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
    s("frame_rate", "Frame rate limit", "A limit your PC can always hold feels smoother than a higher number that jumps around.", [3, 0, 0], Picture, SPEED, &[("\"20\"", "20 FPS"), ("\"30\"", "30 FPS"), ("\"40\"", "40 FPS"), ("\"60\"", "60 FPS"), ("\"120\"", "120 FPS"), ("null", "Default")]),
    s("frame_pacing", "Smooth frame pacing", "Spaces frames evenly when the game runs below the limit. May add a tiny input delay.", [0, 0, 0], Picture, SPEED, EFFECT),
    s("upscaler", "Upscaler", "Draws fewer pixels and rebuilds the picture. DLSS is for NVIDIA RTX, FSR works on any card.", [0, 1, 0], Picture, SPEED, &[("\"dlss\"", "DLSS"), ("\"fsr\"", "FSR"), ("\"xess\"", "XeSS"), ("null", "Game default")]),
    s("upscaler_mode", "Upscaler quality", "Performance is fastest. Quality is sharper but gives the graphics card more work.", [3, 1, 2], Picture, SPEED, &[("\"ultra performance\"", "Ultra Performance"), ("\"performance\"", "Performance"), ("\"balanced\"", "Balanced"), ("\"quality\"", "Quality"), ("\"ultra quality\"", "Ultra Quality"), ("\"native\"", "Native (heaviest)"), ("null", "Automatic")]),
    s("dlssPreset", "DLSS model", "Model E is light and saves about 250 to 400 MB. K and M look a bit cleaner but cost more.", [2, 2, 1], Launch, SPEED, &[("\"E\"", "E (light)"), ("\"K\"", "K"), ("\"M\"", "M"), ("\"default\"", "Automatic")]),
    s("frame_generation", "Frame generation", "Adds in-between frames, so 30 looks like 60. Uses some graphics memory.", [0, 2, 1], Picture, SPEED, &[("\"off\"", "Off"), ("\"2x\"", "2x"), ("\"3x\"", "3x"), ("\"4x\"", "4x")]),
    s("frame_generator", "Frame generation type", "DLSS looks best on RTX cards. FSR works on any card.", [0, 1, 0], Picture, SPEED, &[("\"dlss\"", "DLSS"), ("\"fsr\"", "FSR"), ("\"xess\"", "XeSS")]),
    s("useMfgUnlocker", "Frame generation unlocker", "RTX 20 and 30 cards need it. RTX 40 and 50 do 2x by themselves and run steadier without it.", [0, 0, 0], Launch, SPEED, BOOL),
    s("reflex", "NVIDIA Reflex", "Makes the controls respond faster. NVIDIA cards only.", [0, 0, 0], Picture, SPEED, &[("\"off\"", "Off"), ("\"on\"", "On"), ("\"boost\"", "Boost")]),
    s("frame_warp", "Reflex 2 Frame Warp", "Makes aiming feel quicker. It needs extra graphics memory, which 6 GB cards rarely have.", [1, 2, 0], Picture, SPEED, ON_OFF),
    s("frame_warp_reach", "Frame Warp reach", "How far a frame may be shifted. Lower means fewer smeared edges.", [0, 0, 0], Picture, SPEED, &[("\"1.0\"", "1.0 degree"), ("\"1.5\"", "1.5 degrees"), ("null", "1.9 degrees (default)"), ("\"2.5\"", "2.5 degrees"), ("\"3.0\"", "3.0 degrees"), ("\"4.0\"", "4.0 degrees")]),
    s("vsync", "V-Sync", "Stops the picture from tearing. Adds input delay, so leave it off with a G-Sync or FreeSync screen.", [1, 0, 0], Launch, SPEED, BOOL),
    s("allowTearing", "Allow tearing", "Lets frames appear at once. Turn it off if you see horizontal cuts in the picture.", [0, 0, 0], Launch, SPEED, BOOL),
    s("resolution", "Resolution", "Match your screen. A size with a different shape adds black bars or stretching.", [3, 2, 3], Launch, SCREEN, &[("\"default\"", "Match my screen"), ("\"1280x720\"", "1280 x 720"), ("\"1600x900\"", "1600 x 900"), ("\"1920x1080\"", "1920 x 1080"), ("\"2560x1440\"", "2560 x 1440"), ("\"3440x1440\"", "3440 x 1440"), ("\"3840x2160\"", "3840 x 2160")]),
    s("display_mode", "Window mode", "Borderless fills the screen and switches to other programs at once.", [0, 0, 0], Picture, SCREEN, &[("null", "Borderless (default)"), ("\"windowed\"", "Window")]),
    s("ultrawide", "Ultrawide options", "Only for 21:9 and 32:9 screens. On a normal screen it can break the picture.", [0, 0, 0], Launch, SCREEN, BOOL),
    s("noLetterbox", "Remove black bars in cutscenes", "Fills the whole screen during story scenes.", [0, 0, 1], Launch, SCREEN, BOOL),
    s("upscaler_sharpening", "Sharpening", "Brings back crispness lost to upscaling. Costs almost nothing.", [0, 0, 1], Picture, SCREEN, &[("\"off\"", "Off"), ("\"0.1\"", "0.1"), ("\"0.2\"", "0.2"), ("\"0.3\"", "0.3"), ("\"0.4\"", "0.4"), ("\"0.5\"", "0.5"), ("\"0.6\"", "0.6"), ("\"0.7\"", "0.7"), ("\"0.8\"", "0.8"), ("\"0.9\"", "0.9"), ("\"1\"", "1.0"), ("null", "Default")]),
    s("gamma", "Brightness curve", "The game's own gamma value. Change it in small steps.", [0, 0, 0], Picture, SCREEN, &[("\"5\"", "5"), ("\"8\"", "8"), ("\"10\"", "10"), ("\"12\"", "12"), ("\"14\"", "14"), ("null", "15 (default)"), ("\"16\"", "16"), ("\"18\"", "18"), ("\"20\"", "20"), ("\"22\"", "22"), ("\"25\"", "25")]),
    s("hdr", "HDR", "Brighter highlights on an HDR screen. Turn on HDR in Windows first.", [0, 0, 2], Picture, SCREEN, ON_OFF),
    s("hdr_peak_brightness", "HDR peak brightness", "Set it to the peak brightness of your screen. Only used with HDR.", [0, 0, 1], Picture, SCREEN, &[("\"400\"", "400 nits"), ("\"600\"", "600 nits"), ("\"800\"", "800 nits"), ("null", "1000 nits (default)"), ("\"1200\"", "1200 nits"), ("\"1500\"", "1500 nits"), ("\"2000\"", "2000 nits")]),
    s("hdr_paper_white", "HDR menu brightness", "How bright menus and the map are. Only used with HDR.", [0, 0, 0], Picture, SCREEN, &[("\"100\"", "100 nits"), ("\"120\"", "120 nits"), ("null", "150 nits (default)"), ("\"203\"", "203 nits"), ("\"250\"", "250 nits"), ("\"300\"", "300 nits")]),
    s("console", "Console quality", "Series S uses much less graphics memory. Series X looks sharper but needs 12 GB or more.", [3, 3, 2], Launch, MEMORY, &[("\"series-s\"", "Series S"), ("\"series-x\"", "Series X")]),
    s("texture_detail", "Texture detail", "How sharp surfaces look up close. Each step down frees a lot of graphics memory.", [1, 3, 3], Picture, MEMORY, &[("\"2 levels down\"", "Low (saves most VRAM)"), ("\"1 level down\"", "Medium"), ("null", "Full (default)")]),
    s("texture_sharpness", "Texture sharpness", "Soft calms shimmering on fences and fabric. Sharp keeps fine detail.", [0, 0, 1], Picture, MEMORY, &[("\"off\"", "Off (blurry)"), ("\"soft\"", "Soft"), ("null", "Sharp (default)")]),
    s("anisotropic_filtering", "Sharp roads and floors", "Keeps surfaces clear when you look along them (16x filtering).", [1, 0, 2], Picture, MEMORY, EFFECT),
    s("streamBudget", "Texture streaming memory", "Graphics memory set aside for textures. Too high causes stutter. This is not system RAM.", [1, 3, 2], Launch, MEMORY, &[("1600", "1600 MB"), ("2400", "2400 MB"), ("3200", "3200 MB"), ("4096", "4096 MB"), ("null", "Automatic")]),
    s("keptMipsMb", "Spare texture memory", "Keeps old textures around. Set to 0 on 6 GB cards to free room.", [0, 1, 1], Launch, MEMORY, &[("0", "0 MB"), ("16", "16 MB"), ("64", "64 MB"), ("null", "Automatic")]),
    s("cardBudget", "Graphics memory limit", "Leave this on Automatic. A low number traps the game in constant texture dropping.", [0, 0, 0], Launch, MEMORY, &[("null", "Automatic")]),
    s("draw_scale", "View distance", "How far away objects and grass stay detailed. Lower gives the processor less work.", [3, 1, 2], Picture, WORLD, &[("\"20%\"", "20%"), ("\"30%\"", "30%"), ("\"40%\"", "40%"), ("\"50%\"", "50%"), ("\"60%\"", "60%"), ("\"70%\"", "70%"), ("\"80%\"", "80%"), ("\"90%\"", "90%"), ("null", "100% (default)"), ("\"125%\"", "125%"), ("\"150%\"", "150%")]),
    s("crowd_density", "Crowds", "How many people walk around. Fewer people means less work for the processor.", [2, 1, 2], Picture, WORLD, DENSITY),
    s("traffic_density", "Traffic", "How many cars are on the road. Fewer cars means less work for the processor.", [2, 1, 2], Picture, WORLD, DENSITY),
    s("grass_lod", "Grass distance", "How far away grass stays detailed.", [2, 1, 2], Untested, WORLD, DISTANCE),
    s("lod_scale", "Object distance", "How far away objects stay detailed. View distance above also changes this.", [2, 1, 2], Untested, WORLD, DISTANCE),
    s("tree_quality", "Trees", "How detailed trees and palms are.", [1, 1, 2], Untested, WORLD, LEVEL),
    s("vehicle_hd_count", "Fully detailed cars", "How many cars near you get their most detailed model.", [1, 1, 1], Untested, WORLD, &[("\"0\"", "0"), ("\"1\"", "1"), ("\"2\"", "2"), ("\"3\"", "3"), ("\"4\"", "4"), ("\"6\"", "6"), ("\"8\"", "8"), ("null", "Game default")]),
    s("motion_blur", "Motion blur", "Smears the picture when you move. Turning it off looks clearer.", [1, 0, 1], Picture, EFFECTS, EFFECT),
    s("depth_of_field", "Background blur", "Blurs things that are out of focus. Turning it off keeps everything sharp.", [1, 0, 1], Picture, EFFECTS, EFFECT),
    s("heat_haze", "Heat haze", "A shimmer above hot roads. Only a visual effect.", [1, 0, 1], Picture, EFFECTS, EFFECT),
    s("vignette", "Dark corners", "Darkens the corners of the picture. Only a visual effect.", [0, 0, 1], Picture, EFFECTS, EFFECT),
    s("aim_vignette", "Dark corners while aiming", "Darkens the corners when you aim or drive fast.", [0, 0, 1], Picture, EFFECTS, EFFECT),
    s("dark_edges", "Dark screen edges", "Darkens the borders. Turn it back on if you see square blocks.", [0, 0, 1], Picture, EFFECTS, EFFECT),
    s("color_filter", "Remove yellow tint", "Takes the yellow cast out of the picture. 100% is the strongest.", [0, 0, 1], Picture, EFFECTS, &[("null", "0% (default)"), ("\"25%\"", "25%"), ("\"50%\"", "50%"), ("\"75%\"", "75%"), ("\"100%\"", "100%")]),
    s("directional_shadow_quality", "Sun shadows", "How sharp shadows from the sun are.", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("local_shadow_quality", "Lamp shadows", "Shadows from street lights and headlights.", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("shadow_grass_shadows", "Grass shadows", "Shadows cast by grass.", [1, 0, 1], Untested, LIGHT, LEVEL),
    s("reflection_quality", "Reflections", "Reflections on cars, glass and wet roads.", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("full_reflections", "Full-detail reflections", "Traces every reflection at full detail. Looks best and costs FPS.", [3, 1, 2], Picture, LIGHT, ON_OFF),
    s("mirror_quality", "Mirrors", "Reflections in mirrors.", [1, 1, 1], Untested, LIGHT, LEVEL),
    s("global_illumination_quality", "Bounced light", "How light spreads from walls and the ground.", [3, 1, 2], Untested, LIGHT, LEVEL),
    s("lighting_quality", "Lighting", "The overall quality of lamps and sunlight.", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("volumetrics_quality", "Fog and light rays", "Fog, mist and beams of light.", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("water_quality", "Water", "How detailed the sea, pools and swamps are.", [2, 1, 2], Untested, LIGHT, LEVEL),
    s("particle_quality", "Smoke and sparks", "Smoke, fire, dust and splashes.", [1, 1, 1], Untested, LIGHT, LEVEL),
    s("first_person", "First-person view", "See through your character's eyes. F7 also switches it in the game.", [0, 0, 0], Picture, VIEW, ON_OFF),
    s("first_person_fov", "First-person view angle", "A wider angle shows more at the sides.", [1, 0, 0], Picture, VIEW, &[("\"70\"", "70 degrees"), ("\"80\"", "80 degrees"), ("\"90\"", "90 degrees"), ("\"100\"", "100 degrees"), ("\"110\"", "110 degrees"), ("\"120\"", "120 degrees"), ("null", "Game default")]),
    s("perfOverlay", "FPS counter", "Shows your FPS in the game. F9 also switches it.", [0, 0, 0], Launch, VIEW, BOOL),
    s("panel_scale", "FPS counter size", "How big the FPS counter is.", [0, 0, 0], Picture, VIEW, &[("\"75%\"", "75%"), ("null", "100% (default)"), ("\"125%\"", "125%"), ("\"150%\"", "150%"), ("\"200%\"", "200%")]),
    s("panel_key", "FPS counter key", "The key that shows and hides the FPS counter.", [0, 0, 0], Picture, VIEW, &[("null", "F9 (default)"), ("\"f1\"", "F1"), ("\"f2\"", "F2"), ("\"f3\"", "F3"), ("\"f4\"", "F4"), ("\"f6\"", "F6"), ("\"f12\"", "F12"), ("\"insert\"", "Insert"), ("\"home\"", "Home"), ("\"end\"", "End"), ("\"off\"", "No key")]),
    s("perf_alerts", "Slowdown warnings", "The game warns you when memory or shaders cost FPS.", [0, 0, 0], Picture, VIEW, &[("\"off\"", "Off"), ("null", "Only when needed (default)"), ("\"always\"", "Always")]),
    s("dsInput", "PlayStation controller", "Try SDL if your DualSense or DualShock does not respond.", [0, 0, 0], Launch, PAD, &[("\"auto\"", "Automatic"), ("\"native\"", "Native"), ("\"sdl\"", "SDL")]),
    s("dsTriggers", "Adaptive triggers", "Triggers push back when you shoot or brake. DualSense only.", [0, 0, 0], Launch, PAD, BOOL),
    s("dsTriggerStrength", "Trigger strength", "How hard the triggers push back.", [0, 0, 0], Launch, PAD, &[("\"weak\"", "Weak"), ("\"medium\"", "Medium"), ("\"strong\"", "Strong")]),
    s("dsHaptics", "Fine vibration", "Detailed DualSense vibration. Needs a USB cable.", [0, 0, 0], Launch, PAD, BOOL),
    s("left_stick_sensitivity", "Left stick speed", "Walking and steering with a controller.", [0, 0, 0], Picture, PAD, STICK),
    s("right_stick_sensitivity", "Right stick speed", "Turning the camera with a controller.", [0, 0, 0], Picture, PAD, STICK),
    s("skipIntro", "Skip intro videos", "Goes straight to loading when you start the game.", [0, 0, 0], Launch, GAME, BOOL),
    s("autoMinimize", "Hide launcher while playing", "Minimizes the launcher when the game starts.", [0, 0, 0], Launch, GAME, BOOL),
    s("prepareMode", "Shader preparation", "Full prepares the most before you play, so there are fewer stutters. Fast starts sooner.", [0, 0, 0], Launch, GAME, &[("\"fast\"", "Fast"), ("\"balanced\"", "Balanced"), ("\"full\"", "Full")]),
    s("rainFix", "Rain fix", "Brings back missing rain. Turn it off if the game crashes during missions.", [0, 0, 1], Launch, GAME, BOOL),
    s("weatherFix", "Weather fix", "Corrects some weather. Turn it off if the game crashes during missions.", [0, 0, 1], Launch, GAME, BOOL),
    s("XCL_DEVICE_TYPE", "Console quality", "Series S uses much less graphics memory. Series X looks sharper but needs 12 GB or more.", [3, 3, 2], Env, MEMORY, &[("null", "Runner decides"), ("\"lockhart\"", "Series S"), ("\"anaconda\"", "Series X")]),
    s("dlssInt8", "DLSS INT8 mode", "A speed-up made for RTX 20 and 30 cards. Keep it off on RTX 40 and 50.", [0, 0, 0], Launch, EXPERT, &[("\"off\"", "Off")]),
    s("subrenderWorkers", "Drawing threads", "Leave on Automatic. A number that is too high makes driving stutter.", [1, 0, 0], Launch, EXPERT, &[("0", "Automatic"), ("5", "5"), ("6", "6"), ("7", "7"), ("8", "8")]),
    s("lazyPipelines", "Skip shader loading", "Starts faster but stutters the first time you see something new.", [0, 0, 0], Launch, EXPERT, BOOL),
    s("asyncCompute", "Parallel graphics work", "Lets the graphics card do two kinds of work at once. Leave it on unless the driver crashes.", [0, 0, 0], Launch, EXPERT, BOOL),
    s("gpuCrashDiagnostics", "Graphics crash details", "Writes more information when the graphics card fails. Slower, so turn it off afterwards.", [1, 0, 0], Launch, EXPERT, BOOL),
    s("VICTORY_LEVELS_ON_DEMAND", "Load texture levels on demand", "Loads detail only when needed. On some cards it uses more memory, so undo it if things get worse.", [0, 1, 0], Env, EXPERT, FLAG),
    s("VICTORY_UPLOAD_AHEAD", "Load textures ahead", "Sends textures to the graphics card early for fewer hiccups.", [0, 1, 0], Env, EXPERT, FLAG),
    s("VICTORY_THIN", "Parallel drawing", "Splits drawing over several processor threads.", [0, 0, 0], Env, EXPERT, FLAG),
    s("VICTORY_LOCAL_GPU_INPUTS", "Keep inputs on the graphics card", "Experimental. Can help fast cards and uses more graphics memory.", [0, 2, 0], Env, EXPERT, FLAG),
    s("VICTORY_AMBIENT_FALLBACK", "Simple ambient light", "Experimental. Try it if indoor areas look too dark.", [0, 0, 1], Env, EXPERT, FLAG),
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
