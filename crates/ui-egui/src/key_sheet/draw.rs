//! Drawing the key cheat sheet: the window, the filter field, and the groups in columns.

use egui::accesskit::Role;
use egui::{Align2, Rect, Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2};

use super::{Open, Section, Target};
use crate::FilmcraftApp;
use crate::theme::Tokens;

const MAX_WIDTH: f32 = 980.0;
const TOP: f32 = 56.0;
const FIELD_H: f32 = 40.0;
const TITLE_H: f32 = 30.0;
const ROW_H: f32 = 26.0;
const GROUP_GAP: f32 = 14.0;
const COLUMN_GAP: f32 = 18.0;
/// The keys column of a row; keys that do not fit are still read out.
const KEYS_W: f32 = 100.0;
const CHANGE_W: f32 = 24.0;

pub(super) fn field_id() -> egui::Id {
    egui::Id::unique("key-sheet-field")
}

pub(super) fn row_id(command: &str) -> egui::Id {
    egui::Id::unique(("key-sheet-row", command))
}

pub(super) fn change_id(command: &str) -> egui::Id {
    egui::Id::unique(("key-sheet-change", command))
}

/// Where the groups go: the sheet's width, its columns (group indices, top to bottom), and the rows
/// in reading order (column by column), as (group, row).
pub(super) struct Layout {
    width: f32,
    columns: Vec<Vec<usize>>,
    pub(super) order: Vec<(usize, usize)>,
}

impl Layout {
    pub(super) fn new(ctx: &egui::Context, sections: &[Section]) -> Self {
        let width = MAX_WIDTH.min(ctx.content_rect().width() - 32.0).max(260.0);
        let count = if width >= 860.0 {
            3
        } else if width >= 560.0 {
            2
        } else {
            1
        };
        // each group goes to the shortest column so far, in group order
        let mut columns: Vec<Vec<usize>> = vec![Vec::new(); count];
        let mut heights = vec![0.0_f32; count];
        for (i, s) in sections.iter().enumerate() {
            let c = (0..count).min_by(|a, b| heights[*a].total_cmp(&heights[*b])).unwrap_or(0);
            columns[c].push(i);
            heights[c] += TITLE_H + s.rows.len() as f32 * ROW_H + GROUP_GAP;
        }
        let order = columns.iter().flatten().flat_map(|&s| (0..sections[s].rows.len()).map(move |r| (s, r))).collect();
        Layout { width, columns, order }
    }

    fn column_width(&self) -> f32 {
        let n = self.columns.len().max(1) as f32;
        (self.width - 16.0 - COLUMN_GAP * (n - 1.0)) / n
    }
}

/// What the pointer did this pass.
pub(super) struct Shown {
    /// A row clicked: its place in reading order, and whether it was its pencil.
    pub(super) clicked: Option<(usize, bool)>,
    pub(super) outside: bool,
}

/// The sheet's window: the field, then the groups. `at` is where the focus is.
pub(super) fn sheet(app: &mut FilmcraftApp, ctx: &egui::Context, open: &mut Open, sections: &[Section], layout: &Layout, at: Target) -> Shown {
    let t = app.tokens;
    let screen = ctx.content_rect();
    let mut clicked = None;
    let request = open.request.take();
    let area = egui::Area::new(egui::Id::unique("key-sheet"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(screen.center().x - layout.width / 2.0, screen.top() + TOP))
        .show(ctx, |ui| {
            let frame = egui::Frame::new()
                .fill(t.panel_bg)
                .stroke(Stroke::new(1.0, t.field_border))
                .corner_radius(12)
                .inner_margin(8)
                .shadow(ctx.global_style().visuals.popup_shadow);
            let builder = UiBuilder::new().accessibility_role(Role::Dialog).accessibility_label(tl!("Key Cheat Sheet"));
            ui.scope_builder(builder, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(layout.width - 16.0);
                    field(app, ui, open, layout.width - 16.0, request == Some(Target::Field));
                    ui.add_space(10.0);
                    let max_h = (screen.height() - TOP - FIELD_H - 72.0).max(120.0);
                    let view = View { sections, layout, request, first_chosen: at == Target::Field && !open.query.trim().is_empty(), max_h };
                    clicked = groups(app, ui, &view);
                });
            });
        });
    let outside = ctx.input(|i| i.pointer.any_pressed()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !area.response.rect.contains(p));
    Shown { clicked, outside }
}

