//! Properties with several clips selected (#34, design principle 7): the panel follows the
//! selection and shows the properties the clips share. A value that differs between them reads
//! "Mixed"; a value typed or scrubbed there goes to every selected clip through one
//! `effects.setParam` with a `clips` list, so it is one undo step and the same command an agent
//! runs. Clips on locked tracks are left out, and the header counts them.

use egui::{Align2, Rect, Sense, Stroke, pos2, vec2};
use filmcraft_project::{ParamValue, TrackItem, TrackKind};
use filmcraft_time::Tick;
use serde_json::{Value, json};

use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;
use crate::widgets::HotNumberOptions;

/// Where a row's value starts, from the row's left edge (as in the single-clip panel).
const VALUE_X: f32 = 150.0;
const ROW_H: f32 = 32.0;
const SECTION_H: f32 = 30.0;

/// The selected clips Properties edits together.
pub(crate) struct Multi {
    video: Vec<TrackItem>,
    audio: Vec<TrackItem>,
    /// Selected clips left out because their track is locked.
    locked: usize,
}

impl Multi {
    /// The selection as a group, or `None` when it is at most one video clip and one audio clip:
    /// the single-clip panel shows those (a clip and its linked audio among them).
    pub(crate) fn of(app: &FilmcraftApp) -> Option<Self> {
        let seq = app.session.active_sequence()?;
        let picked: Vec<(TrackKind, bool, TrackItem)> = app
            .session
            .state
            .selection
            .iter()
            .filter_map(|&c| {
                let (tid, it) = seq.find_item(c)?;
                let track = seq.track(tid)?;
                matches!(track.kind, TrackKind::Video | TrackKind::Audio).then(|| (track.kind, track.locked, it.clone()))
            })
            .collect();
        let count = |k: TrackKind| picked.iter().filter(|p| p.0 == k).count();
        if count(TrackKind::Video) < 2 && count(TrackKind::Audio) < 2 {
            return None;
        }
        let editable = |k: TrackKind| picked.iter().filter(|p| p.0 == k && !p.1).map(|p| p.2.clone()).collect();
        Some(Self { video: editable(TrackKind::Video), audio: editable(TrackKind::Audio), locked: picked.iter().filter(|p| p.1).count() })
    }
}

/// One numeric property row: which effect parameter (and which axis of a point) it edits.
struct Field<'a> {
    label: &'a str,
    auto: &'a str,
    effect: &'a str,
    param: &'a str,
    axis: Option<usize>,
    unit: &'a str,
    speed: f64,
    range: (f64, f64),
    decimals: usize,
}

/// What the clips share for `f`: the first clip's value and whether any other differs. `None`
/// when a clip lacks the parameter, so the row is left out rather than shown half-applied.
fn shared(clips: &[TrackItem], ph: Tick, f: &Field<'_>) -> Option<(f64, bool)> {
    let values: Vec<f64> = clips
        .iter()
        .map(|it| {
            let mt = it.effect_time_at(ph.clamp(it.start, (it.end() - Tick(1)).max(it.start)));
            match (it.effect(f.effect)?.param(f.param)?.value_at(mt), f.axis) {
                (ParamValue::Vec2(v), Some(0)) => Some(v.x),
                (ParamValue::Vec2(v), Some(_)) => Some(v.y),
                (v, None) => v.as_f64(),
                _ => None,
            }
        })
        .collect::<Option<_>>()?;
    let first = *values.first()?;
    Some((first, values.iter().any(|v| (v - first).abs() > 1e-6)))
}

/// Draw `f`'s hot number in `vui` and queue the change for every clip in `clips`.
fn number(app: &mut FilmcraftApp, vui: &mut egui::Ui, clips: &[TrackItem], f: &Field<'_>, actions: &mut Vec<(String, Value)>) {
    let ph = app.session.playhead();
    let Some((value, mixed)) = shared(clips, ph, f) else { return };
    let t = app.tokens;
    let (resp, nv) = crate::widgets::hot_number_mixed(
        vui,
        f.label,
        egui::Id::unique(("props-multi", f.auto)),
        value,
        mixed,
        HotNumberOptions::new(f.speed, f.range, f.decimals, f.unit, &t),
    );
    let name = if mixed { format!("{}: {}", f.label, tl!("Mixed")) } else { f.label.to_string() };
    app.auto.add_response(&format!("properties.{}", f.auto), &resp, &name);
    if let Some(nv) = nv {
        let ids: Vec<u64> = clips.iter().map(|it| it.id.0).collect();
        let mut p = json!({"clips": ids, "effect": f.effect, "param": f.param, "value": nv});
        if let Some(a) = f.axis {
            p["axis"] = json!(if a == 0 { "x" } else { "y" });
        }
        actions.push(("effects.setParam".into(), p));
    }
}

