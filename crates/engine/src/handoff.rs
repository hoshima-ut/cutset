//! File ▸ Export ▸ For Handoff: one folder the receiving editor opens, relinks by pointing at it
//! once, and checks against (UX-15, `docs/specs/workflow/編集ソフト間の引き継ぎ/design.md`).
//!
//! `file.handoffCheck {format, sequence?}` is the pre-export list: every element the format
//! cannot carry or will change, with its element key and location, and per element key the
//! choices that work now (`separate`, `omit`) and the ones that do not yet, with the reason
//! (`burnIn`).
//!
//! `file.exportHandoff {path, format, sequence?, copyMedia?, referenceVideo?, choices?, wait?}`
//! writes the folder `path` (new or empty):
//!
//! ```text
//! 00_README.txt          what is inside, the format, the sequence settings, the audio tracks
//! 01_exchange/           the interchange file (+ the separate files chosen: SRT, titles list)
//! 02_media/              copies of the used media (copyMedia, default on)
//! 02_media.tsv           clip, original path, path in the folder or "not copied", duration, TC, reel
//! 03_reference.mp4       reference video with burnt-in timecode (referenceVideo, default off)
//! 04_handoff.tsv/.json   the handoff records: the template's columns, keys and locations
//! 05_fonts.txt           the fonts the graphics and captions use
//! ```
//!
//! `file.exportAudioFinishing` (AAF + guide video for the sound editor) is in
//! [`audio_finishing`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use filmcraft_interchange::{ExportOptions, Format, Level, Location, Report};
use filmcraft_project::{ItemId, ItemKind, MediaRef, Project};

use crate::commands::{CommandSpec, NamedKeys, bad, bool_p, has_seq, str_p};
use crate::{EngineError, Result, Session};

pub mod audio_finishing;
pub mod files;
mod media;

pub use audio_finishing::{AudioFinishingPrefs, HandoffPrefs};

const CHECK: &str = "file.handoffCheck";
const EXPORT: &str = "file.exportHandoff";

/// The formats a handoff folder can carry, by the names the command takes.
pub const FORMATS: [(&str, Format); 4] = [("fcp7xml", Format::Fcp7Xml), ("aaf", Format::Aaf), ("otio", Format::Otio), ("fcpxml", Format::Fcpxml)];

/// What to do with an element the format cannot carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Draw it into the picture of the handed-over media. Not available yet.
    BurnIn,
    /// Write it as a file of its own next to the interchange file.
    Separate,
    /// Leave it out (it stays listed in the records).
    Omit,
}

impl Choice {
    pub fn name(self) -> &'static str {
        match self {
            Choice::BurnIn => "burnIn",
            Choice::Separate => "separate",
            Choice::Omit => "omit",
        }
    }

    fn from_name(name: &str) -> Option<Choice> {
        [Choice::BurnIn, Choice::Separate, Choice::Omit].into_iter().find(|c| c.name() == name)
    }
}

const BURN_IN_WHY: &str = "Burning elements into the media is not available yet; the reference video shows the picture as Cutset plays it.";
const SEPARATE_WHY: &str = "No separate file is written for this element yet.";

/// The choices that work for element `key`, the default first.
pub fn offered(key: &str) -> &'static [Choice] {
    match key {
        files::TITLES_KEY | files::CAPTIONS_KEY => &[Choice::Separate, Choice::Omit],
        _ => &[Choice::Omit],
    }
}

fn default_choice(key: &str) -> Choice {
    offered(key).first().copied().unwrap_or(Choice::Omit)
}

/// The choices not offered for `key`, with why.
fn unavailable(key: &str) -> Vec<Value> {
    let mut v = vec![json!({"choice": Choice::BurnIn.name(), "why": BURN_IN_WHY})];
    if !offered(key).contains(&Choice::Separate) {
        v.push(json!({"choice": Choice::Separate.name(), "why": SEPARATE_WHY}));
    }
    v
}

pub(crate) fn format_param(p: &Value, cmd: &str) -> Result<Format> {
    let name = str_p(p, "format").unwrap_or("fcp7xml");
    let lower = name.to_ascii_lowercase();
    let lower = if lower == "xml" { "fcp7xml".to_string() } else { lower };
    FORMATS.iter().find(|(n, _)| *n == lower).map(|(_, f)| *f).ok_or_else(|| {
        let names: Vec<&str> = FORMATS.iter().map(|(n, _)| *n).collect();
        bad(cmd, format!("unknown handoff format `{name}`: use one of {}", names.join(", ")))
    })
}

pub(crate) fn format_key(format: Format) -> &'static str {
    FORMATS.iter().find(|(_, f)| *f == format).map_or("fcp7xml", |(n, _)| *n)
}

fn sequence_name(p: &Project, seq: ItemId) -> String {
    p.item(seq).map(|i| i.name.clone()).unwrap_or_else(|| "Sequence".into())
}

