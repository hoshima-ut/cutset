//! Home (header "Import"): the next step, as fast as possible. With recent projects, the list on the
//! left keeps the last one selected, Return or a click opens it, ↑↓ move the selection and typing
//! filters it. With none, the empty timeline is the drop target and Import is one key away. No
//! explanatory copy: actions are named with their keys (docs/architecture/editor-ux.md, Home).

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use serde_json::json;

use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// Recent projects listed on Home, as in File ▸ Open Recent.
const RECENT_ROWS: usize = 8;
const ROW_H: f32 = 64.0;
/// Width of the list column, at most this share of the window.
const LIST_W: f32 = 520.0;

fn selected_id() -> egui::Id {
    egui::Id::unique("home-selected")
}
fn filter_id() -> egui::Id {
    egui::Id::unique("home-filter")
}

pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    ui.painter().rect_filled(rect, 0.0, t.tl_ruler_bg);
    let recent: Vec<String> = app.session.prefs.general.recent_projects.iter().take(RECENT_ROWS).cloned().collect();
    if recent.is_empty() {
        first_run(app, ui, rect);
    } else {
        with_recent(app, ui, rect, &recent);
    }
}

/// A project's name as Home shows it: the file name without `.fcproj`.
pub fn display_name(path: &str) -> String {
    std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| crate::menus::recent_name(path))
}

/// The projects whose file name contains `filter` (case-insensitive), with their index in `recent`.
pub fn filtered(recent: &[String], filter: &str) -> Vec<usize> {
    let f = filter.trim().to_lowercase();
    (0..recent.len()).filter(|&i| f.is_empty() || crate::menus::recent_name(&recent[i]).to_lowercase().contains(&f)).collect()
}

fn with_recent(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, recent: &[String]) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let list = Rect::from_min_size(rect.min, vec2(LIST_W.min(rect.width() * 0.42), rect.height()));
    ui.painter().rect_filled(list, 0.0, t.panel_bg);
    tape_logo(ui, pos2(list.min.x + 32.0, list.min.y + 28.0), 22.0);

    // filter: the field keeps the keyboard; ↑↓ move the selection in the list under it
    let mut filter = ctx.data(|d| d.get_temp::<String>(filter_id())).unwrap_or_default();
    let field = Rect::from_min_size(pos2(list.min.x + 24.0, list.min.y + 84.0), vec2(list.width() - 48.0, 40.0));
    ui.painter().rect_filled(field, 10.0, t.field_bg);
    ui.painter().rect_stroke(field, 10.0, Stroke::new(1.0, t.field_border), StrokeKind::Inside);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(field.min.x + 20.0, field.center().y), vec2(15.0, 15.0)), Icon::Search, t.text_faint);
    let edit_rect = Rect::from_min_max(pos2(field.min.x + 36.0, field.min.y + 8.0), pos2(field.max.x - 10.0, field.max.y - 8.0));
    let edit = ui.put(
        edit_rect,
        egui::TextEdit::singleline(&mut filter)
            .hint_text(crate::i18n::t("Project name"))
            .frame(egui::Frame::NONE)
            .font(Tokens::ui(14.0))
            .align(egui::Align2::LEFT_CENTER),
    );
    app.auto.add("home.filter", field, crate::i18n::t("Filter projects"));
    if !ui.ctx().memory(|m| m.focused().is_some()) && app.ui.clip_dialog.is_none() {
        edit.request_focus();
    }
    if edit.has_focus() {
        ui.painter().rect_stroke(field.expand(3.0), 12.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    let shown = filtered(recent, &filter);
    let mut selected = ctx.data(|d| d.get_temp::<usize>(selected_id())).unwrap_or(0).min(shown.len().saturating_sub(1));
    let (up, down, enter) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::Enter)));
    if edit.has_focus() || edit.lost_focus() {
        if down && selected + 1 < shown.len() {
            selected += 1;
        }
        if up {
            selected = selected.saturating_sub(1);
        }
    }
    let mut open = None;
    if enter && (edit.has_focus() || edit.lost_focus()) && !shown.is_empty() {
        open = Some(recent[shown[selected]].clone());
    }

    let mut y = field.max.y + 14.0;
    if shown.is_empty() {
        ui.painter().text(pos2(list.min.x + 32.0, y + 20.0), Align2::LEFT_CENTER, crate::i18n::t("No matching project"), Tokens::ui(13.0), t.text_dim);
    }
    for (row_i, &i) in shown.iter().enumerate() {
        let path = &recent[i];
        let row = Rect::from_min_size(pos2(list.min.x + 16.0, y), vec2(list.width() - 32.0, ROW_H));
        let name = crate::menus::recent_name(path);
        let resp = ui.interact(row, egui::Id::unique(("home-recent", i)), Sense::click()).on_hover_text(path.as_str());
        app.auto.add(&format!("import.recent.{i}"), row, &name);
        let is_sel = row_i == selected;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, is_sel, &name));
        if is_sel {
            ui.painter().rect_filled(row, 12.0, t.row_selected);
            // the selection is a shape as well as a fill: it stays visible while the field has focus
            ui.painter().rect_stroke(row, 12.0, Stroke::new(3.0, t.playhead), StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(row, 12.0, t.hover);
        }
        let well = Rect::from_min_size(pos2(row.min.x + 10.0, row.center().y - 22.0), vec2(78.0, 44.0));
        ui.painter().rect_filled(well, 4.0, t.control_well);
        match crate::home_thumbs::texture(app, &ctx, path) {
            Some(texture) => {
                egui::Image::new(&texture).corner_radius(4).paint_at(ui, well);
            }
            None => icons::paint(ui.painter(), Rect::from_center_size(well.center(), vec2(20.0, 20.0)), Icon::Sequence, t.text_dim),
        }
        let p = ui.painter().with_clip_rect(row.shrink(4.0));
        p.text(pos2(well.max.x + 14.0, row.center().y - 10.0), Align2::LEFT_CENTER, display_name(path), Tokens::semibold(15.0), t.tab_text_active);
        let exists = std::path::Path::new(path).exists();
        let folder = std::path::Path::new(path).parent().and_then(|f| f.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        if exists {
            p.text(pos2(well.max.x + 14.0, row.center().y + 12.0), Align2::LEFT_CENTER, folder, Tokens::ui(12.0), t.text_dim);
        } else {
            let warn = pos2(well.max.x + 14.0, row.center().y + 12.0);
            warning(&p, pos2(warn.x + 6.0, warn.y), 12.0, t.danger);
            p.text(pos2(warn.x + 18.0, warn.y), Align2::LEFT_CENTER, crate::i18n::t("File not found"), Tokens::ui(12.0), t.text);
        }
        if resp.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
            selected = row_i;
        }
        if resp.clicked() {
            open = Some(path.clone());
        }
        y += ROW_H + 4.0;
    }
    ctx.data_mut(|d| {
        d.insert_temp(filter_id(), filter);
        d.insert_temp(selected_id(), selected);
    });

    actions(app, ui, Rect::from_min_max(pos2(list.min.x, list.max.y - 196.0), list.max));
    if let Some(&i) = shown.get(selected) {
        detail(app, ui, Rect::from_min_max(pos2(list.max.x, rect.min.y), rect.max), &recent[i], &mut open);
    }
    if let Some(path) = open {
        open_recent(app, &ctx, path);
    }
}

