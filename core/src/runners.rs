//! One adapter per kind of runner. The rest of the app only talks to `RunnerAdapter`.
use crate::{
    backup::{self, Change},
    crashes::{self, Crash},
    hardware::{self, Hardware, Proc},
    logs::{self, Session},
    optimizer::{self, Goal, Plan, Telemetry},
    playtime::Played,
    settings::{self, Place},
    edit, Env, Res,
};
use memchr::memmem;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        Mutex, OnceLock,
    },
};

pub const TITLE: &str = "7952987A";
pub const GAME_EXE: &str = "game_scarlett_master.exe";

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Family {
    /// VODKA, larp and their forks: settings files, logs and crash reports we can read.
    Larp,
    /// Tuned with Windows user variables.
    Env,
    /// Only the running program can be watched.
    Process,
}

#[derive(Debug)]
pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub tier: u8,
    pub family: Family,
    pub exes: &'static [&'static str],
    pub launchers: &'static [&'static str],
    /// For forks that kept the original file name: a word the folder must contain.
    pub hints: &'static [&'static str],
    /// Folders below `%LOCALAPPDATA%` the runner is known to use.
    pub homes: &'static [&'static str],
    pub env_prefix: &'static str,
}

const fn spec(id: &'static str, name: &'static str, tier: u8, family: Family, exes: &'static [&'static str], launchers: &'static [&'static str]) -> Spec {
    let env_prefix = match family {
        Family::Larp => "LARP_",
        _ => "",
    };
    Spec { id, name, tier, family, exes, launchers, hints: &[], homes: &[], env_prefix }
}

/// Forks with hints come first, so the plain name is only used when nothing more exact fits.
pub static SPECS: &[Spec] = &[
    Spec { hints: &["rdna", "vodka-amd"], ..spec("vodka-rdna", "VODKA RDNA", 1, Family::Larp, &["vodka.exe", "vodka-rdna.exe"], &["vodka-launcher.exe", "vodka-rdna-launcher.exe"]) },
    spec("vodka", "VODKA", 1, Family::Larp, &["vodka.exe"], &["vodka-launcher.exe"]),
    Spec { hints: &["more-better", "morebetter", "znver5"], homes: &["larp-more-better"], ..spec("larp-more-better", "Larp More Better", 1, Family::Larp, &["larp.exe", "larp-znver5.exe"], &["larp-launcher.exe"]) },
    Spec { hints: &["amd", "rdna"], ..spec("larp-amd", "larp AMD", 1, Family::Larp, &["larp.exe", "larp-amd.exe"], &["larp-launcher.exe"]) },
    Spec { homes: &["larp"], ..spec("larp", "larp", 1, Family::Larp, &["larp.exe"], &["larp-launcher.exe"]) },
    Spec { homes: &["darner"], ..spec("darner", "Darner", 1, Family::Larp, &["darner.exe"], &["darner-launcher.exe"]) },
    spec("clancy", "Clancy", 1, Family::Larp, &["clancy.exe"], &["clancy-launcher.exe"]),
    spec("oceandrive", "OceanDrive", 1, Family::Larp, &["oceandrive.exe"], &["oceandrive-launcher.exe"]),
    spec("tequila", "Tequila", 1, Family::Larp, &["tequila.exe"], &["tequila-launcher.exe"]),
    spec("whiskey", "Whiskey", 1, Family::Larp, &["whiskey.exe"], &["whiskey-launcher.exe"]),
    spec("americas", "AmericasLauncher", 2, Family::Process, &["americaslauncher.exe"], &[]),
    Spec { hints: &["revictory"], homes: &["revictory"], env_prefix: "VICTORY_", ..spec("revictory", "ReVIctory", 2, Family::Env, &["victory.exe", "revictory.exe"], &[]) },
    Spec { hints: &["cgbj"], env_prefix: "VICTORY_", ..spec("cgbj", "CGBJ", 2, Family::Env, &["victory.exe", "cgbj.exe"], &[]) },
    Spec { homes: &["victory"], env_prefix: "VICTORY_", ..spec("victory", "VIctory", 2, Family::Env, &["victory.exe"], &[]) },
    Spec { env_prefix: "XCL_", ..spec("xcl", "XCL", 2, Family::Env, &["xcl.exe"], &[]) },
    spec("mandy", "Mandy", 2, Family::Process, &["gta6rt.exe"], &[]),
    spec("leila", "Leila", 2, Family::Process, &["leila.exe"], &[]),
];
static CUSTOM: Spec = spec("custom", "Custom runner", 2, Family::Process, &[], &[]);

pub const ENV_PREFIXES: &[&str] = &["LARP_", "VICTORY_", "XCL_"];

