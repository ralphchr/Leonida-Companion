//! Picks settings for this exact PC and explains every one of them.
use crate::{hardware::{Hardware, Vendor}, settings};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Goal {
    Stable,
    Balanced,
    Quality,
}

/// `vram-observed.json`: what the runner measured while you played.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Telemetry {
    pub gpu: String,
    pub peak_used_mb: u64,
    pub median_used_mb: u64,
    pub median_budget_mb: u64,
    pub max_pressure_level: u32,
    pub over_target_samples: u64,
    pub total_samples: u64,
}

impl Telemetry {
    pub fn read(title: &Path) -> Option<Telemetry> {
        serde_json::from_slice(&std::fs::read(title.join("vram-observed.json")).ok()?).ok()
    }

    /// Share of the time the card held more than the runner wanted, 0 to 1.
    pub fn over_share(&self) -> f64 {
        self.over_target_samples as f64 / self.total_samples.max(1) as f64
    }

    pub fn tight(&self) -> bool {
        self.median_budget_mb > 0 && (self.peak_used_mb > self.median_budget_mb || self.over_share() > 0.5)
    }
}

/// The real graphics memory limit in MB. A measured one beats a guess made while other programs run.
pub fn budget(hw: &Hardware, seen: Option<&Telemetry>) -> u64 {
    seen.map(|t| t.median_budget_mb).filter(|b| *b > 0).or(hw.gpu.as_ref().map(|g| g.budget_mb)).unwrap_or(0)
}

