//! A permanent list of play sessions, so hours survive when the launcher throws old logs away.
use crate::{backup::write_atomic, iso, logs::Session, now, parse_iso, Env, Res};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, sync::Mutex};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Played {
    pub start_utc: String,
    pub end_utc: String,
    pub duration_seconds: f64,
    /// Unknown for sessions that were only seen as a running program.
    #[serde(default)]
    pub loading_seconds: Option<f64>,
    #[serde(default)]
    pub menu_seconds: Option<f64>,
    pub status: String,
    #[serde(default)]
    pub runner: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Ledger {
    sessions: Vec<Played>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub total_seconds: f64,
    pub active_seconds: f64,
    pub loading_seconds: f64,
    pub menu_seconds: f64,
    pub week_seconds: f64,
    /// Sessions that count as active in full because nothing recorded their loading time.
    pub unknown_loading: usize,
    pub live: bool,
    pub sessions: Vec<Played>,
}

/// Tenths of a second are plenty, and keep the history file readable.
fn tenths(s: f64) -> f64 {
    (s * 10.0).round() / 10.0
}

impl Played {
    pub fn start(&self) -> f64 {
        parse_iso(self.start_utc.as_bytes()).unwrap_or(0.0)
    }

    pub fn from_log(s: &Session, runner: &str) -> Played {
        Played {
            start_utc: iso(s.start),
            end_utc: iso(s.end),
            duration_seconds: tenths(s.end - s.start),
            loading_seconds: Some(tenths(s.loading_seconds())),
            menu_seconds: Some(tenths(s.menu_seconds)),
            status: s.status.clone(),
            runner: runner.into(),
        }
    }

    pub fn from_process(start: f64, end: f64, runner: &str, status: &str) -> Played {
        Played {
            start_utc: iso(start),
            end_utc: iso(end),
            duration_seconds: tenths(end - start),
            loading_seconds: None,
            menu_seconds: None,
            status: status.into(),
            runner: runner.into(),
        }
    }
}

/// Adds `new` to `old`. The same session seen twice keeps the longer record.
pub fn merge(old: &mut Vec<Played>, new: impl IntoIterator<Item = Played>) {
    for n in new {
        match old.iter_mut().find(|o| o.runner == n.runner && (o.start() - n.start()).abs() < 2.0) {
            Some(o) if n.duration_seconds >= o.duration_seconds => {
                let loading = n.loading_seconds.or(o.loading_seconds);
                let menu = n.menu_seconds.or(o.menu_seconds);
                *o = Played { loading_seconds: loading, menu_seconds: menu, ..n };
            }
            Some(o) => {
                o.loading_seconds = o.loading_seconds.or(n.loading_seconds);
                o.menu_seconds = o.menu_seconds.or(n.menu_seconds);
            }
            None => old.push(n),
        }
    }
    old.sort_by(|a, b| b.start_utc.cmp(&a.start_utc));
}

static LOCK: Mutex<()> = Mutex::new(());

fn read(path: &Path) -> Res<Ledger> {
    let raw = fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let raw = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&raw);
    serde_json::from_slice(raw).map_err(|e| format!("{} is not a playtime history file ({e}).", path.display()))
}

/// Merges sessions into the saved history and returns all of it.
pub fn record(env: &Env, new: Vec<Played>) -> Res<Vec<Played>> {
    let _one_at_a_time = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = env.home.join("playtime-history.json");
    let mut l = if path.exists() {
        read(&path).or_else(|_| {
            // Never write over a history we could not read.
            let aside = path.with_file_name(format!("playtime-history.unreadable-{}.json", now() as u64));
            fs::rename(&path, aside).map(|()| Ledger::default()).map_err(|e| e.to_string())
        })?
    } else {
        Ledger::default()
    };
    let before = l.sessions.clone();
    merge(&mut l.sessions, new);
    if l.sessions != before {
        fs::create_dir_all(&env.home).map_err(|e| e.to_string())?;
        write_atomic(&path, serde_json::to_string_pretty(&l).map_err(|e| e.to_string())?.as_bytes())?;
    }
    Ok(l.sessions)
}