/// A runner found on this PC, with every path worked out.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Runner {
    pub key: String,
    pub spec: &'static str,
    pub name: String,
    pub tier: u8,
    pub family: Family,
    pub exe: Option<PathBuf>,
    pub config: Option<PathBuf>,
    pub settings: Option<PathBuf>,
    pub bindings: Option<PathBuf>,
    pub data: Option<PathBuf>,
    pub cache: Option<PathBuf>,
    pub logs: Option<PathBuf>,
    /// Folder with saves, `crashes.log` and `vram-observed.json`.
    pub title: Option<PathBuf>,
    pub game: Option<PathBuf>,
    pub last_played: f64,
}

/// A runner the player added by hand.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Custom {
    pub name: String,
    pub exe: PathBuf,
    pub config: Option<PathBuf>,
    pub logs: Option<PathBuf>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Relocatable {
    pub id: &'static str,
    pub label: &'static str,
    pub path: PathBuf,
}

pub trait RunnerAdapter: Sync {
    fn spec(&self) -> &'static Spec;

    /// Works out every folder and file from the program, and its launcher's config if it has one.
    fn get_paths(&self, _env: &Env, exe: Option<&Path>, _config: Option<&Path>) -> Runner {
        blank(self.spec(), exe)
    }

    fn detect(&self, env: &Env, found: &Found) -> Vec<Runner> {
        let mine = |f: &&PathBuf| identify(f).is_some_and(|s| s.id == self.spec().id);
        found.exes.iter().filter(mine).map(|e| self.get_paths(env, Some(e), None)).collect()
    }

    fn is_running(&self, r: &Runner, all: &[Proc]) -> Vec<Proc> {
        let s = self.spec();
        let own = r.exe.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().to_lowercase());
        let near = |p: &Proc| match (&p.path, &r.exe) {
            // Two forks can share a program name, so compare folders when both are known.
            (Some(a), Some(b)) => {
                let (a, b) = (lower_dir(a), lower_dir(b));
                a.starts_with(&b) || b.starts_with(&a)
            }
            _ => true,
        };
        all.iter()
            .filter(|p| {
                let n = p.name.to_lowercase();
                (s.exes.contains(&n.as_str()) || s.launchers.contains(&n.as_str()) || own.as_ref() == Some(&n)) && near(p)
            })
            .cloned()
            .collect()
    }

    /// Current value of every setting this runner supports. Unsupported ones are left out.
    fn read_config(&self, _env: &Env, _r: &Runner) -> Res<Map<String, Value>> {
        Ok(Map::new())
    }

    /// Turns setting ids into exact edits. Refuses anything the runner does not support.
    fn edits(&self, _env: &Env, r: &Runner, _want: &[(String, Value)]) -> Res<Vec<Change>> {
        Err(format!("{} has no settings we can change safely.", r.name))
    }

    /// Checks, backs up and writes only the given settings, then reads the files again to be sure they arrived.
    fn write_config_minimal(&self, env: &Env, r: &Runner, label: &str, want: &[(String, Value)], budget: u64) -> Res<Option<backup::Manifest>> {
        let now = self.read_config(env, r)?;
        let mut todo = vec![];
        for (id, v) in want {
            if now.get(id) != Some(v) {
                settings::check(id, v, budget)?;
                todo.push((id.clone(), v.clone()));
            }
        }
        let done = backup::apply(env, label, &self.edits(env, r, &todo)?)?;
        let after = self.read_config(env, r)?;
        match todo.iter().find(|(id, v)| after.get(id) != Some(v)) {
            Some((id, _)) => Err(format!("{} was written, but the file does not show it. Another program may be changing it.", settings::get(id).map_or(id.as_str(), |s| s.label))),
            None => Ok(done),
        }
    }

    fn parse_logs(&self, r: &Runner) -> Res<Vec<Session>> {
        let Some(dir) = &r.logs else { return Ok(vec![]) };
        logs::scan(&logs::log_files(dir)).map_err(|e| format!("Could not read the logs in {}: {e}", dir.display()))
    }

    fn parse_crashes(&self, r: &Runner) -> Vec<Crash> {
        r.title.as_deref().map(crashes::read).unwrap_or_default()
    }

    fn parse_playtime(&self, r: &Runner) -> Res<Vec<Played>> {
        Ok(self.parse_logs(r)?.iter().map(|s| Played::from_log(s, &r.key)).collect())
    }

    fn get_optimizer_rules(&self, hw: &Hardware, now: &Map<String, Value>, goal: Goal, locks: &[String], seen: Option<&Telemetry>) -> Plan {
        optimizer::plan(hw, now, goal, locks, seen)
    }

    fn get_relocatable_dirs(&self, r: &Runner) -> Vec<Relocatable> {
        let item = |id, label, p: &Option<PathBuf>| p.clone().filter(|p| p.is_dir()).map(|path| Relocatable { id, label, path });
        [item("data", "Saves and settings", &r.data), item("cache", "Shaders and textures", &r.cache)].into_iter().flatten().collect()
    }

    /// Edits that point the runner at a moved folder.
    fn relocate_edits(&self, _env: &Env, _r: &Runner, _id: &str, _to: &Path) -> Vec<Change> {
        vec![]
    }
}

