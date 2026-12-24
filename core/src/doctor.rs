//! Turns logs and crash reports into plain answers with a button that fixes them.
use crate::{
    crashes::{code_words, Crash},
    hardware::Hardware,
    logs::{Perf, Session},
    optimizer::{budget, Telemetry},
    settings,
};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Bad,
    Warn,
    Info,
    Good,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Fix {
    Settings { label: String, changes: Vec<(String, Value)> },
    Env { label: String, names: Vec<String> },
    Pagefile { label: String },
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub id: &'static str,
    pub level: Level,
    pub title: String,
    pub detail: String,
    /// The numbers behind the answer, for the Advanced view.
    pub evidence: Vec<String>,
    pub fix: Option<Fix>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Bottleneck {
    /// `none`, `cpu`, `gpu`, `shaders`, `memory` or `unknown`.
    pub kind: &'static str,
    pub headline: String,
    pub advice: String,
    /// Share of the delay in long frames, 0 to 1.
    pub cpu: f64,
    pub gpu: f64,
    pub shaders: f64,
    pub memory: f64,
    pub fps: f64,
    pub cap: f64,
    pub frame_ms: f64,
    pub draws: f64,
    pub hitches: u32,
    pub fix: Option<Fix>,
}

/// User variables that are known to cause trouble, and why.
pub fn risky_env(name: &str, value: &str) -> Option<&'static str> {
    match name.to_ascii_uppercase().as_str() {
        "LARP_KEEP_GRAPHICS_PIPELINES" if ["base", "all"].contains(&value.trim().to_ascii_lowercase().as_str()) => {
            Some("Keeps tens of thousands of shaders loaded, which can overflow 6 to 8 GB cards and system memory.")
        }
        "LARP_D3D12_DEBUG" | "LARP_D3D12_GBV" if value != "0" => Some("A developer check that makes the game very slow."),
        "LARP_DEFER_LISTS" if value == "0" => Some("An old workaround that now makes driving stutter."),
        _ => None,
    }
}

fn lighter(now: &Map<String, Value>, ids: &[&str]) -> Vec<(String, Value)> {
    ids.iter().filter_map(|id| Some((id.to_string(), settings::lighter(id, now.get(*id)?)?))).collect()
}

fn fix(label: &str, changes: Vec<(String, Value)>) -> Option<Fix> {
    (!changes.is_empty()).then(|| Fix::Settings { label: label.into(), changes })
}

pub fn bottleneck(s: Option<&Session>, now: &Map<String, Value>) -> Bottleneck {
    let mut b = Bottleneck {
        kind: "unknown", headline: "Play for a few minutes first".into(), advice: "The meter needs a session with some time in the open world.".into(),
        cpu: 0.0, gpu: 0.0, shaders: 0.0, memory: 0.0, fps: 0.0, cap: 0.0, frame_ms: 0.0, draws: 0.0, hitches: 0, fix: None,
    };
    let Some(s) = s.filter(|s| s.perf.reports > 0) else { return b };
    let p = &s.perf;
    (b.fps, b.frame_ms, b.draws, b.hitches) = (p.fps, p.frame_ms, p.draws, p.hitches);
    // The limit may have been changed since, so the one that session loaded comes first.
    let limit = match &s.settings {
        Some(all) => all.iter().find(|(k, _)| k == "frame_rate").map(|(_, v)| v.as_str()),
        None => now.get("frame_rate").and_then(Value::as_str),
    };
    b.cap = limit.and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let all = p.prep_ms + p.thin_wait_ms + p.gpu_wait_ms + p.pso_wait_ms + p.residency_ms;
    if all > 0.0 {
        (b.cpu, b.gpu, b.shaders, b.memory) = ((p.prep_ms + p.thin_wait_ms) / all, p.gpu_wait_ms / all, p.pso_wait_ms / all, p.residency_ms / all);
    }
    if b.cap > 0.0 && p.fps >= b.cap * 0.97 {
        b.kind = "none";
        b.headline = format!("Nothing. You hold your {:.0} FPS limit", b.cap);
        b.advice = "Your PC keeps up. Raise the limit or the visuals if you want more.".into();
        return b;
    }
    let top = b.cpu.max(b.gpu).max(b.shaders).max(b.memory);
    let (kind, headline, advice, changes) = if all == 0.0 {
        ("unknown", "No long frames were logged", "The game ran evenly, just below the limit.", vec![])
    } else if top == b.shaders {
        ("shaders", "Shaders are still being built", "This gets better by itself as you play. Let shader preparation finish before you start.", vec![])
    } else if top == b.memory {
        ("memory", "Graphics memory is full", "Lower texture detail to free the most memory.", lighter(now, &["texture_detail", "streamBudget"]))
    } else if top == b.gpu {
        ("gpu", "Your graphics card", "Lower the upscaler quality to give it fewer pixels.", lighter(now, &["upscaler_mode"]))
    } else {
        ("cpu", "Your processor", "Fewer people, fewer cars and a shorter view distance give it less to do.", lighter(now, &["draw_scale", "crowd_density", "traffic_density"]))
    };
    (b.kind, b.headline, b.advice, b.fix) = (kind, headline.into(), advice.into(), fix("Give it less work", changes));
    b
}