/// The export report plus what the interchange writers drop without a word (caption tracks).
fn full_report(project: &Project, seq: ItemId, format: Format, opts: &ExportOptions) -> Result<(Vec<u8>, Report)> {
    let (bytes, mut report) = filmcraft_interchange::export(project, seq, format, opts).map_err(|e| EngineError::Other(e.to_string()))?;
    let q = project.sequence(seq).ok_or(EngineError::NoSequence)?;
    let name = sequence_name(project, seq);
    for (i, t) in q.caption_tracks.iter().enumerate().filter(|(_, t)| !t.captions.is_empty()) {
        let at = Location { track: Some(format!("C{}", i + 1)), ..Location::sequence(&name) };
        let message = format!("caption track \"{}\" is not carried by {}", t.name, format.name());
        report.push_at(Level::Warning, Some(files::CAPTIONS_KEY), Some(at), message, u32::try_from(t.captions.len()).unwrap_or(u32::MAX));
    }
    Ok((bytes, report))
}

/// The pre-export list of `report`: its entries, and per element key the choices.
fn pre_export(report: &Report) -> Value {
    let items: Vec<Value> = report
        .entries
        .iter()
        .map(|e| {
            let key = e.key.as_deref();
            let mut v = serde_json::to_value(e).unwrap_or_default();
            if let Some(k) = key {
                v["choices"] = json!(offered(k).iter().map(|c| c.name()).collect::<Vec<_>>());
                v["unavailable"] = json!(unavailable(k));
            }
            v
        })
        .collect();
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for e in &report.entries {
        if let Some(k) = e.key.as_deref() {
            *kinds.entry(k).or_default() += e.count;
        }
    }
    let kinds: Vec<Value> = kinds
        .into_iter()
        .map(|(k, n)| json!({"key": k, "count": n, "choices": offered(k).iter().map(|c| c.name()).collect::<Vec<_>>(), "default": default_choice(k).name(), "unavailable": unavailable(k)}))
        .collect();
    json!({"items": items, "kinds": kinds})
}

/// `file.handoffCheck`
pub fn check(s: &mut Session, p: &Value) -> Result<Value> {
    let format = format_param(p, CHECK)?;
    let seq = crate::export_tools::sequence_param(s, p, CHECK)?;
    let resolved = crate::doc_path::resolved_project(&s.project, |p| s.media.follow(p));
    let opts = ExportOptions { name: Some(sequence_name(&s.project, seq)), ..Default::default() };
    let (_, report) = full_report(&resolved, seq, format, &opts)?;
    let mut out = pre_export(&report);
    out["format"] = json!(format_key(format));
    out["formatName"] = json!(format.name());
    Ok(out)
}

/// The chosen handling per element key: the default unless `choices` names another offered one.
fn choices_param(p: &Value) -> Result<BTreeMap<String, Choice>> {
    let mut out = BTreeMap::new();
    let Some(given) = p.get("choices").filter(|v| !v.is_null()) else { return Ok(out) };
    let given = given.as_object().ok_or_else(|| bad(EXPORT, "`choices` must map element keys to burnIn, separate or omit"))?;
    for (key, v) in given {
        let name = v.as_str().unwrap_or_default();
        let choice = Choice::from_name(name).ok_or_else(|| bad(EXPORT, format!("{key}: unknown choice `{v}` (burnIn, separate or omit)")))?;
        if !offered(key).contains(&choice) {
            let why = if choice == Choice::BurnIn { BURN_IN_WHY } else { SEPARATE_WHY };
            return Err(bad(EXPORT, format!("{key}: `{name}` is not available: {why}")));
        }
        out.insert(key.clone(), choice);
    }
    Ok(out)
}

fn choice_for(choices: &BTreeMap<String, Choice>, key: &str) -> Choice {
    choices.get(key).copied().unwrap_or_else(|| default_choice(key))
}

/// The new, empty folder to write into.
fn prepare_folder(s: &Session, path: &str) -> Result<PathBuf> {
    let folder = PathBuf::from(crate::export_tools::expand_home(path));
    if s.services.export_in_memory() {
        return Ok(folder);
    }
    if std::fs::read_dir(&folder).is_ok_and(|mut d| d.next().is_some()) {
        return Err(bad(EXPORT, format!("{} is not empty: choose a new folder", folder.display())));
    }
    std::fs::create_dir_all(folder.join(files::EXCHANGE_DIR)).map_err(|e| EngineError::Other(format!("{}: {e}", folder.display())))?;
    Ok(folder)
}

pub(crate) fn write(s: &Session, path: &Path, bytes: &[u8]) -> Result<String> {
    let p = path.to_string_lossy().into_owned();
    s.services.write_file(&p, bytes).map_err(|e| EngineError::Other(format!("{p}: {e}")))?;
    Ok(p)
}