struct Larp(&'static Spec);
struct EnvTuned(&'static Spec);
struct ProcessOnly(&'static Spec);

pub fn adapter(id: &str) -> Box<dyn RunnerAdapter> {
    let s = SPECS.iter().find(|s| s.id == id).unwrap_or(&CUSTOM);
    match s.family {
        Family::Larp => Box::new(Larp(s)),
        Family::Env => Box::new(EnvTuned(s)),
        Family::Process => Box::new(ProcessOnly(s)),
    }
}

fn lower_dir(p: &Path) -> PathBuf {
    p.parent().unwrap_or(p).to_string_lossy().to_lowercase().into()
}

fn blank(s: &'static Spec, exe: Option<&Path>) -> Runner {
    Runner {
        key: s.id.into(),
        spec: s.id,
        name: s.name.into(),
        tier: s.tier,
        family: s.family,
        exe: exe.map(Path::to_path_buf),
        config: None,
        settings: None,
        bindings: None,
        data: None,
        cache: None,
        logs: None,
        title: None,
        game: None,
        last_played: 0.0,
    }
}

pub fn identify(exe: &Path) -> Option<&'static Spec> {
    let name = exe.file_name()?.to_string_lossy().to_lowercase();
    let full = exe.to_string_lossy().to_lowercase();
    SPECS.iter().find(|s| s.exes.contains(&name.as_str()) && (s.hints.is_empty() || s.hints.iter().any(|h| full.contains(h))))
}

/// Setting and variable names that appear inside the program. A name that is missing is not supported.
fn names_in(exe: &Path) -> Vec<&'static str> {
    type Names = HashMap<(PathBuf, u64), Vec<&'static str>>;
    static SEEN: OnceLock<Mutex<Names>> = OnceLock::new();
    let len = fs::metadata(exe).map_or(0, |m| m.len());
    let mut seen = SEEN.get_or_init(Mutex::default).lock().unwrap_or_else(|e| e.into_inner());
    seen.entry((exe.into(), len))
        .or_insert_with(|| {
            let b = fs::read(exe).unwrap_or_default();
            let extra = ["LARP_DATA_DIR", "LARP_CACHE_DIR", "VICTORY_CACHE_DIR"];
            settings::ALL.iter().map(|s| s.id).chain(extra).filter(|n| memmem::find(&b, n.as_bytes()).is_some()).collect()
        })
        .clone()
}

fn json(p: Option<&Path>) -> Option<Value> {
    let raw = fs::read_to_string(p?).ok()?;
    serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()
}

fn text(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

/// Older forks keep settings without a `[picture]` header.
fn section(ini: &str, place: Place) -> &'static str {
    let bare = edit::ini_lines(ini).iter().any(|l| l.0.is_empty() && settings::get(&l.1).is_some());
    match place {
        _ if bare => "",
        Place::Untested => "untested",
        _ => "picture",
    }
}

/// When a file was last written, in seconds since 1970.
pub fn changed(p: &Path) -> f64 {
    let t = fs::metadata(p).and_then(|m| m.modified()).ok();
    t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64())
}

