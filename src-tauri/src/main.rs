#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Thin layer between the window and `leonida-core`. No decisions are made here.
use leonida_core::{
    adrenalin, backup, crashes::Crash, doctor, hardware, logs::Session, now, optimizer, playtime, runners, settings, storage, Env, Res,
};
use runners::{adapter, Custom, Runner};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager, State};

/// What the app remembers between starts.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Prefs {
    custom: Vec<Custom>,
    selected: Option<String>,
    locks: Vec<String>,
    advanced: bool,
    /// What the last scan turned up. Empty until the player presses Scan.
    found: Option<runners::Found>,
}

struct App {
    env: Env,
    prefs: Mutex<Prefs>,
    runners: Mutex<Vec<Runner>>,
    /// One slow or risky job at a time.
    busy: Mutex<()>,
}

type S<'a> = State<'a, App>;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl App {
    fn save_prefs(&self) -> Res<()> {
        std::fs::create_dir_all(&self.env.home).map_err(|e| e.to_string())?;
        let p = serde_json::to_vec_pretty(&*lock(&self.prefs)).map_err(|e| e.to_string())?;
        backup::write_atomic(&self.env.home.join("config.json"), &p)
    }

    fn detect(&self) {
        let (custom, found) = {
            let p = lock(&self.prefs);
            (p.custom.clone(), p.found.clone().unwrap_or_default())
        };
        let all = runners::detect_all(&self.env, &custom, &found, &runners::runner_processes(&self.env));
        *lock(&self.runners) = all;
    }

    /// The chosen runner, or the most recently played one.
    fn current(&self) -> Option<Runner> {
        let want = lock(&self.prefs).selected.clone();
        let all = lock(&self.runners);
        all.iter().find(|r| Some(&r.key) == want.as_ref()).or(all.first()).cloned()
    }

    fn runner(&self) -> Res<Runner> {
        self.current().ok_or("No runner was found. Add yours with the runner menu at the top.".into())
    }

    fn running(&self, r: &Runner) -> Vec<hardware::Proc> {
        let own = r.exe.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().to_lowercase());
        let mut all = runners::runner_processes(&self.env);
        if r.spec == "custom" {
            all.extend(hardware::processes(&|n| Some(n) == own.as_deref()));
        }
        adapter(r.spec).is_running(r, &all)
    }

    /// Refuses to continue while the runner is open, because it would write its old settings back.
    fn closed(&self, r: &Runner) -> Res<()> {
        let open = self.running(r);
        match open.first() {
            None => Ok(()),
            Some(p) => Err(format!("RUNNING:{} is open. Close it first, or it will write its old settings back.", p.name)),
        }
    }

    fn every_runner_closed(&self) -> Res<()> {
        let all = lock(&self.runners).clone();
        all.iter().try_for_each(|r| self.closed(r))
    }
}

/// Runs slow work off the UI thread. Every command goes through here.
async fn work<T: Send + 'static>(app: tauri::AppHandle, f: impl FnOnce(&App, &tauri::AppHandle) -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(move || f(&app.state::<App>(), &app)).await.map_err(|e| format!("Something went wrong inside the app: {e}"))?
}

fn progress(h: &tauri::AppHandle) -> impl Fn(u64, u64) + '_ {
    move |done, total| drop(h.emit("progress", json!({ "done": done, "total": total })))
}

#[tauri::command]
fn get_prefs(app: S) -> Prefs {
    lock(&app.prefs).clone()
}

#[tauri::command]
fn set_prefs(app: S, locks: Vec<String>, advanced: bool) -> Res<()> {
    {
        let mut p = lock(&app.prefs);
        (p.locks, p.advanced) = (locks, advanced);
    }
    app.save_prefs()
}

#[tauri::command]
fn catalog() -> &'static [settings::Setting] {
    settings::ALL
}

