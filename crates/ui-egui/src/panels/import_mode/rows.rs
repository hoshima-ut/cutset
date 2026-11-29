//! Home's recent projects, a list box: each row is the project's last picture, its name, then its
//! length, rate, folder and the day it was last open, and its state: opening, not found, can't
//! open, or a warning when media was not found. Assistive technology hears the same, in the same
//! order. Each row has a pin toggle at its right edge (a check box beside the list box); the
//! selected row's is the keyboard's next stop after the filter field.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2};

use super::RowState;
use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

const ROW_H: f32 = 76.0;
/// The pin toggle's square, at the right edge of a row.
const PIN: f32 = 28.0;

/// What the pointer did to the list this pass.
pub(super) struct Picked {
    pub selected: usize,
    pub open: Option<String>,
    /// The project whose pin was toggled.
    pub pin: Option<String>,
}

pub(super) fn row_id(i: usize) -> egui::Id {
    egui::Id::unique(("home-recent", i))
}

/// "3 media files missing", translated.
pub(super) fn missing_text(n: usize) -> String {
    tlf!("{n} media files missing", n)
}

/// The rows of `shown` (indices into `recent`) inside `area`, `selected` marked, `opening` shown
/// as opening.
pub(super) fn show(
    app: &mut FilmcraftApp,
    ui: &mut egui::Ui,
    area: Rect,
    recent: &[String],
    shown: &[usize],
    selected: usize,
    opening: Option<&str>,
) -> Picked {
    let mut picked = Picked { selected, open: None, pin: None };
    let mut drawn = Vec::new();
    let builder = UiBuilder::new().max_rect(area).accessibility_role(egui::accesskit::Role::ListBox).accessibility_label(crate::i18n::t("Recent Projects"));
    ui.scope_builder(builder, |ui| {
        let mut y = area.min.y;
        for (row_i, &i) in shown.iter().enumerate() {
            let row = Rect::from_min_size(pos2(area.min.x, y), vec2(area.width(), ROW_H));
            let state = super::row_state(app, &recent[i], opening);
            let resp = one(app, ui, row, &recent[i], i, row_i == selected, state);
            if resp.hovered() && ui.input(|inp| inp.pointer.delta() != egui::Vec2::ZERO) {
                picked.selected = row_i;
            }
            if resp.clicked() {
                picked.open = Some(recent[i].clone());
            }
            drawn.push((row, i, row_i == selected, resp.hovered()));
            y += ROW_H + 4.0;
        }
    });
    // the pins beside the list box, not inside it: a list box's children are its options
    for (row, i, is_sel, hovered) in drawn {
        if pin(app, ui, row, &recent[i], i, is_sel, hovered) {
            picked.pin = Some(recent[i].clone());
        }
    }
    picked
}

fn one(app: &mut FilmcraftApp, ui: &mut egui::Ui, row: Rect, path: &str, i: usize, is_sel: bool, state: RowState) -> egui::Response {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    // the keyboard stays in the filter field, where ↑↓ move the selection
    let resp = ui.interact(row, row_id(i), Sense::CLICK).on_hover_text(path);
    app.auto.add(&format!("import.recent.{i}"), row, &crate::menus::recent_name(path));
    if is_sel {
        ui.painter().rect_filled(row, 12.0, t.row_selected);
        // the selection is a shape as well as a fill: it stays visible while the field has focus
        ui.painter().rect_stroke(row, 12.0, Stroke::new(3.0, t.playhead), StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(row, 12.0, t.hover);
    }
    let well = Rect::from_min_size(pos2(row.min.x + 10.0, row.center().y - 27.0), vec2(96.0, 54.0));
    ui.painter().rect_filled(well, 4.0, t.control_well);
    match crate::home_thumbs::texture(app, &ctx, path) {
        Some(texture) => {
            egui::Image::new(&texture).corner_radius(4).paint_at(ui, well);
        }
        None => icons::paint(ui.painter(), Rect::from_center_size(well.center(), vec2(20.0, 20.0)), Icon::Sequence, t.text_dim),
    }
    let text_area = Rect::from_min_max(row.min, pos2(row.max.x - PIN - 14.0, row.max.y));
    let said = texts(app, ui, text_area, well.max.x + 14.0, path, state);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, is_sel, said.join(", ")));
    ctx.accesskit_node_builder(resp.id, |node| node.set_selected(is_sel));
    resp
}

