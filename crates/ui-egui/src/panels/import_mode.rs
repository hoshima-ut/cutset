//! Home (header "Import"): the next step, as fast as possible. With recent projects, the list on the
//! left keeps the last one selected, Return or a click opens it, ↑↓ move the selection and typing
//! filters it; while an input method composes, those keys are the input method's. Escape clears
//! the filter, then returns to the open project. With none, the empty timeline is the drop target
//! and Import is one key away (`first_run`). No explanatory copy: actions are named with their keys
//! (docs/architecture/editor-ux.md, Home).

mod first_run;
mod keys;
mod rows;

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use serde_json::json;

use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// Recent projects listed on Home, as in File ▸ Open Recent.
const RECENT_ROWS: usize = 8;
/// Width of the list column, at most this share of the window.
const LIST_W: f32 = 520.0;

fn selected_id() -> egui::Id {
    egui::Id::unique("home-selected")
}
fn filter_id() -> egui::Id {
    egui::Id::unique("home-filter")
}
/// The filter field's own id: its focus and input method state.
fn field_id() -> egui::Id {
    egui::Id::unique("home-filter-field")
}

pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    ui.painter().rect_filled(rect, 0.0, t.tl_ruler_bg);
    let recent: Vec<String> = app.session.prefs.general.recent_projects.iter().take(RECENT_ROWS).cloned().collect();
    if recent.is_empty() {
        first_run::show(app, ui, rect);
    } else {
        with_recent(app, ui, rect, &recent);
    }
}

/// A project's name as Home shows it: the file name without `.fcproj`.
pub fn display_name(path: &str) -> String {
    std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| crate::menus::recent_name(path))
}

/// The folder a project is in, by name.
fn folder_name(path: &str) -> String {
    std::path::Path::new(path).parent().and_then(|f| f.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The projects whose file name contains `filter`, with their index in `recent`. Case, and
/// hiragana against katakana, do not matter.
pub fn filtered(recent: &[String], filter: &str) -> Vec<usize> {
    let f = fold(filter.trim());
    (0..recent.len()).filter(|&i| f.is_empty() || fold(&crate::menus::recent_name(&recent[i])).contains(&f)).collect()
}

/// `s` in lower case with katakana as hiragana, for matching.
fn fold(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).map(|c| if ('ァ'..='ヶ').contains(&c) { char::from_u32(c as u32 - 0x60).unwrap_or(c) } else { c }).collect()
}

/// Whether a project is open to go back to.
fn project_open(app: &FilmcraftApp) -> bool {
    app.session.path.is_some() || app.session.active_sequence().is_some()
}

fn with_recent(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, recent: &[String]) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let list = Rect::from_min_size(rect.min, vec2(LIST_W.min(rect.width() * 0.42), rect.height()));
    ui.painter().rect_filled(list, 0.0, t.panel_bg);
    first_run::tape_logo(ui, pos2(list.min.x + 32.0, list.min.y + 28.0), 22.0);

    // the keys first, so the filter field does not act on a Return or Escape Home takes
    let keys = keys::take(app, &ctx, field_id());
    let mut filter = ctx.data(|d| d.get_temp::<String>(filter_id())).unwrap_or_default();
    let mut committed = ctx.data(|d| d.get_temp::<String>(keys::committed_id())).unwrap_or_default();
    if keys.escape && !committed.is_empty() {
        filter.clear();
        committed.clear();
    } else if keys.escape && project_open(app) {
        app.set_mode(crate::state::Mode::Edit);
    }
    let field = filter_field(app, ui, list, &mut filter);
    // the list follows the committed text, not an input method's unfinished one
    if !keys::composing(&ctx, field_id()) {
        committed = filter.clone();
    }
    let shown = filtered(recent, &committed);
    let mut selected = ctx.data(|d| d.get_temp::<usize>(selected_id())).unwrap_or(0).min(shown.len().saturating_sub(1));
    if keys.down && selected + 1 < shown.len() {
        selected += 1;
    }
    if keys.up {
        selected = selected.saturating_sub(1);
    }
    let mut open = (keys.enter && !shown.is_empty()).then(|| recent[shown[selected]].clone());

    let top = field.max.y + 14.0;
    if shown.is_empty() {
        ui.painter().text(pos2(list.min.x + 32.0, top + 20.0), Align2::LEFT_CENTER, crate::i18n::t("No matching project"), Tokens::ui(13.0), t.text_dim);
    }
    let picked = rows::show(app, ui, Rect::from_min_max(pos2(list.min.x + 16.0, top), pos2(list.max.x - 16.0, list.max.y - 200.0)), recent, &shown, selected);
    selected = picked.selected;
    open = open.or(picked.open);
    if let Some(&i) = shown.get(selected) {
        let row = rows::row_id(i).accesskit_id();
        ctx.accesskit_node_builder(field_id(), |node| node.set_active_descendant(row));
    }
    ctx.data_mut(|d| {
        d.insert_temp(filter_id(), filter);
        d.insert_temp(keys::committed_id(), committed);
        d.insert_temp(selected_id(), selected);
    });

    first_run::actions(app, ui, Rect::from_min_max(pos2(list.min.x, list.max.y - 196.0), list.max));
    let mut locate = None;
    if let Some(&i) = shown.get(selected) {
        let pane = Rect::from_min_max(pos2(list.max.x, rect.min.y), rect.max);
        detail(app, ui, pane, &recent[i], &mut open, &mut locate);
    }
    if let Some(path) = locate {
        locate_media(app, &ctx, path);
    } else if let Some(path) = open {
        open_recent(app, &ctx, path);
    }
}

