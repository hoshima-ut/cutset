//! Export mode's handoff destinations (left column ▸ Destinations): **For Handoff** writes the
//! handoff folder (`file.exportHandoff`) after the pre-export list (`file.handoffCheck`) and a
//! choice per element; **Audio finishing (AAF + guide video)** exports with the settings from
//! last time (`file.exportAudioFinishing`, kept in the preferences), so opening Export, picking
//! it and pressing Export are all it takes.
//!
//! Automation ids: `export.destination.<mediaFile|handoff|audioFinishing>`,
//! `export.handoff.format.<fcp7xml|aaf|otio|fcpxml>`, `export.handoff.location`,
//! `export.handoff.folder`, `export.handoff.copyMedia`, `export.handoff.referenceVideo`,
//! `export.handoff.kind.<key>`, `export.handoff.choice.<key>.<separate|omit|burnIn>`,
//! `export.audioFinishing.path`, `export.audioFinishing.guideVideo`,
//! `export.audioFinishing.audio.<embedded|separate>`, `export.audioFinishing.sampleRate.<rate>`,
//! `export.audioFinishing.bitDepth.<16|24>`, `export.audioFinishing.handles`; the Export button is
//! `export.button` for every destination.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Align2, Color32, FilmcraftApp, Rect, Reg, Sense, Tokens, Value, is_export_busy, json, pos2, vec2};

pub const MEDIA_FILE: &str = "mediaFile";
pub const HANDOFF: &str = "handoff";
pub const AUDIO_FINISHING: &str = "audioFinishing";
pub const DESTINATIONS: [&str; 3] = [MEDIA_FILE, HANDOFF, AUDIO_FINISHING];

/// The format choices, by format name (the command's names).
const FORMATS: [(&str, &str); 4] = [("fcp7xml", "FCP7 XML"), ("aaf", "AAF"), ("otio", "OpenTimelineIO"), ("fcpxml", "FCPXML")];
const RATES: [u32; 4] = [0, 44_100, 48_000, 96_000];

/// The For Handoff settings (part of [`super::ExportUi`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HandoffDraft {
    pub format: String,
    pub copy_media: bool,
    pub reference_video: bool,
    /// Element key → `separate` | `omit` (the engine's default when absent).
    pub choices: BTreeMap<String, String>,
    /// The pre-export list and what it was made for (format, sequence, revision).
    #[serde(skip)]
    pub check: Option<(String, u64, u64, Value)>,
}

impl Default for HandoffDraft {
    fn default() -> Self {
        HandoffDraft { format: "fcp7xml".into(), copy_media: true, reference_video: false, choices: BTreeMap::new(), check: None }
    }
}

/// A destination's name in the Destinations list.
pub fn label(id: &str) -> &'static str {
    match id {
        HANDOFF => tl!("For Handoff"),
        AUDIO_FINISHING => tl!("Audio finishing (AAF + guide video)"),
        _ => tl!("Media File"),
    }
}

/// A short name for an element key of the pre-export list.
fn kind_label(key: &str) -> String {
    let name = match key {
        "text.title" => tl!("Titles"),
        "text.captions" => tl!("Captions"),
        "skeleton.media" => tl!("Media"),
        "edit.transition" => tl!("Transitions"),
        "edit.speed" => tl!("Speed"),
        "edit.marker" => tl!("Markers"),
        "picture.motion" => tl!("Motion"),
        "audio.level" => tl!("Volume"),
        "origin.effect" => tl!("Effects"),
        "origin.adjustment_layer" => tl!("Adjustment Layer"),
        _ => return key.to_string(),
    };
    name.to_string()
}

fn choice_label(choice: &str) -> &'static str {
    match choice {
        "separate" => tl!("Separate file"),
        "burnIn" => tl!("Burn in"),
        _ => tl!("Omit"),
    }
}

/// The middle and right columns for a handoff destination.
pub(super) fn destination_column(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    // one column across the middle and right: cover the seam between their backgrounds
    ui.painter().rect_filled(rect, t.radius, t.panel_bg);
    let mut reg = Reg::default();
    let busy = is_export_busy(app);
    let body = Rect::from_min_max(rect.min + vec2(14.0, 10.0), pos2(rect.max.x - 14.0, rect.max.y - 56.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body).id_salt("export-handoff"));
    let audio = app.ui.export.destination == AUDIO_FINISHING;
    egui::ScrollArea::vertical().id_salt("export-handoff-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.add_enabled_ui(!busy, |ui| {
            ui.label(egui::RichText::new(label(&app.ui.export.destination)).strong().size(14.0));
            ui.add_space(6.0);
            if audio { audio_settings(app, ui, &mut reg, &t) } else { handoff_settings(app, ui, &mut reg, &t) }
        });
    });
    let go = Rect::from_min_size(pos2(rect.max.x - 120.0, rect.max.y - 44.0), vec2(104.0, 30.0));
    let resp = ui.interact(go, egui::Id::unique("export-handoff-go"), if busy { Sense::hover() } else { Sense::click() });
    let fill = if busy {
        t.field_bg
    } else if resp.hovered() {
        t.accent_hover
    } else {
        t.accent
    };
    ui.painter().rect_filled(go, 15.0, fill);
    ui.painter().text(go.center(), Align2::CENTER_CENTER, tl!("Export"), Tokens::semibold(13.0), if busy { t.text_faint } else { Color32::WHITE });
    reg.add("export.button", go, "Export");
    reg.flush(app);
    if resp.clicked() && !busy {
        let r = if audio { app.session.execute("file.exportAudioFinishing", json!({})) } else { export_handoff(app) };
        app.ui.status = match r {
            Ok(v) => tlf!("Exported {path}", path = v["path"].as_str().unwrap_or_default()),
            Err(e) => e.to_string(),
        };
    }
}

