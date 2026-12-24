//! Every setting the app may change, in plain English. Names and values were checked against a real VODKA install.
use crate::Res;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// `launch` in the launcher's JSON file.
    Launch,
    /// `[picture]` in `settings.ini`. `null` removes the line, so the runner's default applies.
    Picture,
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
const DENSITY: Choices = &[("\"10%\"", "10%"), ("\"65%\"", "65%"), ("\"85%\"", "85%"), ("null", "100% (default)")];
const FLAG: Choices = &[("null", "Runner decides"), ("\"0\"", "Off"), ("\"1\"", "On")];

const fn s(id: &'static str, label: &'static str, help: &'static str, cost: [u8; 3], place: Place, choices: Choices) -> Setting {
    Setting { id, label, help, fps: cost[0], vram: cost[1], looks: cost[2], place, choices }
}

use Place::{Env, Launch, Picture};
pub static ALL: &[Setting] = &[
    s("console", "Console quality", "Series S uses much less graphics memory. Series X looks sharper but needs 12 GB or more.", [3, 3, 2], Launch, &[("\"series-s\"", "Series S"), ("\"series-x\"", "Series X")]),
    s("resolution", "Resolution", "Match your screen. A size with a different shape adds black bars or stretching.", [3, 2, 3], Launch, &[("\"default\"", "Match my screen"), ("\"1280x720\"", "1280 x 720"), ("\"1600x900\"", "1600 x 900"), ("\"1920x1080\"", "1920 x 1080"), ("\"2560x1440\"", "2560 x 1440"), ("\"3440x1440\"", "3440 x 1440"), ("\"3840x2160\"", "3840 x 2160")]),
    s("ultrawide", "Ultrawide options", "Only for 21:9 and 32:9 screens. On a normal screen it can break the picture.", [0, 0, 0], Launch, BOOL),
    s("texture_detail", "Texture detail", "How sharp surfaces look up close. Each step down frees a lot of graphics memory.", [1, 3, 3], Picture, &[("\"2 levels down\"", "Low (saves most VRAM)"), ("\"1 level down\"", "Medium"), ("null", "Full (default)")]),
    s("streamBudget", "Texture streaming memory", "Graphics memory set aside for textures. Too high causes stutter. This is not system RAM.", [1, 3, 2], Launch, &[("1600", "1600 MB"), ("2400", "2400 MB"), ("3200", "3200 MB"), ("4096", "4096 MB"), ("null", "Automatic")]),
    s("keptMipsMb", "Spare texture memory", "Keeps old textures around. Set to 0 on 6 GB cards to free room.", [0, 1, 1], Launch, &[("0", "0 MB"), ("16", "16 MB"), ("64", "64 MB"), ("null", "Automatic")]),
    s("cardBudget", "Graphics memory limit", "Leave this on Automatic. A low number traps the game in constant texture dropping.", [0, 0, 0], Launch, &[("null", "Automatic")]),
    s("upscaler", "Upscaler", "Draws fewer pixels and rebuilds the picture. DLSS is for NVIDIA RTX, FSR works on any card.", [0, 1, 0], Picture, &[("\"dlss\"", "DLSS"), ("\"fsr\"", "FSR"), ("\"xess\"", "XeSS"), ("null", "Game default")]),
    s("upscaler_mode", "Upscaler quality", "Performance is fastest. Quality is sharper but gives the graphics card more work.", [3, 1, 2], Picture, &[("\"ultra performance\"", "Ultra Performance"), ("\"performance\"", "Performance"), ("\"balanced\"", "Balanced"), ("\"quality\"", "Quality"), ("\"native\"", "Native (heaviest)"), ("null", "Automatic")]),
    s("upscaler_sharpening", "Sharpening", "Brings back crispness lost to upscaling. Costs almost nothing.", [0, 0, 1], Picture, &[("\"off\"", "Off"), ("\"0.1\"", "0.1"), ("\"0.2\"", "0.2"), ("\"0.3\"", "0.3"), ("\"0.5\"", "0.5"), ("null", "Default")]),
    s("dlssPreset", "DLSS model", "Model E is light and saves about 250 to 400 MB. K and M look a bit cleaner but cost more.", [2, 2, 1], Launch, &[("\"E\"", "E (light)"), ("\"K\"", "K"), ("\"M\"", "M"), ("\"default\"", "Automatic")]),
    s("dlssInt8", "DLSS INT8 mode", "A speed-up made for RTX 20 and 30 cards. Keep it off on RTX 40 and 50.", [0, 0, 0], Launch, &[("\"off\"", "Off")]),
    s("useMfgUnlocker", "Frame generation unlocker", "RTX 20 and 30 cards need it. RTX 40 and 50 do 2x by themselves and run steadier without it.", [0, 0, 0], Launch, BOOL),
    s("frame_rate", "Frame rate limit", "A limit your PC can always hold feels smoother than a higher number that jumps around.", [3, 0, 0], Picture, &[("\"30\"", "30 FPS"), ("\"60\"", "60 FPS"), ("null", "Default")]),
    s("frame_generation", "Frame generation", "Adds in-between frames, so 30 looks like 60. Uses some graphics memory.", [0, 2, 1], Picture, &[("\"off\"", "Off"), ("\"2x\"", "2x"), ("\"3x\"", "3x"), ("\"4x\"", "4x")]),
    s("frame_generator", "Frame generation type", "DLSS looks best on RTX cards. FSR works on any card.", [0, 1, 0], Picture, &[("\"dlss\"", "DLSS"), ("\"fsr\"", "FSR"), ("\"xess\"", "XeSS")]),
    s("reflex", "NVIDIA Reflex", "Makes the controls respond faster. NVIDIA cards only.", [0, 0, 0], Picture, &[("\"off\"", "Off"), ("\"on\"", "On"), ("\"boost\"", "Boost")]),
    s("frame_warp", "Reflex 2 Frame Warp", "Makes aiming feel quicker. It needs extra graphics memory, which 6 GB cards rarely have.", [1, 2, 0], Picture, ON_OFF),
    s("frame_warp_reach", "Frame Warp reach", "How far a frame may be shifted. Lower means fewer smeared edges.", [0, 0, 0], Picture, &[("\"1.0\"", "1.0 degree"), ("\"1.5\"", "1.5 degrees"), ("null", "1.9 degrees (default)")]),
    s("draw_scale", "View distance", "How far away objects and grass stay detailed. Lower gives the processor less work.", [3, 1, 2], Picture, &[("\"30%\"", "30%"), ("\"60%\"", "60%"), ("\"70%\"", "70%"), ("\"90%\"", "90%"), ("null", "100% (default)"), ("\"125%\"", "125%")]),
    s("crowd_density", "Crowds", "How many people walk around. Fewer people means less work for the processor.", [2, 1, 2], Picture, DENSITY),
    s("traffic_density", "Traffic", "How many cars are on the road. Fewer cars means less work for the processor.", [2, 1, 2], Picture, DENSITY),
    s("motion_blur", "Motion blur", "Smears the picture when you move. Turning it off looks clearer.", [1, 0, 1], Picture, EFFECT),
    s("depth_of_field", "Background blur", "Blurs things that are out of focus. Turning it off keeps everything sharp.", [1, 0, 1], Picture, EFFECT),
    s("heat_haze", "Heat haze", "A shimmer above hot roads. Only a visual effect.", [1, 0, 1], Picture, EFFECT),
    s("vignette", "Dark corners", "Darkens the corners of the picture. Only a visual effect.", [0, 0, 1], Picture, EFFECT),
    s("subrenderWorkers", "Drawing threads", "Leave on Automatic. A number that is too high makes driving stutter.", [1, 0, 0], Launch, &[("0", "Automatic"), ("5", "5"), ("6", "6"), ("7", "7"), ("8", "8")]),
    s("lazyPipelines", "Skip shader loading", "Starts faster but stutters the first time you see something new.", [0, 0, 0], Launch, BOOL),
    s("rainFix", "Rain fix", "Brings back missing rain. Turn it off if the game crashes during missions.", [0, 0, 1], Launch, BOOL),
    s("weatherFix", "Weather fix", "Corrects some weather. Turn it off if the game crashes during missions.", [0, 0, 1], Launch, BOOL),
    s("gpuCrashDiagnostics", "Graphics crash details", "Writes more information when the graphics card fails. Slower, so turn it off afterwards.", [1, 0, 0], Launch, BOOL),
    s("VICTORY_LEVELS_ON_DEMAND", "Load texture levels on demand", "Loads detail only when needed. On some cards it uses more memory, so undo it if things get worse.", [0, 1, 0], Env, FLAG),
    s("VICTORY_UPLOAD_AHEAD", "Load textures ahead", "Sends textures to the graphics card early for fewer hiccups.", [0, 1, 0], Env, FLAG),
    s("VICTORY_THIN", "Parallel drawing", "Splits drawing over several processor threads.", [0, 0, 0], Env, FLAG),
    s("VICTORY_LOCAL_GPU_INPUTS", "Keep inputs on the graphics card", "Experimental. Can help fast cards and uses more graphics memory.", [0, 2, 0], Env, FLAG),
    s("VICTORY_AMBIENT_FALLBACK", "Simple ambient light", "Experimental. Try it if indoor areas look too dark.", [0, 0, 1], Env, FLAG),
    s("XCL_DEVICE_TYPE", "Console quality", "Series S uses much less graphics memory. Series X looks sharper but needs 12 GB or more.", [3, 3, 2], Env, &[("null", "Runner decides"), ("\"lockhart\"", "Series S"), ("\"anaconda\"", "Series X")]),
];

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
        assert_eq!(lighter("draw_scale", &json!("30%")), None);
    }

    #[test]
    fn catalog_is_sound() {
        for (i, s) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|o| o.id != s.id), "{} is listed twice", s.id);
            s.choices.iter().for_each(|c| drop(value(c.0)));
        }
    }
}