impl RunnerAdapter for Larp {
    fn spec(&self) -> &'static Spec {
        self.0
    }

    fn detect(&self, env: &Env, found: &Found) -> Vec<Runner> {
        let me = self.0.id;
        let mine = |e: &Path| identify(e).is_some_and(|s| s.id == me);
        let mut out: Vec<Runner> = vec![];
        for (cfg, exe) in &found.launcher_configs {
            if mine(exe) {
                out.push(self.get_paths(env, Some(exe), Some(cfg)));
            }
        }
        for e in found.exes.iter().filter(|e| mine(e)) {
            if !out.iter().any(|r| r.exe.as_deref().is_some_and(|x| same_file(x, e))) {
                out.push(self.get_paths(env, Some(e), None));
            }
        }
        // A data folder without a program still has logs and saves worth showing.
        if out.is_empty() && self.0.homes.iter().any(|h| env.local.join(h).join("data").is_dir()) {
            out.push(self.get_paths(env, None, None));
        }
        out
    }

    fn get_paths(&self, env: &Env, exe: Option<&Path>, config: Option<&Path>) -> Runner {
        let cfg = json(config);
        let from_cfg = |k: &str| cfg.as_ref().and_then(|c| c["paths"][k].as_str()).filter(|s| !s.is_empty()).map(PathBuf::from);
        let dir = exe.and_then(Path::parent);
        let place = |key: &str, var: &str, name: &str| {
            from_cfg(key)
                .or_else(|| backup::env_get(env, var).map(PathBuf::from))
                .or_else(|| dir.map(|d| d.join(name)).filter(|p| p.is_dir()))
                .unwrap_or_else(|| env.local.join(self.0.homes.first().unwrap_or(&"larp")).join(name))
        };
        let data = place("dataDir", "LARP_DATA_DIR", "data");
        let title = data.join(TITLE);
        let game = from_cfg("gameDir");
        let settings = [title.join("settings.ini"), data.join("settings.ini"), title.join("options.ini"), data.join("options.ini")];
        let settings = settings.iter().find(|p| p.is_file()).unwrap_or(&settings[0]).clone();
        let mut binds: Vec<PathBuf> = from_cfg("bindings").or_else(|| backup::env_get(env, "LARP_MNK_BINDINGS").map(Into::into)).into_iter().collect();
        binds.extend([game.as_deref(), dir, Some(&title), Some(&data)].into_iter().flatten().map(|d| d.join("bindings.ini")));
        let bindings = binds.iter().find(|p| p.is_file()).or(binds.first()).cloned();
        let logs = [config.and_then(Path::parent).map(|d| d.join("logs")), dir.map(|d| d.join("logs")), Some(data.join("logs"))];
        let logs = logs.into_iter().flatten().find(|d| !logs::log_files(d).is_empty());
        let last = logs.iter().map(|d| changed(&d.join("launcher.log"))).chain([changed(&title.join("vram-observed.json"))]).fold(0.0, f64::max);
        Runner {
            config: config.map(Into::into),
            settings: Some(settings),
            bindings,
            cache: Some(place("cacheDir", "LARP_CACHE_DIR", "cache")),
            data: Some(data),
            title: Some(title),
            logs,
            game,
            last_played: last,
            ..blank(self.0, exe)
        }
    }

    fn read_config(&self, _env: &Env, r: &Runner) -> Res<Map<String, Value>> {
        let mut out = Map::new();
        let cfg = json(r.config.as_deref());
        let ini = r.settings.as_deref().map(text).unwrap_or_default();
        let names = r.exe.as_deref().map(names_in).unwrap_or_default();
        for s in settings::ALL {
            match s.place {
                // The launcher writes every key it knows, so a missing key means it is not supported.
                Place::Launch => {
                    if let Some(v) = cfg.as_ref().and_then(|c| c["launch"].get(s.id)) {
                        out.insert(s.id.into(), v.clone());
                    }
                }
                Place::Picture | Place::Untested => {
                    let v = edit::ini_get(&ini, section(&ini, s.place), s.id);
                    if v.is_some() || names.contains(&s.id) {
                        out.insert(s.id.into(), v.map_or(Value::Null, Value::from));
                    }
                }
                Place::Env => {}
            }
        }
        Ok(out)
    }

    fn edits(&self, env: &Env, r: &Runner, want: &[(String, Value)]) -> Res<Vec<Change>> {
        let known = self.read_config(env, r)?;
        want.iter()
            .map(|(id, v)| {
                let s = settings::get(id).filter(|_| known.contains_key(id)).ok_or(format!("{} does not support {id}.", r.name))?;
                match (s.place, &r.config, &r.settings) {
                    (Place::Launch, Some(file), _) => Ok(Change::Json { file: file.clone(), path: vec!["launch".into(), id.clone()], value: v.clone() }),
                    (Place::Picture | Place::Untested, _, Some(file)) => Ok(Change::Ini { file: file.clone(), section: section(&text(file), s.place).into(), key: id.clone(), value: v.as_str().map(Into::into) }),
                    _ => Err(format!("{} has no file for {}.", r.name, s.label)),
                }
            })
            .collect()
    }

    fn relocate_edits(&self, _env: &Env, r: &Runner, id: &str, to: &Path) -> Vec<Change> {
        let (key, var) = if id == "data" { ("dataDir", "LARP_DATA_DIR") } else { ("cacheDir", "LARP_CACHE_DIR") };
        match &r.config {
            Some(file) => vec![Change::Json { file: file.clone(), path: vec!["paths".into(), key.into()], value: Value::from(to.to_string_lossy()) }],
            None if r.exe.as_deref().is_some_and(|e| names_in(e).contains(&var)) => vec![Change::Env { name: var.into(), value: Some(to.to_string_lossy().into()) }],
            None => vec![],
        }
    }
}