fn field(app: &mut FilmcraftApp, ui: &mut egui::Ui, open: &mut Open, width: f32, focus: bool) {
    let t = app.tokens;
    let (rect, _) = ui.allocate_exact_size(vec2(width, FIELD_H), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, t.field_bg);
    crate::icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.min.x + 18.0, rect.center().y), vec2(14.0, 14.0)),
        crate::icons::Icon::Search,
        t.text_faint,
    );
    let inner = Rect::from_min_max(pos2(rect.min.x + 34.0, rect.min.y + 8.0), pos2(rect.max.x - 10.0, rect.max.y - 8.0));
    let edit = egui::TextEdit::singleline(&mut open.query)
        .id(field_id())
        .hint_text(tl!("Command or key"))
        .frame(egui::Frame::NONE)
        .font(Tokens::ui(15.0))
        .desired_width(inner.width())
        .align(Align2::LEFT_CENTER);
    let resp = crate::widgets::accessible_name(ui.put(inner, edit), tl!("Command or key"));
    if focus || !ui.ctx().memory(|m| m.focused().is_some()) {
        resp.request_focus();
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
    }
    app.auto.add("keySheet.field", rect, tl!("Command or key"));
}

/// The groups as this pass draws them.
#[derive(Clone, Copy)]
struct View<'a> {
    sections: &'a [Section],
    layout: &'a Layout,
    /// Where egui's focus goes this pass.
    request: Option<Target>,
    /// With the field focused, Return runs the first row of a filtered sheet: it shows as chosen.
    first_chosen: bool,
    max_h: f32,
}

fn groups(app: &mut FilmcraftApp, ui: &mut egui::Ui, view: &View) -> Option<(usize, bool)> {
    let t = app.tokens;
    let View { sections, layout, request, first_chosen, max_h } = *view;
    if sections.is_empty() {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(tl!("No matching commands")).font(Tokens::ui(13.0)).color(t.text_dim));
        ui.add_space(4.0);
        return None;
    }
    let col_w = layout.column_width();
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("key-sheet-scroll").max_height(max_h).min_scrolled_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = COLUMN_GAP;
            let mut place = 0;
            for column in &layout.columns {
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for &s in column {
                        let section = &sections[s];
                        let builder = UiBuilder::new().accessibility_role(Role::Group).accessibility_label(section.group.title());
                        ui.scope_builder(builder, |ui| {
                            title(ui, &t, section.group.title(), col_w);
                            for row in &section.rows {
                                let shown = RowShown { place, chosen: first_chosen && place == 0, request };
                                if let Some(change) = row_ui(app, ui, row, &shown, col_w) {
                                    clicked = Some((place, change));
                                }
                                place += 1;
                            }
                        });
                        ui.add_space(GROUP_GAP);
                    }
                });
            }
        });
    });
    clicked
}

/// A group's heading: a violet tab, as Home marks its sections, and the name.
fn title(ui: &mut egui::Ui, t: &Tokens, text: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, TITLE_H), Sense::hover());
    let mark = Rect::from_min_size(pos2(rect.min.x + 4.0, rect.center().y - 7.0), vec2(4.0, 14.0));
    ui.painter().rect_filled(mark, 2.0, t.accent);
    ui.painter().text(pos2(mark.max.x + 8.0, rect.center().y), Align2::LEFT_CENTER, text, Tokens::semibold(13.0), t.text);
}

struct RowShown {
    place: usize,
    chosen: bool,
    request: Option<Target>,
}

