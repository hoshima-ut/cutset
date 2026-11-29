//! The pieces the For Handoff and Audio finishing screens are drawn with, in Home's visual
//! language: section headings, the rows of what goes in the handoff folder with a mark and a word
//! for their state (never colour alone), the pre-export check's summary, a segmented choice, and
//! the one primary button.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::panels::import_mode::{palette, rows};
use crate::theme::Tokens;

/// Height of a row in the folder contents and the check.
pub(super) const ROW_H: f32 = 34.0;
/// Where a row's name starts, after its mark.
const NAME_X: f32 = 34.0;
/// Where a contents row's file name starts.
const FILE_X: f32 = 230.0;

/// A section heading over a hairline.
pub(super) fn heading(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add_space(18.0);
    ui.label(egui::RichText::new(text).font(Tokens::semibold(14.0)).color(t.tab_text_active));
    ui.add_space(4.0);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, t.separator));
    ui.add_space(2.0);
}

/// The fill of an included mark or an on switch and the ink on it: the accent with white where
/// the accent stands out from the panel (3:1), else the text colour with the panel's.
fn mark_colours(t: &Tokens) -> (Color32, Color32) {
    if palette::contrast(t.accent, t.panel_bg) >= palette::OUTLINE { (t.accent, Color32::WHITE) } else { (t.text, t.panel_bg) }
}

/// A filled round mark with a tick: included, or carried.
pub(super) fn tick(p: &egui::Painter, c: egui::Pos2, t: &Tokens) {
    let (fill, ink) = mark_colours(t);
    p.circle_filled(c, 8.0, fill);
    let s = Stroke::new(1.8, ink);
    p.line_segment([pos2(c.x - 3.6, c.y + 0.2), pos2(c.x - 1.0, c.y + 2.8)], s);
    p.line_segment([pos2(c.x - 1.0, c.y + 2.8), pos2(c.x + 3.8, c.y - 2.6)], s);
}

/// An open round mark with a dash: left out.
fn dash(p: &egui::Painter, c: egui::Pos2, t: &Tokens) {
    let colour = palette::button_outline(t, t.panel_bg);
    p.circle_stroke(c, 7.5, Stroke::new(1.4, colour));
    p.line_segment([pos2(c.x - 3.5, c.y), pos2(c.x + 3.5, c.y)], Stroke::new(1.6, colour));
}

/// The warning mark, legible on the panel and a hovered row.
pub(super) fn warn(p: &egui::Painter, c: egui::Pos2, t: &Tokens) {
    rows::warning(p, c, 15.0, palette::warning(t, &[t.panel_bg, t.hover]));
}

/// One thing the export writes. `toggle` makes the row a check box with a switch (Space or a
/// click turns it on and off); `hover` is shown under the pointer (a full path).
pub(super) struct Part<'a> {
    pub name: &'a str,
    pub file: &'a str,
    pub included: bool,
    pub toggle: bool,
    pub auto: &'a str,
    pub hover: &'a str,
}

/// A part's row; returns whether it was toggled, and where it is.
pub(super) fn part_row(ui: &mut egui::Ui, t: &Tokens, part: &Part) -> (bool, Rect) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), if part.toggle { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    if part.toggle && (resp.hovered() || resp.has_focus()) {
        p.rect_filled(rect, 8.0, t.hover);
    }
    if resp.has_focus() {
        p.rect_stroke(rect.expand(2.0), 10.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    let mark = pos2(rect.min.x + 16.0, rect.center().y);
    if part.included {
        tick(p, mark, t)
    } else {
        dash(p, mark, t)
    }
    let name_colour = if part.included { t.text } else { t.text_dim };
    p.text(pos2(rect.min.x + NAME_X, rect.center().y), Align2::LEFT_CENTER, part.name, Tokens::ui(13.5), name_colour);
    p.text(pos2(rect.min.x + FILE_X, rect.center().y), Align2::LEFT_CENTER, part.file, Tokens::mono(12.0), t.text_dim);
    let state = if part.included { tl!("Included") } else { tl!("Not included") };
    let mut state_right = rect.max.x - 12.0;
    if part.toggle {
        switch(p, t, pos2(rect.max.x - 12.0, rect.center().y), part.included);
        state_right -= SWITCH_W + 10.0;
    }
    p.text(pos2(state_right, rect.center().y), Align2::RIGHT_CENTER, state, Tokens::ui(12.5), name_colour);
    let name = format!("{}, {}", part.name, state);
    if part.toggle {
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, part.included, part.name));
    } else {
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
    }
    let resp = if part.hover.is_empty() { resp } else { resp.on_hover_text(part.hover) };
    (part.toggle && resp.clicked(), rect)
}

const SWITCH_W: f32 = 30.0;

/// A switch whose right end is at `right_mid`: the knob right and filled when on.
fn switch(p: &egui::Painter, t: &Tokens, right_mid: egui::Pos2, on: bool) {
    let track = Rect::from_min_size(pos2(right_mid.x - SWITCH_W, right_mid.y - 8.0), vec2(SWITCH_W, 16.0));
    if on {
        p.rect_filled(track, 8.0, mark_colours(t).0);
    } else {
        p.rect_filled(track, 8.0, t.field_bg);
        p.rect_stroke(track, 8.0, Stroke::new(1.0, palette::button_outline(t, t.panel_bg)), StrokeKind::Inside);
    }
    let knob = if on { track.max.x - 8.0 } else { track.min.x + 8.0 };
    p.circle_filled(pos2(knob, track.center().y), 5.5, if on { mark_colours(t).1 } else { t.text_dim });
}