pub struct Input<'a> {
    pub hw: &'a Hardware,
    pub now: &'a Map<String, Value>,
    pub sessions: &'a [Session],
    pub crashes: &'a [Crash],
    pub seen: Option<&'a Telemetry>,
    pub env: &'a [(String, String)],
    /// Folder with the `RTXMFG-*.log` files.
    pub exe_dir: Option<&'a Path>,
}

pub fn diagnose(i: &Input) -> Vec<Finding> {
    let mut out = vec![];
    let mut add = |id, level, title: &str, detail: String, evidence: Vec<String>, fix| out.push(Finding { id, level, title: title.into(), detail, evidence, fix });
    let limit = budget(i.hw, i.seen);
    let last = i.sessions.iter().rev().find(|s| s.world.is_some()).or(i.sessions.last());
    let perf = last.map(|s| s.perf.clone()).unwrap_or_default();

    let card = i.now.get("cardBudget").and_then(Value::as_u64).filter(|n| *n > 0);
    let trapped = card.is_some_and(|n| limit > 0 && n < limit);
    if let Some(n) = card.filter(|_| trapped) {
        add(
            "card-budget", Level::Bad, "Graphics memory limit is set too low",
            format!("The limit is {n} MB but Windows allows {limit} MB. That leaves about {} MB, so the game never stops throwing textures away and loading them again.", settings::card_target(n)),
            vec![format!("cardBudget={n} budget_mb={limit} target_mb={}", settings::card_target(n))],
            fix("Set it to Automatic", vec![("cardBudget".into(), Value::Null)]),
        );
    }

    let risky: Vec<_> = i.env.iter().filter_map(|(n, v)| Some((n, v, risky_env(n, v)?))).collect();
    if !risky.is_empty() {
        add(
            "env", Level::Bad, "A leftover Windows variable is hurting the game",
            risky.iter().map(|r| r.2).collect::<Vec<_>>().join(" "),
            risky.iter().map(|r| format!("{}={}", r.0, r.1)).collect(),
            Some(Fix::Env { label: "Remove it".into(), names: risky.iter().map(|r| r.0.clone()).collect() }),
        );
    }
    if perf.pipelines > 50_000.0 {
        add("pipelines", Level::Warn, "Too many shaders are kept loaded", format!("{:.0} shaders were in memory at once. Normal is under 20,000.", perf.pipelines), vec![format!("pipelines={:.0}", perf.pipelines)], None);
    }

    let stuck = perf.card_reports > 0 && f64::from(perf.level4) / f64::from(perf.card_reports) > 0.5;
    let spilled = perf.over_budget > 0;
    let tight = i.seen.is_some_and(Telemetry::tight);
    if !trapped && (stuck || spilled || tight) {
        let mut ev = vec![];
        if perf.card_reports > 0 {
            ev.push(format!("card_mb={:.0} budget_mb={:.0} target_mb={:.0}, over budget in {} of {} reports, level 4 in {}", perf.card_mb, perf.budget_mb, perf.target_mb, perf.over_budget, perf.card_reports, perf.level4));
            ev.push(format!("dropped={:.0} no_room={:.0}", perf.dropped, perf.no_room));
        }
        if let Some(t) = i.seen {
            ev.push(format!("peak {} MB, median {} MB of {} MB, over target {:.0}% of the time, pressure level {}", t.peak_used_mb, t.median_used_mb, t.median_budget_mb, t.over_share() * 100.0, t.max_pressure_level));
        }
        let mut c = lighter(i.now, &["texture_detail", "upscaler_mode"]);
        if i.now.get("frame_warp") == Some(&json!("on")) && limit < 6500 {
            c.push(("frame_warp".into(), json!("off")));
        }
        if i.now.get("keptMipsMb").is_some_and(|v| *v != json!(0)) && limit < 6500 {
            c.push(("keptMipsMb".into(), json!(0)));
        }
        if limit < 6500 && i.now.get("dlssPreset").is_some_and(|v| *v != json!("E")) && i.hw.gpu.as_ref().is_some_and(|g| g.family.starts_with("RTX")) {
            c.push(("dlssPreset".into(), json!("E")));
        }
        let detail = if spilled || i.seen.is_some_and(|t| t.peak_used_mb > t.median_budget_mb) {
            "The game needed more graphics memory than your card can give. The rest spills into slower system memory, which you feel as stutter."
        } else {
            "The game sits right at the edge of your graphics memory and keeps lowering textures to fit."
        };
        add("vram", if spilled || stuck { Level::Bad } else { Level::Warn }, "Graphics memory runs full", detail.into(), ev, fix("Free up graphics memory", c));
    }

    let low_commit = ran_out(&perf);
    if !i.hw.pagefile_managed {
        add(
            "pagefile", if low_commit { Level::Bad } else { Level::Warn }, "Windows memory is not set to automatic",
            "The game needs a lot of backup memory on disk (the page file). When it is too small the game closes without a message.".into(),
            vec![format!("Page file: {}", i.hw.pagefile_text)],
            Some(Fix::Pagefile { label: "Let Windows manage it".into() }),
        );
    } else if low_commit {
        add(
            "commit", Level::Warn, "Windows almost ran out of memory",
            "Close browsers and other big programs before you play, and keep at least 20 GB free on your Windows drive so the page file can grow.".into(),
            vec![format!("Lowest free memory while playing: {:.0} MB", perf.min_commit_mb.unwrap_or(0.0))], None,
        );
    }

    if let Some(c) = i.crashes.first() {
        crash(c, i, &mut add);
    } else if let Some(s) = i.sessions.iter().rev().find(|s| s.crash.is_some()) {
        add("crash", Level::Warn, "The game crashed", "The launcher noticed a crash, but no report was saved.".into(), s.crash.iter().cloned().collect(), None);
    }

    // With the unlocker off, its log is a leftover from an earlier day.
    let unlocker = i.now.get("useMfgUnlocker");
    if let Some((file, line)) = i.exe_dir.filter(|_| unlocker != Some(&json!(false))).and_then(mfg_problem) {
        let off = unlocker == Some(&json!(true));
        add("mfg", Level::Warn, "The frame generation unlocker reported a problem", "RTX 40 and 50 cards do not need it for 2x frame generation.".into(), vec![format!("{file}: {line}")], off.then(|| fix("Turn the unlocker off", vec![("useMfgUnlocker".into(), json!(false))])).flatten());
    }
    if out.iter().all(|f| f.level > Level::Warn) {
        let detail = if i.sessions.is_empty() { "Your Windows memory and variables look fine. There are no game logs to check yet." } else { "Logs, memory and crash reports all look fine." };
        out.push(Finding { id: "ok", level: Level::Good, title: "No problems found".into(), detail: detail.into(), evidence: vec![], fix: None });
    }
    out.sort_by(|a, b| a.level.partial_cmp(&b.level).unwrap_or(std::cmp::Ordering::Equal));
    out
}