/// The row's three lines, painted from `x`; returns what they say, in order.
fn texts(app: &FilmcraftApp, ui: &egui::Ui, row: Rect, x: f32, path: &str, state: RowState) -> Vec<String> {
    let t = app.tokens;
    let p = ui.painter().with_clip_rect(row.shrink(4.0));
    let name = super::display_name(path);
    p.text(pos2(x, row.center().y - 18.0), Align2::LEFT_CENTER, &name, Tokens::semibold(15.0), t.tab_text_active);
    let facts = crate::home_thumbs::facts(app, ui.ctx(), path);
    let mut said = vec![name];
    let mut line = Vec::new();
    if let Some(f) = &facts {
        line.push(crate::home_facts::duration_text(f.duration_seconds));
        if !f.fps.is_empty() {
            line.push(format!("{} fps", f.fps));
        }
    }
    line.push(super::folder_name(path));
    let offset: fn(i64) -> i32 = match &app.session.persistence {
        Some(p) => p.local_offset,
        None => |_| 0,
    };
    if let Some(day) = facts.as_ref().and_then(|f| crate::home_facts::last_opened_text(&f.last_opened, crate::home_facts::now(), offset)) {
        line.push(day);
    }
    p.text(pos2(x, row.center().y + 2.0), Align2::LEFT_CENTER, line.join(" · "), Tokens::ui(12.0), t.text_dim);
    said.extend(line);
    let at = pos2(x, row.center().y + 21.0);
    let problem = match state.word() {
        Some(word) => Some(crate::i18n::t(word).to_string()),
        None => super::missing_media(app, ui.ctx(), path).filter(|n| *n > 0).map(missing_text),
    };
    if state == RowState::Opening {
        // opening is progress, not a problem: no warning mark, a bar after the word
        let word = opening_text(app);
        let g = p.layout_no_wrap(word.clone(), Tokens::ui(12.0), t.text);
        let bar_x = at.x + g.size().x + 12.0;
        p.galley(pos2(at.x, at.y - g.size().y / 2.0), g, t.text);
        let bar = Rect::from_min_max(pos2(bar_x, at.y - 2.0), pos2((row.max.x - 12.0).max(bar_x + 24.0), at.y + 2.0));
        // painted only: a list box's children are its options; the detail pane names the progress
        progress_bar(app, ui, bar, None);
        said.push(word);
    } else if let Some(text) = super::elsewhere_text(app, path).filter(|_| state == RowState::Elsewhere) {
        // where it is open: information, not a warning, so a lock in the text colour
        lock_mark(&p, pos2(at.x + 6.0, at.y), t.text);
        p.text(pos2(at.x + 18.0, at.y), Align2::LEFT_CENTER, &text, Tokens::ui(12.0), t.text);
        said.push(text);
    } else if let Some(problem) = problem {
        warning(&p, pos2(at.x + 6.0, at.y), 12.0, super::palette::warning(&t, &super::palette::row_fills(&t)));
        p.text(pos2(at.x + 18.0, at.y), Align2::LEFT_CENTER, &problem, Tokens::ui(12.0), t.text);
        said.push(problem);
    }
    said
}

/// "Opening… 42%" while the file is read, "Opening…" while it is decoded.
pub(super) fn opening_text(app: &FilmcraftApp) -> String {
    let word = crate::i18n::t(tl!("Opening…"));
    match app.home_open.progress().and_then(|p| p.fraction()) {
        Some(f) => format!("{word} {}%", (f * 100.0).round() as u32),
        None => word.to_string(),
    }
}

/// The opening's progress in `bar`: filled to the share read, or, while decoding (of unknown
/// length), a short segment that sweeps across. With an `id`, assistive technology reads it as a
/// progress indicator with its value when there is one.
pub(super) fn progress_bar(app: &FilmcraftApp, ui: &egui::Ui, bar: Rect, id: Option<egui::Id>) {
    let t = app.tokens;
    let p = ui.painter();
    p.rect_filled(bar, bar.height() / 2.0, t.control_well);
    let mut behind = super::palette::row_fills(&t).to_vec();
    behind.push(t.tl_ruler_bg);
    p.rect_stroke(bar, bar.height() / 2.0, Stroke::new(1.0, super::palette::track_outline(&t, &behind)), StrokeKind::Outside);
    let fraction = app.home_open.progress().and_then(|p| p.fraction());
    let fill = match fraction {
        Some(f) => Rect::from_min_size(bar.min, vec2(bar.width() * f.clamp(0.0, 1.0), bar.height())),
        None => {
            let phase = (ui.input(|i| i.time) * 0.8).fract() as f32;
            let w = bar.width() * 0.3;
            let x = bar.min.x + (bar.width() + w) * phase - w;
            Rect::from_min_max(pos2(x.max(bar.min.x), bar.min.y), pos2((x + w).min(bar.max.x), bar.max.y))
        }
    };
    if fill.width() > 0.0 {
        p.rect_filled(fill, bar.height() / 2.0, t.accent);
    }
    let Some(id) = id else { return };
    let resp = ui.interact(bar, id, Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, crate::i18n::t("Opening…")));
    ui.ctx().accesskit_node_builder(resp.id, |node| {
        if let Some(f) = fraction {
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(100.0);
            node.set_numeric_value(f64::from(f * 100.0).round());
        }
    });
}