#[derive(Clone, Debug, Serialize)]
pub struct Suggestion {
    pub id: String,
    pub before: Value,
    pub after: Value,
    pub why: String,
    /// Ticked by default. Trade-offs are left for the player to decide.
    pub selected: bool,
    pub locked: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Plan {
    pub changes: Vec<Suggestion>,
    pub warnings: Vec<String>,
    pub headline: String,
}

/// Frame Warp does nothing without NVIDIA's file, and the runner only says so in its own menu.
pub fn frame_warp_problem(exe: Option<&Path>, now: &Map<String, Value>) -> Option<String> {
    const DLL: &str = "nvngx_latewarp.dll";
    let dir = exe?.parent()?;
    let found = dir.join("dlss").join(DLL).is_file() || dir.join(DLL).is_file() || Path::new(r"C:\ProgramData\NVIDIA\NGX\models\latewarp").is_dir();
    (now.get("frame_warp") == Some(&json!("on")) && !found)
        .then(|| format!("Reflex 2 Frame Warp is on, but {DLL} is missing, so it does nothing. Use Get Runtimes in the launcher, or turn Frame Warp off."))
}

pub fn plan(hw: &Hardware, now: &Map<String, Value>, goal: Goal, locks: &[String], seen: Option<&Telemetry>) -> Plan {
    let mut p = Plan::default();
    let Some(gpu) = &hw.gpu else {
        p.warnings.push("No graphics card was found, so there is nothing to base settings on.".into());
        return p;
    };
    let mut want = |id: &str, after: Value, selected: bool, why: &str| {
        // A setting the runner does not have is skipped, never written.
        if let Some(before) = now.get(id).filter(|b| **b != after) {
            let locked = locks.iter().any(|l| l == id);
            p.changes.push(Suggestion { id: id.into(), before: before.clone(), after, why: why.into(), selected: selected && !locked, locked });
        }
    };
    let limit = budget(hw, seen);
    let rtx: u32 = gpu.family.strip_prefix("RTX ").and_then(|n| n.parse().ok()).unwrap_or(0);
    let tier = match gpu.vram_mb {
        0..7000 => 6,
        7000..11000 => 8,
        _ => 12,
    };
    let pick = |a: &str, b: &str, c: &str| -> Value {
        let v = match goal {
            Goal::Stable => a,
            Goal::Balanced => b,
            Goal::Quality => c,
        };
        if v.is_empty() { Value::Null } else { json!(v) }
    };

    // Graphics memory comes first: running out of it causes most stutter and many crashes.
    want("cardBudget", Value::Null, true, "Automatic lets the game use all the memory Windows allows. A low limit causes constant texture dropping.");
    match tier {
        6 => {
            want("console", json!("series-s"), true, "Series S textures are the only ones that fit in 6 GB.");
            want("texture_detail", json!("2 levels down"), true, "Frees the most graphics memory, which is what a 6 GB card runs out of first.");
            want("streamBudget", json!(1600), true, "Leaves room for frame generation and DLSS on a 6 GB card.");
            want("keptMipsMb", json!(0), true, "Old textures are dropped at once instead of filling memory.");
            want("upscaler_mode", pick("performance", "performance", "balanced"), true, "Fewer pixels to draw means more FPS and less memory.");
            if rtx > 0 {
                want("dlssPreset", json!("E"), true, "The light DLSS model saves about 250 to 400 MB and 10 to 15% of the graphics card's time.");
            }
            want("draw_scale", pick("60%", "70%", "70%"), true, "Less far-away detail for the processor and the card to handle.");
        }
        8 => {
            want("console", json!("series-s"), true, "Series S textures fit in 8 GB with room to spare.");
            want("texture_detail", pick("1 level down", "1 level down", ""), true, "A good match for 8 GB cards.");
            want("streamBudget", json!(2400), true, "A safe amount of texture memory for 8 GB cards.");
            want("keptMipsMb", json!(16), true, "Keeps a few textures ready without filling memory.");
            want("upscaler_mode", pick("balanced", "balanced", "quality"), true, "A good balance of sharpness and speed for your card.");
            want("draw_scale", pick("70%", "90%", ""), true, "Matches how much your processor and card can draw.");
        }
        _ => {
            want("console", pick("series-s", "series-x", "series-x"), true, "Your card has the memory for this profile.");
            want("texture_detail", Value::Null, true, "Your card has room for full textures.");
            let stream = if goal != Goal::Quality { Value::Null } else if gpu.vram_mb > 15000 { json!(4096) } else { json!(3200) };
            want("streamBudget", stream, true, "Lets textures use the free memory on your card.");
            want("upscaler_mode", json!("quality"), true, "Sharper picture. Your card can handle it.");
            want("draw_scale", pick("", "", "125%"), true, "How far away things stay detailed.");
        }
    }
    if tier > 6 && rtx > 0 {
        want("dlssPreset", json!("default"), true, "The runner picks the best DLSS model for your card.");
    }

    // Smooth motion.
    let sixty = tier > 6 && goal == Goal::Balanced || tier > 8 && goal == Goal::Quality;
    want("frame_rate", json!(if sixty { "60" } else { "30" }), true, "A limit your PC can always hold feels smoother than a number that jumps around.");
    want("upscaler_sharpening", json!("0.2"), true, "A little sharpness back after upscaling, at almost no cost.");
    match gpu.vendor {
        Vendor::Nvidia if rtx > 0 => {
            want("upscaler", json!("dlss"), true, "DLSS gives the best picture on RTX cards.");
            want("frame_generation", json!("2x"), true, "Doubles the frames you see.");
            want("frame_generator", json!("dlss"), true, "The best looking frame generation on RTX cards.");
            want("reflex", json!("on"), true, "Takes away most of the delay that frame generation adds.");
            if rtx >= 40 {
                want("useMfgUnlocker", json!(false), true, "RTX 40 and 50 cards do 2x by themselves. Without the extra hook there is less to crash.");
                want("dlssInt8", json!("off"), true, "INT8 is made for RTX 20 and 30 cards only.");
            }
        }
        Vendor::Amd => {
            want("upscaler", json!("fsr"), true, "FSR is made for Radeon cards.");
            want("frame_generator", json!("fsr"), true, "The frame generation that works on Radeon cards.");
            want("frame_generation", json!("2x"), false, "Doubles the frames you see. Radeon support is still new, so try the game without it first.");
        }
        _ => {}
    }
    want("subrenderWorkers", json!(0), true, "Automatic picks 6, 7 or 8 threads for your processor. A fixed number can make driving stutter.");
    if goal == Goal::Stable && hw.threads <= 12 {
        want("crowd_density", json!("65%"), true, "Fewer people on the street frees up your processor.");
        want("traffic_density", json!("65%"), true, "Fewer cars on the road frees up your processor.");
    }
    if goal != Goal::Quality {
        want("motion_blur", json!("off"), true, "A clearer picture when you turn, and slightly more FPS.");
    }
    if tier == 6 && now.get("frame_warp") == Some(&json!("on")) {
        want("frame_warp", json!("off"), false, "It makes aiming quicker but takes graphics memory your 6 GB card is short of. Your choice.");
    }

    // Screen shape.
    let shape = |v: &Value| {
        let (w, h) = v.as_str()?.split_once('x')?;
        Some(crate::hardware::aspect(w.parse().ok()?, h.parse().ok()?))
    };
    if let Some(a) = now.get("resolution").and_then(shape).filter(|a| *a != hw.aspect && !hw.aspect.is_empty()) {
        want("resolution", json!("default"), true, &format!("This resolution is {a} but your screen is {}. That adds black bars or stretching.", hw.aspect));
    }
    if ["16:9", "16:10", "3:2", "4:3"].contains(&hw.aspect.as_str()) {
        want("ultrawide", json!(false), true, &format!("Your screen is {}, not ultrawide.", hw.aspect));
    }

    // Env-tuned runners. These are the values the public VIctory launch scripts ship with.
    for (id, why) in [
        ("VICTORY_UPLOAD_AHEAD", "Sends textures early, so there are fewer hiccups."),
        ("VICTORY_THIN", "Uses more of your processor for drawing."),
        ("VICTORY_LEVELS_ON_DEMAND", "Loads texture detail only when it is needed."),
    ] {
        want(id, json!("1"), true, why);
    }
    want("XCL_DEVICE_TYPE", json!(if tier == 12 && goal != Goal::Stable { "anaconda" } else { "lockhart" }), true, "The console profile that fits your graphics memory.");

    if let Some(n) = now.get("cardBudget").and_then(Value::as_u64).filter(|n| *n > 0 && *n < limit) {
        p.warnings.push(format!(
            "Your graphics memory limit is set to {n} MB, but Windows allows {limit} MB. The game only gets about {} MB and keeps dropping textures. Set it to Automatic.",
            settings::card_target(n)
        ));
    }
    for id in ["streamBudget", "keptMipsMb"] {
        if now.get(id).and_then(Value::as_u64).is_some_and(|n| limit > 0 && n > limit) {
            p.warnings.push(format!("{} is larger than your graphics memory. It looks like a system RAM number.", settings::get(id).map_or(id, |s| s.label)));
        }
    }
    if gpu.vram_mb < 5000 {
        p.warnings.push("Your graphics card has less than 6 GB. These settings help, but expect stutter.".into());
    }
    if gpu.vendor == Vendor::Amd {
        p.warnings.push("Radeon support in these runners is still experimental. Some crashes are not caused by your settings.".into());
    }
    if let Some(t) = seen.filter(|t| t.tight()) {
        p.warnings.push(format!(
            "Last time you played, the game used up to {} MB of {} MB graphics memory and was over its target {:.0}% of the time.",
            t.peak_used_mb, t.median_budget_mb, t.over_share() * 100.0
        ));
    }
    if now.contains_key("console") {
        p.warnings.push("Do not click the launcher's own Quality Presets afterwards. They overwrite these settings.".into());
    }
    p.headline = format!("{} with {:.0} GB, {} threads, {} MB usable", gpu.name, gpu.vram_mb as f64 / 1000.0, hw.threads, limit);
    p
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::hardware::{gpu_family, Gpu};

    pub fn pc(gpu: &str, vendor: Vendor, vram: u64, budget: u64, threads: u32) -> Hardware {
        Hardware {
            cpu: "Test".into(), cores: threads / 2, threads, hybrid: false,
            gpu: Some(Gpu { name: gpu.into(), vendor, vram_mb: vram, budget_mb: budget, family: gpu_family(gpu) }),
            ram_mb: 32000, ram_free_mb: 16000, commit_limit_mb: 48000, commit_free_mb: 24000,
            pagefile_managed: true, pagefile_text: String::new(), width: 1920, height: 1080, refresh: 144, aspect: "16:9".into(), drives: vec![],
        }
    }

    fn all(set: &[(&str, Value)]) -> Map<String, Value> {
        let mut m: Map<_, _> = settings::ALL.iter().map(|s| (s.id.to_string(), json!("?"))).collect();
        m.extend(set.iter().map(|(k, v)| (k.to_string(), v.clone())));
        m
    }

    fn after(p: &Plan, id: &str) -> Option<Value> {
        p.changes.iter().find(|c| c.id == id).map(|c| c.after.clone())
    }

    #[test]
    fn six_gb_rtx_40() {
        let hw = pc("NVIDIA GeForce RTX 4050 Laptop GPU", Vendor::Nvidia, 5920, 5152, 12);
        let p = plan(&hw, &all(&[("cardBudget", json!(4500)), ("resolution", json!("1680x1050")), ("ultrawide", json!(true))]), Goal::Stable, &[], None);
        for (id, v) in [
            ("console", json!("series-s")), ("texture_detail", json!("2 levels down")), ("streamBudget", json!(1600)), ("keptMipsMb", json!(0)),
            ("upscaler_mode", json!("performance")), ("dlssPreset", json!("E")), ("draw_scale", json!("60%")), ("cardBudget", Value::Null),
            ("frame_rate", json!("30")), ("frame_generation", json!("2x")), ("reflex", json!("on")), ("upscaler_sharpening", json!("0.2")),
            ("useMfgUnlocker", json!(false)), ("dlssInt8", json!("off")), ("subrenderWorkers", json!(0)), ("resolution", json!("default")), ("ultrawide", json!(false)),
        ] {
            assert_eq!(after(&p, id), Some(v), "{id}");
        }
        assert!(p.warnings[0].contains("3956"));
    }

    #[test]
    fn other_cards() {
        let p = plan(&pc("NVIDIA GeForce RTX 3070", Vendor::Nvidia, 8000, 7200, 16), &all(&[]), Goal::Balanced, &[], None);
        assert_eq!((after(&p, "streamBudget"), after(&p, "keptMipsMb"), after(&p, "dlssPreset")), (Some(json!(2400)), Some(json!(16)), Some(json!("default"))));
        assert_eq!((after(&p, "useMfgUnlocker"), after(&p, "dlssInt8")), (None, None), "RTX 30 may need both");
        let p = plan(&pc("AMD Radeon RX 7900 XTX", Vendor::Amd, 24000, 23000, 24), &all(&[]), Goal::Quality, &[], None);
        assert_eq!((after(&p, "console"), after(&p, "streamBudget"), after(&p, "upscaler")), (Some(json!("series-x")), Some(json!(4096)), Some(json!("fsr"))));
        assert_eq!((after(&p, "reflex"), after(&p, "XCL_DEVICE_TYPE")), (None, Some(json!("anaconda"))));
    }

    #[test]
    fn locks_and_unsupported_settings_are_respected() {
        let hw = pc("NVIDIA GeForce RTX 4050", Vendor::Nvidia, 5920, 5152, 12);
        let now: Map<_, _> = [("crowd_density".to_string(), Value::Null), ("frame_rate".to_string(), json!("30"))].into_iter().collect();
        let p = plan(&hw, &now, Goal::Stable, &["crowd_density".into()], None);
        assert_eq!(p.changes.len(), 1);
        assert!(p.changes[0].locked && !p.changes[0].selected);
    }

    #[test]
    fn every_suggestion_is_a_valid_choice() {
        let cards = [("NVIDIA GeForce RTX 4050", Vendor::Nvidia, 5920, 5152), ("NVIDIA GeForce RTX 3070", Vendor::Nvidia, 8000, 7200), ("NVIDIA GeForce RTX 5090", Vendor::Nvidia, 32000, 31000), ("AMD Radeon RX 9070", Vendor::Amd, 16000, 15000), ("Intel Arc", Vendor::Intel, 12000, 11000)];
        for (n, v, a, b) in cards {
            for g in [Goal::Stable, Goal::Balanced, Goal::Quality] {
                for c in plan(&pc(n, v, a, b, 16), &all(&[("frame_warp", json!("on"))]), g, &[], None).changes {
                    settings::check(&c.id, &c.after, b).unwrap();
                }
            }
        }
    }

    #[test]
    fn frame_warp_needs_its_file() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("vodka.exe");
        let on = all(&[("frame_warp", json!("on"))]);
        // A PC with NVIDIA's own copy never sees the warning.
        let system = Path::new(r"C:\ProgramData\NVIDIA\NGX\models\latewarp").is_dir();
        assert_eq!(frame_warp_problem(Some(&exe), &on).is_some(), !system);
        std::fs::create_dir(d.path().join("dlss")).unwrap();
        std::fs::write(d.path().join("dlss/nvngx_latewarp.dll"), "x").unwrap();
        assert_eq!(frame_warp_problem(Some(&exe), &on), None);
    }

    #[test]
    fn reads_real_telemetry() {
        let t: Telemetry = serde_json::from_str(include_str!("../tests/fixtures/vram-observed.json")).unwrap();
        assert!(t.tight() && t.over_share() > 0.98 && t.median_budget_mb == 5152 && t.max_pressure_level == 4);
        assert_eq!(settings::card_target(t.median_budget_mb), 4608);
    }
}
