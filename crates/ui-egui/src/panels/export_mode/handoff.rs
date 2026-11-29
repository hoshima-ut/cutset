//! Export mode's handoff destinations (left column ▸ Destinations): **For Handoff** writes the
//! handoff folder (`file.exportHandoff`) after the pre-export list (`file.handoffCheck`) and a
//! choice per element; **Audio finishing (AAF + guide video)** exports with the settings from
//! last time (`file.exportAudioFinishing`, kept in the preferences), so opening Export, picking
//! it and pressing Export are all it takes.
//!
//! Automation ids: `export.destination.<mediaFile|handoff|audioFinishing>`,
//! `export.handoff.format.<fcp7xml|aaf|otio|fcpxml>`, `export.handoff.location`,
//! `export.handoff.folder`, `export.handoff.copyMedia`, `export.handoff.referenceVideo`,
//! `export.handoff.part.<exchange|records|fonts>`, `export.handoff.check`,
//! `export.handoff.kind.<key>`, `export.handoff.choice.<key>.<separate|omit|burnIn>`,
//! `export.audioFinishing.path`, `export.audioFinishing.guideVideo`,
//! `export.audioFinishing.audio.<embedded|separate>`, `export.audioFinishing.sampleRate.<rate>`,
//! `export.audioFinishing.bitDepth.<16|24>`, `export.audioFinishing.handles`; the Export button is
//! `export.button` for every destination.
//!
//! For Handoff is laid out as Home is: the format as a segmented choice, then what goes in the
//! folder (each part with a mark and a word for its state; media and the reference video turn on
//! and off there), then the check with its summary, then one Export button.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::handoff_ui::{self as draw, Part};
use super::{FilmcraftApp, Rect, Reg, Tokens, Value, is_export_busy, json, pos2, vec2};
use filmcraft_engine::handoff::files;

pub const MEDIA_FILE: &str = "mediaFile";
pub const HANDOFF: &str = "handoff";
pub const AUDIO_FINISHING: &str = "audioFinishing";
pub const DESTINATIONS: [&str; 3] = [MEDIA_FILE, HANDOFF, AUDIO_FINISHING];

/// The format choices, by format name (the command's names).
const FORMATS: [(&str, &str); 4] = [("fcp7xml", "FCP7 XML"), ("aaf", "AAF"), ("otio", "OpenTimelineIO"), ("fcpxml", "FCPXML")];
const RATES: [u32; 4] = [0, 44_100, 48_000, 96_000];
/// Width of a setting's name, before its control.
const LABEL_W: f32 = 120.0;
/// Width of a kind's name in the check.
const KIND_W: f32 = 180.0;
/// The settings column is no wider than this, so a row's state stays near its name.
const MAX_W: f32 = 760.0;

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
    let body = Rect::from_min_max(rect.min + vec2(28.0, 18.0), pos2(rect.max.x - 28.0, rect.max.y - 72.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body).id_salt("export-handoff"));
    let audio = app.ui.export.destination == AUDIO_FINISHING;
    egui::ScrollArea::vertical().id_salt("export-handoff-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
        ui.set_max_width(MAX_W.min(ui.available_width()));
        ui.add_enabled_ui(!busy, |ui| {
            ui.label(egui::RichText::new(label(&app.ui.export.destination)).font(Tokens::semibold(20.0)).color(t.tab_text_active));
            ui.add_space(10.0);
            if audio { audio_settings(app, ui, &mut reg, &t) } else { handoff_settings(app, ui, &mut reg, &t) }
        });
    });
    let footer = Rect::from_min_max(pos2(body.min.x, rect.max.y - 64.0), pos2(rect.max.x - 28.0, rect.max.y - 8.0));
    ui.painter().hline(footer.x_range(), footer.min.y, egui::Stroke::new(1.0, t.separator));
    let (go, button) = draw::primary(ui, &t, footer, tl!("Export"), busy);
    reg.add("export.button", button, "Export");
    reg.flush(app);
    if go {
        let r = if audio { app.session.execute("file.exportAudioFinishing", json!({})) } else { export_handoff(app) };
        app.ui.status = match r {
            Ok(v) => tlf!("Exported {path}", path = v["path"].as_str().unwrap_or_default()),
            Err(e) => e.to_string(),
        };
    }
}