fn row<R>(ui: &mut egui::Ui, t: &Tokens, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.add_sized(vec2(132.0, 20.0), egui::Label::new(egui::RichText::new(label).color(t.text_dim).size(12.0)).truncate());
        add(ui)
    })
    .inner
}

/// The folder For Handoff writes: `<location>/<name> Handoff`, numbered when that one is taken.
fn handoff_folder(app: &FilmcraftApp) -> String {
    let ex = &app.ui.export;
    let name = if ex.file_name.trim().is_empty() { "Sequence" } else { ex.file_name.trim() };
    let dir = std::path::PathBuf::from(filmcraft_engine::export_tools::expand_home(ex.location.trim()));
    (1..1000)
        .map(|n| dir.join(if n == 1 { format!("{name} Handoff") } else { format!("{name} Handoff {n}") }))
        .find(|p| std::fs::read_dir(p).map_or(true, |mut d| d.next().is_none()))
        .unwrap_or_else(|| dir.join(format!("{name} Handoff")))
        .to_string_lossy()
        .into_owned()
}

fn export_handoff(app: &mut FilmcraftApp) -> Result<Value, filmcraft_engine::EngineError> {
    let d = &app.ui.export.handoff;
    let params = json!({
        "path": handoff_folder(app),
        "format": d.format,
        "copyMedia": d.copy_media,
        "referenceVideo": d.reference_video,
        "choices": d.choices,
    });
    app.session.execute("file.exportHandoff", params)
}

/// The pre-export list for the current format, sequence and edit (asked again when one changes).
fn pre_export(app: &mut FilmcraftApp) -> Value {
    let seq = app.session.state.active_sequence.map_or(0, |s| s.0);
    let key = (app.ui.export.handoff.format.clone(), seq, app.session.revision);
    if let Some((f, s, r, v)) = &app.ui.export.handoff.check
        && (f, *s, *r) == (&key.0, key.1, key.2)
    {
        return v.clone();
    }
    let v = app.session.execute("file.handoffCheck", json!({"format": key.0})).unwrap_or_else(|e| json!({"error": e.to_string()}));
    app.ui.export.handoff.check = Some((key.0, key.1, key.2, v.clone()));
    v
}

fn handoff_settings(app: &mut FilmcraftApp, ui: &mut egui::Ui, reg: &mut Reg, t: &Tokens) {
    let check = pre_export(app);
    let folder = handoff_folder(app);
    let d = &mut app.ui.export.handoff;
    row(ui, t, tl!("Format"), |ui| {
        for (k, name) in FORMATS {
            let r = ui.radio(d.format == k, name);
            if r.clicked() {
                d.format = k.into();
            }
            reg.add(format!("export.handoff.format.{k}"), r.rect, name);
        }
    });
    row(ui, t, tl!("Location"), |ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut app.ui.export.location).desired_width(f32::INFINITY));
        reg.add("export.handoff.location", r.rect, app.ui.export.location.clone());
    });
    let d = &mut app.ui.export.handoff;
    row(ui, t, tl!("Folder"), |ui| {
        let r = ui.add(egui::Label::new(egui::RichText::new(&folder).size(11.5)).truncate());
        reg.add("export.handoff.folder", r.rect, folder.clone());
    });
    row(ui, t, "", |ui| {
        let r = ui.checkbox(&mut d.copy_media, tl!("Copy media"));
        reg.add("export.handoff.copyMedia", r.rect, d.copy_media.to_string());
        let r = ui.checkbox(&mut d.reference_video, tl!("Reference video"));
        reg.add("export.handoff.referenceVideo", r.rect, d.reference_video.to_string());
    });
    ui.add_space(8.0);
    let kinds = check["kinds"].as_array().cloned().unwrap_or_default();
    ui.label(egui::RichText::new(tlf!("Not carried ({n})", n = kinds.len())).strong());
    if let Some(e) = check["error"].as_str() {
        ui.label(egui::RichText::new(e).color(t.danger));
    }
    egui::Grid::new("export-handoff-kinds").num_columns(3).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
        for kind in &kinds {
            kind_row(ui, reg, t, d, kind);
            ui.end_row();
        }
    });
}

