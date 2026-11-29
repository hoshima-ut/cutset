//! The handoff folder's text files: README, separate files (titles, captions), the records, the
//! fonts list, and the reference video job.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Value, json};

use filmcraft_interchange::{Format, Report};
use filmcraft_project::graphic::{LayerContent, eval_layer, layer_indices};
use filmcraft_project::{ItemId, Project, TrackKind};
use filmcraft_time::{Tick, format_timecode_frames};

use super::media::{Listed, NOT_COPIED};
use super::write;
use crate::{EngineError, Result, Session};

pub const README: &str = "00_README.txt";
pub const EXCHANGE_DIR: &str = "01_exchange";
pub const MEDIA_DIR: &str = "02_media";
pub const MEDIA_LIST: &str = "02_media.tsv";
pub const REFERENCE: &str = "03_reference.mp4";
pub const RECORDS: &str = "04_handoff";
pub const FONTS: &str = "05_fonts.txt";

pub const TITLES_KEY: &str = "text.title";
pub const CAPTIONS_KEY: &str = "text.captions";

/// The columns of `docs/verification/handoff/TEMPLATE.csv`, in order.
pub const RECORD_COLUMNS: [&str; 22] = [
    "record_id",
    "direction",
    "route",
    "base_case",
    "input_sha256",
    "output_sha256",
    "cutset_revision",
    "premiere_environment",
    "category",
    "element_key",
    "location",
    "expected",
    "observed",
    "judgement",
    "fix_description",
    "fix_minutes",
    "listed_before_export",
    "reported_after_import",
    "trouble_level",
    "evidence_path",
    "recorder",
    "date",
];

/// A file name made of letters, digits, spaces and `-_.` only.
pub fn safe_name(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_alphanumeric() || " -_.()".contains(c) { c } else { '_' }).collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() { "Sequence".into() } else { n }
}

/// A TSV cell: tabs and line breaks become spaces.
pub fn tsv_cell(s: &str) -> String {
    s.chars().map(|c| if matches!(c, '\t' | '\n' | '\r') { ' ' } else { c }).collect()
}

fn tc(project: &Project, seq: ItemId, t: Tick) -> String {
    let Some(q) = project.sequence(seq) else { return String::new() };
    let rate = q.settings.frame_rate;
    format_timecode_frames(rate.frame_at(t).saturating_add(q.start_timecode), rate, q.settings.drop_frame)
}

/// The category of the handoff records (分類) for element `key`.
fn category(key: &str) -> &'static str {
    match key.split('.').next().unwrap_or("") {
        "skeleton" => "骨格",
        "edit" => "編集の詳細",
        "audio" => "音",
        "picture" => "画",
        "text" => "文字",
        "organize" => "整理",
        "origin" => "相手側由来",
        _ => "",
    }
}

/// `titles.tsv`: every text layer of the sequence's video clips, with where it plays.
pub fn write_titles(s: &Session, project: &Project, seq: ItemId, path: &Path) -> Result<Vec<String>> {
    let q = project.sequence(seq).ok_or(EngineError::NoSequence)?;
    let frame = (q.settings.width, q.settings.height);
    let mut out = String::from("track\tstart\tend\ttext\tfont\tstyle\n");
    for (ti, track) in q.tracks(TrackKind::Video).iter().enumerate() {
        for it in &track.items {
            for i in layer_indices(&it.effects) {
                let Some(LayerContent::Text(t)) = eval_layer(&it.effects[i], it.source_in, frame).map(|l| l.content) else { continue };
                let cells = [format!("V{}", ti + 1), tc(project, seq, it.start), tc(project, seq, it.end()), t.text, t.font, t.style];
                let row: Vec<String> = cells.iter().map(|c| tsv_cell(c)).collect();
                let _ = writeln!(out, "{}", row.join("\t"));
            }
        }
    }
    Ok(vec![write(s, path, out.as_bytes())?])
}