/// The selected project on the right: its last picture, large, then its name, where it lives, and Open.
fn detail(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, path: &str, open: &mut Option<String>) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let x = rect.min.x + 64.0;
    let w = rect.width() - 128.0;
    let picture = Rect::from_min_size(pos2(x, rect.min.y + 56.0), vec2(w, (w * 9.0 / 16.0).min(rect.height() * 0.55)));
    let picture = Rect::from_center_size(picture.center(), vec2(picture.height() * 16.0 / 9.0, picture.height()));
    let picture = Rect::from_min_size(pos2(x, picture.min.y), picture.size());
    if let Some(texture) = crate::home_thumbs::texture(app, &ctx, path) {
        // the project's own picture on black, as the Program monitor shows it
        ui.painter().rect_filled(picture, 3.0, Color32::BLACK);
        let size = texture.size_vec2();
        let scale = (picture.width() / size.x).min(picture.height() / size.y);
        egui::Image::new(&texture).paint_at(ui, Rect::from_center_size(picture.center(), size * scale));
    } else {
        ui.painter().rect_filled(picture, 3.0, t.control_well);
        icons::paint(ui.painter(), Rect::from_center_size(picture.center(), vec2(40.0, 40.0)), Icon::Sequence, t.text_faint);
    }
    let name = display_name(path);
    let top = picture.max.y + 36.0;
    ui.painter().text(pos2(x, top), Align2::LEFT_CENTER, &name, Tokens::semibold(28.0), t.tab_text_active);
    if let Some(folder) = std::path::Path::new(path).parent() {
        let folder = folder.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        ui.painter().text(pos2(x, top + 34.0), Align2::LEFT_CENTER, folder, Tokens::ui(13.0), t.text_dim);
    }
    let label = crate::i18n::t("Open");
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::semibold(17.0), Color32::WHITE);
    let button = Rect::from_min_size(pos2(picture.max.x - (g.size().x + 76.0), top - 24.0), vec2(g.size().x + 76.0, 48.0));
    let resp = ui.interact(button, egui::Id::unique("home-open"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add("home.open", button, label);
    ui.painter().rect_filled(button, 24.0, if resp.hovered() { t.accent_hover } else { t.accent });
    ui.painter().galley(pos2(button.min.x + 26.0, button.center().y - g.size().y / 2.0), g, Color32::WHITE);
    let key = Rect::from_min_size(pos2(button.max.x - 42.0, button.center().y - 10.0), vec2(22.0, 20.0));
    ui.painter().rect_stroke(key, 5.0, Stroke::new(1.0, Color32::from_white_alpha(140)), StrokeKind::Inside);
    ui.painter().text(key.center(), Align2::CENTER_CENTER, "↩", Tokens::mono(12.0), Color32::WHITE);
    if resp.clicked() {
        *open = Some(path.to_string());
    }
    let legend = format!("↑ ↓  {}    ↩  {}", crate::i18n::t("Select"), crate::i18n::t("Open"));
    ui.painter().text(pos2(x, rect.max.y - 32.0), Align2::LEFT_CENTER, legend, Tokens::ui(12.0), t.text_faint);
}

/// The other ways to start, each with its key from the current shortcuts.
fn actions(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, t.separator));
    let rows = [
        ("file.open", crate::i18n::t("Open Another Project"), "home.openOther"),
        ("file.newProject", crate::i18n::t("New Project"), "home.newProject"),
        ("file.import", crate::i18n::t("Import Media"), "import.file.import"),
        ("file.openDemoProject", crate::i18n::t("Demo Project"), "import.file.openDemoProject"),
    ];
    let mut y = rect.min.y + 18.0;
    for (cmd, label, id) in rows {
        let row = Rect::from_min_size(pos2(rect.min.x + 24.0, y), vec2(rect.width() - 48.0, 30.0));
        let resp = ui.interact(row, egui::Id::unique(("home-action", cmd)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        app.auto.add(id, row, label);
        if resp.hovered() {
            ui.painter().rect_filled(row, 6.0, t.hover);
        }
        ui.painter().text(pos2(row.min.x + 8.0, row.center().y), Align2::LEFT_CENTER, label, Tokens::ui(13.0), t.text);
        if let Some(keys) = app.session.shortcuts.primary(cmd) {
            ui.painter().text(pos2(row.max.x - 8.0, row.center().y), Align2::RIGHT_CENTER, crate::menus::shortcut_text(&keys), Tokens::mono(12.0), t.text_dim);
        }
        if resp.clicked() {
            let _ = crate::menus::invoke(app, &ctx, cmd, json!({}));
            if matches!(cmd, "file.newProject" | "file.openDemoProject" | "file.import") {
                app.ui.mode = crate::state::Mode::Edit;
            }
        }
        y += 32.0;
    }
    debug_assert!(y <= rect.max.y - 24.0, "the actions overlap the links");
    links(app, ui, pos2(rect.min.x + 32.0, rect.max.y - 16.0));
}

/// Source code and handbook, small, at the foot of the list.
fn links(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let mut x = at.x;
    for (id, label, url) in crate::links::ALL.iter() {
        let label = crate::i18n::t(label);
        let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::ui(11.5), t.text_faint);
        let r = Rect::from_min_size(pos2(x, at.y - g.size().y), g.size());
        let resp = ui.interact(r.expand(4.0), egui::Id::unique(("home-link", *id)), Sense::click()).on_hover_text(*url);
        app.auto.add(&format!("import.link.{}", id.trim_start_matches("help.")), r, label);
        let colour = if resp.hovered() { t.text } else { t.text_faint };
        ui.painter().galley_with_override_text_color(r.min, g, colour);
        if resp.clicked() {
            crate::links::open(app, &ctx, url);
        }
        x = r.max.x + 18.0;
    }
}

