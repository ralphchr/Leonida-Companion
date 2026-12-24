//! Reads launcher logs once, line by line, and keeps a short summary of every play session.
use crate::parse_iso;
use memchr::memmem;
use serde::Serialize;
use std::{fs::{File, OpenOptions}, io::{BufRead, BufReader}, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}};

/// A frame report with at least this many draws shows the 3D world, not a loading screen.
const WORLD_DRAWS: f64 = 300.0;
/// Once in the world, fewer draws than this means a pause menu or the map.
const MENU_DRAWS: f64 = 200.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Perf {
    pub reports: u32,
    pub fps: f64,
    pub frame_ms: f64,
    pub preparing_ms: f64,
    pub draws: f64,
    pub hitches: u32,
    /// Average milliseconds per long frame, by cause.
    pub prep_ms: f64,
    pub thin_wait_ms: f64,
    pub gpu_wait_ms: f64,
    pub pso_wait_ms: f64,
    pub residency_ms: f64,
    pub card_reports: u32,
    pub card_mb: f64,
    pub budget_mb: f64,
    pub target_mb: f64,
    pub over_budget: u32,
    pub level4: u32,
    pub dropped: f64,
    pub no_room: f64,
    pub pipelines: f64,
    pub min_commit_mb: Option<f64>,
    pub commit_error: bool,
    pub device_removed: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub start: f64,
    pub end: f64,
    /// When the 3D world first appeared.
    pub world: Option<f64>,
    pub menu_seconds: f64,
    pub status: String,
    pub crash: Option<String>,
    /// The options the game says it loaded from `settings.ini` when it started.
    #[serde(skip)]
    pub settings: Option<Vec<(String, String)>>,
    pub perf: Perf,
    #[serde(skip)]
    pub(crate) last_report: f64,
}

/// `launcher.log` and its older copies, oldest first, because a session can run across a rotation.
pub fn log_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<(u32, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            let rest = n.strip_prefix("launcher.log")?;
            Some((if rest.is_empty() { 0 } else { rest.strip_prefix('.')?.parse().ok()? }, e.path()))
        })
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().map(|x| x.1).collect()
}

/// The number right after `name` in a log line. `name` includes its leading space and `=`.
fn field(line: &[u8], name: &str) -> Option<f64> {
    let at = memmem::find(line, name.as_bytes())? + name.len();
    let n = line[at..].iter().take_while(|c| c.is_ascii_digit() || **c == b'.').count();
    std::str::from_utf8(&line[at..at + n]).ok()?.parse().ok()
}

/// The number right before `unit`, as in `30.0 fps`.
fn before(line: &[u8], unit: &str) -> Option<f64> {
    let end = memmem::find(line, unit.as_bytes())?;
    let n = line[..end].iter().rev().take_while(|c| c.is_ascii_digit() || **c == b'.').count();
    std::str::from_utf8(&line[end - n..end]).ok()?.parse().ok()
}

fn has(line: &[u8], s: &str) -> bool {
    memmem::find(line, s.as_bytes()).is_some()
}