fn kind_row(ui: &mut egui::Ui, reg: &mut Reg, t: &Tokens, d: &mut HandoffDraft, kind: &Value) {
    let key = kind["key"].as_str().unwrap_or_default().to_string();
    let r = ui.label(egui::RichText::new(kind_label(&key)).color(t.text).size(12.0)).on_hover_text(&key);
    reg.add(format!("export.handoff.kind.{key}"), r.rect, key.clone());
    ui.label(egui::RichText::new(format!("×{}", kind["count"].as_u64().unwrap_or(0))).color(t.text_dim).size(11.5));
    let current = d.choices.get(&key).cloned().unwrap_or_else(|| kind["default"].as_str().unwrap_or("omit").to_string());
    ui.horizontal(|ui| {
        for c in kind["choices"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let r = ui.radio(current == c, choice_label(c));
            if r.clicked() {
                d.choices.insert(key.clone(), c.to_string());
            }
            reg.add(format!("export.handoff.choice.{key}.{c}"), r.rect, choice_label(c));
        }
        for u in kind["unavailable"].as_array().into_iter().flatten() {
            let c = u["choice"].as_str().unwrap_or_default();
            let r = ui.add_enabled(false, egui::RadioButton::new(false, choice_label(c))).on_disabled_hover_text(u["why"].as_str().unwrap_or_default());
            reg.add(format!("export.handoff.choice.{key}.{c}"), r.rect, choice_label(c));
        }
    });
}

/// Write one audio finishing preference (kept for the next export).
fn set_pref(app: &mut FilmcraftApp, key: &str, value: Value) {
    if let Err(e) = app.session.execute("prefs.set", json!({"key": format!("handoff.audioFinishing.{key}"), "value": value})) {
        app.ui.status = e.to_string();
    }
}

fn audio_settings(app: &mut FilmcraftApp, ui: &mut egui::Ui, reg: &mut Reg, t: &Tokens) {
    let mut a = app.session.prefs.handoff.audio_finishing.clone();
    let before = a.clone();
    if let Some(seq) = app.session.state.active_sequence {
        let path = filmcraft_engine::handoff::audio_finishing::default_path(&app.session, seq, &a);
        row(ui, t, tl!("Output"), |ui| {
            let r = ui.add(egui::Label::new(egui::RichText::new(&path).size(11.5)).truncate());
            reg.add("export.audioFinishing.path", r.rect, path.clone());
        });
    }
    row(ui, t, "", |ui| {
        let r = ui.checkbox(&mut a.guide_video, tl!("Guide video"));
        reg.add("export.audioFinishing.guideVideo", r.rect, a.guide_video.to_string());
    });
    row(ui, t, tl!("Audio:"), |ui| {
        for (k, name) in [("embedded", tl!("Embed")), ("separate", tl!("Separate Files"))] {
            let r = ui.radio(a.audio == k, name);
            if r.clicked() {
                a.audio = k.into();
            }
            reg.add(format!("export.audioFinishing.audio.{k}"), r.rect, name);
        }
    });
    row(ui, t, tl!("Sample Rate:"), |ui| {
        for rate in RATES {
            let name = if rate == 0 { tl!("Sequence").to_string() } else { rate.to_string() };
            let r = ui.radio(a.sample_rate == rate, &name);
            if r.clicked() {
                a.sample_rate = rate;
            }
            reg.add(format!("export.audioFinishing.sampleRate.{rate}"), r.rect, name);
        }
    });
    row(ui, t, tl!("Bits per Sample:"), |ui| {
        for b in [16u32, 24] {
            let r = ui.radio(a.bit_depth == b, b.to_string());
            if r.clicked() {
                a.bit_depth = b;
            }
            reg.add(format!("export.audioFinishing.bitDepth.{b}"), r.rect, format!("{b}-bit"));
        }
    });
    row(ui, t, tl!("Handle Frames:"), |ui| {
        let mut h = i64::from(a.handles);
        let r = ui.add(crate::widgets::number_drag(&mut h).range(0..=10_000));
        a.handles = u32::try_from(h).unwrap_or(0);
        reg.add("export.audioFinishing.handles", r.rect, a.handles.to_string());
    });
    let fields = [
        ("guideVideo", a.guide_video != before.guide_video, json!(a.guide_video)),
        ("audio", a.audio != before.audio, json!(a.audio)),
        ("sampleRate", a.sample_rate != before.sample_rate, json!(a.sample_rate)),
        ("bitDepth", a.bit_depth != before.bit_depth, json!(a.bit_depth)),
        ("handles", a.handles != before.handles, json!(a.handles)),
    ];
    for (key, changed, value) in fields {
        if changed {
            set_pref(app, key, value);
        }
    }
}