/// No recent project: the empty timeline is the drop target, Import one key away.
fn first_run(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    tape_logo(ui, pos2(rect.center().x - 150.0, rect.min.y + 110.0), 64.0);
    let w = (rect.width() - 160.0).min(1040.0);
    let x0 = rect.center().x - w / 2.0;
    let track = Rect::from_min_size(pos2(x0, rect.min.y + 300.0), vec2(w, 120.0));
    let resp = ui.interact(track, egui::Id::unique("home-drop"), Sense::click());
    let label = crate::i18n::t("Import Media");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add("import.file.import", track, label);
    ui.painter().rect_filled(track, 10.0, if resp.hovered() { t.hover } else { t.panel_bg });
    ui.painter().rect_stroke(track, 10.0, Stroke::new(2.0, t.button_border), StrokeKind::Inside);
    let keys = app.session.shortcuts.primary("file.import").map(|k| crate::menus::shortcut_text(&k)).unwrap_or_default();
    ui.painter().text(track.center() - vec2(0.0, 0.0), Align2::CENTER_CENTER, format!("{label}   {keys}"), Tokens::semibold(16.0), t.tab_text_active);
    for (i, name) in ["V1", "A1", "A2"].iter().enumerate() {
        let y = if i == 0 { track.center().y } else { track.max.y + 26.0 + (i as f32 - 1.0) * 46.0 };
        ui.painter().text(pos2(x0 - 16.0, y), Align2::RIGHT_CENTER, *name, Tokens::mono(12.0), t.text_dim);
        if i > 0 {
            let lane = Rect::from_min_size(pos2(x0, y - 20.0), vec2(w, 40.0));
            ui.painter().rect_filled(lane, 10.0, t.control_surface);
        }
    }
    if resp.clicked() {
        let _ = crate::menus::invoke(app, &ctx, "file.import", json!({}));
        app.ui.mode = crate::state::Mode::Edit;
    }
    actions(app, ui, Rect::from_min_max(pos2(x0, rect.max.y - 190.0), pos2(x0 + 360.0, rect.max.y)));
}