impl RunnerAdapter for EnvTuned {
    fn spec(&self) -> &'static Spec {
        self.0
    }

    fn get_paths(&self, env: &Env, exe: Option<&Path>, _config: Option<&Path>) -> Runner {
        let var = |n: &str| backup::env_get(env, &format!("{}{n}", self.0.env_prefix)).map(PathBuf::from);
        let home = self.0.homes.first().map(|h| env.local.join(h));
        let sub = |n: &str| home.as_ref().map(|h| h.join(n)).filter(|p| p.is_dir());
        Runner { cache: var("CACHE_DIR").or_else(|| sub("cache")), data: sub("data").or_else(|| sub("saves")), game: var("GAME_DIR"), ..blank(self.0, exe) }
    }

    fn read_config(&self, env: &Env, r: &Runner) -> Res<Map<String, Value>> {
        let names = r.exe.as_deref().map(names_in).unwrap_or_default();
        Ok(settings::ALL
            .iter()
            .filter(|s| s.place == Place::Env && s.id.starts_with(self.0.env_prefix) && names.contains(&s.id))
            .map(|s| (s.id.into(), backup::env_get(env, s.id).map_or(Value::Null, Value::from)))
            .collect())
    }

    fn edits(&self, env: &Env, r: &Runner, want: &[(String, Value)]) -> Res<Vec<Change>> {
        let known = self.read_config(env, r)?;
        want.iter()
            .map(|(id, v)| {
                known.get(id).ok_or(format!("{} does not support {id}.", r.name))?;
                Ok(Change::Env { name: id.clone(), value: v.as_str().map(Into::into) })
            })
            .collect()
    }

    fn relocate_edits(&self, _env: &Env, r: &Runner, id: &str, to: &Path) -> Vec<Change> {
        let known = r.exe.as_deref().is_some_and(|e| names_in(e).contains(&"VICTORY_CACHE_DIR"));
        if id != "cache" || !known {
            return vec![];
        }
        vec![Change::Env { name: "VICTORY_CACHE_DIR".into(), value: Some(to.to_string_lossy().into()) }]
    }
}

impl RunnerAdapter for ProcessOnly {
    fn spec(&self) -> &'static Spec {
        self.0
    }

    fn get_paths(&self, env: &Env, exe: Option<&Path>, _config: Option<&Path>) -> Runner {
        let mut r = blank(self.0, exe);
        if self.0.id == "americas" {
            // The portable build keeps its files in `Data` beside the program.
            let homes = [exe.and_then(Path::parent).map(|d| d.join("Data")), Some(env.local.join("AmericasLauncher"))];
            r.config = homes.into_iter().flatten().map(|d| d.join("config.json")).find(|p| p.is_file());
            let cfg = json(r.config.as_deref());
            let path = |k: &str| cfg.as_ref().and_then(|c| c[k].as_str()).filter(|s| !s.is_empty()).map(PathBuf::from);
            r.game = path("GameFolder");
            r.cache = path("CustomCacheDir");
        }
        r
    }
}

/// Everything a search of the PC turned up. Saved, so the next start does not need another search.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Found {
    pub exes: Vec<PathBuf>,
    /// `(launcher-config.json, the runner it starts)`
    pub launcher_configs: Vec<(PathBuf, PathBuf)>,
    /// Folders that hold the game itself.
    pub games: Vec<PathBuf>,
    /// Playtime files kept by other tools.
    pub histories: Vec<PathBuf>,
}

fn same_file(a: &Path, b: &Path) -> bool {
    let plain = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
    plain(a) == plain(b)
}

fn known_program(name: &str) -> bool {
    SPECS.iter().any(|s| s.exes.contains(&name) || s.launchers.contains(&name))
}

pub fn runner_processes(env: &Env) -> Vec<Proc> {
    let mut all = hardware::processes(&known_program);
    if env.is_sandbox() {
        // Never touch a game that is really running.
        all.retain(|p| p.path.as_ref().is_some_and(|p| env.home.parent().is_some_and(|root| p.starts_with(root))));
    }
    all
}

fn launcher_config(file: PathBuf) -> Option<(PathBuf, PathBuf)> {
    let exe = json(Some(&file))?["paths"]["larpExe"].as_str().map(PathBuf::from)?;
    Some((file, exe))
}