/// One command: its keys as chips, its name, and the pencil that opens Keyboard Shortcuts… on it.
/// Some(true) = the pencil was clicked, Some(false) = the row.
fn row_ui(app: &mut FilmcraftApp, ui: &mut egui::Ui, row: &super::Row, shown: &RowShown, width: f32) -> Option<bool> {
    let t = app.tokens;
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    let body = Rect::from_min_max(rect.min, pos2(rect.max.x - CHANGE_W - 2.0, rect.max.y));
    let pencil = Rect::from_min_max(pos2(body.max.x + 2.0, rect.min.y + 1.0), pos2(rect.max.x, rect.max.y - 1.0));
    let resp = ui.interact(body, row_id(&row.id), Sense::click());
    let spoken = row.spoken();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &spoken));
    let change_name = format!("{} {}", tl!("Change Key"), row.label);
    let change = ui.interact(pencil, change_id(&row.id), Sense::click()).on_hover_text(tl!("Change Key"));
    change.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &change_name));
    if shown.request == Some(Target::Row(shown.place)) {
        resp.request_focus();
        resp.scroll_to_me(None);
    }
    app.auto.add(&format!("keySheet.row.{}", row.id), body, &spoken);
    app.auto.add(&format!("keySheet.change.{}", row.id), pencil, &change_name);
    if ui.is_rect_visible(rect) {
        paint_row(ui, &t, row, body, &resp, shown.chosen);
        let lit = resp.hovered() || resp.has_focus() || change.hovered() || change.has_focus();
        if change.has_focus() {
            ui.painter().rect_stroke(pencil, 6.0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
        } else if change.hovered() {
            ui.painter().rect_filled(pencil, 6.0, t.hover);
        }
        // the pencil shows on the row the pointer or the focus is on, so the sheet stays quiet
        if lit {
            let icon = Rect::from_center_size(pencil.center(), vec2(13.0, 13.0));
            crate::icons::paint(ui.painter(), icon, crate::icons::Icon::Pen, t.text);
        }
    }
    if change.clicked() { Some(true) } else { resp.clicked().then_some(false) }
}

fn paint_row(ui: &egui::Ui, t: &Tokens, row: &super::Row, body: Rect, resp: &egui::Response, chosen: bool) {
    let p = ui.painter().with_clip_rect(body.intersect(ui.clip_rect()));
    if resp.has_focus() || chosen {
        p.rect_filled(body, 6.0, t.row_selected);
    } else if resp.hovered() {
        p.rect_filled(body, 6.0, t.hover);
    }
    if resp.has_focus() {
        // a shape as well as a fill
        p.rect_stroke(body, 6.0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
    }
    let mut x = body.min.x + 6.0;
    let keys_end = body.min.x + KEYS_W;
    let mut drawn: Vec<&str> = Vec::new();
    for chip in &row.chips {
        // the same key in several panels is one chip; the panels follow the name
        if drawn.contains(&chip.text.as_str()) {
            continue;
        }
        drawn.push(&chip.text);
        let g = p.layout_no_wrap(chip.text.clone(), Tokens::mono(12.0), t.text);
        let w = g.size().x + 12.0;
        if x + w > keys_end && x > body.min.x + 6.0 {
            break;
        }
        let r = Rect::from_min_size(pos2(x, body.center().y - 9.0), vec2(w, 18.0));
        p.rect(r, 5.0, t.field_bg, Stroke::new(1.0, t.button_border), StrokeKind::Inside);
        p.galley(pos2(r.min.x + 6.0, r.center().y - g.size().y / 2.0), g, t.text);
        x = r.max.x + 4.0;
    }
    let name_x = keys_end.max(x) + 6.0;
    let name = p.text(pos2(name_x, body.center().y), Align2::LEFT_CENTER, &row.label, Tokens::ui(13.0), t.text);
    let panels: Vec<&str> = row.chips.iter().filter_map(|c| c.panel.as_deref()).collect();
    if !panels.is_empty() {
        let mut seen: Vec<&str> = Vec::new();
        for name in panels {
            if !seen.contains(&name) {
                seen.push(name);
            }
        }
        p.text(pos2(name.max.x + 8.0, body.center().y), Align2::LEFT_CENTER, seen.join(" · "), Tokens::ui(11.5), t.text_dim);
    }
}
