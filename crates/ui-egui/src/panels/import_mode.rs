//! Home (header "Import"): the next step, as fast as possible. With recent projects, the list on the
//! left keeps the last one selected, Return or a click opens it, ↑↓ move the selection and typing
//! filters it; while an input method composes, those keys are the input method's. Escape clears
//! the filter, then calls off an opening, then returns to the open project. Pinned projects come
//! first. With none, the empty timeline is the drop target and Import is one key away
//! (`first_run`). No explanatory copy: actions are named with their keys
//! (docs/architecture/editor-ux.md, Home).
//!
//! Opening a project is synchronous, so Home shows the row as opening for one frame, then opens it
//! at the start of the next; Escape in that frame calls it off. A project that cannot be found or
//! read says so on its row and offers Locate…, Recovery Versions… (when it has readable
//! auto-saves) and Remove from List instead of Open.

mod detail;
mod first_run;
mod keys;
pub(crate) mod palette;
pub(crate) mod rows;

use egui::{Align2, Rect, Stroke, StrokeKind, pos2, vec2};
use serde_json::json;

use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// Recent projects listed on Home, as in File ▸ Open Recent (pinned ones come on top of these).
const RECENT_ROWS: usize = 8;
/// Width of the list column, at most this share of the window.
const LIST_W: f32 = 520.0;
/// How often a running media check is looked at, in seconds.
const CHECK_POLL_S: f32 = 0.05;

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
/// The opening waiting for the next frame ([`Pending`]).
fn pending_id() -> egui::Id {
    egui::Id::unique("home-pending-open")
}

/// A project to open at the start of the next frame, after this one showed it as opening.
#[derive(Clone, Debug)]
struct Pending {
    path: String,
    /// Then Link Media for its missing files (Locate… under the missing media).
    link_media: bool,
    /// A frame has shown the row as opening.
    shown: bool,
}

/// What a row can say about its project, besides its facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowState {
    Ready,
    Opening,
    /// The project file is not where the list remembers it.
    NotFound,
    /// The file is there but cannot be read or opened.
    Broken,
}

impl RowState {
    /// The short state word a row shows, if any.
    fn word(self) -> Option<&'static str> {
        match self {
            Self::Ready => None,
            Self::Opening => Some(tl!("Opening…")),
            Self::NotFound => Some(tl!("File not found")),
            Self::Broken => Some(tl!("Can't open")),
        }
    }

    /// Whether Locate… and Remove from List take Open's place.
    fn cannot_open(self) -> bool {
        matches!(self, Self::NotFound | Self::Broken)
    }
}

pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    ui.painter().rect_filled(rect, 0.0, t.tl_ruler_bg);
    let general = &app.session.prefs.general;
    let listed = listed(&general.recent_projects, &general.pinned_projects);
    if listed.is_empty() {
        first_run::show(app, ui, rect);
    } else {
        with_recent(app, ui, rect, &listed);
    }
}

