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
