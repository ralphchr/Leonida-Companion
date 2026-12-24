//! Every change goes through here: save the original first, write safely, and be able to undo it.
use crate::{edit, iso, now, storage, Env, Res};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io::Write, path::{Path, PathBuf}};
use winreg::{enums::*, RegKey};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Entry {
    File { path: PathBuf, stored: String, existed: bool },
    Dir { path: PathBuf, stored: String },
    Env { name: String, value: Option<String> },
    /// `path` used to live here and was moved to `to`.
    Moved { path: PathBuf, to: PathBuf },
    Note { text: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub id: String,
    pub label: String,
    pub created_utc: String,
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub restored: bool,
}

/// What to save before a change.
#[derive(Clone)]
pub enum Save<'a> {
    File(&'a Path),
    Dir(&'a Path),
    Env(&'a str),
    Moved(&'a Path, &'a Path),
    Note(String),
}

fn io<T>(what: &str, p: &Path, r: std::io::Result<T>) -> Res<T> {
    r.map_err(|e| format!("Could not {what} {}: {e}", p.display()))
}

pub fn write_atomic(path: &Path, data: &[u8]) -> Res<()> {
    let tmp = path.with_file_name(format!("{}.leonida-tmp", path.file_name().unwrap_or_default().to_string_lossy()));
    let run = || {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    };
    let done = run();
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    io("save", path, done)
}

pub fn create(env: &Env, label: &str, saves: &[Save]) -> Res<Manifest> {
    let stamp = iso(now()).replace(['-', ':'], "").replace(['T', '.'], "-").replace('Z', "");
    let slug: String = label.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).take(40).collect();
    let root = env.home.join("backups");
    let mut id = format!("{stamp}-{slug}");
    while root.join(&id).exists() {
        id.push('x');
    }
    let dir = root.join(&id);
    io("create", &dir, fs::create_dir_all(&dir))?;
    let mut entries = vec![];
    for (i, s) in saves.iter().enumerate() {
        entries.push(match s {
            Save::File(p) => {
                let stored = format!("{i}_{}", p.file_name().unwrap_or_default().to_string_lossy());
                let existed = p.exists();
                if existed {
                    let data = io("read", p, fs::read(p))?;
                    io("write", &dir, fs::write(dir.join(&stored), &data))?;
                    if fs::read(dir.join(&stored)).ok().as_ref() != Some(&data) {
                        return Err(format!("The backup of {} did not verify, so nothing was changed.", p.display()));
                    }
                }
                Entry::File { path: p.to_path_buf(), stored, existed }
            }
            Save::Dir(p) => {
                let stored = format!("{i}_{}", p.file_name().unwrap_or_default().to_string_lossy());
                storage::copy_verified(p, &dir.join(&stored))?;
                Entry::Dir { path: p.to_path_buf(), stored }
            }
            Save::Env(n) => Entry::Env { name: (*n).into(), value: env_get(env, n) },
            Save::Moved(a, b) => Entry::Moved { path: a.to_path_buf(), to: b.to_path_buf() },
            Save::Note(t) => Entry::Note { text: t.clone() },
        });
    }
    let m = Manifest { id, label: label.into(), created_utc: iso(now()), entries, restored: false };
    write_manifest(&dir, &m)?;
    write_atomic(&dir.join("rollback.ps1"), include_bytes!("rollback.ps1"))?;
    Ok(m)
}

fn write_manifest(dir: &Path, m: &Manifest) -> Res<()> {
    write_atomic(&dir.join("manifest.json"), serde_json::to_string_pretty(m).map_err(|e| e.to_string())?.as_bytes())
}

pub fn list(env: &Env) -> Vec<Manifest> {
    let mut all: Vec<Manifest> = fs::read_dir(env.home.join("backups"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| serde_json::from_slice(&fs::read(d.path().join("manifest.json")).ok()?).ok())
        .collect();
    all.sort_by(|a, b| b.id.cmp(&a.id));
    all
}

/// Undoes one backup. What is there now is backed up first, so an undo can be undone.
pub fn restore(env: &Env, id: &str, progress: &dyn Fn(u64, u64)) -> Res<()> {
    let mut m = list(env).into_iter().find(|m| m.id == id).ok_or("That backup no longer exists.")?;
    let dir = env.home.join("backups").join(&m.id);
    let mut saves = vec![];
    for e in &m.entries {
        match e {
            Entry::File { path, .. } => saves.push(Save::File(path)),
            Entry::Dir { path, .. } if path.exists() => saves.push(Save::Dir(path)),
            Entry::Env { name, .. } => saves.push(Save::Env(name)),
            Entry::Moved { path, to } if to.exists() => saves.push(Save::Moved(to, path)),
            _ => {}
        }
    }
    create(env, &format!("Before undoing: {}", m.label), &saves)?;
    // Folders first, so restored settings never point at a missing folder.
    let mut leftovers = vec![];
    for e in &m.entries {
        if let Entry::Moved { path, to } = e {
            if to.exists() {
                storage::copy_tree(to, path, progress)?;
                leftovers.push(to);
            }
        }
    }
    for e in &m.entries {
        match e {
            Entry::File { path, stored, existed: true } => {
                write_atomic(path, &io("read", path, fs::read(dir.join(stored)))?)?;
            }
            Entry::File { path, .. } if path.exists() => io("remove", path, fs::remove_file(path))?,
            Entry::Dir { path, stored } => storage::copy_verified(&dir.join(stored), path)?,
            Entry::Env { name, value } => env_set(env, name, value.as_deref())?,
            _ => {}
        }
    }
    for p in leftovers {
        storage::delete_tree(p)?;
    }
    m.restored = true;
    write_manifest(&dir, &m)
}

/// One change to one file or variable.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Json { file: PathBuf, path: Vec<String>, value: Value },
    Ini { file: PathBuf, section: String, key: String, value: Option<String> },
    Env { name: String, value: Option<String> },
}

fn read_text(p: &Path) -> Res<String> {
    if !p.exists() {
        return Ok(String::new());
    }
    String::from_utf8(io("read", p, fs::read(p))?).map_err(|_| format!("{} is not a text file we can edit safely.", p.display()))
}

pub fn apply(env: &Env, label: &str, changes: &[Change]) -> Res<Option<Manifest>> {
    apply_with(env, label, changes, &[])
}

/// Works out every new file first, backs up, then writes. A failed write puts the originals back.
/// `also` is saved in the same backup. Returns `None` when nothing needed to change.
pub fn apply_with(env: &Env, label: &str, changes: &[Change], also: &[Save]) -> Res<Option<Manifest>> {
    let mut files: Vec<(PathBuf, String, String)> = vec![];
    for c in changes {
        let (Change::Json { file, .. } | Change::Ini { file, .. }) = c else { continue };
        if !files.iter().any(|f| f.0 == *file) {
            let t = read_text(file)?;
            files.push((file.clone(), t.clone(), t));
        }
        let text = &mut files.iter_mut().find(|f| f.0 == *file).expect("just added").2;
        *text = match c {
            Change::Json { path, value, .. } => edit::json_set(text, &path.iter().map(String::as_str).collect::<Vec<_>>(), value)?,
            Change::Ini { section, key, value, .. } => edit::ini_set(text, section, key, value.as_deref())?,
            Change::Env { .. } => unreachable!("skipped above"),
        };
    }
    files.retain(|f| f.1 != f.2);
    let vars: Vec<_> = changes
        .iter()
        .filter_map(|c| match c {
            Change::Env { name, value } if env_get(env, name) != *value => Some((name, value)),
            _ => None,
        })
        .collect();
    if files.is_empty() && vars.is_empty() && also.is_empty() {
        return Ok(None);
    }
    let saves: Vec<_> = also.iter().cloned().chain(files.iter().map(|f| Save::File(&f.0))).chain(vars.iter().map(|v| Save::Env(v.0))).collect();
    let m = create(env, label, &saves)?;
    for (i, (path, old, new)) in files.iter().enumerate() {
        let wrote = if read_text(path)? == *old {
            write_atomic(path, new.as_bytes())
        } else {
            Err(format!("{} changed while we were saving. Close the launcher and try again.", path.display()))
        };
        if let Err(e) = wrote {
            for (p, o, _) in &files[..i] {
                write_atomic(p, o.as_bytes())?;
            }
            return Err(e);
        }
    }
    for (name, value) in vars {
        env_set(env, name, value.as_deref())?;
    }
    Ok(Some(m))
}

pub fn env_get(env: &Env, name: &str) -> Option<String> {
    RegKey::predef(HKEY_CURRENT_USER).open_subkey(&env.env_key).ok()?.get_value(name).ok()
}

/// The player's own variables that belong to a runner.
pub fn env_list(env: &Env, prefixes: &[&str]) -> Vec<(String, String)> {
    let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(&env.env_key) else { return vec![] };
    k.enum_values()
        .flatten()
        .filter(|(n, _)| prefixes.iter().any(|p| n.to_ascii_uppercase().starts_with(p)))
        .map(|(n, _)| (n.clone(), k.get_value(&n).unwrap_or_default()))
        .collect()
}

pub fn env_set(env: &Env, name: &str, value: Option<&str>) -> Res<()> {
    let fail = |e: std::io::Error| format!("Could not change the variable {name}: {e}");
    let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(&env.env_key).map_err(fail)?;
    match value {
        Some(v) => k.set_value(name, &v).map_err(fail)?,
        None => match k.delete_value(name) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(e)),
            _ => {}
        },
    }
    if env.env_key != "Environment" {
        return Ok(());
    }
    // Tells Explorer, so programs started from now on see the change.
    use windows::{core::w, Win32::{Foundation::*, UI::WindowsAndMessaging::*}};
    unsafe {
        let area = w!("Environment");
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(area.as_ptr() as isize), SMTO_ABORTIFHUNG, 200, None);
    }
    Ok(())
}