/// Home's list: the pinned projects in the order they were pinned, then the recent ones.
pub fn listed(recent: &[String], pinned: &[String]) -> Vec<String> {
    let rest = recent.iter().filter(|p| !pinned.contains(p)).take(RECENT_ROWS);
    pinned.iter().chain(rest).cloned().collect()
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

/// `path`'s state on Home this frame.
pub(super) fn row_state(app: &FilmcraftApp, path: &str, opening: Option<&str>) -> RowState {
    if opening == Some(path) {
        RowState::Opening
    } else if !std::path::Path::new(path).exists() {
        RowState::NotFound
    } else if app.home_check.broken(path).is_some() {
        RowState::Broken
    } else {
        RowState::Ready
    }
}

/// `path`'s missing media: this visit's check, else the result saved when it was last left.
pub(super) fn missing_media(app: &FilmcraftApp, ctx: &egui::Context, path: &str) -> Option<usize> {
    app.home_check.missing(path).or_else(|| crate::home_thumbs::facts(app, ctx, path).map(|f| f.missing_media))
}

/// How many recovery versions of `path` can be opened, read again only when its Auto-Save folder
/// changes (offered on Home for a project that cannot open).
#[derive(Clone)]
struct RecoveryCount {
    dir: std::path::PathBuf,
    modified: Option<std::time::SystemTime>,
    count: usize,
}

fn folder_modified(dir: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(dir).and_then(|m| m.modified()).ok()
}

pub(super) fn recovery_versions(app: &mut FilmcraftApp, ctx: &egui::Context, path: &str) -> usize {
    let id = egui::Id::unique(("home-recovery-versions", path));
    if let Some(known) = ctx.data(|d| d.get_temp::<RecoveryCount>(id))
        && folder_modified(&known.dir) == known.modified
    {
        return known.count;
    }
    let listed = app.session.execute("file.recoveryVersions", json!({ "project": path })).unwrap_or_default();
    let dir = std::path::PathBuf::from(listed["dir"].as_str().unwrap_or_default());
    let modified = folder_modified(&dir);
    let versions = listed["versions"].as_array().map_or(&[][..], Vec::as_slice);
    let count = versions.iter().filter(|v| crate::panels::recovery_versions::readable(v)).count();
    ctx.data_mut(|d| d.insert_temp(id, RecoveryCount { dir, modified, count }));
    count
}

/// Start or follow the background media check of the listed projects; a finished result is
/// saved with the project's facts.
fn follow_check(app: &mut FilmcraftApp, ctx: &egui::Context, listed: &[String]) {
    app.home_check.ensure(listed);
    for (path, n) in app.home_check.poll() {
        crate::home_thumbs::save_missing(app, &path, n);
    }
    if app.home_check.running() {
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(CHECK_POLL_S));
    }
}

fn with_recent(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, recent: &[String]) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    follow_check(app, &ctx, recent);
    let list = Rect::from_min_size(rect.min, vec2(LIST_W.min(rect.width() * 0.42), rect.height()));
    ui.painter().rect_filled(list, 0.0, t.panel_bg);
    first_run::tape_logo(ui, pos2(list.min.x + 32.0, list.min.y + 28.0), 22.0);

    // the keys first, so the filter field does not act on a Return or Escape Home takes
    let keys = keys::take(app, &ctx, field_id());
    let mut filter = ctx.data(|d| d.get_temp::<String>(filter_id())).unwrap_or_default();
    let mut committed = ctx.data(|d| d.get_temp::<String>(keys::committed_id())).unwrap_or_default();
    let mut pending = ctx.data(|d| d.get_temp::<Pending>(pending_id()));
    if keys.escape && !committed.is_empty() {
        filter.clear();
        committed.clear();
    } else if keys.escape && pending.is_some() {
        pending = None;
    } else if keys.escape && project_open(app) {
        app.set_mode(crate::state::Mode::Edit);
    }
    // an opening the last frame showed happens at the end of this one; one asked for after the
    // rows were drawn (a click) is shown in this frame first
    let (due, mut waiting) = match pending {
        Some(p) if p.shown => (Some(p), None),
        other => (None, other),
    };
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
    if keys.enter && !shown.is_empty() {
        waiting = Some(Pending { path: recent[shown[selected]].clone(), link_media: false, shown: false });
    }

    let top = field.max.y + 14.0;
    if shown.is_empty() {
        ui.painter().text(pos2(list.min.x + 32.0, top + 20.0), Align2::LEFT_CENTER, crate::i18n::t("No matching project"), Tokens::ui(13.0), t.text_dim);
    }
    let opening = due.as_ref().or(waiting.as_ref()).map(|p| p.path.clone());
    let area = Rect::from_min_max(pos2(list.min.x + 16.0, top), pos2(list.max.x - 16.0, list.max.y - 200.0));
    let picked = rows::show(app, ui, area, recent, &shown, selected, opening.as_deref());
    selected = picked.selected;
    let mut clicked = picked.open.map(|path| Pending { path, link_media: false, shown: false });
    if let Some(&i) = shown.get(selected) {
        let row = rows::row_id(i).accesskit_id();
        ctx.accesskit_node_builder(field_id(), |node| node.set_active_descendant(row));
    }
    let mut action = None;
    if let Some(&i) = shown.get(selected) {
        let pane = Rect::from_min_max(pos2(list.max.x, rect.min.y), rect.max);
        let state = row_state(app, &recent[i], opening.as_deref());
        action = detail::show(app, ui, pane, &recent[i], state);
    }
    // after the detail pane, so Tab goes from the list to Open first
    first_run::actions(app, ui, Rect::from_min_max(pos2(list.min.x, list.max.y - 196.0), list.max));
    if let Some(pin) = picked.pin {
        toggle_pin(app, &pin);
    }
    match action {
        Some(detail::Action::Open(path)) => clicked = clicked.or(Some(Pending { path, link_media: false, shown: false })),
        Some(detail::Action::LocateMedia(path)) => clicked = Some(Pending { path, link_media: true, shown: false }),
        Some(detail::Action::LocateProject(path)) => locate_project(app, &ctx, path),
        Some(detail::Action::Forget(path)) => forget(app, &path),
        Some(detail::Action::RecoveryVersions(path)) => {
            if let Err(e) = crate::panels::recovery_versions::open_for(app, Some(&path)) {
                app.ui.status = e;
            }
        }
        None => {}
    }
    // what was drawn as opening opens next frame; a click is drawn first
    let next = if due.is_some() { None } else { waiting.map(|p| Pending { shown: true, ..p }).or(clicked) };
    if next.is_some() {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| {
        d.insert_temp(filter_id(), filter);
        d.insert_temp(keys::committed_id(), committed);
        d.insert_temp(selected_id(), selected);
        match next {
            Some(p) => {
                d.insert_temp(pending_id(), p);
            }
            None => d.remove::<Pending>(pending_id()),
        }
    });
    if let Some(p) = due {
        if p.link_media {
            locate_media(app, &ctx, p.path);
        } else {
            open_recent(app, &ctx, p.path);
        }
    }
}

