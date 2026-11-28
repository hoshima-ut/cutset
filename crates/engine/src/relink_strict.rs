//! The check automatic relinking uses (Relink Others, `media.autoRelink`; issue #28).
//!
//! Camera files repeat names from card to card (`C0001.MXF`), so a name is not an identity. A
//! file is connected without asking only when its file name and extension, duration, start
//! timecode, frame size (with frame rate and audio channels) and reel name all match what the
//! clip recorded. The `match` options can add checks (Clip ID) but not drop these. A property the
//! clip never recorded, or one the file cannot show (the reel name: files carry none we read),
//! counts as a difference. Any other found file is reported for confirmation.

use filmcraft_project::ItemId;
use filmcraft_time::Tick;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::relink::{Candidate, MatchOptions, check_candidate};
use crate::{Result, Session};

/// The project field that holds a clip's reel (tape) name.
const REEL_FIELD: &str = "Tape Name";

/// Check `path` for `item` as an automatic relink would: `ok` only on an exact match.
pub(crate) fn auto_candidate(s: &Session, item: ItemId, path: &str, o: &MatchOptions) -> Result<Candidate> {
    let strict = MatchOptions { file_name: true, extension: true, duration: true, media_start: true, metadata: true, ..o.clone() };
    let mut c = check_candidate(s, item, path, &strict)?;
    let Some(it) = s.project.item(item) else { return Ok(c) };
    if c.info.is_some() && it.as_media().is_some_and(|m| m.info.duration <= Tick::ZERO) {
        c.problems.push("the clip records no duration to compare".into());
        c.differs.push("duration");
    }
    if let Some(reel) = it.metadata.get(REEL_FIELD).map(|r| r.trim()).filter(|r| !r.is_empty()) {
        c.problems.push(format!("reel name {reel} can't be confirmed from the file"));
        c.differs.push("reelName");
    }
    c.ok = c.problems.is_empty();
    Ok(c)
}

/// The `needsConfirmation` row for a found file that is not an exact match. None when nothing was
/// compared (the file could not be read or opened): that is a failure, not a candidate.
pub(crate) fn confirmation_row(item: ItemId, c: &Candidate) -> Option<Value> {
    (!c.differs.is_empty()).then(|| json!({"item": item.0, "path": c.path, "differs": c.differs, "problems": c.problems}))
}

/// A found file waiting for the user to accept it for a missing clip (a `needsConfirmation` row).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Confirmation {
    pub item: u64,
    pub path: String,
    /// The compared properties that differ (the names of [`Candidate::differs`]).
    pub differs: Vec<String>,
    pub problems: Vec<String>,
}

/// Keep `rows` for the Link Media dialog: drop what waits for a clip that is no longer missing,
/// then add each new row (a file already listed for the same clip is updated, not repeated).
pub(crate) fn remember(s: &mut Session, rows: &[Value]) {
    let missing = s.offline.missing.clone();
    s.offline.confirm.retain(|c| missing.contains(&ItemId(c.item)));
    for row in rows.iter().filter_map(|r| serde_json::from_value::<Confirmation>(r.clone()).ok()) {
        if !missing.contains(&ItemId(row.item)) {
            continue;
        }
        match s.offline.confirm.iter_mut().find(|c| c.item == row.item && c.path == row.path) {
            Some(c) => *c = row,
            None => s.offline.confirm.push(row),
        }
    }
}