/// A name at the start of a row, left-aligned and cut to `width`.
pub(super) fn row_name(ui: &mut egui::Ui, t: &Tokens, text: &str, width: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    painter.text(pos2(rect.min.x, rect.center().y), Align2::LEFT_CENTER, text, Tokens::ui(13.5), t.text);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    resp
}

/// The check's summary under its heading: a tick and "All carried", or the warning mark and how
/// many kinds are not carried. Returns its text and where it is.
pub(super) fn summary(ui: &mut egui::Ui, t: &Tokens, not_carried: usize) -> (String, Rect) {
    let text = if not_carried == 0 { tl!("All carried").to_string() } else { tlf!("{n} not carried", n = not_carried) };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let mark = pos2(rect.min.x + 16.0, rect.center().y);
    if not_carried == 0 {
        tick(ui.painter(), mark, t)
    } else {
        warn(ui.painter(), mark, t)
    }
    ui.painter().text(pos2(rect.min.x + NAME_X, rect.center().y), Align2::LEFT_CENTER, &text, Tokens::semibold(13.5), t.text);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    (text, rect)
}

/// One option of a segmented choice; `enabled` false shows it, unselectable, with `why` on hover.
/// Returns its response (clicked when chosen).
pub(super) fn segment(ui: &mut egui::Ui, t: &Tokens, label: &str, selected: bool, enabled: bool, why: &str) -> egui::Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::ui(12.5), t.text);
    let size = vec2(g.size().x + 24.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    // an option that cannot be chosen yet has no fill and a quiet outline
    let (fill, text) = if selected {
        (t.accent, Color32::WHITE)
    } else if !enabled {
        (Color32::TRANSPARENT, t.text_faint)
    } else if resp.hovered() {
        (t.hover, t.text)
    } else {
        (t.field_bg, t.text)
    };
    p.rect_filled(rect, 13.0, fill);
    if !selected {
        let outline = if enabled { palette::button_outline(t, t.panel_bg) } else { t.separator };
        p.rect_stroke(rect, 13.0, Stroke::new(1.0, outline), StrokeKind::Inside);
    }
    if resp.has_focus() {
        p.rect_stroke(rect.expand(2.0), 15.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, label, Tokens::ui(12.5), text);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, selected, label));
    if enabled { resp } else { resp.on_hover_text(why) }
}

/// The one primary button at the bottom right of `area`; true when pressed.
pub(super) fn primary(ui: &mut egui::Ui, t: &Tokens, area: Rect, label: &str, busy: bool) -> (bool, Rect) {
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::semibold(15.0), Color32::WHITE);
    let width = (g.size().x + 64.0).max(140.0);
    let button = Rect::from_min_size(pos2(area.max.x - width, area.center().y - 20.0), vec2(width, 40.0));
    let resp = ui.interact(button, egui::Id::unique("export-handoff-go"), if busy { Sense::hover() } else { Sense::click() });
    let fill = if busy {
        t.field_bg
    } else if resp.hovered() {
        t.accent_hover
    } else {
        t.accent
    };
    ui.painter().rect_filled(button, 20.0, fill);
    if resp.has_focus() {
        ui.painter().rect_stroke(button.expand(3.0), 23.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    ui.painter().text(button.center(), Align2::CENTER_CENTER, label, Tokens::semibold(15.0), if busy { t.text_faint } else { Color32::WHITE });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !busy, label));
    (resp.clicked() && !busy, button)
}

#[cfg(test)]
mod tests {
    use super::mark_colours;
    use super::palette::{self, OUTLINE, TEXT, contrast};
    use crate::theme::{ThemeKind, Tokens};
    use egui::Color32;

    #[test]
    fn handoff_text_reads_and_its_marks_stand_out_in_every_theme() {
        let mut low = Vec::new();
        for kind in [ThemeKind::Dark, ThemeKind::Medium, ThemeKind::Light] {
            let t = Tokens::for_kind(kind);
            let mut need = |ratio: f32, role: &str, fg: Color32, bg: Color32| {
                let got = contrast(fg, bg);
                if got < ratio {
                    low.push(format!("{kind:?}: {role} is {got:.2}:1, under {ratio}:1"));
                }
            };
            for (surface, bg) in [("panel", t.panel_bg), ("hovered row", t.hover), ("option", t.field_bg)] {
                for (role, fg) in [("text", t.text), ("left-out part and labels", t.text_dim)] {
                    need(TEXT, &format!("{role} on {surface}"), fg, bg);
                }
            }
            need(TEXT, "chosen option and Export", Color32::WHITE, t.accent);
            need(TEXT, "hovered Export", Color32::WHITE, t.accent_hover);
            for (role, fg) in [
                ("included mark and switch", mark_colours(&t).0),
                ("left-out mark and option outline", palette::button_outline(&t, t.panel_bg)),
                ("warning mark", palette::warning(&t, &[t.panel_bg, t.hover])),
                ("focus ring", t.focus),
            ] {
                need(OUTLINE, role, fg, t.panel_bg);
            }
        }
        assert!(low.is_empty(), "{low:#?}");
    }
}
