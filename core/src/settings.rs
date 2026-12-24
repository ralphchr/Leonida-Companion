//! Every setting the app may change, in plain English. Names and values come from VODKA's own option table (0.9.0).
//! Options that VODKA says nothing reads (`texture_quality`, `desired_fps`, `graphics_quality_preset`, `sharpen_intensity`) are left out on purpose.
use crate::{logs::Session, Res};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// `launch` in the launcher's JSON file.
    Launch,
    /// `[picture]` in `settings.ini`. `null` removes the line, so the runner's default applies.
    Picture,
    /// `[untested]` in `settings.ini`: the game's own quality levels, which the runner passes on without testing them.
    Untested,
    /// A Windows user variable.
    Env,
}

#[derive(Debug, Serialize)]
pub struct Setting {
    pub id: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    /// How much turning it up costs in FPS and VRAM and adds in looks, 0 to 3.
    pub fps: u8,
    pub vram: u8,
    pub looks: u8,
    pub place: Place,
    pub group: &'static str,
    /// `(JSON value, label)`, from lightest to heaviest where that makes sense.
    #[serde(serialize_with = "choices")]
    pub choices: &'static [(&'static str, &'static str)],
}

fn choices<S: serde::Serializer>(c: &&[(&str, &str)], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(c.iter().map(|(v, l)| serde_json::json!({ "value": value(v), "label": l })))
}

fn value(json: &str) -> Value {
    serde_json::from_str(json).expect("catalog values are valid JSON")
}

type Choices = &'static [(&'static str, &'static str)];
const ON_OFF: Choices = &[("\"off\"", "Off"), ("\"on\"", "On")];
const EFFECT: Choices = &[("\"off\"", "Off"), ("null", "On (default)")];
const BOOL: Choices = &[("false", "Off"), ("true", "On")];
const DENSITY: Choices = &[("\"0%\"", "0%"), ("\"10%\"", "10%"), ("\"25%\"", "25%"), ("\"40%\"", "40%"), ("\"50%\"", "50%"), ("\"65%\"", "65%"), ("\"75%\"", "75%"), ("\"85%\"", "85%"), ("null", "100% (default)"), ("\"125%\"", "125%"), ("\"150%\"", "150%")];
const LEVEL: Choices = &[("\"low\"", "Low"), ("\"medium\"", "Medium"), ("\"high\"", "High"), ("\"ultra\"", "Ultra"), ("null", "Game default")];
const DISTANCE: Choices = &[("\"0.25\"", "0.25x"), ("\"0.5\"", "0.5x"), ("\"0.75\"", "0.75x"), ("\"1\"", "1x"), ("\"1.5\"", "1.5x"), ("\"2\"", "2x"), ("\"4\"", "4x"), ("null", "Game default")];
const STICK: Choices = &[("\"25%\"", "25%"), ("\"50%\"", "50%"), ("\"60%\"", "60%"), ("\"70%\"", "70%"), ("\"80%\"", "80%"), ("\"90%\"", "90%"), ("null", "100% (default)"), ("\"110%\"", "110%"), ("\"120%\"", "120%"), ("\"130%\"", "130%"), ("\"140%\"", "140%"), ("\"150%\"", "150%"), ("\"175%\"", "175%"), ("\"200%\"", "200%")];
const FLAG: Choices = &[("null", "Runner decides"), ("\"0\"", "Off"), ("\"1\"", "On")];

const SPEED: &str = "Speed and smoothness";
const SCREEN: &str = "Screen and sharpness";
const MEMORY: &str = "Textures and memory";
const WORLD: &str = "World and distance";
const EFFECTS: &str = "Screen effects";
const LIGHT: &str = "Shadows, light and water";
const VIEW: &str = "Camera and overlay";
const PAD: &str = "Controller";
const GAME: &str = "Game and fixes";
const EXPERT: &str = "Expert";

const fn s(id: &'static str, label: &'static str, help: &'static str, [fps, vram, looks]: [u8; 3], place: Place, group: &'static str, choices: Choices) -> Setting {
    Setting { id, label, help, fps, vram, looks, place, group, choices }
}

