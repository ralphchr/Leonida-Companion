//! Moving big folders to another drive and clearing shader caches, without ever losing a file.
use crate::{backup::{self, Change, Save}, hardware, Env, Res};
use serde::Serialize;
use std::{
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::Stdio,
};
use winreg::{enums::*, RegKey};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Size {
    pub files: u64,
    pub bytes: u64,
}

/// Every file under `root` as `(path below root, bytes)`. Links and junctions are never followed.
fn walk(root: &Path) -> std::io::Result<Vec<(PathBuf, u64)>> {
    let (mut out, mut todo) = (vec![], vec![PathBuf::new()]);
    while let Some(rel) = todo.pop() {
        for e in fs::read_dir(root.join(&rel))? {
            let e = e?;
            let t = e.file_type()?;
            if t.is_dir() {
                todo.push(rel.join(e.file_name()));
            } else if t.is_file() {
                out.push((rel.join(e.file_name()), e.metadata()?.len()));
            }
        }
    }
    Ok(out)
}

fn list(root: &Path) -> Res<Vec<(PathBuf, u64)>> {
    walk(root).map_err(|e| format!("Could not read {}: {e}", root.display()))
}

pub fn size(root: &Path) -> Size {
    let files = walk(root).unwrap_or_default();
    Size { files: files.len() as u64, bytes: files.iter().map(|f| f.1).sum() }
}

/// Small folders such as saves: copy, then compare every byte.
pub fn copy_verified(from: &Path, to: &Path) -> Res<()> {
    for (rel, _) in list(from)? {
        let (a, b) = (from.join(&rel), to.join(&rel));
        let run = || {
            fs::create_dir_all(b.parent().unwrap_or(to))?;
            fs::copy(&a, &b)?;
            Ok::<_, std::io::Error>(fs::read(&a)? == fs::read(&b)?)
        };
        match run() {
            Ok(true) => {}
            Ok(false) => return Err(format!("The copy of {} did not match the original.", a.display())),
            Err(e) => return Err(format!("Could not copy {}: {e}", a.display())),
        }
    }
    Ok(())
}

/// Big folders: robocopy on 16 threads, then check that every file arrived at its full size.
pub fn copy_tree(from: &Path, to: &Path, progress: &dyn Fn(u64, u64)) -> Res<Size> {
    let files = list(from)?;
    let total = Size { files: files.len() as u64, bytes: files.iter().map(|f| f.1).sum() };
    let mut child = hardware::hidden("robocopy")
        .args([from, to])
        .args(["/E", "/MT:16", "/R:1", "/W:1", "/XJ", "/NP", "/NDL", "/NC", "/NS", "/NJH", "/NJS"])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start the Windows copy tool: {e}"))?;
    let mut done = 0;
    for line in BufReader::new(child.stdout.take().ok_or("The Windows copy tool gave no output.")?).split(b'\n') {
        if line.is_ok_and(|l| l.iter().any(|c| !c.is_ascii_whitespace())) {
            done += 1;
            if done % 200 == 0 {
                progress(done.min(total.files), total.files);
            }
        }
    }
    // Codes below 8 all mean the copy worked.
    let code = child.wait().map_err(|e| e.to_string())?.code().unwrap_or(16);
    if code >= 8 {
        return Err(format!("Windows could not copy every file (robocopy code {code}). The original folder was not touched."));
    }
    for (rel, bytes) in &files {
        if fs::metadata(to.join(rel)).map(|m| m.len()).ok() != Some(*bytes) {
            return Err(format!("{} did not arrive complete. The original folder was not touched.", rel.display()));
        }
    }
    progress(total.files, total.files);
    Ok(total)
}

pub fn delete_tree(p: &Path) -> Res<()> {
    fs::remove_dir_all(p).map_err(|e| format!("Some old files in {} could not be removed: {e}", p.display()))
}