/// Reads every folder on the given drives. `tick` gets the number of folders read so far and the newest one.
pub fn search(roots: &[PathBuf], tick: &(dyn Fn(usize, &Path) + Sync)) -> Found {
    let skip = ["$recycle.bin", "system volume information", "winsxs", "windowsapps", "node_modules", ".git"];
    let (found, read) = (Mutex::new(Found::default()), AtomicUsize::new(0));
    let mut level = roots.to_vec();
    while !level.is_empty() {
        let (next, at) = (Mutex::new(vec![]), AtomicUsize::new(0));
        let work = || {
            let mut below = vec![];
            while let Some(dir) = level.get(at.fetch_add(1, Relaxed)) {
                tick(read.fetch_add(1, Relaxed) + 1, dir);
                for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                    let Ok(t) = e.file_type() else { continue };
                    let name = e.file_name().to_string_lossy().to_lowercase();
                    // Links are neither a folder nor a file here, so the search cannot run in circles.
                    if t.is_dir() {
                        if !skip.contains(&name.as_str()) && !(name == "windows" && dir.parent().is_none()) {
                            below.push(e.path());
                        }
                    } else if t.is_file() {
                        let f = || found.lock().unwrap_or_else(|e| e.into_inner());
                        match name.as_str() {
                            GAME_EXE => f().games.push(dir.clone()),
                            "playtime-history.json" => f().histories.push(e.path()),
                            "launcher-config.json" => f().launcher_configs.extend(launcher_config(e.path())),
                            _ if name.ends_with(".exe") => {
                                // Other programs share these names, so a tunable runner must know its own settings.
                                let real = |s: &Spec| s.family == Family::Process || !names_in(&e.path()).is_empty();
                                if identify(&e.path()).is_some_and(real) {
                                    f().exes.push(e.path());
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            next.lock().unwrap_or_else(|e| e.into_inner()).append(&mut below);
        };
        // Four readers keep the disk free enough for a game that is running.
        std::thread::scope(|t| (0..4).for_each(|_| drop(t.spawn(work))));
        level = next.into_inner().unwrap_or_else(|e| e.into_inner());
    }
    found.into_inner().unwrap_or_else(|e| e.into_inner())
}

/// Every fixed drive.
pub fn search_roots(env: &Env) -> Vec<PathBuf> {
    if env.is_sandbox() {
        return vec![env.profile.with_file_name("Games")];
    }
    hardware::drives().into_iter().map(|d| format!("{}\\", d.letter).into()).collect()
}

/// Adds what can be seen without a search: launcher configs in the usual place and running programs.
fn refresh(env: &Env, old: &Found, procs: &[Proc]) -> Found {
    let mut f = Found { exes: vec![], launcher_configs: vec![], ..old.clone() };
    let usual = fs::read_dir(&env.appdata).into_iter().flatten().flatten().filter_map(|d| launcher_config(d.path().join("launcher-config.json")));
    // A launcher writes its logs beside its config. A config without logs is a backup copy that nothing reads.
    let elsewhere = old.launcher_configs.iter().filter(|c| c.0.with_file_name("logs").is_dir()).filter_map(|c| launcher_config(c.0.clone()));
    for c in usual.chain(elsewhere) {
        if !f.launcher_configs.iter().any(|o| same_file(&o.1, &c.1)) {
            f.launcher_configs.push(c);
        }
    }
    for p in procs.iter().filter_map(|p| p.path.as_ref()).filter(|p| identify(p).is_some()).chain(&old.exes) {
        if p.is_file() && !f.exes.iter().any(|e| same_file(e, p)) {
            f.exes.push(p.clone());
        }
    }
    f
}

/// Every runner on this PC, most recently played first.
pub fn detect_all(env: &Env, custom: &[Custom], found: &Found, procs: &[Proc]) -> Vec<Runner> {
    let found = refresh(env, found, procs);
    let mut all: Vec<Runner> = SPECS.iter().flat_map(|s| adapter(s.id).detect(env, &found)).collect();
    for c in custom {
        // A known runner in an unusual place still gets its full support.
        let known = identify(&c.exe);
        let mut r = adapter(known.map_or("custom", |s| s.id)).get_paths(env, Some(&c.exe), c.config.as_deref());
        if known.is_none() {
            r.config.clone_from(&c.config);
            r.title.clone_from(&c.logs);
        }
        r.logs = c.logs.clone().or(r.logs);
        r.name.clone_from(&c.name);
        r.key = format!("custom:{}", c.name);
        all.push(r);
    }
    // Two copies of the same runner need different keys.
    for i in 1..all.len() {
        if all[..i].iter().any(|r| r.key == all[i].key) {
            all[i].key = format!("{}@{}", all[i].spec, all[i].exe.as_deref().unwrap_or(Path::new("")).display()).to_lowercase();
        }
    }
    let game = all.iter().find_map(|r| r.game.clone()).or_else(|| found.games.iter().find(|g| g.is_dir()).cloned());
    for r in &mut all {
        r.game = r.game.take().or(game.clone());
    }
    all.sort_by(|a, b| b.last_played.total_cmp(&a.last_played).then(a.tier.cmp(&b.tier)));
    all
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::json;

    /// An `Env` that lives in a temp folder and a scratch registry key of its own.
    pub fn env(root: &Path) -> Env {
        let e = Env::sandbox(root);
        for d in [&e.appdata, &e.local, &e.profile] {
            fs::create_dir_all(d).unwrap();
        }
        e
    }

    pub fn clear(e: &Env) {
        let _ = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).delete_subkey_all(&e.env_key);
    }

    /// A small VODKA install. The program only has to contain the names of its settings.
    pub fn vodka(e: &Env, root: &Path) -> Runner {
        let dir = root.join("Games/VODKA");
        let title = dir.join("data").join(TITLE);
        fs::create_dir_all(title.join("saves")).unwrap();
        fs::create_dir_all(dir.join("cache")).unwrap();
        let names: Vec<_> = settings::ALL.iter().filter(|s| matches!(s.place, Place::Picture | Place::Untested)).map(|s| s.id).collect();
        fs::write(dir.join("vodka.exe"), names.join("|")).unwrap();
        fs::write(title.join("settings.ini"), "[picture]\nupscaler = dlss\nframe_rate = 60\n\n[untested]\n").unwrap();
        let home = e.appdata.join("app.skuza.vodka");
        fs::create_dir_all(home.join("logs")).unwrap();
        fs::write(home.join("logs/launcher.log"), "").unwrap();
        let cfg = json!({
            "paths": {"gameDir": root.join("game"), "larpExe": dir.join("vodka.exe"), "dataDir": dir.join("data"), "cacheDir": dir.join("cache"), "bindings": ""},
            "launch": {"console": "series-x", "resolution": "default", "streamBudget": 4096, "cardBudget": 4500, "keptMipsMb": null, "dlssPreset": "K", "dlssInt8": "on", "subrenderWorkers": 8, "ultrawide": false, "rainFix": true, "weatherFix": false, "useMfgUnlocker": true}
        });
        fs::write(home.join("launcher-config.json"), serde_json::to_string_pretty(&cfg).unwrap()).unwrap();
        detect_all(e, &[], &Found::default(), &[]).remove(0)
    }

    #[test]
    fn tells_forks_apart() {
        let id = |p: &str| identify(Path::new(p)).map(|s| s.id);
        assert_eq!(id(r"D:\Games\VODKA\vodka.exe"), Some("vodka"));
        assert_eq!(id(r"D:\vodka-rdna\VODKA.exe"), Some("vodka-rdna"));
        assert_eq!(id(r"C:\LarpMoreBetter-0.8.1\bin\larp.exe"), Some("larp-more-better"));
        assert_eq!(id(r"C:\CNF-Larp-AMD\larp.exe"), Some("larp-amd"));
        assert_eq!(id(r"C:\larp\larp.exe"), Some("larp"));
        assert_eq!(id(r"C:\ReVIctory\victory.exe"), Some("revictory"));
        assert_eq!(id(r"C:\VIctory\victory.exe"), Some("victory"));
        assert_eq!(id(r"C:\x\gta6rt.exe"), Some("mandy"));
        assert_eq!(id(r"C:\x\notepad.exe"), None);
    }

    #[test]
    fn finds_and_configures_vodka() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let r = vodka(&e, d.path());
        assert_eq!((r.spec, r.game.clone()), ("vodka", Some(d.path().join("game"))));
        assert_eq!(r.bindings, Some(d.path().join("game/bindings.ini")));
        let a = adapter(r.spec);
        let now = a.read_config(&e, &r).unwrap();
        assert_eq!((&now["frame_rate"], &now["reflex"], now.contains_key("lazyPipelines")), (&json!("60"), &Value::Null, false));

        let before = fs::read_to_string(r.config.as_ref().unwrap()).unwrap();
        let set = |w: &[(&str, Value)]| a.write_config_minimal(&e, &r, "test", &w.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<Vec<_>>(), 5152);
        let m = set(&[("cardBudget", Value::Null), ("frame_rate", json!("30")), ("reflex", json!("on"))]).unwrap().unwrap();
        assert_eq!(fs::read_to_string(r.config.as_ref().unwrap()).unwrap(), before.replace("\"cardBudget\": 4500", "\"cardBudget\": null"));
        assert_eq!(text(r.settings.as_ref().unwrap()), "[picture]\nupscaler = dlss\nframe_rate = 30\nreflex = on\n\n[untested]\n");
        assert!(set(&[("frame_rate", json!("30"))]).unwrap().is_none(), "nothing to do, no backup");
        assert!(set(&[("lazyPipelines", json!(true))]).unwrap_err().contains("does not support"));
        assert!(set(&[("cardBudget", json!(4500))]).is_err());

        backup::restore(&e, &m.id, &|_, _| {}).unwrap();
        assert_eq!(fs::read_to_string(r.config.as_ref().unwrap()).unwrap(), before);
        assert!(text(r.settings.as_ref().unwrap()).contains("frame_rate = 60\n\n"));
    }

    #[test]
    fn quality_levels_go_into_their_own_section() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let r = vodka(&e, d.path());
        let a = adapter(r.spec);
        let set = |v: Value| a.write_config_minimal(&e, &r, "t", &[("water_quality".into(), v)], 0).unwrap();
        set(json!("low"));
        assert_eq!(text(r.settings.as_ref().unwrap()), "[picture]\nupscaler = dlss\nframe_rate = 60\n\n[untested]\nwater_quality = low\n");
        set(Value::Null);
        assert_eq!(text(r.settings.as_ref().unwrap()), "[picture]\nupscaler = dlss\nframe_rate = 60\n\n[untested]\n");
    }

    #[test]
    fn a_search_finds_everything_in_odd_places() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let real = vodka(&e, d.path());
        let deep = d.path().join("Games/a/b/c/d/e");
        for (p, s) in [("larp/larp.exe", "frame_rate"), ("xcl/xcl.exe", "a chess game"), ("gta/game_scarlett_master.exe", ""), ("old/playtime-history.json", "{}")] {
            fs::create_dir_all(deep.join(p).parent().unwrap()).unwrap();
            fs::write(deep.join(p), s).unwrap();
        }
        // A backup copy of the launcher's settings must never become the file we edit.
        fs::copy(real.config.as_ref().unwrap(), deep.join("launcher-config.json")).unwrap();
        let count = AtomicUsize::new(0);
        let f = search(&search_roots(&e), &|n, _| {
            count.fetch_max(n, Relaxed);
        });
        assert_eq!((f.exes.len(), f.games.len(), f.histories.len(), f.launcher_configs.len()), (2, 1, 1, 1));
        assert!(count.into_inner() > 12);
        let all = detect_all(&e, &[], &f, &[]);
        assert_eq!(all.iter().map(|r| r.spec).collect::<Vec<_>>(), ["vodka", "larp"]);
        assert_eq!(all[0].config, real.config);
        fs::remove_file(real.config.as_ref().unwrap()).unwrap();
        assert!(detect_all(&e, &[], &f, &[]).iter().all(|r| r.config.is_none()));
        fs::remove_file(deep.join("larp/larp.exe")).unwrap();
        assert_eq!(detect_all(&e, &[], &f, &[]).len(), 1, "a deleted runner is forgotten");
    }

    #[test]
    fn rollback_script_works_without_the_app() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let r = vodka(&e, d.path());
        backup::env_set(&e, "LARP_X", Some("old")).unwrap();
        let ini = r.settings.unwrap();
        let before = text(&ini);
        let m = backup::apply(&e, "script", &[
            Change::Ini { file: ini.clone(), section: "picture".into(), key: "frame_rate".into(), value: Some("30".into()) },
            Change::Env { name: "LARP_X".into(), value: None },
        ]).unwrap().unwrap();
        assert!(text(&ini) != before && backup::env_get(&e, "LARP_X").is_none());
        let script = e.home.join("backups").join(m.id).join("rollback.ps1");
        let o = hardware::hidden("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(script).args(["-Yes", "-EnvKey", &e.env_key]).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        assert_eq!((text(&ini), backup::env_get(&e, "LARP_X")), (before, Some("old".into())));
        clear(&e);
    }

    #[test]
    fn env_runners_use_variables_they_know() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let exe = d.path().join("Games/VIctory/victory.exe");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "VICTORY_THIN VICTORY_UPLOAD_AHEAD").unwrap();
        let r = detect_all(&e, &[], &search(&search_roots(&e), &|_, _| {}), &[]).remove(0);
        let a = adapter(r.spec);
        assert_eq!(a.read_config(&e, &r).unwrap().len(), 2);
        a.write_config_minimal(&e, &r, "t", &[("VICTORY_THIN".into(), json!("1"))], 0).unwrap();
        assert_eq!(backup::env_get(&e, "VICTORY_THIN").as_deref(), Some("1"));
        assert!(a.write_config_minimal(&e, &r, "t", &[("VICTORY_LEVELS_ON_DEMAND".into(), json!("1"))], 0).is_err());
        clear(&e);
    }

    #[test]
    fn running_programs_belong_to_the_right_copy() {
        let d = tempfile::tempdir().unwrap();
        let r = vodka(&env(d.path()), d.path());
        let p = |name: &str, path: &Path| Proc { pid: 1, name: name.into(), path: Some(path.into()), started: 0.0 };
        let near = p("vodka-launcher.exe", &d.path().join("games/vodka/vodka-launcher.exe"));
        let far = p("vodka.exe", Path::new(r"X:\other\vodka.exe"));
        assert_eq!(adapter("vodka").is_running(&r, &[near, far]).len(), 1);
    }
}
