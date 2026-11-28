//! Home's recent projects, a list box: each row is the project's last picture, its name, then its
//! length, rate, folder and the day it was last open, and a warning when media was not found.
//! Assistive technology hears the same, in the same order.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2};

use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

const ROW_H: f32 = 76.0;

/// What the pointer did to the list this pass.
pub(super) struct Picked {
    pub selected: usize,
    pub open: Option<String>,
}

pub(super) fn row_id(i: usize) -> egui::Id {
    egui::Id::unique(("home-recent", i))
}

/// "3 media files missing", translated.
pub(super) fn missing_text(n: usize) -> String {
    tlf!("{n} media files missing", n)
}

/// The rows of `shown` (indices into `recent`) inside `area`, `selected` marked.
pub(super) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, area: Rect, recent: &[String], shown: &[usize], selected: usize) -> Picked {
    let mut picked = Picked { selected, open: None };
    let builder = UiBuilder::new().max_rect(area).accessibility_role(egui::accesskit::Role::ListBox).accessibility_label(crate::i18n::t("Recent Projects"));
    ui.scope_builder(builder, |ui| {
        let mut y = area.min.y;
        for (row_i, &i) in shown.iter().enumerate() {
            let row = Rect::from_min_size(pos2(area.min.x, y), vec2(area.width(), ROW_H));
            let resp = one(app, ui, row, &recent[i], i, row_i == selected);
            if resp.hovered() && ui.input(|inp| inp.pointer.delta() != egui::Vec2::ZERO) {
                picked.selected = row_i;
            }
            if resp.clicked() {
                picked.open = Some(recent[i].clone());
            }
            y += ROW_H + 4.0;
        }
    });
    picked
}

fn one(app: &mut FilmcraftApp, ui: &mut egui::Ui, row: Rect, path: &str, i: usize, is_sel: bool) -> egui::Response {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let resp = ui.interact(row, row_id(i), Sense::click()).on_hover_text(path);
    app.auto.add(&format!("import.recent.{i}"), row, &crate::menus::recent_name(path));
    if is_sel {
        ui.painter().rect_filled(row, 12.0, t.row_selected);
        // the selection is a shape as well as a fill: it stays visible while the field has focus
        ui.painter().rect_stroke(row, 12.0, Stroke::new(3.0, t.playhead), StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(row, 12.0, t.hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(row.expand(3.0), 14.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    let well = Rect::from_min_size(pos2(row.min.x + 10.0, row.center().y - 27.0), vec2(96.0, 54.0));
    ui.painter().rect_filled(well, 4.0, t.control_well);
    match crate::home_thumbs::texture(app, &ctx, path) {
        Some(texture) => {
            egui::Image::new(&texture).corner_radius(4).paint_at(ui, well);
        }
        None => icons::paint(ui.painter(), Rect::from_center_size(well.center(), vec2(20.0, 20.0)), Icon::Sequence, t.text_dim),
    }
    let said = texts(app, ui, row, well.max.x + 14.0, path);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, is_sel, said.join(", ")));
    ctx.accesskit_node_builder(resp.id, |node| node.set_selected(is_sel));
    resp
}

/// The row's three lines, painted from `x`; returns what they say, in order.
fn texts(app: &FilmcraftApp, ui: &egui::Ui, row: Rect, x: f32, path: &str) -> Vec<String> {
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
    let warn = pos2(x, row.center().y + 21.0);
    let problem = if !std::path::Path::new(path).exists() {
        Some(crate::i18n::t("File not found").to_string())
    } else {
        facts.as_ref().map(|f| f.missing_media).filter(|n| *n > 0).map(missing_text)
    };
    if let Some(problem) = problem {
        warning(&p, pos2(warn.x + 6.0, warn.y), 12.0, t.danger);
        p.text(pos2(warn.x + 18.0, warn.y), Align2::LEFT_CENTER, &problem, Tokens::ui(12.0), t.text);
        said.push(problem);
    }
    said
}

/// A warning triangle with an exclamation mark, centred on `c`: the shape, not only the colour, says "warning".
pub(super) fn warning(p: &egui::Painter, c: egui::Pos2, size: f32, colour: Color32) {
    let h = size / 2.0;
    let stroke = Stroke::new(1.6, colour);
    p.add(egui::Shape::closed_line(vec![pos2(c.x, c.y - h), pos2(c.x + h, c.y + h), pos2(c.x - h, c.y + h)], stroke));
    p.line_segment([pos2(c.x, c.y - h * 0.3), pos2(c.x, c.y + h * 0.35)], stroke);
    p.circle_filled(pos2(c.x, c.y + h * 0.65), 0.9, colour);
}