/// Brings in sessions from another history file. Returns how many were new.
pub fn import(env: &Env, file: &Path, runner: &str) -> Res<usize> {
    let mut add = read(file)?.sessions;
    for s in &mut add {
        if s.runner.is_empty() {
            s.runner = runner.into();
        }
        // A history written mid-game must not leave a session that never ends.
        if s.status == "Playing now" {
            s.status = "Interrupted".into();
        }
    }
    let had = record(env, vec![])?.len();
    Ok(record(env, add)?.len() - had)
}

/// Totals for one runner. `live_since` is when the game that is running now was started.
pub fn summary(all: Vec<Played>, runner: &str, live_since: Option<f64>, now: f64) -> Summary {
    let mut s = Summary::default();
    for mut p in all.into_iter().filter(|p| p.runner == runner) {
        // The log starts a few seconds after the program does.
        if live_since.is_some_and(|t| p.start() - t > -5.0 && p.start() - t < 180.0) {
            p.duration_seconds = now - p.start();
            p.end_utc = iso(now);
            p.status = "Playing now".into();
            s.live = true;
        }
        let loading = p.loading_seconds.unwrap_or(0.0).min(p.duration_seconds);
        s.total_seconds += p.duration_seconds;
        s.loading_seconds += loading;
        s.active_seconds += p.duration_seconds - loading;
        s.menu_seconds += p.menu_seconds.unwrap_or(0.0);
        s.unknown_loading += usize::from(p.loading_seconds.is_none());
        if now - p.start() < 7.0 * 86400.0 {
            s.week_seconds += p.duration_seconds;
        }
        s.sessions.push(p);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(start: f64, secs: f64, loading: Option<f64>) -> Played {
        Played { loading_seconds: loading, ..Played::from_process(start, start + secs, "vodka", "Completed") }
    }

    #[test]
    fn merging_twice_changes_nothing() {
        let mut l = vec![p(1000.0, 60.0, None)];
        merge(&mut l, [p(1000.4, 90.0, Some(10.0)), p(5000.0, 30.0, Some(5.0))]);
        assert_eq!(l.len(), 2);
        assert_eq!((l[1].duration_seconds, l[1].loading_seconds), (90.0, Some(10.0)));
        let again = l.clone();
        merge(&mut l, again.clone());
        assert_eq!(l, again);
    }

    #[test]
    fn totals_leave_out_loading_and_follow_the_live_game() {
        let s = summary(vec![p(1000.0, 100.0, Some(40.0)), p(9000.0, 50.0, None)], "vodka", Some(8990.0), 9200.0);
        assert_eq!((s.total_seconds, s.active_seconds, s.loading_seconds, s.unknown_loading, s.live), (300.0, 260.0, 40.0, 1, true));
        assert_eq!(s.sessions[1].status, "Playing now");
    }

    #[test]
    fn history_survives_log_rotation_and_bad_files() {
        let d = tempfile::tempdir().unwrap();
        let env = crate::runners::tests::env(d.path());
        record(&env, vec![p(1000.0, 60.0, None)]).unwrap();
        assert_eq!(record(&env, vec![p(9000.0, 60.0, None)]).unwrap().len(), 2);
        let other = d.path().join("other.json");
        fs::write(&other, "\u{feff}{\"game\": \"x\", \"sessions\": [{\"startUtc\": \"2026-12-14T21:54:31.4495850+00:00\", \"endUtc\": \"2026-12-14T23:19:03.4764960+00:00\", \"durationSeconds\": 5072, \"status\": \"Completed\"}]}").unwrap();
        assert_eq!(import(&env, &other, "vodka").unwrap(), 1);
        assert_eq!(import(&env, &other, "vodka").unwrap(), 0);
        fs::write(env.home.join("playtime-history.json"), "{oops").unwrap();
        assert_eq!(record(&env, vec![]).unwrap().len(), 0);
        assert!(fs::read_dir(&env.home).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("unreadable")));
    }
}
