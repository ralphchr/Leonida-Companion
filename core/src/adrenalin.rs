//! Optional: lists the runner in AMD Software: Adrenalin as Grand Theft Auto VI, with its playtime.
use crate::{backup::{self, Change}, hardware, Env, Res};
use serde::Serialize;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, thread::sleep, time::Duration};

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub available: bool,
    pub listed: bool,
    pub minutes: u64,
}

fn db(env: &Env) -> PathBuf {
    env.local.join(r"AMD\CN\gmdb.blb")
}

fn games(env: &Env) -> Res<Vec<Value>> {
    let raw = fs::read_to_string(db(env)).map_err(|e| format!("Could not read the AMD game list: {e}"))?;
    let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).map_err(|_| "The AMD game list has a format we do not know.")?;
    v["games"].as_array().cloned().ok_or("The AMD game list has a format we do not know.".into())
}

fn find(games: &[Value], exe: &Path) -> Option<usize> {
    let exe = exe.to_string_lossy();
    games.iter().position(|g| g["exe_path"].as_str().is_some_and(|p| p.eq_ignore_ascii_case(&exe)))
}

pub fn status(env: &Env, exe: Option<&Path>) -> Status {
    let Ok(g) = games(env) else { return Status::default() };
    let hit = exe.and_then(|e| find(&g, e)).map(|i| &g[i]);
    Status { available: true, listed: hit.is_some(), minutes: hit.and_then(|h| h["total_played_mins"].as_u64()).unwrap_or(0) }
}

/// The edits that add or update the runner's entry.
pub fn changes(env: &Env, exe: &Path, icon: Option<&Path>, minutes: u64) -> Res<Vec<Change>> {
    let g = games(env)?;
    let image = icon.unwrap_or(exe);
    let set = |i: &str, k: &str, value: Value| Change::Json { file: db(env), path: vec!["games".into(), i.into(), k.into()], value };
    if let Some(i) = find(&g, exe) {
        let n = i.to_string();
        // Adrenalin counts by itself as well, so never lower its number.
        let minutes = minutes.max(g[i]["total_played_mins"].as_u64().unwrap_or(0));
        return Ok(vec![set(&n, "title", json!("Grand Theft Auto VI")), set(&n, "image_info", json!(image)), set(&n, "total_played_mins", json!(minutes))]);
    }
    let guid = unsafe { windows::Win32::System::Com::CoCreateGuid() }.map_err(|e| e.to_string())?;
    // The same fields Adrenalin writes when you add a program by hand.
    let entry = json!({
        "amdId": -1, "appDisplayScalingSet": "FALSE", "appHistogramCapture": "FALSE", "arguments": "",
        "athena_support": "FALSE", "auto_enable_ps_state": "USEGLOBAL", "averageFPS": -1,
        "color_enabled": "FALSE", "colors": [], "commandline": "", "exe_path": exe,
        "eyefinity_enabled": "FALSE", "framegen_enabled": 0, "freeSyncForceSet": "FALSE",
        "guid": format!("{{{guid:?}}}").to_lowercase(), "has_framegen_profile": "FALSE", "has_upscaling_profile": "FALSE",
        "hidden": "FALSE", "image_info": image, "install_location": "", "installer_id": "",
        "is_appforlink": "FALSE", "is_favourite": "FALSE", "last_played_mins": 0, "lastlaunchtime": "",
        "lastperformancereporttime": "", "lnk_path": "", "manual": "TRUE", "origin_id": -1, "overdrive": [],
        "overdrive_enabled": "FALSE", "percentile95_msec": -1, "profileCustomized": "FALSE",
        "profileEnabled": "TRUE", "rayTracing": "FALSE", "rendering_process": "", "revertuserprofiletype": -1,
        "smartshift_enabled": "FALSE", "special_flags": "", "steam_id": -1, "title": "Grand Theft Auto VI",
        "total_played_mins": minutes, "uninstall_location": -1, "uninstalled": "FALSE", "uplay_id": -1,
        "upscaling_enabled": "FALSE", "upscaling_sharpness": 75, "upscaling_target_resolution": "",
        "upscaling_use_borderless": "FALSE", "useEyefinity": "FALSE", "userprofiletype": 4, "week_played_mins": 0
    });
    Ok(vec![Change::Json { file: db(env), path: vec!["games".into(), "-".into()], value: entry }])
}

/// Closes Adrenalin, edits its list, and starts it again. It rewrites the file on exit, so order matters.
pub fn sync(env: &Env, exe: &Path, icon: Option<&Path>, minutes: u64) -> Res<()> {
    // A sandbox run must not close the player's real Adrenalin.
    let running = || if env.is_sandbox() { vec![] } else { hardware::processes(&|n| n == "radeonsoftware.exe") };
    let app = running().into_iter().find_map(|p| p.path);
    if !running().is_empty() {
        let _ = hardware::hidden("taskkill").args(["/IM", "RadeonSoftware.exe"]).output();
        for _ in 0..20 {
            sleep(Duration::from_millis(250));
            if running().is_empty() {
                break;
            }
        }
        // It lives in the tray and often ignores a polite close.
        if !running().is_empty() {
            let _ = hardware::hidden("taskkill").args(["/F", "/IM", "RadeonSoftware.exe"]).output();
            sleep(Duration::from_millis(500));
        }
    }
    let done = changes(env, exe, icon, minutes).and_then(|c| backup::apply(env, "AMD Adrenalin game list", &c));
    if let Some(app) = app {
        let _ = hardware::hidden(&app.to_string_lossy()).spawn();
    }
    done.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_then_updates_without_touching_other_games() {
        let d = tempfile::tempdir().unwrap();
        let e = crate::runners::tests::env(d.path());
        fs::create_dir_all(db(&e).parent().unwrap()).unwrap();
        let before = "{\n    \"games\": [\n        {\n            \"exe_path\": \"C:\\\\osu.exe\",\n            \"title\": \"osu!\",\n            \"total_played_mins\": 17\n        }\n    ],\n    \"lst\": 2\n}";
        fs::write(db(&e), before).unwrap();
        let exe = Path::new(r"D:\Games\VODKA\vodka.exe");
        assert!(!status(&e, Some(exe)).listed);
        backup::apply(&e, "amd", &changes(&e, exe, None, 90).unwrap()).unwrap();
        assert_eq!((status(&e, Some(exe)).listed, status(&e, Some(exe)).minutes), (true, 90));
        backup::apply(&e, "amd", &changes(&e, exe, None, 40).unwrap()).unwrap();
        assert_eq!(status(&e, Some(exe)).minutes, 90, "never lowers the count");
        let now = fs::read_to_string(db(&e)).unwrap();
        assert!(now.starts_with(&before[..before.find("\n    ],").unwrap()]) && now.ends_with("\"lst\": 2\n}"));
        assert_eq!(games(&e).unwrap().len(), 2);
    }
}