/// Searches every drive, remembers what it finds, and brings in playtime kept by other tools.
#[tauri::command]
async fn search(h: tauri::AppHandle) -> Res<Value> {
    work(h, |app, h| {
        let _one = lock(&app.busy);
        let (folders, last) = (AtomicUsize::new(0), Mutex::new(Instant::now()));
        let found = runners::search(&runners::search_roots(&app.env), &|n, dir| {
            folders.fetch_max(n, Relaxed);
            // Ten updates a second look live and cost nothing.
            if let Ok(mut t) = last.try_lock() {
                if t.elapsed() > Duration::from_millis(100) {
                    *t = Instant::now();
                    let _ = h.emit("searching", json!({ "folders": n, "dir": dir }));
                }
            }
        });
        let folders = folders.into_inner();
        let _ = h.emit("searching", json!({ "folders": folders, "dir": "" }));
        let histories = found.histories.clone();
        lock(&app.prefs).found = Some(found);
        app.save_prefs()?;
        app.detect();
        let mut added = 0;
        if let Some(r) = app.current() {
            // The logs go first, because they know the loading times.
            playtime::record(&app.env, adapter(r.spec).parse_playtime(&r).unwrap_or_default())?;
            for f in histories.iter().filter(|f| !f.starts_with(&app.env.home)) {
                // Another program may use the same file name for something else.
                added += playtime::import(&app.env, f, &r.key).unwrap_or(0);
            }
        }
        Ok(json!({ "folders": folders, "added": added }))
    })
    .await
}

#[tauri::command]
async fn overview(h: tauri::AppHandle, refresh: bool) -> Res<Value> {
    work(h, move |app, _| {
        if refresh || lock(&app.runners).is_empty() {
            app.detect();
        }
        let hw = hardware::read();
        let current = app.current();
        let running = current.as_ref().map(|r| app.running(r)).unwrap_or_default();
        let seen = current.as_ref().and_then(|r| r.title.as_deref()).and_then(optimizer::Telemetry::read);
        let game = current.as_ref().and_then(|r| r.game.as_ref()).map(|g| g.join(runners::GAME_EXE)).filter(|p| p.is_file());
        Ok(json!({ "budgetMb": optimizer::budget(&hw, seen.as_ref()), "hardware": hw, "runners": *lock(&app.runners), "current": current, "running": running, "telemetry": seen, "gameExe": game }))
    })
    .await
}

#[tauri::command]
fn select_runner(app: S, key: String) -> Res<()> {
    lock(&app.prefs).selected = Some(key);
    app.save_prefs()
}

