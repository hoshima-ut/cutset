//! Properties with nothing selected (#42, design principle 7): the active sequence's settings,
//! changed in place as a document's are when nothing is selected in a design tool. Frame size and
//! its orientation, frame rate and audio sample rate are the values of Sequence ▸ Sequence
//! Settings…, and each change is one `sequence.settings` (one undo step), as the dialog's OK
//! runs it. A size change scales motion with the frame, the dialog's default. A dragged size is
//! applied when the drag ends, so a drag is one step too.
//!
//! Automation ids (`properties.sequence.` + …): `name`, `width`, `height`,
//! `orientation.<landscape|portrait|square>`, `fps` (+ `fps.option.<num>/<den>` while open),
//! `sampleRate` (+ `sampleRate.option.<hz>` while open).

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use filmcraft_project::SequenceSettings;
use filmcraft_time::FrameRate;
use serde_json::{Map, Value, json};

use crate::FilmcraftApp;
use crate::panels::sequence_settings::{SAMPLE_RATES, TIMEBASES};
use crate::theme::Tokens;
use crate::widgets::HotNumberOptions;

/// Where a row's value starts, from the row's left edge (as in the clip panels).
const VALUE_X: f32 = 150.0;
const ROW_H: f32 = 32.0;
/// The frame sizes the size fields accept (the engine checks the rest).
const SIZE_RANGE: (f64, f64) = (16.0, 16_384.0);
/// A square frame turned landscape or portrait becomes 16:9 on its short side.
const WIDE: (u32, u32) = (16, 9);

/// The frame's orientation, as the three buttons show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Orientation {
    Landscape,
    Portrait,
    Square,
}

impl Orientation {
    const ALL: [Self; 3] = [Self::Landscape, Self::Portrait, Self::Square];

    fn of(w: u32, h: u32) -> Self {
        match w.cmp(&h) {
            std::cmp::Ordering::Greater => Self::Landscape,
            std::cmp::Ordering::Less => Self::Portrait,
            std::cmp::Ordering::Equal => Self::Square,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Landscape => "landscape",
            Self::Portrait => "portrait",
            Self::Square => "square",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Landscape => tl!("Landscape"),
            Self::Portrait => tl!("Portrait"),
            Self::Square => tl!("Square"),
        }
    }

    /// The frame size `w` x `h` turned to this orientation: the sides swap, a square takes the
    /// short side, and a square turned wide takes 16:9 on its side (an even number of pixels).
    pub(crate) fn apply(self, w: u32, h: u32) -> (u32, u32) {
        let (long, short) = (w.max(h), w.min(h));
        let long = if long == short { (short * WIDE.0 / WIDE.1).next_multiple_of(2) } else { long };
        match self {
            Self::Landscape => (long, short),
            Self::Portrait => (short, long),
            Self::Square => (short, short),
        }
    }
}

/// The `sequence.settings` parameters for a new frame size.
fn size_params(w: u32, h: u32) -> Map<String, Value> {
    let mut p = Map::new();
    p.insert("width".into(), json!(w));
    p.insert("height".into(), json!(h));
    p.insert("scaleMotion".into(), json!(true));
    p
}

/// The `sequence.settings` parameters for a new frame rate: drop-frame timecode goes off when
/// the new rate has none, as the dialog does.
fn rate_params(cur: &SequenceSettings, r: FrameRate) -> Map<String, Value> {
    let mut p = Map::new();
    p.insert("fps".into(), json!(r.as_f64()));
    if cur.drop_frame && !r.supports_drop_frame() {
        p.insert("dropFrame".into(), json!(false));
    }
    p
}

/// A row with its label, and the child `Ui` its values go in.
fn row(ui: &mut egui::Ui, label: &str, t: &Tokens) -> egui::Ui {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
    ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, label, Tokens::ui(12.0), t.text_dim);
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(pos2(r.min.x + VALUE_X, r.min.y + 4.0), pos2(r.max.x - 8.0, r.max.y - 4.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    )
}

/// One side of the frame size as a hot number. A typed value is returned at once; a dragged one
/// shows while the drag goes on and is returned when it ends.
fn size_number(app: &mut FilmcraftApp, ui: &mut egui::Ui, auto: &str, label: &str, value: u32) -> Option<u32> {
    let t = app.tokens;
    let id = egui::Id::unique(("props-seq", auto));
    let pending_id = id.with("pending");
    let pending: Option<f64> = ui.data(|d| d.get_temp(pending_id));
    let shown = pending.unwrap_or(f64::from(value));
    let (resp, nv) = crate::widgets::hot_number(ui, label, id, shown, HotNumberOptions::new(2.0, SIZE_RANGE, 0, "", &t));
    app.auto.add_response(&format!("properties.sequence.{auto}"), &resp, label);
    if resp.dragged() {
        if let Some(nv) = nv {
            ui.data_mut(|d| d.insert_temp(pending_id, nv));
        }
        return None;
    }
    ui.data_mut(|d| d.remove::<f64>(pending_id));
    let out = nv.or(pending)?.round();
    // the range keeps it in u32
    let out = out.clamp(SIZE_RANGE.0, SIZE_RANGE.1) as u32;
    (out != value).then_some(out)
}