/// Moves `from` to `to`, points the settings at the new place, and only then removes the old copy.
/// Returns the size moved, and a message when old files were left behind.
pub fn relocate(env: &Env, name: &str, from: &Path, to: &Path, saves: &[PathBuf], config: &[Change], progress: &dyn Fn(u64, u64)) -> Res<(Size, Option<String>)> {
    if !from.is_dir() {
        return Err(format!("{} does not exist.", from.display()));
    }
    if !to.is_absolute() || to.starts_with(from) || from.starts_with(to) {
        return Err("Pick a folder outside the one you are moving.".into());
    }
    if to.exists() && fs::read_dir(to).map_err(|e| e.to_string())?.next().is_some() {
        return Err(format!("{} already has files in it. Pick an empty folder.", to.display()));
    }
    if config.is_empty() {
        return Err("This runner has no setting for that folder, so moving it would break the game.".into());
    }
    let need = size(from).bytes;
    let (free, _) = hardware::free_bytes(to)?;
    if free < need + (1 << 30) {
        return Err(format!("Not enough space. This needs {:.1} GB and the drive has {:.1} GB free.", need as f64 / 1e9 + 1.0, free as f64 / 1e9));
    }
    if !saves.is_empty() {
        backup::create(env, "Saves before moving a folder", &saves.iter().map(|s| Save::Dir(s)).collect::<Vec<_>>())?;
    }
    let moved = copy_tree(from, to, progress)?;
    if let Err(e) = backup::apply_with(env, &format!("Move {name}"), config, &[Save::Moved(from, to)]) {
        // The destination was empty before, so everything in it is our own copy.
        let _ = delete_tree(to);
        return Err(e);
    }
    Ok((moved, delete_tree(from).err()))
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cache {
    pub id: String,
    pub group: String,
    pub label: String,
    pub path: PathBuf,
    pub files: u64,
    pub bytes: u64,
    /// The runner's own GTA VI shaders. Clearing them means a long rebuild.
    pub protected: bool,
}

fn steam_libraries(env: &Env) -> Vec<PathBuf> {
    if env.is_sandbox() {
        return vec![];
    }
    let Ok(root) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam").and_then(|k| k.get_value::<String, _>("SteamPath")) else {
        return vec![];
    };
    let vdf = fs::read_to_string(Path::new(&root).join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let mut v = vec![PathBuf::from(&root)];
    // "path"		"D:\\SteamLibrary"
    v.extend(vdf.lines().filter_map(|l| Some(l.trim().strip_prefix("\"path\"")?.trim().trim_matches('"').replace("\\\\", "\\").into())));
    v
}

pub fn caches(env: &Env, runner_cache: Option<&Path>) -> Vec<Cache> {
    let low = env.profile.join(r"AppData\LocalLow");
    let mut spots: Vec<(&str, String, PathBuf, bool)> = vec![];
    for (base, names) in [
        (env.local.join("NVIDIA"), &["DXCache", "GLCache", "ComputeCache", "OptixCache"][..]),
        (env.appdata.join("NVIDIA"), &["ComputeCache"]),
        (low.join("NVIDIA"), &["DXCache"]),
        (low.join(r"NVIDIA\PerDriverVersion"), &["DXCache", "GLCache"]),
    ] {
        spots.extend(names.iter().map(|n| ("NVIDIA", format!("NVIDIA {n}"), base.join(n), false)));
    }
    spots.push(("Windows", "DirectX shader cache".into(), env.local.join("D3DSCache"), false));
    for n in ["DxCache", "DxcCache", "GLCache", "OglCache", "VkCache"] {
        spots.push(("AMD", format!("AMD {n}"), env.local.join("AMD").join(n), false));
    }
    for lib in steam_libraries(env) {
        spots.push(("Steam", format!("Steam shader cache ({})", lib.display()), lib.join(r"steamapps\shadercache"), false));
    }
    if let Some(c) = runner_cache {
        spots.push(("GTA VI", "GTA VI shaders and textures".into(), c.into(), true));
    }
    let mut seen = std::collections::HashSet::new();
    spots.retain(|s| s.2.is_dir() && seen.insert(s.2.to_string_lossy().to_lowercase().replace('/', "\\")));
    std::thread::scope(|t| {
        let jobs: Vec<_> = spots.iter().map(|s| (s, t.spawn(|| size(&s.2)))).collect();
        jobs.into_iter()
            .map(|((group, label, path, protected), job)| {
                let Size { files, bytes } = job.join().unwrap_or_default();
                Cache { id: path.to_string_lossy().into(), group: (*group).into(), label: label.clone(), path: path.clone(), files, bytes, protected: *protected }
            })
            .collect()
    })
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cleaned {
    pub freed: u64,
    pub removed: u64,
    /// Files another program is using. They are left alone.
    pub skipped: u64,
}

/// Empties the caches with these ids. Only folders from the list above can ever be touched.
pub fn clean(known: &[Cache], ids: &[String], allow_protected: bool, progress: &dyn Fn(u64, u64)) -> Res<Cleaned> {
    let picked: Vec<_> = known.iter().filter(|c| ids.contains(&c.id)).collect();
    if picked.iter().any(|c| c.protected) && !allow_protected {
        return Err("The GTA VI shader cache is protected. Unlock it first if you really want to clear it.".into());
    }
    let total = picked.iter().map(|c| c.files).sum::<u64>().max(1);
    let mut out = Cleaned::default();
    for c in picked {
        for (rel, bytes) in list(&c.path)? {
            match fs::remove_file(c.path.join(&rel)) {
                Ok(()) => {
                    out.removed += 1;
                    out.freed += bytes;
                }
                Err(_) => out.skipped += 1,
            }
            if (out.removed + out.skipped) % 200 == 0 {
                progress((out.removed + out.skipped).min(total), total);
            }
        }
        remove_empty(&c.path);
    }
    progress(total, total);
    Ok(out)
}

/// Removes empty folders below `p`. `remove_dir` refuses anything that still holds a file.
fn remove_empty(p: &Path) {
    for e in fs::read_dir(p).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            remove_empty(&e.path());
            let _ = fs::remove_dir(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{backup, runners::tests::env};

    fn fill(p: &Path) {
        fs::create_dir_all(p.join("7952987A/saves/slot1")).unwrap();
        fs::write(p.join("7952987A/saves/slot1/save.bin"), [7u8; 5000]).unwrap();
        for i in 0..300 {
            fs::write(p.join(format!("f{i}")), vec![1u8; i]).unwrap();
        }
    }

    #[test]
    fn a_folder_moves_and_comes_back() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let (from, to, cfg) = (d.path().join("old data"), d.path().join("new/data"), d.path().join("c.json"));
        fill(&from);
        let text = serde_json::json!({"paths": {"dataDir": from}}).to_string();
        fs::write(&cfg, &text).unwrap();
        let change = Change::Json { file: cfg.clone(), path: vec!["paths".into(), "dataDir".into()], value: serde_json::json!(to) };
        let was = size(&from);
        let (moved, left) = relocate(&e, "data", &from, &to, &[from.join("7952987A/saves")], &[change], &|_, _| {}).unwrap();
        assert_eq!((moved, left, from.exists(), size(&to)), (was, None, false, was));
        assert!(fs::read_to_string(&cfg).unwrap().contains("new"));

        let all = backup::list(&e);
        assert_eq!(all.len(), 2, "one for the saves, one for the move");
        backup::restore(&e, &all[0].id, &|_, _| {}).unwrap();
        assert_eq!((size(&from), to.exists()), (was, false));
        assert_eq!(fs::read_to_string(&cfg).unwrap(), text);
    }

    #[test]
    fn a_bad_move_leaves_everything_alone() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let (from, busy) = (d.path().join("data"), d.path().join("busy"));
        fill(&from);
        fill(&busy);
        let missing = [Change::Json { file: d.path().join("none.json"), path: vec!["a".into(), "b".into()], value: 1.into() }];
        let go = |to: &Path, c: &[Change]| relocate(&e, "data", &from, to, &[], c, &|_, _| {}).is_err();
        assert!(go(&busy, &missing) && go(&from.join("in"), &missing) && go(&d.path().join("x"), &[]));
        assert!(go(&d.path().join("y"), &missing));
        assert!(from.join("f299").exists() && !d.path().join("y").exists());
    }

    #[test]
    fn cleaning_protects_gta_and_skips_files_in_use() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let nv = e.local.join("NVIDIA/DXCache/sub");
        fs::create_dir_all(&nv).unwrap();
        fs::write(nv.join("a"), [0; 100]).unwrap();
        fs::write(nv.join("busy"), [0; 50]).unwrap();
        let gta = d.path().join("cache");
        fill(&gta);
        let all = caches(&e, Some(&gta));
        let ids: Vec<_> = all.iter().filter(|c| c.path.starts_with(d.path())).map(|c| c.id.clone()).collect();
        assert_eq!(ids.len(), 2);
        assert!(clean(&all, &ids, false, &|_, _| {}).is_err());
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(nv.join("busy")).unwrap();
        let r = clean(&all, &ids[..1], false, &|_, _| {}).unwrap();
        assert_eq!((r.freed, r.removed, r.skipped), (100, 1, 1));
        drop(held);
        assert!(nv.join("busy").exists() && gta.join("f1").exists());
    }
}