#[tauri::command]
async fn add_runner(h: tauri::AppHandle, custom: Custom) -> Res<()> {
    work(h, move |app, _| {
        if !custom.exe.is_file() || custom.name.trim().is_empty() {
            return Err("Pick the runner's .exe file and give it a name.".into());
        }
        {
            let mut p = lock(&app.prefs);
            p.custom.retain(|c| c.name != custom.name);
            p.selected = Some(format!("custom:{}", custom.name));
            p.custom.push(custom);
        }
        app.save_prefs()?;
        app.detect();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn remove_runner(h: tauri::AppHandle, name: String) -> Res<()> {
    work(h, move |app, _| {
        lock(&app.prefs).custom.retain(|c| c.name != name);
        app.save_prefs()?;
        app.detect();
        Ok(())
    })
    .await
}

/// Asks the runner to close and waits up to 12 seconds. Never kills it, so no save can be lost.
#[tauri::command]
async fn close_runner(h: tauri::AppHandle) -> Res<()> {
    work(h, |app, _| {
        let r = app.runner()?;
        hardware::close_politely(&app.running(&r).iter().map(|p| p.pid).collect::<Vec<_>>());
        for _ in 0..48 {
            if app.running(&r).is_empty() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err("It is still open. It may be asking you to confirm. Close it by hand and try again.".into())
    })
    .await
}

#[derive(Serialize)]
struct Settings {
    values: Map<String, Value>,
    plan: optimizer::Plan,
}

#[tauri::command]
async fn plan(h: tauri::AppHandle, goal: optimizer::Goal) -> Res<Settings> {
    work(h, move |app, _| {
        let r = app.runner()?;
        let a = adapter(r.spec);
        let values = a.read_config(&app.env, &r)?;
        let seen = r.title.as_deref().and_then(optimizer::Telemetry::read);
        let locks = lock(&app.prefs).locks.clone();
        let mut plan = a.get_optimizer_rules(&hardware::read(), &values, goal, &locks, seen.as_ref());
        plan.warnings.extend(optimizer::frame_warp_problem(r.exe.as_deref(), &values));
        Ok(Settings { values, plan })
    })
    .await
}

/// The values in the real files, and what the game's log says about them.
#[tauri::command]
async fn read_settings(h: tauri::AppHandle) -> Res<Value> {
    work(h, |app, _| {
        let r = app.runner()?;
        let a = adapter(r.spec);
        let values = a.read_config(&app.env, &r)?;
        let saved = r.settings.as_deref().map_or(0.0, runners::changed);
        let proof = settings::proof(&values, &a.parse_logs(&r).unwrap_or_default(), saved);
        Ok(json!({ "values": values, "proof": proof }))
    })
    .await
}

#[tauri::command]
async fn apply(h: tauri::AppHandle, label: String, changes: Vec<(String, Value)>) -> Res<Option<backup::Manifest>> {
    work(h, move |app, _| {
        let _one = lock(&app.busy);
        let r = app.runner()?;
        app.closed(&r)?;
        let seen = r.title.as_deref().and_then(optimizer::Telemetry::read);
        let limit = optimizer::budget(&hardware::read(), seen.as_ref());
        adapter(r.spec).write_config_minimal(&app.env, &r, &label, &changes, limit)
    })
    .await
}

#[tauri::command]
async fn diagnose(h: tauri::AppHandle) -> Res<Value> {
    work(h, |app, _| {
        let r = app.runner()?;
        let a = adapter(r.spec);
        let now = a.read_config(&app.env, &r)?;
        let sessions: Vec<Session> = a.parse_logs(&r)?;
        let crashes: Vec<Crash> = a.parse_crashes(&r);
        let seen = r.title.as_deref().and_then(optimizer::Telemetry::read);
        let env = backup::env_list(&app.env, runners::ENV_PREFIXES);
        let hw = hardware::read();
        let findings = doctor::diagnose(&doctor::Input {
            hw: &hw,
            now: &now,
            sessions: &sessions,
            crashes: &crashes,
            seen: seen.as_ref(),
            env: &env,
            exe_dir: r.exe.as_deref().and_then(Path::parent),
        });
        let last = sessions.iter().rev().find(|s| s.perf.reports > 0);
        let vars: Vec<_> = env.iter().map(|(n, v)| json!({ "name": n, "value": v, "risk": doctor::risky_env(n, v) })).collect();
        Ok(json!({ "findings": findings, "bottleneck": doctor::bottleneck(last, &now), "crashes": crashes, "last": last, "env": vars, "hasLogs": r.logs.is_some() }))
    })
    .await
}

#[tauri::command]
async fn set_env(h: tauri::AppHandle, changes: Vec<(String, Option<String>)>) -> Res<()> {
    work(h, move |app, _| {
        let ok = |n: &str| runners::ENV_PREFIXES.iter().any(|p| n.starts_with(p)) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !changes.iter().all(|c| ok(&c.0)) {
            return Err("Only runner variables can be changed here.".into());
        }
        let c: Vec<_> = changes.into_iter().map(|(name, value)| backup::Change::Env { name, value }).collect();
        backup::apply(&app.env, "Windows variables", &c).map(|_| ())
    })
    .await
}

#[tauri::command]
async fn fix_pagefile(h: tauri::AppHandle) -> Res<()> {
    work(h, |app, _| hardware::manage_pagefile(&app.env)).await
}

#[tauri::command]
async fn folders(h: tauri::AppHandle) -> Res<Value> {
    work(h, |app, _| {
        let Some(r) = app.current() else { return Ok(json!([])) };
        let a = adapter(r.spec);
        let list: Vec<_> = a
            .get_relocatable_dirs(&r)
            .into_iter()
            .map(|f| {
                let movable = !a.relocate_edits(&app.env, &r, f.id, &f.path).is_empty();
                json!({ "id": f.id, "label": f.label, "size": storage::size(&f.path), "path": f.path, "movable": movable })
            })
            .collect();
        Ok(json!(list))
    })
    .await
}

#[tauri::command]
async fn relocate(h: tauri::AppHandle, id: String, parent: PathBuf) -> Res<Value> {
    work(h, move |app, h| {
        let _one = lock(&app.busy);
        let r = app.runner()?;
        app.closed(&r)?;
        let a = adapter(r.spec);
        let f = a.get_relocatable_dirs(&r).into_iter().find(|f| f.id == id).ok_or("That folder no longer exists.")?;
        let to = parent.join(&r.name).join(f.id);
        let saves = r.title.iter().map(|t| t.join("saves")).filter(|s| s.is_dir() && s.starts_with(&f.path)).collect::<Vec<_>>();
        let edits = a.relocate_edits(&app.env, &r, f.id, &to);
        let done = storage::relocate(&app.env, f.label, &f.path, &to, &saves, &edits, &progress(h));
        app.detect();
        let (size, left) = done?;
        Ok(json!({ "size": size, "to": to, "leftover": left }))
    })
    .await
}

#[tauri::command]
async fn caches(h: tauri::AppHandle) -> Res<Vec<storage::Cache>> {
    work(h, |app, _| Ok(storage::caches(&app.env, app.current().and_then(|r| r.cache).as_deref()))).await
}

#[tauri::command]
async fn clean(h: tauri::AppHandle, ids: Vec<String>, unlocked: bool) -> Res<storage::Cleaned> {
    work(h, move |app, h| {
        let _one = lock(&app.busy);
        if unlocked {
            app.closed(&app.runner()?)?;
        }
        let known = storage::caches(&app.env, app.current().and_then(|r| r.cache).as_deref());
        storage::clean(&known, &ids, unlocked, &progress(h))
    })
    .await
}

#[tauri::command]
async fn bindings(h: tauri::AppHandle) -> Res<Value> {
    work(h, |app, _| {
        let r = app.runner()?;
        let Some(file) = r.bindings.filter(|p| p.is_file()) else { return Ok(Value::Null) };
        let text = std::fs::read_to_string(&file).map_err(|e| format!("Could not read {}: {e}", file.display()))?;
        let keys: Vec<_> = leonida_core::edit::ini_lines(&text).into_iter().map(|l| json!([l.1, l.2])).collect();
        Ok(json!({ "file": file, "keys": keys }))
    })
    .await
}

/// The runner reloads `bindings.ini` while you play, so this one is safe with the game open.
#[tauri::command]
async fn set_binding(h: tauri::AppHandle, key: String, value: String) -> Res<()> {
    work(h, move |app, _| {
        let file = app.runner()?.bindings.filter(|p| p.is_file()).ok_or("No controls file yet. Start the game once to create it.")?;
        let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let line = leonida_core::edit::ini_lines(&text).into_iter().find(|l| l.1 == key);
        let section = line.map(|l| l.0).unwrap_or_default();
        backup::apply(&app.env, &format!("Controls: {key}"), &[backup::Change::Ini { file, section, key, value: Some(value) }]).map(|_| ())
    })
    .await
}

#[tauri::command]
async fn backups(h: tauri::AppHandle) -> Res<Vec<backup::Manifest>> {
    work(h, |app, _| Ok(backup::list(&app.env))).await
}

#[tauri::command]
async fn restore(h: tauri::AppHandle, id: String) -> Res<()> {
    work(h, move |app, h| {
        let _one = lock(&app.busy);
        app.every_runner_closed()?;
        let done = backup::restore(&app.env, &id, &progress(h));
        app.detect();
        done
    })
    .await
}

/// The game itself, not its launcher.
fn live_since(app: &App, r: &Runner) -> Option<f64> {
    let game = r.exe.as_deref()?.file_name()?.to_string_lossy().to_lowercase();
    app.running(r).iter().filter(|p| p.name.to_lowercase() == game && p.started > 0.0).map(|p| p.started).reduce(f64::min)
}

#[tauri::command]
async fn playtime_summary(h: tauri::AppHandle) -> Res<Value> {
    work(h, |app, _| {
        let r = app.runner()?;
        let all = playtime::record(&app.env, adapter(r.spec).parse_playtime(&r)?)?;
        let s = playtime::summary(all, &r.key, live_since(app, &r), now());
        let amd = adrenalin::status(&app.env, r.exe.as_deref());
        Ok(json!({ "summary": s, "adrenalin": amd, "fromLogs": r.logs.is_some() }))
    })
    .await
}

#[tauri::command]
async fn import_history(h: tauri::AppHandle, file: PathBuf) -> Res<usize> {
    work(h, move |app, _| playtime::import(&app.env, &file, &app.runner()?.key)).await
}

#[tauri::command]
async fn sync_adrenalin(h: tauri::AppHandle) -> Res<()> {
    work(h, |app, _| {
        let _one = lock(&app.busy);
        let r = app.runner()?;
        let exe = r.exe.clone().ok_or("This runner has no .exe to add.")?;
        let icon = r.game.as_ref().map(|g| g.join("xbs_logo_480.png")).filter(|p| p.is_file());
        let all = playtime::record(&app.env, adapter(r.spec).parse_playtime(&r)?)?;
        let total = playtime::summary(all, &r.key, live_since(app, &r), now()).total_seconds;
        adrenalin::sync(&app.env, &exe, icon.as_deref(), (total / 60.0) as u64)
    })
    .await
}

/// Tracks runners that keep no log we can read, by watching their program.
fn watch(h: tauri::AppHandle) {
    let mut open: HashMap<String, f64> = HashMap::new();
    let mut tick = 0u32;
    loop {
        std::thread::sleep(Duration::from_secs(10));
        tick += 1;
        let app = h.state::<App>();
        let silent: Vec<Runner> = lock(&app.runners).iter().filter(|r| r.logs.is_none() && r.spec != "americas").cloned().collect();
        let mut seen = vec![];
        for r in silent {
            match (live_since(&app, &r), open.get(&r.key).copied()) {
                (Some(start), _) => {
                    open.insert(r.key.clone(), start);
                    // Once a minute is enough to lose almost nothing if the PC loses power.
                    if tick.is_multiple_of(6) {
                        seen.push(playtime::Played::from_process(start, now(), &r.key, "Interrupted"));
                    }
                }
                (None, Some(start)) => {
                    open.remove(&r.key);
                    seen.push(playtime::Played::from_process(start, now(), &r.key, "Completed"));
                }
                _ => {}
            }
        }
        if !seen.is_empty() {
            let _ = playtime::record(&app.env, seen);
        }
    }
}

fn main() {
    let env = Env::system().unwrap_or_else(|e| panic!("{e}"));
    let prefs = std::fs::read(env.home.join("config.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(App { env, prefs: Mutex::new(prefs), runners: Mutex::default(), busy: Mutex::default() })
        .invoke_handler(tauri::generate_handler![
            get_prefs, set_prefs, catalog, overview, select_runner, add_runner, remove_runner, close_runner, search, plan, read_settings, apply, diagnose, set_env,
            fix_pagefile, folders, relocate, caches, clean, bindings, set_binding, backups, restore, playtime_summary, import_history, sync_adrenalin
        ])
        .setup(|app| {
            let h = app.handle().clone();
            std::thread::spawn(move || watch(h));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