type Add<'a> = &'a mut dyn FnMut(&'static str, Level, &str, String, Vec<String>, Option<Fix>);

/// Windows had almost no memory left to hand out.
fn ran_out(p: &Perf) -> bool {
    p.commit_error || p.min_commit_mb.is_some_and(|m| m < 1024.0)
}

fn crash(c: &Crash, i: &Input, add: Add) {
    // Only the session it happened in says something about this crash.
    let then = i.sessions.iter().find(|s| (s.start - 60.0..s.end + 120.0).contains(&c.time)).map(|s| &s.perf);
    let recent = crate::now() - c.time < 14.0 * 86400.0;
    let level = if recent { Level::Bad } else { Level::Info };
    let m = c.module.to_lowercase();
    let mut ev = vec![c.detail.clone()];
    ev.extend(c.context.iter().map(|(k, v)| format!("{k}: {v}")));
    // Only offer to turn off what is on right now.
    let hooks: Vec<(String, Value)> = ["rainFix", "weatherFix", "useMfgUnlocker"].iter().filter(|h| i.now.get(**h) == Some(&json!(true))).map(|h| (h.to_string(), json!(false))).collect();
    let warp = (i.now.get("frame_warp") == Some(&json!("on"))).then(|| ("frame_warp".to_string(), json!("off")));
    let device = matches!(c.code.as_str(), "0x887A0005" | "0x887A0006" | "0x887A0007") || then.is_some_and(|p| p.device_removed);
    let memory = then.is_some_and(ran_out) || matches!(c.code.as_str(), "0xC0000017" | "0xC000012D") || c.detail.contains("1455");
    let (why, f) = if memory {
        ("Windows had almost no memory left at that moment. That points to the page file, not to your graphics card.", (!i.hw.pagefile_managed).then(|| Fix::Pagefile { label: "Let Windows manage it".into() }))
    } else if device {
        ("The graphics driver reset. Full graphics memory, an overclock or an old driver are the usual reasons.", fix("Free up graphics memory", lighter(i.now, &["texture_detail", "upscaler_mode"]).into_iter().chain(warp).collect()))
    } else if ["nvngx", "sl.", "mfg", "xess", "fidelityfx"].iter().any(|n| m.starts_with(n) || m.contains("mfgunlocker")) {
        ("It happened inside the upscaler or frame generation.", fix("Use the safe setup", hooks.into_iter().filter(|h| h.0 == "useMfgUnlocker").chain(warp).collect()))
    } else if ["nvwgf2", "nvd3d", "amdxc", "atidxx"].iter().any(|n| m.starts_with(n)) {
        ("It happened inside the graphics driver. Install the newest driver, or go back one version if this began after an update.", None)
    } else {
        let game = m.starts_with("larp-image");
        let f = fix("Turn off risky extras", hooks.into_iter().chain(warp).collect());
        match (game, f.is_some()) {
            (true, true) => ("It happened inside the game itself, not in Windows or the driver. Extras that change the game while it runs are the first thing to turn off.", f),
            (true, false) => ("It happened inside the game itself. The risky extras are already off, so this is most likely a runner bug. Look for an update and load an earlier save if it happens at the same spot.", None),
            _ => ("It happened inside the runner. Turning off extras often helps, and so does an update.", f),
        }
    };
    let title = if recent { code_words(&c.code).to_string() } else { format!("An older crash: {}", code_words(&c.code).to_lowercase()) };
    add("crash", level, &title, why.into(), ev, f);
}

/// The last failure in the newest frame generation log, if there is one.
fn mfg_problem(dir: &Path) -> Option<(String, String)> {
    let newest = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("RTXMFG-") && n.ends_with(".log") && !n.contains(".previous")
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())?;
    let text = String::from_utf8_lossy(&std::fs::read(newest.path()).ok()?).to_string();
    let bad = |l: &&str| {
        let l = l.to_lowercase();
        l.contains("error") || l.contains(" failed") || l.contains("routefailure=") && !l.contains("routefailure=0")
    };
    Some((newest.file_name().to_string_lossy().into(), text.lines().rev().find(bad)?.trim().chars().take(200).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{crashes::parse_crashes_log, hardware::Vendor, logs, optimizer::tests::pc};

    fn session() -> Vec<Session> {
        logs::scan(&[concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/launcher.log.1").into(), concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/launcher.log").into()]).unwrap()
    }

    fn cfg(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn run(now: Value, sessions: &[Session], crashes: &[Crash], env: &[(String, String)], managed: bool) -> Vec<Finding> {
        let mut hw = pc("NVIDIA GeForce RTX 4050", Vendor::Nvidia, 5920, 5152, 12);
        hw.pagefile_managed = managed;
        diagnose(&Input { hw: &hw, now: &cfg(now), sessions, crashes, seen: None, env, exe_dir: None })
    }

    #[test]
    fn low_card_budget_is_named_as_the_cause() {
        let f = run(json!({"cardBudget": 4500, "texture_detail": null}), &session(), &[], &[], true);
        assert_eq!(f[0].id, "card-budget");
        assert!(f[0].detail.contains("3956") && f.iter().all(|x| x.id != "vram"));
    }

    #[test]
    fn full_memory_gets_a_fix_that_fits() {
        let f = run(json!({"cardBudget": null, "texture_detail": null, "frame_warp": "on", "upscaler_mode": "performance"}), &session(), &[], &[], true);
        let v = f.iter().find(|x| x.id == "vram").unwrap();
        assert_eq!(v.level, Level::Bad);
        let Some(Fix::Settings { changes, .. }) = &v.fix else { panic!() };
        assert!(changes.contains(&("texture_detail".into(), json!("1 level down"))) && changes.contains(&("frame_warp".into(), json!("off"))));
    }

    #[test]
    fn bad_variables_and_page_file() {
        let env = [("LARP_KEEP_GRAPHICS_PIPELINES".to_string(), "base".to_string()), ("LARP_ARENA_KEEP".into(), "512".into())];
        let f = run(json!({}), &[], &[], &env, false);
        let Some(Fix::Env { names, .. }) = &f.iter().find(|x| x.id == "env").unwrap().fix else { panic!() };
        assert_eq!(names, &["LARP_KEEP_GRAPHICS_PIPELINES"]);
        assert!(f.iter().any(|x| matches!(x.fix, Some(Fix::Pagefile { .. }))));
        assert_eq!(run(json!({}), &[], &[], &[], true)[0].id, "ok");
    }

    #[test]
    fn crashes_are_told_apart() {
        let at = |code: &str, module: &str| parse_crashes_log(&format!("unix time {}, process 1\nlarp: unhandled exception {code} at {module}+0x10 (x)", crate::now() as u64));
        let say = |now: Value, c: Vec<Crash>| run(now, &[], &c, &[], true).into_iter().find(|f| f.id == "crash").unwrap();
        let hook = say(json!({"rainFix": true, "weatherFix": false}), at("0xc0000005", "larp-image-1.dll"));
        let Some(Fix::Settings { changes, .. }) = hook.fix else { panic!() };
        assert_eq!(changes, [("rainFix".to_string(), json!(false))]);
        assert!(say(json!({"rainFix": false}), at("0xc0000005", "larp-image-1.dll")).fix.is_none());
        assert!(say(json!({}), at("0x887a0005", "x.dll")).detail.contains("driver reset"));
        assert!(say(json!({}), at("0xc0000017", "x.dll")).detail.contains("page file"));
        assert!(say(json!({}), at("0xc0000005", "nvwgf2umx.dll")).detail.contains("graphics driver"));
    }

    #[test]
    fn a_crash_is_judged_by_its_own_session() {
        let now = crate::now();
        let mut starved = session().remove(0);
        (starved.start, starved.end) = (now - 1000.0, now);
        starved.perf = Perf { min_commit_mb: Some(300.0), ..Default::default() };
        let say = |ago: f64| {
            let c = parse_crashes_log(&format!("unix time {}, process 1\nlarp: unhandled exception 0xc0000005 at x.dll+0x10 (x)", (now - ago) as u64));
            run(json!({}), std::slice::from_ref(&starved), &c, &[], true).into_iter().find(|f| f.id == "crash").unwrap().detail
        };
        assert!(say(10.0).contains("no memory left"));
        assert!(!say(90_000.0).contains("no memory left"));
    }

    #[test]
    fn old_unlocker_logs_do_not_matter_once_it_is_off() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("RTXMFG-x.log"), "State: routeFailure=3").unwrap();
        let hw = pc("NVIDIA GeForce RTX 4050", Vendor::Nvidia, 5920, 5152, 12);
        let warns = |on: bool| {
            let now = cfg(json!({ "useMfgUnlocker": on }));
            diagnose(&Input { hw: &hw, now: &now, sessions: &[], crashes: &[], seen: None, env: &[], exe_dir: Some(d.path()) }).iter().any(|f| f.id == "mfg")
        };
        assert!(warns(true) && !warns(false));
    }

    #[test]
    fn names_what_holds_fps_back() {
        let s = session();
        let b = bottleneck(s.last(), &cfg(json!({"frame_rate": "60", "draw_scale": "70%", "crowd_density": null})));
        assert_eq!(b.kind, "cpu");
        let Some(Fix::Settings { changes, .. }) = b.fix else { panic!() };
        assert_eq!(changes[0], ("draw_scale".to_string(), json!("60%")));
        assert_eq!(bottleneck(s.last(), &cfg(json!({"frame_rate": "25"}))).kind, "none");
        // The limit was changed after playing: judge the session by the one it ran with.
        let played = Session { settings: Some(vec![("frame_rate".into(), "60".into())]), ..s.last().unwrap().clone() };
        let b = bottleneck(Some(&played), &cfg(json!({"frame_rate": "25"})));
        assert_eq!((b.kind, b.cap), ("cpu", 60.0));
        assert_eq!(bottleneck(None, &Map::new()).kind, "unknown");
    }
}