/// `[stdout] settings  <file>: 2 of 142 options set: frame_rate=30, texture_detail=2 levels down; ...`
fn loaded(line: &[u8]) -> Option<Vec<(String, String)>> {
    let text = std::str::from_utf8(line.strip_prefix(b"[stdout] settings ")?).ok()?.trim();
    if text.contains("every option at default") {
        return Some(vec![]);
    }
    let set = text.split_once(" options set: ")?.1.split(';').next()?;
    Some(set.split(", ").filter_map(|p| p.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect())
}

impl Session {
    fn line(&mut self, l: &[u8]) {
        if let Some(s) = loaded(l) {
            self.settings = Some(s);
        }
        // Every engine line looks like `[stderr] 2026-12-22T02:02:05.332763Z  INFO ...`.
        let Some(t) = memchr::memchr(b' ', &l[..l.len().min(12)]).and_then(|p| parse_iso(&l[p + 1..])) else { return };
        if self.start == 0.0 {
            self.start = t;
        }
        self.end = t;
        let p = &mut self.perf;
        if has(l, " draws/frame") {
            let draws = before(l, " draws/frame").unwrap_or(0.0);
            if self.world.is_none() && draws >= WORLD_DRAWS {
                self.world = Some(t);
            }
            if self.world.is_some() {
                if draws < MENU_DRAWS && self.last_report > 0.0 {
                    // Reports come every 5 s. A longer gap is a sleeping PC, not a menu.
                    self.menu_seconds += (t - self.last_report).min(30.0);
                } else if draws >= WORLD_DRAWS {
                    p.reports += 1;
                    p.fps += before(l, " fps").unwrap_or(0.0);
                    p.frame_ms += before(l, " ms/frame").unwrap_or(0.0);
                    p.preparing_ms += before(l, " ms preparing").unwrap_or(0.0);
                    p.draws += draws;
                }
            }
            self.last_report = t;
        } else if has(l, "card memory summary") {
            let f = |n| field(l, n).unwrap_or(0.0);
            p.card_reports += 1;
            p.card_mb = p.card_mb.max(f(" card_mb="));
            p.budget_mb = f(" budget_mb=");
            p.target_mb = f(" target_mb=");
            p.over_budget += u32::from(f(" card_mb=") > f(" budget_mb="));
            p.level4 += u32::from(f(" level=") >= 4.0);
            p.dropped = p.dropped.max(f(" dropped="));
            p.no_room = p.no_room.max(f(" no_room="));
            p.pipelines = p.pipelines.max(f(" pipelines="));
            if let Some(c) = field(l, " pc_commit_free_mb=") {
                p.min_commit_mb = Some(p.min_commit_mb.map_or(c, |m| m.min(c)));
            }
        } else if has(l, "hitch: frame interval") && self.world.is_some() {
            let f = |n| field(l, n).unwrap_or(0.0);
            p.hitches += 1;
            p.prep_ms += f(" prep_ms=");
            p.thin_wait_ms += f(" thin_wait_ms=");
            p.gpu_wait_ms += f(" gpu_wait_ms=");
            p.pso_wait_ms += f(" pso_wait_ms=");
            p.residency_ms += f(" residency_ms=");
        } else if has(l, "os error 1455") {
            p.commit_error = true;
        } else if has(l, "0x887A0005") || has(l, "0x887a0005") || has(l, "DEVICE_REMOVED") {
            p.device_removed = true;
        }
    }

    /// Turns the running sums into averages.
    fn close(mut self) -> Option<Session> {
        let p = &mut self.perf;
        let r = f64::from(p.reports.max(1));
        for v in [&mut p.fps, &mut p.frame_ms, &mut p.preparing_ms, &mut p.draws] {
            *v /= r;
        }
        let h = f64::from(p.hitches.max(1));
        for v in [&mut p.prep_ms, &mut p.thin_wait_ms, &mut p.gpu_wait_ms, &mut p.pso_wait_ms, &mut p.residency_ms] {
            *v /= h;
        }
        (self.end - self.start >= 5.0).then_some(self)
    }

    /// Time spent before the 3D world appeared.
    pub fn loading_seconds(&self) -> f64 {
        self.world.unwrap_or(self.end) - self.start
    }
}

/// Every play session in these files. `Prepare Shaders` runs are left out.
/// A session with no end marker keeps the status `Interrupted`.
pub fn scan(files: &[PathBuf]) -> std::io::Result<Vec<Session>> {
    let mut out = vec![];
    let mut open: Option<Session> = None;
    let mut buf = Vec::with_capacity(4096);
    for path in files {
        // Share everything: the launcher may be writing or rotating this file right now.
        let file: File = OpenOptions::new().read(true).share_mode(7).open(path)?;
        let mut r = BufReader::with_capacity(1 << 18, file);
        loop {
            buf.clear();
            if r.read_until(b'\n', &mut buf)? == 0 {
                break;
            }
            let Some(msg) = buf.strip_prefix(b"[launcher] ") else {
                if let Some(s) = &mut open {
                    s.line(&buf);
                }
                continue;
            };
            let msg = String::from_utf8_lossy(msg).trim().to_string();
            let ended = |s: &str| s.contains("finished") || s.contains("ended") || s.contains("stopped");
            if msg.starts_with("Play ") && !ended(&msg) || msg.starts_with("Prepare Shaders") && !ended(&msg) {
                out.extend(open.take().and_then(Session::close));
                if msg.starts_with("Play ") {
                    open = Some(Session { status: "Interrupted".into(), ..Default::default() });
                }
            } else if let Some(s) = &mut open {
                if msg.starts_with("Crash") {
                    s.status = "Crashed".into();
                    s.crash = Some(msg);
                } else if msg.starts_with("Play finished") || msg.starts_with("Play ended") || msg.starts_with("Game stopped") {
                    if s.crash.is_none() {
                        s.status = if msg.starts_with("Game stopped") { "Stopped" } else { "Completed" }.into();
                    }
                    out.extend(open.take().and_then(Session::close));
                }
            }
        }
    }
    out.extend(open.and_then(Session::close));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_from_rotated_logs() {
        let files = log_files(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures")));
        assert_eq!(files.len(), 2);
        assert!(files[0].ends_with("launcher.log.1"), "oldest first");
        let s = scan(&files).unwrap();
        // The 40 minutes of shader preparation are not play time.
        assert_eq!(s.iter().map(|s| s.status.as_str()).collect::<Vec<_>>(), ["Stopped", "Crashed", "Interrupted"]);

        assert_eq!((s[0].world, s[0].loading_seconds()), (None, 240.0));

        // Runs across the rotation: 60.5 s of loading, then 10 s in a menu.
        let c = &s[1];
        assert_eq!((c.end - c.start, c.loading_seconds(), c.menu_seconds), (600.0, 60.5, 10.0));
        assert!(c.crash.as_ref().unwrap().contains("0xC0000005"));
        let p = &c.perf;
        assert_eq!((p.reports, p.fps, p.hitches, p.thin_wait_ms), (3, 27.0, 1, 25.1));
        assert_eq!((p.card_mb, p.budget_mb, p.target_mb, p.level4, p.over_budget), (5235.0, 5152.0, 4607.0, 2, 1));
        assert_eq!((p.no_room, p.pipelines, p.min_commit_mb), (51934.0, 18965.0, Some(1329.0)));
    }

    #[test]
    fn reads_what_the_game_loaded() {
        let l = b"[stdout] settings       D:\\VODKA\\data\\7952987A\\settings.ini: 2 of 142 options set: frame_rate=30, texture_detail=2 levels down; fixed by the environment: x\r\n";
        assert_eq!(loaded(l).unwrap(), [("frame_rate".into(), "30".into()), ("texture_detail".into(), "2 levels down".into())]);
        assert_eq!(loaded(b"[stdout] settings       a.ini: every option at default (the title's own values)\n"), Some(vec![]));
        assert_eq!(loaded(b"[stdout] settings       the title's first settings apply: ours put in: frame_rate 30\n"), None);
    }

    #[test]
    fn numbers_are_read_by_exact_name() {
        let l = b" pool_budget_mb=3977 budget_mb=5152 level=4";
        assert_eq!((field(l, " budget_mb="), field(l, " level="), field(l, " nope=")), (Some(5152.0), Some(4.0), None));
        assert_eq!(before(b": 28.0 fps, 35.7 ms/frame", " fps"), Some(28.0));
    }
}
