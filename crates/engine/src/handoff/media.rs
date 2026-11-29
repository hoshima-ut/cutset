//! The handoff folder's media: copies in `02_media/` (or left in place) and the `02_media.tsv` list.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Value, json};

use filmcraft_project::{ItemId, Project};
use filmcraft_time::{Tick, TimeDisplay, format_time, format_timecode_frames};

use super::files::{MEDIA_DIR, safe_name, tsv_cell};
use crate::Session;

/// What the media list says for a file that was not copied.
pub const NOT_COPIED: &str = "not copied";

/// One media file the sequence uses.
pub struct Listed {
    pub item: ItemId,
    /// The file as the session opens it.
    pub resolved: String,
    /// Where the copy is (absolute), when it was copied.
    pub copy: Option<String>,
    /// The copy's path relative to the folder, `02_media/<name>`.
    pub relative: Option<String>,
    /// Why it was not copied, when copying was asked for.
    pub problem: Option<String>,
}

impl Listed {
    pub fn to_json(&self) -> Value {
        json!({"item": self.item.0, "original": self.resolved, "relativePath": self.relative, "problem": self.problem})
    }
}

/// The file media `seq` uses (following nested sequences), copied into `folder/02_media` when
/// `copy` is set. Names are kept; a second file with a taken name gets a number.
pub fn collect(s: &Session, seq: ItemId, folder: &Path, copy: bool) -> Vec<Listed> {
    let (_, used) = crate::project_manager::used_ranges(&s.project, &[seq]);
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for item in used {
        let Some((stored, _)) = super::is_file_media(&s.project, item) else { continue };
        let resolved = s.media.follow(&stored).unwrap_or(stored);
        if !seen.insert(resolved.clone()) {
            continue;
        }
        let mut listed = Listed { item, resolved: resolved.clone(), copy: None, relative: None, problem: None };
        if copy {
            let name = unique_name(&resolved, &mut taken);
            let dest = folder.join(MEDIA_DIR).join(&name);
            match copy_file(s, &resolved, &dest) {
                Ok(()) => {
                    listed.copy = Some(dest.to_string_lossy().into_owned());
                    listed.relative = Some(format!("{MEDIA_DIR}/{name}"));
                }
                Err(e) => listed.problem = Some(e),
            }
        }
        out.push(listed);
    }
    out
}

fn unique_name(path: &str, taken: &mut BTreeSet<String>) -> String {
    let p = Path::new(path);
    let stem = safe_name(&p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "media".into()));
    let ext = p.extension().map(|e| format!(".{}", safe_name(&e.to_string_lossy()))).unwrap_or_default();
    let mut n = 1;
    loop {
        let name = if n == 1 { format!("{stem}{ext}") } else { format!("{stem} ({n}){ext}") };
        if taken.insert(name.to_lowercase()) {
            return name;
        }
        n += 1;
    }
}

fn copy_file(s: &Session, from: &str, to: &Path) -> std::result::Result<(), String> {
    if s.services.export_in_memory() {
        let bytes = s.services.read_file(from).map_err(|e| format!("{from}: {e}"))?;
        return s.services.write_file(&to.to_string_lossy(), &bytes).map_err(|e| e.to_string());
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::copy(from, to).map(|_| ()).map_err(|e| format!("{from}: {e}"))
}

/// The media list: one row per file with its clip name, where it was and where it is now.
pub fn list_tsv(project: &Project, listed: &[Listed]) -> String {
    let mut out = String::from("clip\toriginalPath\trelativePath\tduration\tstartTimecode\treel\n");
    for m in listed {
        let Some(item) = project.item(m.item) else { continue };
        let media = item.as_media();
        let rate = item.frame_rate();
        let duration = media.map_or(Tick::ZERO, |c| c.info.duration);
        let start = media.and_then(|c| c.info.start_timecode).map(|f| format_timecode_frames(f, rate, false)).unwrap_or_default();
        let reel = Path::new(&m.resolved).file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let relative = m.relative.clone().unwrap_or_else(|| NOT_COPIED.to_string());
        let cells = [item.name.clone(), m.resolved.clone(), relative, format_time(duration, rate, false, TimeDisplay::Timecode, 48_000), start, reel];
        let row: Vec<String> = cells.iter().map(|c| tsv_cell(c)).collect();
        out.push_str(&row.join("\t"));
        out.push('\n');
    }
    out
}