/// The filter field at the top of the list; it keeps the keyboard. Returns its frame.
fn filter_field(app: &mut FilmcraftApp, ui: &mut egui::Ui, list: Rect, filter: &mut String) -> Rect {
    let t = app.tokens;
    let field = Rect::from_min_size(pos2(list.min.x + 24.0, list.min.y + 84.0), vec2(list.width() - 48.0, 40.0));
    ui.painter().rect_filled(field, 10.0, t.field_bg);
    ui.painter().rect_stroke(field, 10.0, Stroke::new(1.0, palette::field_outline(&t)), StrokeKind::Inside);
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

/// Change the preferences; a failure to save them goes to the status line.
fn update_prefs(app: &mut FilmcraftApp, change: impl FnOnce(&mut filmcraft_engine::autosave::Preferences)) {
    let mut next = app.session.prefs.clone();
    change(&mut next);
    if let Err(e) = app.session.set_prefs(next) {
        app.ui.status = e.to_string();
    }
}

fn toggle_pin(app: &mut FilmcraftApp, path: &str) {
    update_prefs(app, |p| {
        p.toggle_pin(path);
    });
}

/// Remove from List: the project leaves Home's list (recent and pinned); its file stays.
fn forget(app: &mut FilmcraftApp, path: &str) {
    update_prefs(app, |p| p.forget_project(path));
    app.home_check.note_open(path, None);
}

/// Locate… for a project that cannot be opened: pick its file, forget the old place, open it.
fn locate_project(app: &mut FilmcraftApp, ctx: &egui::Context, old: String) {
    let ctx = ctx.clone();
    app.pick_ui(crate::native_dialogs::FileDialog::OpenProject, move |app, paths| {
        let Some(path) = paths.into_iter().next() else { return };
        if path != old {
            forget(app, &old);
        }
        open_recent(app, &ctx, path);
    });
}

fn open_recent(app: &mut FilmcraftApp, ctx: &egui::Context, path: String) {
    // unsaved changes: Save / Don't Save / Cancel first, asked over the project they were made in;
    // Home switches to Edit once the chosen project opens, and stays after Cancel
    if crate::panels::clip_dialogs::ask_before_open(app, &path).is_some() {
        if let Some(info) = app.ui.clip_dialog.as_mut().and_then(|d| d.info.as_object_mut()) {
            info.insert("editAfterOpen".into(), json!(true));
        }
        return;
    }
    match crate::menus::invoke(app, ctx, "file.open", json!({"path": path})) {
        Ok(_) => {
            app.home_check.note_open(&path, None);
            app.ui.mode = crate::state::Mode::Edit;
        }
        Err(e) => app.home_check.note_open(&path, Some(e)),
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
    use super::palette::{self, contrast};
    use super::{filtered, listed};
    use crate::theme::{ThemeKind, Tokens};
    use egui::Color32;

    #[test]
    fn the_filter_keeps_matching_projects_in_recent_order() {
        let recent = ["/a/Interview Pilot.fcproj", "/b/promo cut.fcproj", "/c/interview-64s.fcproj", "/d/インタビュー.fcproj"].map(String::from);
        assert_eq!(filtered(&recent, ""), vec![0, 1, 2, 3]);
        assert_eq!(filtered(&recent, "INTERVIEW"), vec![0, 2]);
        assert_eq!(filtered(&recent, "いんたびゅー"), vec![3], "hiragana finds katakana");
        assert_eq!(filtered(&recent, "ビュー"), vec![3]);
        assert!(filtered(&recent, "zzz").is_empty());
    }

    #[test]
    fn pinned_projects_come_first_and_are_not_listed_twice() {
        let recent = ["/r1.fcproj", "/p2.fcproj", "/r3.fcproj"].map(String::from);
        let pinned = ["/p2.fcproj", "/old.fcproj"].map(String::from);
        assert_eq!(listed(&recent, &pinned), ["/p2.fcproj", "/old.fcproj", "/r1.fcproj", "/r3.fcproj"]);
        assert_eq!(listed(&recent, &[]), recent);
        assert!(listed(&[], &[]).is_empty());
    }

    #[test]
    fn home_text_reads_and_its_outlines_stand_out_in_every_theme() {
        let mut low = Vec::new();
        for kind in [ThemeKind::Dark, ThemeKind::Medium, ThemeKind::Light] {
            let t = Tokens::for_kind(kind);
            let mut need = |ratio: f32, role: &str, fg: Color32, bg: Color32| {
                let got = contrast(fg, bg);
                if got < ratio {
                    low.push(format!("{kind:?}: {role} is {got:.2}:1, under {ratio}:1"));
                }
            };
            // the list column, its selected and hovered rows, the filter field, the detail pane
            let surfaces = [("list", t.panel_bg), ("selected row", t.row_selected), ("hovered row", t.hover), ("field", t.field_bg), ("detail", t.tl_ruler_bg)];
            for (surface, bg) in surfaces {
                for (role, fg) in [("name", t.tab_text_active), ("text", t.text), ("facts", t.text_dim)] {
                    need(palette::TEXT, &format!("{role} on {surface}"), fg, bg);
                }
            }
            for (role, fg, bg) in [
                ("Locate… link", palette::link(&t), t.tl_ruler_bg),
                ("key legend", palette::quiet(&t, t.tl_ruler_bg), t.tl_ruler_bg),
                ("source and handbook links", palette::quiet(&t, t.panel_bg), t.panel_bg),
                ("Open", Color32::WHITE, t.accent),
                ("hovered Open", Color32::WHITE, t.accent_hover),
            ] {
                need(palette::TEXT, role, fg, bg);
            }
            for (role, fg, bg) in [
                ("filter outline", palette::field_outline(&t), t.panel_bg),
                ("selection outline", t.playhead, t.row_selected),
                ("focus ring on the list", t.focus, t.panel_bg),
                ("focus ring on the detail", t.focus, t.tl_ruler_bg),
                ("warning mark on a row", palette::warning(&t, &palette::row_fills(&t)), t.panel_bg),
                ("warning mark on the hovered row", palette::warning(&t, &palette::row_fills(&t)), t.hover),
                ("warning mark on the selected row", palette::warning(&t, &palette::row_fills(&t)), t.row_selected),
                ("warning mark on the detail", palette::warning(&t, &[t.tl_ruler_bg]), t.tl_ruler_bg),
                ("secondary button and shape outlines", palette::button_outline(&t, t.tl_ruler_bg), t.tl_ruler_bg),
            ] {
                need(palette::OUTLINE, role, fg, bg);
            }
        }
        assert!(low.is_empty(), "{low:#?}");
    }
}