/// One SubRip file per caption track that has captions.
pub fn write_captions(s: &Session, project: &Project, seq: ItemId, dir: &Path, stem: &str) -> Result<Vec<String>> {
    let q = project.sequence(seq).ok_or(EngineError::NoSequence)?;
    let rate = filmcraft_captions::FrameRate { num: q.settings.frame_rate.num, den: q.settings.frame_rate.den };
    let opts = filmcraft_captions::write_options(q.settings.drop_frame, Some(rate));
    let mut written = Vec::new();
    for t in q.caption_tracks.iter().filter(|t| !t.captions.is_empty()) {
        let doc = filmcraft_captions::document_from_track(t, Tick::ZERO);
        let bytes = filmcraft_captions::write(&doc, filmcraft_captions::Format::Srt, opts);
        written.push(write(s, &dir.join(format!("{stem} {}.srt", safe_name(&t.name))), &bytes)?);
    }
    Ok(written)
}

/// Start the reference video: H.264 at a low bitrate with the timecode and the sequence name
/// and date burnt in, as a background job (or wait for it).
pub fn reference_video(s: &mut Session, seq: ItemId, path: &Path, name: &str, wait: bool) -> Result<Value> {
    let mut settings = filmcraft_export::presets::find_builtin(LIGHT_PRESET).map(|p| p.settings).unwrap_or_default();
    settings.effects.timecode_overlay.enabled = true;
    settings.effects.name_overlay.enabled = true;
    settings.effects.name_overlay.text = format!("{name}  {}", today());
    settings.effects.name_overlay.placement = filmcraft_export::Placement::TopCenter;
    let params = json!({"path": path.to_string_lossy(), "sequence": seq.0, "settings": serde_json::to_value(&settings).unwrap_or_default(), "wait": wait});
    let r = crate::export_tools::export_media(s, &params)?;
    Ok(json!({"path": r["path"], "job": r["job"]}))
}

/// The light preset guide and reference videos use.
pub const LIGHT_PRESET: &str = "Match Source – Adaptive Low Bitrate";

/// Today's date (UTC), `YYYY-MM-DD`.
fn today() -> String {
    let secs = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let secs = i64::try_from(secs).unwrap_or(0);
    chrono::DateTime::from_timestamp(secs, 0).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// `04_handoff.tsv` (the template's columns, one row per element and place) and `.json` (the
/// same entries with their messages, counts and choices, and the entries without a key).
pub fn write_records(s: &Session, folder: &Path, report: &Report, chosen: &BTreeMap<String, &'static str>, format: Format) -> Result<Vec<String>> {
    let route = if format == Format::Fcp7Xml { "fcp7-xml".to_string() } else { super::format_key(format).to_string() };
    let date = today();
    let mut tsv = RECORD_COLUMNS.join("\t");
    tsv.push('\n');
    let mut entries = Vec::new();
    let mut notes = Vec::new();
    for e in &report.entries {
        let Some(key) = e.key.as_deref() else {
            notes.push(json!({"message": e.message, "count": e.count}));
            continue;
        };
        let location = e.location.as_ref().map(ToString::to_string).unwrap_or_default();
        let row: BTreeMap<&str, String> = [
            ("direction", "cutset-to-premiere".to_string()),
            ("route", route.clone()),
            ("category", category(key).to_string()),
            ("element_key", key.to_string()),
            ("location", location.clone()),
            ("judgement", "未確認".to_string()),
            ("listed_before_export", "出た".to_string()),
            ("reported_after_import", "対象外".to_string()),
            ("date", date.clone()),
        ]
        .into_iter()
        .collect();
        let cells: Vec<String> = RECORD_COLUMNS.iter().map(|c| tsv_cell(row.get(c).map_or("", String::as_str))).collect();
        tsv.push_str(&cells.join("\t"));
        tsv.push('\n');
        entries.push(json!({
            "key": key, "category": category(key), "location": e.location, "locationText": location,
            "message": e.message, "count": e.count, "level": e.level, "choice": chosen.get(key),
        }));
    }
    let doc = json!({"generatedBy": "Cutset", "date": date, "direction": "cutset-to-premiere", "route": route, "entries": entries, "notes": notes});
    let json_bytes = serde_json::to_vec_pretty(&doc).map_err(|e| EngineError::Other(e.to_string()))?;
    Ok(vec![write(s, &folder.join(format!("{RECORDS}.tsv")), tsv.as_bytes())?, write(s, &folder.join(format!("{RECORDS}.json")), &json_bytes)?])
}

/// `05_fonts.txt`: family, style and how many places use it.
pub fn fonts_text(s: &Session) -> String {
    let mut out = String::from("Fonts used by graphics and captions in this project (family, style, uses).\n\n");
    for (family, style, n) in crate::graphic_templates::fonts_used(s) {
        let _ = writeln!(out, "{family}\t{style}\t{n}");
    }
    out
}

/// What `00_README.txt` is made from.
pub struct Readme<'a> {
    pub project: &'a Project,
    pub seq: ItemId,
    pub format: Format,
    pub exchange: &'a [String],
    pub media: &'a [Listed],
    pub reference: Option<&'a Value>,
    pub report: &'a Report,
    pub chosen: &'a BTreeMap<String, &'static str>,
}

