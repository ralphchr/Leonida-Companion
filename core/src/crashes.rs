//! Reads `crashes.log` and the game's own `*.crash.log` reports.
use serde::Serialize;
use std::{fs, path::Path};

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Crash {
    pub time: f64,
    pub process: u32,
    /// Upper-case Windows code such as `0xC0000005`. Empty when none was logged.
    pub code: String,
    pub module: String,
    pub offset: String,
    pub detail: String,
    pub context: Vec<(String, String)>,
}

fn after<'a>(s: &'a str, tag: &str) -> Option<&'a str> {
    s.split_once(tag).map(|x| x.1.trim())
}

pub fn parse_crashes_log(text: &str) -> Vec<Crash> {
    let mut out: Vec<Crash> = vec![];
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("unix time ") {
            let (t, p) = rest.split_once(", process ").unwrap_or((rest, ""));
            out.push(Crash { time: t.trim().parse().unwrap_or(0.0), process: p.trim().parse().unwrap_or(0), ..Default::default() });
        } else if let Some(c) = out.last_mut().filter(|c| c.detail.is_empty() && !line.trim().is_empty()) {
            c.detail = line.trim().into();
            if let Some(p) = line.find("0x") {
                let hex: String = line[p + 2..].chars().take_while(char::is_ascii_hexdigit).collect();
                c.code = format!("0x{}", hex.to_uppercase());
            }
            if let Some((m, o)) = after(line, " at ").and_then(|a| a.split(' ').next()).and_then(|a| a.rsplit_once('+')) {
                c.module = m.into();
                c.offset = o.into();
            }
        }
    }
    out
}

/// The useful lines of a game report, in plain words.
pub fn parse_report(text: &str) -> Vec<(String, String)> {
    const WANTED: [(&str, &str); 9] = [
        ("Game Running Time:", "Played for"),
        ("Game State:", "Game state"),
        ("Paused:", "Paused"),
        ("TileHeap:", "Texture memory"),
        ("Conole Type:", "Console profile"),
        ("Version:", "Game version"),
        ("Current Mission Name:", "Mission"),
        ("Current script program:", "Script"),
        ("Current Vehicle:", "Vehicle"),
    ];
    WANTED
        .iter()
        .filter_map(|(tag, label)| {
            let v = text.lines().find_map(|l| l.trim().strip_prefix(tag))?;
            // `[T:123]` and `[F:123]` are engine clock marks that mean nothing to a player.
            let v = v.split(" [T:").next()?.split(" [F:").next()?.trim();
            (!v.is_empty() && !v.starts_with("[T:") && v != "0x0").then(|| (label.to_string(), v.to_string()))
        })
        .collect()
}

/// All crashes of one title folder, newest first.
pub fn read(title_dir: &Path) -> Vec<Crash> {
    let text = fs::read(title_dir.join("crashes.log")).unwrap_or_default();
    let mut out = parse_crashes_log(&String::from_utf8_lossy(&text));
    for e in fs::read_dir(title_dir.join("temp")).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        // game_scarlett_master-20261223-155843-14748.crash.log
        let Some(stem) = name.strip_suffix(".crash.log") else { continue };
        let process = stem.rsplit('-').next().and_then(|p| p.parse().ok()).unwrap_or(0);
        let time = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64());
        let context = parse_report(&String::from_utf8_lossy(&fs::read(e.path()).unwrap_or_default()));
        // Windows reuses process numbers, so the time has to match as well.
        match out.iter_mut().find(|c| c.process == process && (c.time - time).abs() < 600.0) {
            Some(c) => c.context = context,
            None => out.push(Crash { time, process, detail: "The game wrote a report, but the runner logged no error code.".into(), context, ..Default::default() }),
        }
    }
    out.sort_by(|a, b| b.time.total_cmp(&a.time));
    out
}

/// Error codes are only useful to a beginner with a sentence next to them.
pub fn code_words(code: &str) -> &'static str {
    match code {
        "0xC0000005" => "The game read memory that was not there",
        "0x887A0005" | "0x887A0006" | "0x887A0007" => "The graphics card stopped responding",
        "0x80000003" => "The runner stopped itself after a failed check",
        "0xC0000409" => "The runner shut down in an emergency stop",
        "0xC0000017" | "0xC000012D" => "Windows ran out of memory",
        _ => "The game closed unexpectedly",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "unix time 1798041522, process 14748\nlarp: unhandled exception 0xc0000005 at larp-image-b99f.dll+0x3de6d94 (read 0x10: nothing mapped there)\n  rax 0x12d rbx 0x3c\n  #0  larp-image-b99f.dll+0x3de6d94\n\nunix time 1798049999, process 77\nlarp: unhandled exception 0x887a0005 at KERNELBASE.dll+0x1\n";

    #[test]
    fn reads_every_block() {
        let c = parse_crashes_log(LOG);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].code.as_str(), c[0].module.as_str(), c[0].offset.as_str(), c[0].process), ("0xC0000005", "larp-image-b99f.dll", "0x3de6d94", 14748));
        assert_eq!(c[1].code, "0x887A0005");
    }

    #[test]
    fn report_keeps_only_what_helps() {
        let r = parse_report(include_str!("../tests/fixtures/report.crash.log"));
        let get = |k: &str| r.iter().find(|x| x.0 == k).map(|x| x.1.as_str());
        assert_eq!(get("Played for"), Some("1h:11m:40s"));
        assert_eq!(get("Mission"), Some("0x3b9248ee"));
        assert_eq!(get("Paused"), Some("No"));
        assert_eq!(get("Vehicle"), None);
    }

    #[test]
    fn pairs_a_report_with_its_crash() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir(d.path().join("temp")).unwrap();
        let log = format!("unix time {}, process 14748\nlarp: unhandled exception 0xc0000005 at a.dll+0x1\n", crate::now() as u64);
        fs::write(d.path().join("crashes.log"), log).unwrap();
        fs::write(d.path().join("temp/game-20261223-155843-14748.crash.log"), "Paused: No\n").unwrap();
        fs::write(d.path().join("temp/game-20261223-155843-9.crash.log"), "Paused: Yes\n").unwrap();
        let c = read(d.path());
        assert_eq!(c.len(), 2);
        assert_eq!(c.iter().find(|c| c.process == 14748).unwrap().context, [("Paused".to_string(), "No".to_string())]);
    }
}
