//! What Home says about a project without opening it: the sequence and playhead it was left at,
//! its length and rate, how many media files were not found and when it was last open. Saved as
//! JSON beside the project's picture (`home_thumbs`) when the editor leaves the project, so Home
//! shows the last result at once.

use chrono::{DateTime, Datelike, FixedOffset, SecondsFormat, Utc};
use filmcraft_engine::Session;
use filmcraft_time::{TimeDisplay, format_time};
use serde::{Deserialize, Serialize};

/// One project's facts, as saved (`camelCase` JSON).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectFacts {
    /// The sequence that was open.
    pub sequence: String,
    /// Its playhead, as timecode.
    pub playhead: String,
    /// Its length.
    pub duration_seconds: f64,
    /// Its frame rate, as the sequence settings name it (`25`, `29.97`).
    pub fps: String,
    /// Media files of the project that were not found.
    pub missing_media: usize,
    /// When the project was last open, RFC 3339 in UTC.
    pub last_opened: String,
}

/// The open project's facts at `now` (seconds since 1970, UTC); `None` without a sequence.
pub fn collect(s: &Session, now: i64) -> Option<ProjectFacts> {
    let seq = s.active_sequence()?;
    let rate = seq.settings.frame_rate;
    let sequence = s.state.active_sequence.and_then(|id| s.project.item(id)).map(|i| i.name.clone()).unwrap_or_default();
    let missing = filmcraft_engine::relink::scan(&s.project, &s.media, &*s.services).iter().filter(|m| m.status == "missing").count();
    Some(ProjectFacts {
        sequence,
        playhead: format_time(s.playhead(), rate, seq.settings.drop_frame, TimeDisplay::Timecode, 48000),
        duration_seconds: seq.duration().seconds(),
        fps: rate.label(),
        missing_media: missing,
        last_opened: DateTime::<Utc>::from_timestamp(now, 0).map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true)).unwrap_or_default(),
    })
}

/// Seconds since 1970 now (UTC).
pub fn now() -> i64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).ok().and_then(|d| i64::try_from(d.as_secs()).ok()).unwrap_or(0)
}

/// A length as people say it: `1 min 04 s`, `12 s`, `1 h 05 min` (translated: `1分04秒`).
pub fn duration_text(seconds: f64) -> String {
    // whole seconds, rounded; `as` saturates, and no project is 2^64 s long
    let total = if seconds.is_finite() { seconds.max(0.0).round() as u64 } else { 0 };
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h > 0 {
        tlf!("{h} h {m} min", h, m = format!("{m:02}"))
    } else if m > 0 {
        tlf!("{m} min {s} s", m, s = format!("{s:02}"))
    } else {
        tlf!("{s} s", s)
    }
}

/// The day a project was last open, in local time: `11/28` this year, `2025/11/28` before
/// (translated: `11月28日`, `2025年11月28日`). `offset` is the local offset from UTC in seconds at
/// that time; `now` decides the year shown.
pub fn last_opened_text(last_opened: &str, now: i64, offset: impl Fn(i64) -> i32) -> Option<String> {
    let utc = DateTime::parse_from_rfc3339(last_opened).ok()?.with_timezone(&Utc);
    let local = |t: DateTime<Utc>| FixedOffset::east_opt(offset(t.timestamp())).map(|o| t.with_timezone(&o));
    let at = local(utc)?;
    let this_year = DateTime::<Utc>::from_timestamp(now, 0).and_then(local).map(|n| n.year());
    let (y, m, d) = (at.year(), at.month(), at.day());
    Some(if this_year == Some(y) { tlf!("{m}/{d}", m, d) } else { tlf!("{y}/{m}/{d}", y, m, d) })
}

/// The project's facts saved in `file`, if any.
pub fn load(file: &std::path::Path) -> Option<ProjectFacts> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// The folder Cutset suggests for a new project: `Documents/Cutset` in the home folder.
pub fn default_project_dir(home: &str) -> std::path::PathBuf {
    std::path::Path::new(home).join("Documents").join("Cutset")
}

/// `dir` as the editor reads it: under the home folder, its folders joined by ` › ` and translated
/// (`Documents › Cutset`, `書類 › Cutset`); elsewhere its last two folders (`Show › Reel 2`).
pub fn folder_text(home: Option<&str>, dir: &std::path::Path) -> String {
    let names = |p: &std::path::Path| -> Vec<String> {
        p.components()
            .filter_map(|c| match c {
                std::path::Component::Normal(n) => Some(crate::i18n::t(&n.to_string_lossy()).to_string()),
                _ => None,
            })
            .collect()
    };
    let under_home = home.and_then(|h| dir.strip_prefix(h).ok()).map(names).filter(|n| !n.is_empty());
    let shown = under_home.unwrap_or_else(|| {
        let all = names(dir);
        all[all.len().saturating_sub(2)..].to_vec()
    });
    if shown.is_empty() { dir.to_string_lossy().into_owned() } else { shown.join(" › ") }
}

/// The local time of day of `unix` (`14:32`); `offset` is the local offset from UTC in seconds.
pub fn time_of_day(unix: i64, offset: i32) -> Option<String> {
    let at = DateTime::<Utc>::from_timestamp(unix, 0)?.with_timezone(&FixedOffset::east_opt(offset)?);
    Some(at.format("%H:%M").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_read_as_minutes_and_seconds() {
        assert_eq!(duration_text(64.0), "1 min 04 s");
        assert_eq!(duration_text(12.4), "12 s");
        assert_eq!(duration_text(3900.0), "1 h 05 min");
        assert_eq!(duration_text(-3.0), "0 s");
        assert_eq!(duration_text(f64::NAN), "0 s");
    }

    #[test]
    fn the_last_opened_day_is_local_and_names_the_year_only_when_it_is_not_this_one() {
        let now = DateTime::parse_from_rfc3339("2026-11-29T03:00:00Z").unwrap().timestamp();
        // 20:00 UTC on the 28th is already the 29th in Tokyo
        assert_eq!(last_opened_text("2026-11-28T20:00:00Z", now, |_| 9 * 3600).as_deref(), Some("11/29"));
        assert_eq!(last_opened_text("2026-11-28T20:00:00Z", now, |_| 0).as_deref(), Some("11/28"));
        assert_eq!(last_opened_text("2025-11-28T20:00:00Z", now, |_| 0).as_deref(), Some("2025/11/28"));
        assert_eq!(last_opened_text("yesterday", now, |_| 0), None);
    }

    #[test]
    fn facts_name_the_open_sequence_and_survive_a_round_trip() {
        let mut s = Session::default();
        assert!(collect(&s, 0).is_none(), "no sequence, no facts");
        s.execute("file.openDemoProject", serde_json::json!({})).unwrap();
        let facts = collect(&s, 1_764_374_400).unwrap();
        assert!(!facts.sequence.is_empty() && facts.duration_seconds > 0.0 && !facts.fps.is_empty());
        assert!(facts.playhead.contains(':'), "timecode: {}", facts.playhead);
        assert_eq!(facts.missing_media, 0, "the demo's media is generated");
        assert_eq!(facts.last_opened, "2025-11-29T00:00:00Z");
        let back: ProjectFacts = serde_json::from_value(serde_json::to_value(&facts).unwrap()).unwrap();
        assert_eq!(back, facts);
    }
}
