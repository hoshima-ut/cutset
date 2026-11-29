//! Export ▸ Audio finishing (AAF + guide video): the daily handoff to the sound editor in one
//! step, with the settings from last time.
//!
//! `file.exportAudioFinishing {path?, sequence?, guideVideo?, audio?, sampleRate?, bitDepth?,
//! handles?, wait?}` writes the AAF (`file.exportAaf`, audio trimmed to the used ranges plus the
//! handles) and starts the guide video: H.264 at a low bitrate with the timecode burnt in, a file
//! of its own next to the AAF (the AAF does not reference it). The settings it used are kept in
//! the preferences (`handoff.audioFinishing`) and are the defaults of the next run.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::commands::{CommandSpec, NamedKeys, bad, bool_p, has_seq, str_p, u64_p};
use crate::{EngineError, Result, Session};

const CMD: &str = "file.exportAudioFinishing";

/// The settings of the audio finishing handoff, as last used.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioFinishingPrefs {
    /// Also write the guide video.
    pub guide_video: bool,
    /// `embedded` or `separate` audio (as `file.exportAaf`).
    pub audio: String,
    /// Hz; 0 = the sequence's rate.
    pub sample_rate: u32,
    pub bit_depth: u32,
    /// Frames of handle around each used range.
    pub handles: u32,
    /// The folder of the last export ("" = the project's folder).
    pub folder: String,
}

impl Default for AudioFinishingPrefs {
    fn default() -> Self {
        AudioFinishingPrefs { guide_video: true, audio: "embedded".into(), sample_rate: 0, bit_depth: 24, handles: 48, folder: String::new() }
    }
}

/// Handoff settings kept between runs (`prefs.handoff`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HandoffPrefs {
    pub audio_finishing: AudioFinishingPrefs,
}

/// The last settings with the ones `p` gives on top, checked.
pub fn settings_from(s: &Session, p: &Value) -> Result<AudioFinishingPrefs> {
    let mut a = s.prefs.handoff.audio_finishing.clone();
    if let Some(v) = bool_p(p, "guideVideo") {
        a.guide_video = v;
    }
    if let Some(v) = str_p(p, "audio") {
        a.audio = v.to_string();
    }
    if let Some(v) = u64_p(p, "sampleRate") {
        a.sample_rate = u32::try_from(v).map_err(|_| bad(CMD, "sampleRate is out of range"))?;
    }
    if let Some(v) = u64_p(p, "bitDepth") {
        a.bit_depth = u32::try_from(v).unwrap_or(0);
    }
    if let Some(v) = u64_p(p, "handles") {
        a.handles = u32::try_from(v).map_err(|_| bad(CMD, "handles is out of range"))?;
    }
    if !matches!(a.audio.as_str(), "embedded" | "separate") {
        return Err(bad(CMD, format!("audio must be embedded or separate, not {:?}", a.audio)));
    }
    if !matches!(a.bit_depth, 16 | 24) {
        return Err(bad(CMD, format!("bitDepth must be 16 or 24, not {}", a.bit_depth)));
    }
    if a.sample_rate != 0 && !(8_000..=192_000).contains(&a.sample_rate) {
        return Err(bad(CMD, "sampleRate must be 0 (the sequence's) or 8000–192000"));
    }
    Ok(a)
}

/// Where the AAF goes when no `path` is given: the last folder, `<sequence>.aaf`.
pub fn default_path(s: &Session, seq: filmcraft_project::ItemId, a: &AudioFinishingPrefs) -> String {
    let dir = if a.folder.is_empty() { crate::export_tools::default_export_dir(s) } else { crate::export_tools::expand_home(&a.folder).into() };
    let name = super::files::safe_name(&s.project.item(seq).map(|i| i.name.clone()).unwrap_or_default());
    dir.join(format!("{name}.aaf")).to_string_lossy().into_owned()
}

/// `file.exportAudioFinishing`
pub fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let seq = crate::export_tools::sequence_param(s, p, CMD)?;
    let mut a = settings_from(s, p)?;
    let path = str_p(p, "path").map(str::to_string).unwrap_or_else(|| default_path(s, seq, &a));
    let mut aaf = json!({"path": path, "sequence": seq.0, "audio": a.audio, "bitDepth": a.bit_depth, "trimAudio": true, "handles": a.handles});
    if a.sample_rate != 0 {
        aaf["sampleRate"] = json!(a.sample_rate);
    }
    let written = crate::aaf_omf::export_aaf(s, &aaf)?;
    let file = std::path::Path::new(&path);
    a.folder = file.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    if a != s.prefs.handoff.audio_finishing {
        let mut next = s.prefs.clone();
        next.handoff.audio_finishing = a.clone();
        s.set_prefs(next).map_err(|e| EngineError::Other(format!("saving preferences: {e}")))?;
    }
    let guide = if a.guide_video {
        let stem = file.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Guide".into());
        let at = file.with_file_name(format!("{stem} Guide.mp4"));
        let name = s.project.item(seq).map(|i| i.name.clone()).unwrap_or_default();
        Some(super::files::reference_video(s, seq, &at, &name, bool_p(p, "wait").unwrap_or(false))?)
    } else {
        None
    };
    Ok(json!({
        "path": path,
        "aaf": written,
        "guideVideo": guide,
        "settings": serde_json::to_value(&a).unwrap_or_default(),
        "notes": ["The guide video is a file of its own next to the AAF; the AAF does not reference it."],
    }))
}

pub fn commands() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: CMD,
        label: "Audio Finishing (AAF + Guide Video)…",
        menu: &[],
        shortcut: None,
        params: r#"{"path":str?,"sequence":id?,"guideVideo":bool?,"audio":"embedded|separate"?,"sampleRate":int?,"bitDepth":"16|24"?,"handles":frames?,"wait":bool=false}"#,
        enabled: has_seq,
        run: export,
        journal: true,
        named: NamedKeys::NONE,
    }]
}