/// The three orientation buttons, each a small frame of that shape.
fn orientation_buttons(app: &mut FilmcraftApp, ui: &mut egui::Ui, w: u32, h: u32) -> Option<Orientation> {
    let t = app.tokens;
    let now = Orientation::of(w, h);
    let mut picked = None;
    for o in Orientation::ALL {
        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 22.0), Sense::click());
        let on = o == now;
        let hot = resp.hovered() || resp.has_focus();
        let fill = if on {
            t.row_selected
        } else if hot {
            t.row_alt
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(r, 4.0, fill);
        if resp.has_focus() {
            ui.painter().rect_stroke(r, 4.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        let glyph = match o {
            Orientation::Landscape => vec2(16.0, 10.0),
            Orientation::Portrait => vec2(10.0, 16.0),
            Orientation::Square => vec2(12.0, 12.0),
        };
        let colour = if on { t.text } else { t.text_dim };
        ui.painter().rect_stroke(Rect::from_center_size(r.center(), glyph), 1.5, Stroke::new(if on { 1.6 } else { 1.2 }, colour), StrokeKind::Inside);
        let label = o.label();
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
        let resp = resp.on_hover_text(label);
        app.auto.add(&format!("properties.sequence.orientation.{}", o.id()), r, label);
        if resp.clicked() && !on {
            picked = Some(o);
        }
        ui.add_space(2.0);
    }
    picked
}

/// A drop-down of `options` (value, label, automation suffix) showing `current`; the value picked.
fn choice<T: Copy + PartialEq>(
    app: &mut FilmcraftApp,
    ui: &mut egui::Ui,
    auto: &str,
    label: &str,
    current: T,
    options: &[(T, String, String)],
    shown: String,
) -> Option<T> {
    let mut sel = current;
    let mut elems = Vec::new();
    let w = ui.available_width().min(150.0);
    let combo = crate::legacy_dropdown::Dropdown::from_id_salt(("props-seq", auto)).selected_text(shown.clone()).width(w).show_ui(ui, |ui| {
        for (v, text, suffix) in options {
            let r = ui.selectable_value(&mut sel, *v, text.as_str());
            elems.push((format!("properties.sequence.{auto}.option.{suffix}"), r.rect, text.clone()));
        }
    });
    let resp = crate::widgets::accessible_name(combo.response, label);
    app.auto.add(&format!("properties.sequence.{auto}"), resp.rect, &shown);
    for (id, rect, text) in elems {
        app.auto.add(&id, rect, &text);
    }
    (sel != current).then_some(sel)
}

/// Properties for the active sequence; nothing at all when no sequence is open.
pub(crate) fn panel(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let Some(cur) = app.session.active_sequence().map(|q| q.settings.clone()) else { return };
    let name = app.session.state.active_sequence.and_then(|id| app.session.project.item(id)).map(|i| i.name.clone()).unwrap_or_default();
    let mut changes: Option<Map<String, Value>> = None;
    let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(14.0, 8.0))).id_salt("props-sequence"));
    let (hr, _) = bui.allocate_exact_size(vec2(bui.available_width(), 30.0), Sense::hover());
    bui.painter().text(pos2(hr.min.x, hr.center().y), Align2::LEFT_CENTER, &name, Tokens::semibold(12.5), t.text);
    app.auto.add("properties.sequence.name", hr, &name);
    bui.painter().line_segment([pos2(hr.min.x, hr.max.y), pos2(hr.max.x, hr.max.y)], Stroke::new(1.0, t.separator));
    bui.add_space(4.0);

    let mut vui = row(&mut bui, tl!("Frame Size"), &t);
    if let Some(w) = size_number(app, &mut vui, "width", tl!("Width"), cur.width) {
        changes = Some(size_params(w, cur.height));
    }
    vui.label(egui::RichText::new("×").color(t.text_dim));
    if let Some(h) = size_number(app, &mut vui, "height", tl!("Height"), cur.height) {
        changes = Some(size_params(cur.width, h));
    }
    let mut vui = row(&mut bui, tl!("Orientation"), &t);
    if let Some(o) = orientation_buttons(app, &mut vui, cur.width, cur.height) {
        let (w, h) = o.apply(cur.width, cur.height);
        changes = Some(size_params(w, h));
    }
    let mut vui = row(&mut bui, tl!("Frame Rate"), &t);
    let rates: Vec<(FrameRate, String, String)> =
        TIMEBASES.iter().map(|&(num, den)| FrameRate { num, den }).map(|r| (r, tlf!("{rate} fps", rate = r.label()), format!("{}/{}", r.num, r.den))).collect();
    if let Some(r) = choice(app, &mut vui, "fps", tl!("Frame Rate"), cur.frame_rate, &rates, tlf!("{rate} fps", rate = cur.frame_rate.label())) {
        changes = Some(rate_params(&cur, r));
    }
    let mut vui = row(&mut bui, tl!("Sample Rate"), &t);
    let hz: Vec<(u32, String, String)> = SAMPLE_RATES.iter().map(|&s| (s, tlf!("{hz} Hz", hz = s), s.to_string())).collect();
    if let Some(s) = choice(app, &mut vui, "sampleRate", tl!("Sample Rate"), cur.sample_rate, &hz, tlf!("{hz} Hz", hz = cur.sample_rate)) {
        let mut p = Map::new();
        p.insert("sampleRate".into(), json!(s));
        changes = Some(p);
    }
    if let Some(p) = changes {
        crate::panels::effect_controls::run(app, ui.ctx(), vec![("sequence.settings".into(), Value::Object(p))]);
    }
}