fn row<R>(ui: &mut egui::Ui, t: &Tokens, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.set_min_height(30.0);
        let left = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(vec2(LABEL_W, 26.0), left, |ui| {
            ui.set_min_width(LABEL_W);
            ui.add(egui::Label::new(egui::RichText::new(label).color(t.text_dim).size(13.0)).truncate());
        });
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
        ui.spacing_mut().item_spacing.x = 6.0;
        for (k, name) in FORMATS {
            let r = draw::segment(ui, t, name, d.format == k, true, "");
            if r.clicked() {
                d.format = k.into();
            }
            reg.add(format!("export.handoff.format.{k}"), r.rect, name);
        }
    });
    ui.add_space(4.0);
    row(ui, t, tl!("Location"), |ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut app.ui.export.location).font(Tokens::ui(13.0)).desired_width(f32::INFINITY));
        reg.add("export.handoff.location", r.rect, app.ui.export.location.clone());
    });
    row(ui, t, tl!("Folder"), |ui| {
        let name = std::path::Path::new(&folder).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let r = ui.add(egui::Label::new(egui::RichText::new(&name).font(Tokens::semibold(13.5)).color(t.text)).truncate()).on_hover_text(&folder);
        reg.add("export.handoff.folder", r.rect, folder.clone());
    });
    contents(app, ui, reg, t);
    let kinds = check["kinds"].as_array().cloned().unwrap_or_default();
    draw::heading(ui, t, tl!("Check"));
    let (said, at) = draw::summary(ui, t, kinds.len());
    reg.add("export.handoff.check", at, said);
    if let Some(e) = check["error"].as_str() {
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(32.0, 22.0), egui::Sense::hover());
            draw::warn(ui.painter(), mark.center(), t);
            ui.label(egui::RichText::new(e).color(t.text));
        });
    }
    let d = &mut app.ui.export.handoff;
    for kind in &kinds {
        kind_row(ui, reg, t, d, kind);
    }
}

/// What goes in the handoff folder, part by part; media and the reference video turn on and off.
fn contents(app: &mut FilmcraftApp, ui: &mut egui::Ui, reg: &mut Reg, t: &Tokens) {
    let d = &mut app.ui.export.handoff;
    let format = FORMATS.iter().find(|(k, _)| *k == d.format).map_or("", |(_, n)| *n);
    let exchange = tlf!("Exchange file ({format})", format);
    let records = format!("{}.tsv", files::RECORDS);
    draw::heading(ui, t, tl!("In the folder"));
    let parts = [
        Part { name: &exchange, file: files::EXCHANGE_DIR, included: true, toggle: false, auto: "export.handoff.part.exchange", hover: "" },
        Part { name: tl!("Media"), file: files::MEDIA_DIR, included: d.copy_media, toggle: true, auto: "export.handoff.copyMedia", hover: "" },
        Part {
            name: tl!("Reference video"),
            file: files::REFERENCE,
            included: d.reference_video,
            toggle: true,
            auto: "export.handoff.referenceVideo",
            hover: "",
        },
        Part { name: tl!("Handoff sheet"), file: &records, included: true, toggle: false, auto: "export.handoff.part.records", hover: "" },
        Part { name: tl!("Fonts"), file: files::FONTS, included: true, toggle: false, auto: "export.handoff.part.fonts", hover: "" },
    ];
    let mut flipped = None;
    for part in &parts {
        let (toggled, rect) = draw::part_row(ui, t, part);
        reg.add(part.auto, rect, part.name);
        if toggled {
            flipped = Some(part.auto);
        }
    }
    match flipped {
        Some("export.handoff.copyMedia") => d.copy_media = !d.copy_media,
        Some("export.handoff.referenceVideo") => d.reference_video = !d.reference_video,
        _ => {}
    }
}