fn file_name(p: &str) -> String {
    Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

impl Readme<'_> {
    pub fn text(&self) -> String {
        let mut o = String::new();
        let name = self.project.item(self.seq).map(|i| i.name.clone()).unwrap_or_default();
        let _ = writeln!(o, "Handoff folder written by Cutset {} on {}", env!("CARGO_PKG_VERSION"), today());
        let _ = writeln!(o, "Sequence: {name}\nFormat: {}\n", self.format.name());
        self.settings(&mut o);
        self.contents(&mut o);
        self.lost(&mut o);
        o
    }

    fn settings(&self, o: &mut String) {
        let Some(q) = self.project.sequence(self.seq) else { return };
        let st = &q.settings;
        let df = if st.drop_frame { "drop frame" } else { "non-drop frame" };
        let _ = writeln!(o, "Sequence settings: {}x{}, {} fps ({df}), {} Hz", st.width, st.height, st.frame_rate.label(), st.sample_rate);
        let _ = writeln!(o, "Start timecode: {}", tc(self.project, self.seq, Tick::ZERO));
        let _ = writeln!(o, "Audio tracks:");
        for (i, t) in q.tracks(TrackKind::Audio).iter().enumerate() {
            let _ = writeln!(o, "  A{}  {}  {:?}", i + 1, t.name, t.channels);
        }
        o.push('\n');
    }

    fn contents(&self, o: &mut String) {
        let _ = writeln!(o, "Contents:");
        for f in self.exchange {
            let _ = writeln!(o, "  {EXCHANGE_DIR}/{}", file_name(f));
        }
        let copied = self.media.iter().filter(|m| m.relative.is_some()).count();
        let _ = writeln!(o, "  {MEDIA_DIR}/  {copied} of {} media files copied", self.media.len());
        let _ = writeln!(o, "  {MEDIA_LIST}  every media file: original path, path in this folder or \"{NOT_COPIED}\", duration, timecode, reel");
        match self.reference {
            Some(r) => {
                let _ = writeln!(o, "  {}  reference video (timecode and sequence name burnt in)", file_name(r["path"].as_str().unwrap_or(REFERENCE)));
            }
            None => {
                let _ = writeln!(o, "  (no reference video: it was not asked for)");
            }
        }
        let _ = writeln!(o, "  {RECORDS}.tsv / {RECORDS}.json  handoff records: what did not carry, by element key and place");
        let _ = writeln!(o, "  {FONTS}  fonts used\n");
        let _ = writeln!(o, "To relink: open the file in {EXCHANGE_DIR}, then point the relink dialog at the {MEDIA_DIR} folder once.\n");
        for m in self.media.iter().filter_map(|m| m.problem.as_ref()) {
            let _ = writeln!(o, "Not copied: {m}");
        }
    }

    fn lost(&self, o: &mut String) {
        let keyed: Vec<_> = self.report.entries.iter().filter(|e| e.key.is_some()).collect();
        if keyed.is_empty() {
            let _ = writeln!(o, "Nothing was reported lost or changed.");
            return;
        }
        let _ = writeln!(o, "Not carried or changed ({} entries; choice per element):", keyed.len());
        for e in keyed {
            let key = e.key.as_deref().unwrap_or_default();
            let at = e.location.as_ref().map(ToString::to_string).unwrap_or_default();
            let _ = writeln!(o, "  {key}  {at}  {}  [{}]", e.message, self.chosen.get(key).copied().unwrap_or("omit"));
        }
        let _ = writeln!(o, "\nNot available yet: burning elements into the media.");
    }
}