/// The filter field at the top of the list; it keeps the keyboard. Returns its frame.
fn filter_field(app: &mut FilmcraftApp, ui: &mut egui::Ui, list: Rect, filter: &mut String) -> Rect {
    let t = app.tokens;
    let field = Rect::from_min_size(pos2(list.min.x + 24.0, list.min.y + 84.0), vec2(list.width() - 48.0, 40.0));
    ui.painter().rect_filled(field, 10.0, t.field_bg);
    ui.painter().rect_stroke(field, 10.0, Stroke::new(1.0, t.field_border), StrokeKind::Inside);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(field.min.x + 20.0, field.center().y), vec2(15.0, 15.0)), Icon::Search, t.text_faint);
    let edit_rect = Rect::from_min_max(pos2(field.min.x + 36.0, field.min.y + 8.0), pos2(field.max.x - 10.0, field.max.y - 8.0));
    // ↑↓ and Escape stay with the field (Home reads them); Return does not end the input
    let keep = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, tab: false };
    let edit = ui.put(
        edit_rect,
        egui::TextEdit::singleline(filter)
            .id(field_id())
            .hint_text(crate::i18n::t("Project name"))
            .frame(egui::Frame::NONE)
            .font(Tokens::ui(14.0))
            .return_key(None)
            .event_filter(keep)
            .align(egui::Align2::LEFT_CENTER),
    );
    let name = crate::i18n::t("Filter projects");
    ui.ctx().accesskit_node_builder(edit.id, |node| node.set_label(name));
    app.auto.add("home.filter", field, name);
    if !ui.ctx().memory(|m| m.focused().is_some()) && app.ui.clip_dialog.is_none() && app.dialog.is_none() {
        edit.request_focus();
    }
    if edit.has_focus() {
        ui.painter().rect_stroke(field.expand(3.0), 12.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    field
}

/// The selected project on the right: its last picture, large, then its name, the sequence and
/// playhead it was left at, missing media with Locate, where it lives, and Open.
fn detail(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, path: &str, open: &mut Option<String>, locate: &mut Option<String>) {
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
    let facts = crate::home_thumbs::facts(app, &ctx, path);
    let mut y = top + 34.0;
    let mut said = vec![name.clone()];
    if let Some(f) = facts.as_ref().filter(|f| !f.sequence.is_empty()) {
        let at = format!("{} · {}", f.sequence, f.playhead);
        ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, &at, Tokens::mono(13.0), t.text_dim);
        said.push(at);
        y += 26.0;
    }
    if let Some(n) = facts.as_ref().map(|f| f.missing_media).filter(|n| *n > 0) {
        let missing = rows::missing_text(n);
        rows::warning(ui.painter(), pos2(x + 7.0, y), 14.0, t.danger);
        ui.painter().text(pos2(x + 22.0, y), Align2::LEFT_CENTER, &missing, Tokens::semibold(14.0), t.text);
        said.push(missing);
        if locate_link(app, ui, pos2(x, y + 24.0)) {
            *locate = Some(path.to_string());
        }
        y += 52.0;
    }
    let folder = folder_name(path);
    ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, &folder, Tokens::ui(13.0), t.text_dim);
    announce(ui, Rect::from_min_size(pos2(x, top - 16.0), vec2(w * 0.5, 32.0)), said.join(", "));
    if open_button(app, ui, picture, top) {
        *open = Some(path.to_string());
    }
    let legend = format!("↑ ↓  {}    ↩  {}", crate::i18n::t("Select"), crate::i18n::t("Open"));
    ui.painter().text(pos2(x, rect.max.y - 32.0), Align2::LEFT_CENTER, legend, Tokens::ui(12.0), t.text_faint);
}