/// A row with its label, and the child `Ui` its values go in.
fn row(ui: &mut egui::Ui, label: &str, t: &Tokens) -> egui::Ui {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
    ui.painter().text(pos2(r.min.x + 18.0, r.center().y), Align2::LEFT_CENTER, label, Tokens::ui(12.0), t.text_dim);
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(pos2(r.min.x + VALUE_X, r.min.y + 4.0), pos2(r.max.x - 8.0, r.max.y - 4.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    )
}

/// A collapsible section header sharing its open state with the single-clip panel's.
fn section(ui: &mut egui::Ui, app: &mut FilmcraftApp, name: &str) -> bool {
    let t = app.tokens;
    ui.add_space(4.0);
    let key = format!("props:{name}");
    let open = !app.ui.collapsed_fx.contains(&key);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), SECTION_H), Sense::click());
    ui.painter().line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, t.separator));
    let chevron = if open { Icon::ChevronDown } else { Icon::ChevronRight };
    icons::paint(ui.painter(), Rect::from_center_size(pos2(r.min.x + 6.0, r.center().y), vec2(10.0, 10.0)), chevron, t.text_dim);
    ui.painter().text(pos2(r.min.x + 18.0, r.center().y), Align2::LEFT_CENTER, crate::i18n::t(name), Tokens::semibold(13.0), t.text);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, crate::i18n::t(name)));
    if resp.clicked() {
        if open {
            app.ui.collapsed_fx.push(key);
        } else {
            app.ui.collapsed_fx.retain(|k| *k != key);
        }
    }
    open
}

/// The header: how many clips the panel edits and, when some are on locked tracks, how many
/// were left out (a short count beside a lock).
fn header(app: &mut FilmcraftApp, ui: &mut egui::Ui, m: &Multi) {
    let t = app.tokens;
    let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let n = m.video.len() + m.audio.len();
    ui.painter().text(pos2(hr.min.x, hr.center().y), Align2::LEFT_CENTER, tlf!("{n} clips", n = n), Tokens::semibold(12.5), t.text);
    if m.locked > 0 {
        let text = tlf!("{n} locked", n = m.locked);
        let galley = ui.painter().layout_no_wrap(text.clone(), Tokens::ui(12.0), t.text_dim);
        let right = hr.max.x - 8.0;
        let tr = Rect::from_min_size(pos2(right - galley.size().x, hr.center().y - galley.size().y / 2.0), galley.size());
        let lock = Rect::from_center_size(pos2(tr.min.x - 10.0, hr.center().y), vec2(11.0, 11.0));
        icons::paint(ui.painter(), lock, Icon::Lock, t.text_dim);
        ui.painter().galley(tr.min, galley, t.text_dim);
        let resp = ui.interact(lock.union(tr), egui::Id::unique("props-multi-locked"), Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
        app.auto.add("properties.locked", lock.union(tr), &text);
    }
}

/// Properties for a group of selected clips: Transform for the video clips, Audio for the audio.
pub(crate) fn panel(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, m: &Multi) {
    let t = app.tokens;
    let mut actions: Vec<(String, Value)> = Vec::new();
    let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(14.0, 8.0))).id_salt("props-multi"));
    header(app, &mut bui, m);
    egui::ScrollArea::vertical().id_salt("props-multi-scroll").auto_shrink([false, false]).show(&mut bui, |ui| {
        ui.set_max_width((ui.available_width() - 14.0).max(1.0));
        if !m.video.is_empty() && section(ui, app, "Transform") {
            let pos = |auto, axis, unit| Field {
                label: tl!("Position"),
                auto,
                effect: "motion",
                param: "position",
                axis: Some(axis),
                unit,
                speed: 1.0,
                range: (-100_000.0, 100_000.0),
                decimals: 0,
            };
            let mut vui = row(ui, tl!("Position"), &t);
            number(app, &mut vui, &m.video, &Field { label: &format!("{} X", tl!("Position")), ..pos("position.x", 0, " X") }, &mut actions);
            vui.add_space(10.0);
            number(app, &mut vui, &m.video, &Field { label: &format!("{} Y", tl!("Position")), ..pos("position.y", 1, " Y") }, &mut actions);
            for f in [
                Field {
                    label: tl!("Scale"),
                    auto: "scale",
                    effect: "motion",
                    param: "scale",
                    axis: None,
                    unit: " %",
                    speed: 0.5,
                    range: (0.0, 10_000.0),
                    decimals: 0,
                },
                Field {
                    label: tl!("Rotation"),
                    auto: "rotation",
                    effect: "motion",
                    param: "rotation",
                    axis: None,
                    unit: " °",
                    speed: 0.5,
                    range: (-36_000.0, 36_000.0),
                    decimals: 1,
                },
                Field {
                    label: tl!("Opacity"),
                    auto: "opacity",
                    effect: "opacity",
                    param: "opacity",
                    axis: None,
                    unit: " %",
                    speed: 0.5,
                    range: (0.0, 100.0),
                    decimals: 0,
                },
            ] {
                let mut vui = row(ui, f.label, &t);
                number(app, &mut vui, &m.video, &f, &mut actions);
            }
        }
        if !m.audio.is_empty() && section(ui, app, "Audio") {
            for f in [
                Field {
                    label: tl!("Level"),
                    auto: "level",
                    effect: "volume",
                    param: "level",
                    axis: None,
                    unit: " dB",
                    speed: 0.1,
                    range: (-96.0, 15.0),
                    decimals: 1,
                },
                Field {
                    label: tl!("Pan"),
                    auto: "pan",
                    effect: "panner",
                    param: "balance",
                    axis: None,
                    unit: "",
                    speed: 0.5,
                    range: (-100.0, 100.0),
                    decimals: 0,
                },
            ] {
                let mut vui = row(ui, f.label, &t);
                number(app, &mut vui, &m.audio, &f, &mut actions);
            }
        }
    });
    crate::panels::effect_controls::run(app, ui.ctx(), actions);
}