/// A warning triangle with an exclamation mark, centred on `c`: the shape, not only the colour, says "warning".
fn warning(p: &egui::Painter, c: egui::Pos2, size: f32, colour: Color32) {
    let h = size / 2.0;
    let stroke = Stroke::new(1.6, colour);
    p.add(egui::Shape::closed_line(vec![pos2(c.x, c.y - h), pos2(c.x + h, c.y + h), pos2(c.x - h, c.y + h)], stroke));
    p.line_segment([pos2(c.x, c.y - h * 0.3), pos2(c.x, c.y + h * 0.35)], stroke);
    p.circle_filled(pos2(c.x, c.y + h * 0.65), 0.9, colour);
}

/// The wordmark on a slightly turned paper tape, as on the installer: the brand's one playful touch.
fn tape_logo(ui: &mut egui::Ui, at: egui::Pos2, height: f32) {
    let Some(texture) = crate::panels::dialogs::wordmark_texture(ui.ctx()) else { return };
    let size = texture.size_vec2() * (height / texture.size_vec2().y);
    let pad = vec2(height * 0.55, height * 0.3);
    let rect = Rect::from_min_size(at, size + pad * 2.0);
    let angle: f32 = -2.0_f32.to_radians();
    let c = rect.center();
    let turn = |p: egui::Pos2| {
        let d = p - c;
        c + vec2(d.x * angle.cos() - d.y * angle.sin(), d.x * angle.sin() + d.y * angle.cos())
    };
    let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()].map(turn);
    ui.painter().add(egui::Shape::convex_polygon(corners.to_vec(), Color32::from_rgb(0xf6, 0xf5, 0xf2), Stroke::NONE));
    let image = egui::Image::new(&texture).rotate(angle, vec2(0.5, 0.5)).alt_text("Cutset");
    image.paint_at(ui, Rect::from_center_size(c, size));
}

fn open_recent(app: &mut FilmcraftApp, ctx: &egui::Context, path: String) {
    // unsaved changes: Save / Don't Save / Cancel first, asked over the project they were made in;
    // Home switches to Edit once the chosen project opens, and stays after Cancel
    if crate::panels::clip_dialogs::ask_before_open(app, &path).is_some() {
        if let Some(info) = app.ui.clip_dialog.as_mut().and_then(|d| d.info.as_object_mut()) {
            info.insert("editAfterOpen".into(), json!(true));
        }
    } else if crate::menus::invoke(app, ctx, "file.open", json!({"path": path})).is_ok() {
        app.ui.mode = crate::state::Mode::Edit;
    }
}

#[cfg(test)]
mod tests {
    use super::filtered;

    #[test]
    fn the_filter_keeps_matching_projects_in_recent_order() {
        let recent = ["/a/Interview Pilot.fcproj", "/b/promo cut.fcproj", "/c/interview-64s.fcproj"].map(String::from);
        assert_eq!(filtered(&recent, ""), vec![0, 1, 2]);
        assert_eq!(filtered(&recent, "INTERVIEW"), vec![0, 2]);
        assert!(filtered(&recent, "zzz").is_empty());
    }
}