use Place::{Env, Launch, Picture, Untested};
/// Listed in the order the app shows them.
pub static ALL: &[Setting] = &[
    s("frame_rate", "Frame rate limit", "Pick a number your PC can always hold", [3, 0, 0], Picture, SPEED, &[("\"20\"", "20 FPS"), ("\"30\"", "30 FPS"), ("\"40\"", "40 FPS"), ("\"60\"", "60 FPS"), ("\"120\"", "120 FPS"), ("null", "Default")]),
    s("frame_pacing", "Smooth frame pacing", "Spaces frames evenly. Tiny input delay", [0, 0, 0], Picture, SPEED, EFFECT),
    s("upscaler", "Upscaler", "DLSS for NVIDIA RTX, FSR for any card", [0, 1, 0], Picture, SPEED, &[("\"dlss\"", "DLSS"), ("\"fsr\"", "FSR"), ("\"xess\"", "XeSS"), ("null", "Game default")]),
    s("upscaler_mode", "Upscaler quality", "Performance is faster, Quality is sharper", [3, 1, 2], Picture, SPEED, &[("\"ultra performance\"", "Ultra Performance"), ("\"performance\"", "Performance"), ("\"balanced\"", "Balanced"), ("\"quality\"", "Quality"), ("\"ultra quality\"", "Ultra Quality"), ("\"native\"", "Native (heaviest)"), ("null", "Automatic")]),
    s("dlssPreset", "DLSS model", "E is lightest. K and M look cleaner", [2, 2, 1], Launch, SPEED, &[("\"E\"", "E (light)"), ("\"K\"", "K"), ("\"M\"", "M"), ("\"default\"", "Automatic")]),
    s("frame_generation", "Frame generation", "Makes 30 FPS look like 60", [0, 2, 1], Picture, SPEED, &[("\"off\"", "Off"), ("\"2x\"", "2x"), ("\"3x\"", "3x"), ("\"4x\"", "4x")]),
    s("frame_generator", "Frame generation type", "DLSS for NVIDIA RTX, FSR for any card", [0, 1, 0], Picture, SPEED, &[("\"dlss\"", "DLSS"), ("\"fsr\"", "FSR"), ("\"xess\"", "XeSS")]),
    s("useMfgUnlocker", "Frame generation unlocker", "Only RTX 20 and 30 cards need it", [0, 0, 0], Launch, SPEED, BOOL),
    s("reflex", "NVIDIA Reflex", "Faster controls on NVIDIA cards", [0, 0, 0], Picture, SPEED, &[("\"off\"", "Off"), ("\"on\"", "On"), ("\"boost\"", "Boost")]),
    s("frame_warp", "Reflex 2 Frame Warp", "Quicker aiming, but needs spare graphics memory", [1, 2, 0], Picture, SPEED, ON_OFF),
    s("frame_warp_reach", "Frame Warp reach", "Lower means fewer smeared edges", [0, 0, 0], Picture, SPEED, &[("\"1.0\"", "1.0 degree"), ("\"1.5\"", "1.5 degrees"), ("null", "1.9 degrees (default)"), ("\"2.5\"", "2.5 degrees"), ("\"3.0\"", "3.0 degrees"), ("\"4.0\"", "4.0 degrees")]),
    s("vsync", "V-Sync", "Stops tearing, adds input delay", [1, 0, 0], Launch, SPEED, BOOL),
    s("allowTearing", "Allow tearing", "Turn off if you see cuts in the picture", [0, 0, 0], Launch, SPEED, BOOL),
    s("resolution", "Resolution", "Match your screen", [3, 2, 3], Launch, SCREEN, &[("\"default\"", "Match my screen"), ("\"1280x720\"", "1280 x 720"), ("\"1600x900\"", "1600 x 900"), ("\"1920x1080\"", "1920 x 1080"), ("\"2560x1440\"", "2560 x 1440"), ("\"3440x1440\"", "3440 x 1440"), ("\"3840x2160\"", "3840 x 2160")]),
    s("display_mode", "Window mode", "Borderless switches programs fastest", [0, 0, 0], Picture, SCREEN, &[("null", "Borderless (default)"), ("\"windowed\"", "Window")]),
    s("ultrawide", "Ultrawide options", "Only for 21:9 and 32:9 screens", [0, 0, 0], Launch, SCREEN, BOOL),
    s("noLetterbox", "Remove black bars in cutscenes", "Fills the screen during story scenes", [0, 0, 1], Launch, SCREEN, BOOL),
    s("upscaler_sharpening", "Sharpening", "Brings back crispness, almost free", [0, 0, 1], Picture, SCREEN, &[("\"off\"", "Off"), ("\"0.1\"", "0.1"), ("\"0.2\"", "0.2"), ("\"0.3\"", "0.3"), ("\"0.4\"", "0.4"), ("\"0.5\"", "0.5"), ("\"0.6\"", "0.6"), ("\"0.7\"", "0.7"), ("\"0.8\"", "0.8"), ("\"0.9\"", "0.9"), ("\"1\"", "1.0"), ("null", "Default")]),
    s("gamma", "Brightness curve", "Change it in small steps", [0, 0, 0], Picture, SCREEN, &[("\"5\"", "5"), ("\"8\"", "8"), ("\"10\"", "10"), ("\"12\"", "12"), ("\"14\"", "14"), ("null", "15 (default)"), ("\"16\"", "16"), ("\"18\"", "18"), ("\"20\"", "20"), ("\"22\"", "22"), ("\"25\"", "25")]),
    s("hdr", "HDR", "Turn on HDR in Windows first", [0, 0, 2], Picture, SCREEN, ON_OFF),
    s("hdr_peak_brightness", "HDR peak brightness", "Match your screen's peak brightness", [0, 0, 1], Picture, SCREEN, &[("\"400\"", "400 nits"), ("\"600\"", "600 nits"), ("\"800\"", "800 nits"), ("null", "1000 nits (default)"), ("\"1200\"", "1200 nits"), ("\"1500\"", "1500 nits"), ("\"2000\"", "2000 nits")]),
    s("hdr_paper_white", "HDR menu brightness", "Brightness of menus and the map", [0, 0, 0], Picture, SCREEN, &[("\"100\"", "100 nits"), ("\"120\"", "120 nits"), ("null", "150 nits (default)"), ("\"203\"", "203 nits"), ("\"250\"", "250 nits"), ("\"300\"", "300 nits")]),
    s("console", "Console quality", "Series S is lighter. Series X needs 12 GB", [3, 3, 2], Launch, MEMORY, &[("\"series-s\"", "Series S"), ("\"series-x\"", "Series X")]),
    s("texture_detail", "Texture detail", "Lower frees the most graphics memory", [1, 3, 3], Picture, MEMORY, &[("\"2 levels down\"", "Low (saves most VRAM)"), ("\"1 level down\"", "Medium"), ("null", "Full (default)")]),
    s("texture_sharpness", "Texture sharpness", "Soft calms shimmer, Sharp keeps detail", [0, 0, 1], Picture, MEMORY, &[("\"off\"", "Off (blurry)"), ("\"soft\"", "Soft"), ("null", "Sharp (default)")]),
    s("anisotropic_filtering", "Sharp roads and floors", "Clearer surfaces at an angle", [1, 0, 2], Picture, MEMORY, EFFECT),
    s("streamBudget", "Texture streaming memory", "Graphics memory for textures, not system RAM", [1, 3, 2], Launch, MEMORY, &[("1600", "1600 MB"), ("2400", "2400 MB"), ("3200", "3200 MB"), ("4096", "4096 MB"), ("null", "Automatic")]),
    s("keptMipsMb", "Spare texture memory", "Use 0 on 6 GB cards", [0, 1, 1], Launch, MEMORY, &[("0", "0 MB"), ("16", "16 MB"), ("64", "64 MB"), ("null", "Automatic")]),
    s("cardBudget", "Graphics memory limit", "Keep this on Automatic", [0, 0, 0], Launch, MEMORY, &[("null", "Automatic")]),
    s("draw_scale", "View distance", "Lower helps your processor", [3, 1, 2], Picture, WORLD, &[("\"20%\"", "20%"), ("\"30%\"", "30%"), ("\"40%\"", "40%"), ("\"50%\"", "50%"), ("\"60%\"", "60%"), ("\"70%\"", "70%"), ("\"80%\"", "80%"), ("\"90%\"", "90%"), ("null", "100% (default)"), ("\"125%\"", "125%"), ("\"150%\"", "150%")]),
    s("crowd_density", "Crowds", "Fewer people helps your processor", [2, 1, 2], Picture, WORLD, DENSITY),
    s("traffic_density", "Traffic", "Fewer cars helps your processor", [2, 1, 2], Picture, WORLD, DENSITY),
    s("grass_lod", "Grass distance", "How far grass stays detailed", [2, 1, 2], Untested, WORLD, DISTANCE),
    s("lod_scale", "Object distance", "How far objects stay detailed", [2, 1, 2], Untested, WORLD, DISTANCE),
    s("tree_quality", "Trees", "Detail of trees and palms", [1, 1, 2], Untested, WORLD, LEVEL),
    s("vehicle_hd_count", "Fully detailed cars", "How many nearby cars get full detail", [1, 1, 1], Untested, WORLD, &[("\"0\"", "0"), ("\"1\"", "1"), ("\"2\"", "2"), ("\"3\"", "3"), ("\"4\"", "4"), ("\"6\"", "6"), ("\"8\"", "8"), ("null", "Game default")]),
    s("motion_blur", "Motion blur", "Off looks clearer", [1, 0, 1], Picture, EFFECTS, EFFECT),
    s("depth_of_field", "Background blur", "Off keeps everything sharp", [1, 0, 1], Picture, EFFECTS, EFFECT),
    s("heat_haze", "Heat haze", "Shimmer above hot roads", [1, 0, 1], Picture, EFFECTS, EFFECT),
    s("vignette", "Dark corners", "Darkens the corners", [0, 0, 1], Picture, EFFECTS, EFFECT),
    s("aim_vignette", "Dark corners while aiming", "Darkens the corners when you aim", [0, 0, 1], Picture, EFFECTS, EFFECT),
    s("dark_edges", "Dark screen edges", "Turn on if you see square blocks", [0, 0, 1], Picture, EFFECTS, EFFECT),
    s("color_filter", "Remove yellow tint", "100% removes the most yellow", [0, 0, 1], Picture, EFFECTS, &[("null", "0% (default)"), ("\"25%\"", "25%"), ("\"50%\"", "50%"), ("\"75%\"", "75%"), ("\"100%\"", "100%")]),
    s("directional_shadow_quality", "Sun shadows", "Shadows from the sun", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("local_shadow_quality", "Lamp shadows", "Shadows from street lights and headlights", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("shadow_grass_shadows", "Grass shadows", "Shadows cast by grass", [1, 0, 1], Untested, LIGHT, LEVEL),
    s("reflection_quality", "Reflections", "Cars, glass and wet roads", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("full_reflections", "Full-detail reflections", "Looks best, costs a lot of FPS", [3, 1, 2], Picture, LIGHT, ON_OFF),
    s("mirror_quality", "Mirrors", "Reflections in mirrors", [1, 1, 1], Untested, LIGHT, LEVEL),
    s("global_illumination_quality", "Bounced light", "Light that spreads from walls and ground", [3, 1, 2], Untested, LIGHT, LEVEL),
    s("lighting_quality", "Lighting", "Lamps and sunlight", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("volumetrics_quality", "Fog and light rays", "Fog, mist and beams of light", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("water_quality", "Water", "Sea, pools and swamps", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("particle_quality", "Smoke and sparks", "Smoke, fire, dust and splashes", [1, 1, 1], Untested, LIGHT, LEVEL),
    s("first_person", "First-person view", "F7 switches it in the game", [0, 0, 0], Picture, VIEW, ON_OFF),
    s("first_person_fov", "First-person view angle", "Wider shows more at the sides", [1, 0, 0], Picture, VIEW, &[("\"70\"", "70 degrees"), ("\"80\"", "80 degrees"), ("\"90\"", "90 degrees"), ("\"100\"", "100 degrees"), ("\"110\"", "110 degrees"), ("\"120\"", "120 degrees"), ("null", "Game default")]),
    s("perfOverlay", "FPS counter", "F9 switches it in the game", [0, 0, 0], Launch, VIEW, BOOL),
    s("panel_scale", "FPS counter size", "Size of the FPS counter", [0, 0, 0], Picture, VIEW, &[("\"75%\"", "75%"), ("null", "100% (default)"), ("\"125%\"", "125%"), ("\"150%\"", "150%"), ("\"200%\"", "200%")]),
    s("panel_key", "FPS counter key", "Shows and hides the FPS counter", [0, 0, 0], Picture, VIEW, &[("null", "F9 (default)"), ("\"f1\"", "F1"), ("\"f2\"", "F2"), ("\"f3\"", "F3"), ("\"f4\"", "F4"), ("\"f6\"", "F6"), ("\"f12\"", "F12"), ("\"insert\"", "Insert"), ("\"home\"", "Home"), ("\"end\"", "End"), ("\"off\"", "No key")]),
    s("perf_alerts", "Slowdown warnings", "Warns when something costs FPS", [0, 0, 0], Picture, VIEW, &[("\"off\"", "Off"), ("null", "Only when needed (default)"), ("\"always\"", "Always")]),
    s("dsInput", "PlayStation controller", "Try SDL if your controller does not respond", [0, 0, 0], Launch, PAD, &[("\"auto\"", "Automatic"), ("\"native\"", "Native"), ("\"sdl\"", "SDL")]),
    s("dsTriggers", "Adaptive triggers", "DualSense only", [0, 0, 0], Launch, PAD, BOOL),
    s("dsTriggerStrength", "Trigger strength", "How hard the triggers push back", [0, 0, 0], Launch, PAD, &[("\"weak\"", "Weak"), ("\"medium\"", "Medium"), ("\"strong\"", "Strong")]),
    s("dsHaptics", "Fine vibration", "DualSense with a USB cable", [0, 0, 0], Launch, PAD, BOOL),
    s("left_stick_sensitivity", "Left stick speed", "Walking and steering", [0, 0, 0], Picture, PAD, STICK),
    s("right_stick_sensitivity", "Right stick speed", "Turning the camera", [0, 0, 0], Picture, PAD, STICK),
    s("skipIntro", "Skip intro videos", "Goes straight to loading", [0, 0, 0], Launch, GAME, BOOL),
    s("autoMinimize", "Hide launcher while playing", "Hides it when the game starts", [0, 0, 0], Launch, GAME, BOOL),
    s("prepareMode", "Shader preparation", "Full stutters less, Fast starts sooner", [0, 0, 0], Launch, GAME, &[("\"fast\"", "Fast"), ("\"balanced\"", "Balanced"), ("\"full\"", "Full")]),
    s("rainFix", "Rain fix", "Turn off if missions crash", [0, 0, 1], Launch, GAME, BOOL),
    s("weatherFix", "Weather fix", "Turn off if missions crash", [0, 0, 1], Launch, GAME, BOOL),
    s("XCL_DEVICE_TYPE", "Console quality", "Series S is lighter. Series X needs 12 GB", [3, 3, 2], Env, MEMORY, &[("null", "Runner decides"), ("\"lockhart\"", "Series S"), ("\"anaconda\"", "Series X")]),
    s("dlssInt8", "DLSS INT8 mode", "Only for RTX 20 and 30 cards", [0, 0, 0], Launch, EXPERT, &[("\"off\"", "Off")]),
    s("subrenderWorkers", "Drawing threads", "Keep this on Automatic", [1, 0, 0], Launch, EXPERT, &[("0", "Automatic"), ("5", "5"), ("6", "6"), ("7", "7"), ("8", "8")]),
    s("lazyPipelines", "Skip shader loading", "Starts faster, stutters more", [0, 0, 0], Launch, EXPERT, BOOL),
    s("asyncCompute", "Parallel graphics work", "Turn off only if the driver crashes", [0, 0, 0], Launch, EXPERT, BOOL),
    s("gpuCrashDiagnostics", "Graphics crash details", "Slower. Only for finding a crash", [1, 0, 0], Launch, EXPERT, BOOL),
    s("VICTORY_LEVELS_ON_DEMAND", "Load texture levels on demand", "Undo it if memory gets worse", [0, 1, 0], Env, EXPERT, FLAG),
    s("VICTORY_UPLOAD_AHEAD", "Load textures ahead", "Fewer hiccups", [0, 1, 0], Env, EXPERT, FLAG),
    s("VICTORY_THIN", "Parallel drawing", "Uses more processor threads", [0, 0, 0], Env, EXPERT, FLAG),
    s("VICTORY_LOCAL_GPU_INPUTS", "Keep inputs on the graphics card", "Experimental. Uses more graphics memory", [0, 2, 0], Env, EXPERT, FLAG),
    s("VICTORY_AMBIENT_FALLBACK", "Simple ambient light", "Experimental. For dark indoor areas", [0, 0, 1], Env, EXPERT, FLAG),
];

/// What the game's own log says about one line of its settings file.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Seen {
    /// The game loaded exactly this value.
    Loaded,
    /// Changed after the game was last started, so it loads next time.
    Waiting,
    /// The file already said this, but the game started with something else.
    Ignored,
}

#[derive(Debug, Serialize)]
pub struct Proof {
    /// When the game was started.
    pub time: f64,
    pub seen: HashMap<&'static str, Seen>,
}

/// Compares the settings file with what the game reported loading. `saved` is when the file last changed.
pub fn proof(now: &Map<String, Value>, sessions: &[Session], saved: f64) -> Option<Proof> {
    let last = sessions.iter().rev().find(|s| s.settings.is_some())?;
    let loaded: HashMap<_, _> = last.settings.iter().flatten().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let seen = ALL.iter().filter(|s| matches!(s.place, Place::Picture | Place::Untested)).filter_map(|s| {
        let is = match (now.get(s.id)?.as_str(), loaded.get(s.id).copied()) {
            (None, None) => return None,
            (a, b) if a == b => Seen::Loaded,
            _ if saved > last.start => Seen::Waiting,
            _ => Seen::Ignored,
        };
        Some((s.id, is))
    });
    Some(Proof { time: last.start, seen: seen.collect() })
}

pub fn get(id: &str) -> Option<&'static Setting> {
    ALL.iter().find(|s| s.id == id)
}

/// Accepts a listed value, or a sensible number of megabytes for the memory settings.
/// `budget` is the real graphics memory limit in MB, or 0 when unknown.
pub fn check(id: &str, v: &Value, budget: u64) -> Res<()> {
    let s = get(id).ok_or(format!("{id} is not a setting we can change."))?;
    if s.choices.iter().any(|c| value(c.0) == *v) {
        return Ok(());
    }
    let (Some(n), true) = (v.as_u64(), ["streamBudget", "cardBudget", "keptMipsMb"].contains(&id)) else {
        return Err(format!("{v} is not a valid choice for {}.", s.label));
    };
    let top = if budget == 0 { 4096 } else { budget };
    match id {
        "cardBudget" if budget == 0 || n < budget => Err(format!(
            "A limit of {n} MB would leave the game about {} MB to work with and cause constant texture dropping. Leave it on Automatic.",
            card_target(n)
        )),
        "cardBudget" | "keptMipsMb" if n <= top => Ok(()),
        "streamBudget" if (512..=top).contains(&n) => Ok(()),
        _ => Err(format!("{n} MB does not fit your graphics card, which has about {top} MB to use. This setting is graphics memory, not system RAM.")),
    }
}

/// The runner keeps this much below the limit, as its own log shows (5152 becomes 4607, 4500 becomes 3956).
pub fn card_target(limit: u64) -> u64 {
    limit.saturating_sub(544)
}

/// The next lighter choice, if there is one.
pub fn lighter(id: &str, now: &Value) -> Option<Value> {
    let c = get(id)?.choices;
    let i = c.iter().position(|x| value(x.0) == *now)?;
    i.checked_sub(1).map(|i| value(c[i].0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn blocks_ram_sized_numbers_and_the_low_limit_trap() {
        assert!(check("streamBudget", &json!(1600), 5152).is_ok());
        assert!(check("streamBudget", &json!(1800), 5152).is_ok());
        assert!(check("streamBudget", &json!(16384), 5152).unwrap_err().contains("not system RAM"));
        assert!(check("cardBudget", &json!(4500), 5152).unwrap_err().contains("3956"));
        assert!(check("cardBudget", &json!(32000), 5152).is_err());
        assert!(check("cardBudget", &Value::Null, 5152).is_ok());
        assert!(check("texture_detail", &json!("ultra"), 0).is_err());
        assert!(check("nope", &json!(1), 0).is_err());
    }

    #[test]
    fn lighter_steps_down() {
        assert_eq!(lighter("upscaler_mode", &json!("quality")), Some(json!("balanced")));
        assert_eq!(lighter("draw_scale", &Value::Null), Some(json!("90%")));
        assert_eq!(lighter("draw_scale", &json!("20%")), None);
    }

    #[test]
    fn catalog_is_sound() {
        for (i, s) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|o| o.id != s.id), "{} is listed twice", s.id);
            s.choices.iter().for_each(|c| drop(value(c.0)));
        }
    }

    #[test]
    fn the_games_own_log_proves_a_setting() {
        let now = json!({"frame_rate": "30", "vignette": null, "reflex": "on", "crowd_density": "65%", "streamBudget": 1600});
        let game = |start, set: &[(&str, &str)]| Session { start, settings: Some(set.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()), ..Default::default() };
        let s = [game(100.0, &[("frame_rate", "30"), ("reflex", "boost"), ("crowd_density", "65%")]), Session { start: 200.0, ..Default::default() }];
        let p = |saved| proof(now.as_object().unwrap(), &s, saved).unwrap();
        // Defaults on both sides and launcher settings have nothing to prove.
        assert_eq!((p(150.0).time, p(150.0).seen.len()), (100.0, 3));
        assert_eq!((p(150.0).seen["frame_rate"], p(150.0).seen["reflex"], p(50.0).seen["reflex"]), (Seen::Loaded, Seen::Waiting, Seen::Ignored));
        assert!(proof(now.as_object().unwrap(), &s[1..], 0.0).is_none());
    }
}