/// What the detail pane says, for assistive technology: politely announced when it changes.
fn announce(ui: &mut egui::Ui, rect: Rect, text: String) {
    let resp = ui.interact(rect, egui::Id::unique("home-detail"), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_live(egui::accesskit::Live::Polite));
}

/// "Locate…" under the missing media: opens the project, then Link Media.
fn locate_link(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2) -> bool {
    let t = app.tokens;
    let label = crate::i18n::t("Locate…");
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::ui(13.0), t.accent_hover);
    let r = Rect::from_min_size(pos2(at.x, at.y - g.size().y / 2.0), g.size());
    let resp = ui.interact(r.expand(4.0), egui::Id::unique("home-locate"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, label));
    app.auto.add("home.locate", r, label);
    ui.painter().galley(r.min, g, t.accent_hover);
    if resp.hovered() || resp.has_focus() {
        ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, t.accent_hover));
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r.expand(4.0), 4.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    resp.clicked()
}

/// The primary button, Open ↩, right of the name. True when pressed.
fn open_button(app: &mut FilmcraftApp, ui: &mut egui::Ui, picture: Rect, top: f32) -> bool {
    let t = app.tokens;
    let label = crate::i18n::t("Open");
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::semibold(17.0), Color32::WHITE);
    let button = Rect::from_min_size(pos2(picture.max.x - (g.size().x + 76.0), top - 24.0), vec2(g.size().x + 76.0, 48.0));
    let resp = ui.interact(button, egui::Id::unique("home-open"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add("home.open", button, label);
    ui.painter().rect_filled(button, 24.0, if resp.hovered() { t.accent_hover } else { t.accent });
    if resp.has_focus() {
        ui.painter().rect_stroke(button.expand(3.0), 27.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    ui.painter().galley(pos2(button.min.x + 26.0, button.center().y - g.size().y / 2.0), g, Color32::WHITE);
    let key = Rect::from_min_size(pos2(button.max.x - 42.0, button.center().y - 10.0), vec2(22.0, 20.0));
    ui.painter().rect_stroke(key, 5.0, Stroke::new(1.0, Color32::from_white_alpha(140)), StrokeKind::Inside);
    ui.painter().text(key.center(), Align2::CENTER_CENTER, "↩", Tokens::mono(12.0), Color32::WHITE);
    resp.clicked()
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

/// Open the project, then Link Media for its missing files. With unsaved changes to answer first,
/// the project opens as from the list, and asks for its missing media itself.
fn locate_media(app: &mut FilmcraftApp, ctx: &egui::Context, path: String) {
    let asks_first = app.session.is_dirty();
    open_recent(app, ctx, path.clone());
    if !asks_first && app.session.path.as_deref() == Some(path.as_str()) {
        let _ = crate::menus::invoke(app, ctx, "media.linkMedia", json!({}));
    }
}

#[cfg(test)]
mod tests {
    use super::filtered;

    #[test]
    fn the_filter_keeps_matching_projects_in_recent_order() {
        let recent = ["/a/Interview Pilot.fcproj", "/b/promo cut.fcproj", "/c/interview-64s.fcproj", "/d/インタビュー.fcproj"].map(String::from);
        assert_eq!(filtered(&recent, ""), vec![0, 1, 2, 3]);
        assert_eq!(filtered(&recent, "INTERVIEW"), vec![0, 2]);
        assert_eq!(filtered(&recent, "いんたびゅー"), vec![3], "hiragana finds katakana");
        assert_eq!(filtered(&recent, "ビュー"), vec![3]);
        assert!(filtered(&recent, "zzz").is_empty());
    }
}
