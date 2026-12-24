//! Everything Leonida Companion does, with no UI attached.
#![recursion_limit = "256"]
pub mod adrenalin;
pub mod backup;
pub mod crashes;
pub mod doctor;
pub mod edit;
pub mod hardware;
pub mod logs;
pub mod optimizer;
pub mod playtime;
pub mod runners;
pub mod settings;
pub mod storage;

use std::path::PathBuf;

/// Errors are plain sentences because they are shown to the player as they are.
pub type Res<T> = Result<T, String>;

/// Where Windows keeps things. Tests point this at a temp folder and a scratch registry key.
#[derive(Clone, Debug)]
pub struct Env {
    pub appdata: PathBuf,
    pub local: PathBuf,
    pub profile: PathBuf,
    /// Folder for our own config, ledger and backups.
    pub home: PathBuf,
    /// Registry key under HKCU that holds the user's environment variables.
    pub env_key: String,
}

impl Env {
    /// The real PC, or a throwaway copy of it when `LEONIDA_SANDBOX` names a folder.
    pub fn system() -> Res<Env> {
        if let Some(root) = std::env::var_os("LEONIDA_SANDBOX").map(PathBuf::from) {
            return Ok(Env::sandbox(&root));
        }
        let dir = |n: &str| std::env::var_os(n).map(PathBuf::from).ok_or(format!("Windows did not say where {n} is."));
        let local = dir("LOCALAPPDATA")?;
        Ok(Env {
            appdata: dir("APPDATA")?,
            profile: dir("USERPROFILE")?,
            home: local.join("LeonidaCompanion"),
            env_key: "Environment".into(),
            local,
        })
    }

    /// Keeps every file and registry change inside `root` and one scratch key.
    pub fn sandbox(root: &std::path::Path) -> Env {
        Env {
            appdata: root.join("Roaming"),
            local: root.join("Local"),
            profile: root.join("me"),
            home: root.join("home"),
            env_key: format!(r"Software\LeonidaCompanionTest\{}", root.file_name().unwrap_or_default().to_string_lossy()),
        }
    }

    pub fn is_sandbox(&self) -> bool {
        self.env_key != "Environment"
    }
}

pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// Seconds since 1970 to `2026-12-24T05:48:20.257Z`.
pub fn iso(t: f64) -> String {
    let ms = (t * 1000.0).round() as i64;
    let (secs, ms) = (ms.div_euclid(1000), ms.rem_euclid(1000));
    let (days, s) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{ms:03}Z", s / 3600, s / 60 % 60, s % 60)
}

/// Reads a UTC timestamp (`Z` or `+00:00`) at the start of `b`.
pub fn parse_iso(b: &[u8]) -> Option<f64> {
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        b.get(r)?.iter().try_fold(0i64, |a, c| c.is_ascii_digit().then(|| a * 10 + i64::from(c - b'0')))
    };
    if *b.get(4)? != b'-' || *b.get(10)? != b'T' || *b.get(16)? != b':' {
        return None;
    }
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    let mut t = (days * 86400 + num(11..13)? * 3600 + num(14..16)? * 60 + num(17..19)?) as f64;
    if b.get(19) == Some(&b'.') {
        let frac: Vec<u8> = b[20..].iter().copied().take_while(u8::is_ascii_digit).collect();
        t += format!("0.{}", String::from_utf8(frac).ok()?).parse::<f64>().ok()?;
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_round_trip() {
        for s in ["2026-12-24T05:48:20.257Z", "2024-02-29T00:00:00.000Z", "1970-01-01T00:00:00.000Z"] {
            assert_eq!(iso(parse_iso(s.as_bytes()).unwrap()), s);
        }
        assert_eq!(parse_iso(b"2026-12-23T15:58:42Z"), Some(1_798_041_522.0));
        assert_eq!(parse_iso(b"not a time at all.."), None);
    }
}