/// One kind the format does not carry: the warning mark, its name and count, and the choices.
fn kind_row(ui: &mut egui::Ui, reg: &mut Reg, t: &Tokens, d: &mut HandoffDraft, kind: &Value) {
    let key = kind["key"].as_str().unwrap_or_default().to_string();
    let current = d.choices.get(&key).cloned().unwrap_or_else(|| kind["default"].as_str().unwrap_or("omit").to_string());
    ui.horizontal(|ui| {
        ui.set_min_height(draw::ROW_H);
        let (mark, _) = ui.allocate_exact_size(vec2(26.0, draw::ROW_H), egui::Sense::hover());
        draw::warn(ui.painter(), pos2(mark.min.x + 16.0, mark.center().y), t);
        let name = format!("{} ×{}", kind_label(&key), kind["count"].as_u64().unwrap_or(0));
        let r = draw::row_name(ui, t, &name, KIND_W).on_hover_text(&key);
        reg.add(format!("export.handoff.kind.{key}"), r.rect, key.clone());
        ui.spacing_mut().item_spacing.x = 6.0;
        for c in kind["choices"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let r = draw::segment(ui, t, choice_label(c), current == c, true, "");
            if r.clicked() {
                d.choices.insert(key.clone(), c.to_string());
            }
            reg.add(format!("export.handoff.choice.{key}.{c}"), r.rect, choice_label(c));
        }
        for u in kind["unavailable"].as_array().into_iter().flatten() {
            let c = u["choice"].as_str().unwrap_or_default();
            let r = draw::segment(ui, t, choice_label(c), false, false, u["why"].as_str().unwrap_or_default());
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

/// A segmented choice among `options` (value, label, automation id); returns the one clicked.
fn choose<T: PartialEq + Copy>(ui: &mut egui::Ui, t: &Tokens, reg: &mut Reg, options: &[(T, String, String)], current: T) -> Option<T> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.x = 6.0;
    for (value, name, auto) in options {
        let r = draw::segment(ui, t, name, *value == current, true, "");
        if r.clicked() {
            picked = Some(*value);
        }
        reg.add(auto.clone(), r.rect, name.clone());
    }
    picked
}

fn audio_settings(app: &mut FilmcraftApp, ui: &mut egui::Ui, reg: &mut Reg, t: &Tokens) {
    let mut a = app.session.prefs.handoff.audio_finishing.clone();
    let before = a.clone();
    draw::heading(ui, t, tl!("Output"));
    if let Some(seq) = app.session.state.active_sequence {
        let path = filmcraft_engine::handoff::audio_finishing::default_path(&app.session, seq, &a);
        let file = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let aaf = Part { name: "AAF", file: &file, included: true, toggle: false, auto: "export.audioFinishing.path", hover: &path };
        let (_, rect) = draw::part_row(ui, t, &aaf);
        reg.add("export.audioFinishing.path", rect, path.clone());
    }
    let guide = Part { name: tl!("Guide video"), file: "", included: a.guide_video, toggle: true, auto: "export.audioFinishing.guideVideo", hover: "" };
    let (flip, rect) = draw::part_row(ui, t, &guide);
    reg.add(guide.auto, rect, guide.name);
    if flip {
        a.guide_video = !a.guide_video;
    }
    draw::heading(ui, t, tl!("Audio"));
    let audio = [("embedded", tl!("Embed")), ("separate", tl!("Separate Files"))].map(|(k, n)| (k, n.to_string(), format!("export.audioFinishing.audio.{k}")));
    let now = a.audio.clone();
    if let Some(k) = row(ui, t, tl!("Audio Files"), |ui| choose(ui, t, reg, &audio, now.as_str())) {
        a.audio = k.into();
    }
    let rates = RATES.map(|r| (r, if r == 0 { tl!("Sequence").to_string() } else { r.to_string() }, format!("export.audioFinishing.sampleRate.{r}")));
    if let Some(r) = row(ui, t, tl!("Sample Rate"), |ui| choose(ui, t, reg, &rates, a.sample_rate)) {
        a.sample_rate = r;
    }
    let depths = [16u32, 24].map(|b| (b, format!("{b}-bit"), format!("export.audioFinishing.bitDepth.{b}")));
    if let Some(b) = row(ui, t, tl!("Bit Depth"), |ui| choose(ui, t, reg, &depths, a.bit_depth)) {
        a.bit_depth = b;
    }
    row(ui, t, tl!("Handle Frames"), |ui| {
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