/// Row `i`'s pin toggle; true when toggled. Only the selected row's takes keyboard focus, so Tab
/// goes from the filter field to it, then on to Open.
fn pin(app: &mut FilmcraftApp, ui: &mut egui::Ui, row: Rect, path: &str, i: usize, is_sel: bool, row_hovered: bool) -> bool {
    let t = app.tokens;
    let pinned = app.session.prefs.general.pinned_projects.iter().any(|p| p == path);
    let r = Rect::from_center_size(pos2(row.max.x - 10.0 - PIN / 2.0, row.center().y), vec2(PIN, PIN));
    let sense = if is_sel { Sense::click() } else { Sense::CLICK };
    let resp = ui.interact(r, egui::Id::unique(("home-pin", i)), sense).on_hover_text(crate::i18n::t("Pin to Top"));
    let label = tlf!("Pin {name} to Top", name = super::display_name(path));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, pinned, &label));
    let toggled = if pinned { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False };
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_toggled(toggled));
    app.auto.add(&format!("home.pin.{i}"), r, &label);
    // pinned: a solid pin always; unpinned: an outline where the pointer or the selection is
    let active = resp.hovered() || resp.has_focus();
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, t.hover);
    }
    if pinned || active || row_hovered || is_sel {
        pin_mark(ui.painter(), r.center(), pinned, if pinned || active { t.text } else { t.text_dim });
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r.expand(2.0), 8.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    // a pointer click leaves the keyboard with the filter field
    if resp.clicked_by(egui::PointerButton::Primary) {
        resp.surrender_focus();
    }
    resp.clicked()
}

/// A push pin centred on `c`: a round head and its needle, the head filled when pinned, so the
/// shape, not only the colour, tells the state.
fn pin_mark(p: &egui::Painter, c: egui::Pos2, pinned: bool, colour: Color32) {
    let head = pos2(c.x + 2.5, c.y - 2.5);
    let stroke = Stroke::new(1.6, colour);
    p.line_segment([pos2(head.x - 3.0, head.y + 3.0), pos2(c.x - 6.0, c.y + 6.0)], stroke);
    p.line_segment([pos2(head.x - 6.0, head.y - 1.0), pos2(head.x + 1.0, head.y + 6.0)], stroke);
    if pinned {
        p.circle_filled(head, 4.5, colour);
    } else {
        p.circle_stroke(head, 4.0, stroke);
    }
}

/// A padlock centred on `c`: a project open elsewhere (the shape, not the colour, tells it).
pub(crate) fn lock_mark(p: &egui::Painter, c: egui::Pos2, colour: Color32) {
    let stroke = Stroke::new(1.6, colour);
    let body = Rect::from_center_size(pos2(c.x, c.y + 2.0), vec2(11.0, 8.0));
    p.rect_filled(body, 2.0, colour);
    let (l, r, top) = (c.x - 3.2, c.x + 3.2, c.y - 5.0);
    p.add(egui::Shape::line(
        vec![pos2(l, body.min.y), pos2(l, top + 2.5), pos2(c.x - 1.6, top), pos2(c.x + 1.6, top), pos2(r, top + 2.5), pos2(r, body.min.y)],
        stroke,
    ));
}

/// A warning triangle with an exclamation mark, centred on `c`: the shape, not only the colour, says "warning".
pub(crate) fn warning(p: &egui::Painter, c: egui::Pos2, size: f32, colour: Color32) {
    let h = size / 2.0;
    let stroke = Stroke::new(1.6, colour);
    p.add(egui::Shape::closed_line(vec![pos2(c.x, c.y - h), pos2(c.x + h, c.y + h), pos2(c.x - h, c.y + h)], stroke));
    p.line_segment([pos2(c.x, c.y - h * 0.3), pos2(c.x, c.y + h * 0.35)], stroke);
    p.circle_filled(pos2(c.x, c.y + h * 0.65), 0.9, colour);
}