/// `file.exportHandoff`
pub fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let path = str_p(p, "path").ok_or_else(|| bad(EXPORT, "need `path` (the folder to write)"))?.to_string();
    let format = format_param(p, EXPORT)?;
    let seq = crate::export_tools::sequence_param(s, p, EXPORT)?;
    let choices = choices_param(p)?;
    let copy = bool_p(p, "copyMedia").unwrap_or(true);
    let folder = prepare_folder(s, &path)?;
    let name = sequence_name(&s.project, seq);
    let stem = files::safe_name(&name);
    let exchange_dir = folder.join(files::EXCHANGE_DIR);

    let listed = media::collect(s, seq, &folder, copy);
    let copies: BTreeMap<String, String> = listed.iter().filter_map(|m| m.copy.clone().map(|c| (m.resolved.clone(), c))).collect();
    let project = crate::doc_path::resolved_project(&s.project, |p| {
        let resolved = s.media.follow(p).unwrap_or_else(|_| p.to_string());
        Ok(copies.get(&resolved).cloned().unwrap_or(resolved))
    });
    let opts = ExportOptions { relative_to: Some(exchange_dir.to_string_lossy().into_owned()), name: Some(name.clone()), ..Default::default() };
    let (bytes, report) = full_report(&project, seq, format, &opts)?;
    let exchange = exchange_dir.join(format!("{stem}.{}", format.extension()));
    let mut exchange_files = vec![write(s, &exchange, &bytes)?];

    let keys: BTreeSet<&str> = report.entries.iter().filter_map(|e| e.key.as_deref()).collect();
    if keys.contains(files::TITLES_KEY) && choice_for(&choices, files::TITLES_KEY) == Choice::Separate {
        exchange_files.extend(files::write_titles(s, &project, seq, &exchange_dir.join(format!("{stem} titles.tsv")))?);
    }
    if keys.contains(files::CAPTIONS_KEY) && choice_for(&choices, files::CAPTIONS_KEY) == Choice::Separate {
        exchange_files.extend(files::write_captions(s, &project, seq, &exchange_dir, &stem)?);
    }
    let reference = if bool_p(p, "referenceVideo").unwrap_or(false) {
        Some(files::reference_video(s, seq, &folder.join(files::REFERENCE), &name, bool_p(p, "wait").unwrap_or(false))?)
    } else {
        None
    };
    let chosen: BTreeMap<String, &'static str> = keys.iter().map(|k| (k.to_string(), choice_for(&choices, k).name())).collect();
    let media_list = write(s, &folder.join(files::MEDIA_LIST), media::list_tsv(&project, &listed).as_bytes())?;
    let records = files::write_records(s, &folder, &report, &chosen, format)?;
    let fonts = write(s, &folder.join(files::FONTS), files::fonts_text(s).as_bytes())?;
    let readme = files::Readme {
        project: &project,
        seq,
        format,
        exchange: &exchange_files,
        media: &listed,
        reference: reference.as_ref(),
        report: &report,
        chosen: &chosen,
    };
    let readme = write(s, &folder.join(files::README), readme.text().as_bytes())?;
    Ok(json!({
        "path": folder.to_string_lossy(),
        "format": format_key(format),
        "readme": readme,
        "exchange": exchange_files,
        "media": listed.iter().map(media::Listed::to_json).collect::<Vec<_>>(),
        "mediaList": media_list,
        "referenceVideo": reference,
        "records": records,
        "fonts": fonts,
        "choices": chosen,
        "preExport": pre_export(&report),
        "report": report.entries.iter().map(|e| e.message.clone()).collect::<Vec<_>>(),
        "reportEntries": crate::interchange::report_entries(&report),
        "notSupported": [BURN_IN_WHY],
    }))
}

pub(crate) fn is_file_media(p: &Project, item: ItemId) -> Option<(String, &filmcraft_project::MediaClip)> {
    match &p.item(item)?.kind {
        ItemKind::Media(m) => match &m.media {
            MediaRef::File { path } => Some((path.clone(), m)),
            _ => None,
        },
        _ => None,
    }
}

pub fn commands() -> Vec<CommandSpec> {
    let mut v = vec![
        CommandSpec {
            id: CHECK,
            label: "Check Handoff",
            menu: &[],
            shortcut: None,
            params: r#"{"format":"fcp7xml|aaf|otio|fcpxml"=fcp7xml,"sequence":id?}"#,
            enabled: has_seq,
            run: check,
            journal: false,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: EXPORT,
            label: "For Handoff…",
            menu: &[],
            shortcut: None,
            params: r#"{"path":str,"format":"fcp7xml|aaf|otio|fcpxml"=fcp7xml,"sequence":id?,"copyMedia":bool=true,"referenceVideo":bool=false,"choices":{key:"separate|omit"}?,"wait":bool=false}"#,
            enabled: has_seq,
            run: export,
            journal: true,
            named: NamedKeys::NONE,
        },
    ];
    v.extend(audio_finishing::commands());
    v
}
