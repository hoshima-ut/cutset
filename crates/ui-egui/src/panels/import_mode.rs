//! Home (header "Import"): the next step, as fast as possible. With recent projects, the list on the
//! left keeps the last one selected, Return or a click opens it, ↑↓ move the selection and typing
//! filters it; while an input method composes, those keys are the input method's. Escape clears
//! the filter, then calls off an opening, then returns to the open project. Pinned projects come
//! first. With none, the empty timeline is the drop target and Import is one key away
//! (`first_run`). No explanatory copy: actions are named with their keys
//! (docs/architecture/editor-ux.md, Home).
//!
//! A project opens in the background (`home_open`): its row shows the progress while its file is
//! read and decoded on a worker, Home keeps answering, and Escape or Cancel calls the opening off;
//! the project is installed in the pass its read finishes. A project that cannot be found or read
//! says so on its row and offers Locate…, Recovery Versions… (when it has readable auto-saves) and
//! Remove from List instead of Open. A project open on another machine or in another running app
//! (its marker, `filmcraft_engine::project_marker`) says where on its row and offers Open as Copy
//! (Return) and Open Anyway instead of Open; the engine has no read-only mode to offer.

mod detail;
mod first_run;
pub(crate) mod home_import;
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
use crate::home_open::Then;

/// What a row can say about its project, besides its facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowState {
    Ready,
    Opening,
    /// The project file is not where the list remembers it.
    NotFound,
    /// The file is there but cannot be read or opened.
    Broken,
    /// Another process has it open (its marker is live).
    Elsewhere,
}

impl RowState {
    /// The short state word a row shows, if any.
    fn word(self) -> Option<&'static str> {
        match self {
            Self::Ready | Self::Elsewhere => None,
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
    // before the list: an opening asked for from a row that has since left it (Locate…) ends too
    follow_opening(app, ui.ctx());
    home_import::follow(app, ui.ctx());
    if app.ui.mode != crate::state::Mode::Import {
        return;
    }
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
    } else if app.home_check.elsewhere(path).is_some() {
        RowState::Elsewhere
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

/// "Open on edit-bay-2": where `path` is open, from its marker as last read.
pub(super) fn elsewhere_text(app: &FilmcraftApp, path: &str) -> Option<String> {
    app.home_check.elsewhere(path).map(|m| tlf!("Open on {machine}", machine = m.machine))
}

/// How a project is asked to open from Home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    /// Open, unless another process has it open: then its row offers the choices.
    Open,
    /// Open a copy beside it (`file.openAsCopy`).
    Copy,
    /// Open it although another process has it open.
    Anyway,
}

/// Start or follow the background media check of the listed projects; a finished result is
/// saved with the project's facts.
fn follow_check(app: &mut FilmcraftApp, ctx: &egui::Context, listed: &[String]) {
    let host = app.session.markers.host().cloned();
    app.home_check.ensure(listed, host.as_ref());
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
    if keys.escape && !committed.is_empty() {
        filter.clear();
        committed.clear();
    } else if keys.escape && app.home_open.cancel() {
        // the opening is called off; what was open stays open
    } else if keys.escape && project_open(app) {
        app.set_mode(crate::state::Mode::Edit);
    }
    let mut request: Option<(String, Then, Ask)> = None;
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
        // Return is the primary button: Open as Copy for a project open elsewhere
        let path = recent[shown[selected]].clone();
        let ask = if app.home_check.elsewhere(&path).is_some() { Ask::Copy } else { Ask::Open };
        request = Some((path, Then::Edit, ask));
    }

    let top = field.max.y + 14.0;
    if shown.is_empty() {
        ui.painter().text(pos2(list.min.x + 32.0, top + 20.0), Align2::LEFT_CENTER, crate::i18n::t("No matching project"), Tokens::ui(13.0), t.text_dim);
    }
    let opening = app.home_open.path().map(str::to_string);
    let area = Rect::from_min_max(pos2(list.min.x + 16.0, top), pos2(list.max.x - 16.0, list.max.y - first_run::ACTIONS_HEIGHT - 4.0));
    let picked = rows::show(app, ui, area, recent, &shown, selected, opening.as_deref());
    selected = picked.selected;
    if let Some(path) = picked.open {
        request = Some((path, Then::Edit, Ask::Open));
    }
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
    first_run::actions(app, ui, Rect::from_min_max(pos2(list.min.x, list.max.y - first_run::ACTIONS_HEIGHT), list.max));
    if let Some(pin) = picked.pin {
        toggle_pin(app, &pin);
    }
    match action {
        Some(detail::Action::Open(path)) => request = request.or(Some((path, Then::Edit, Ask::Open))),
        Some(detail::Action::OpenCopy(path)) => request = Some((path, Then::Edit, Ask::Copy)),
        Some(detail::Action::OpenAnyway(path)) => request = Some((path, Then::Edit, Ask::Anyway)),
        Some(detail::Action::LocateMedia(path)) => request = Some((path, Then::LinkMedia, Ask::Open)),
        Some(detail::Action::CancelOpen) => {
            app.home_open.cancel();
        }
        Some(detail::Action::LocateProject(path)) => locate_project(app, &ctx, path),
        Some(detail::Action::Forget(path)) => forget(app, &path),
        Some(detail::Action::RecoveryVersions(path)) => {
            if let Err(e) = crate::panels::recovery_versions::open_for(app, Some(&path)) {
                app.ui.status = e;
            }
        }
        None => {}
    }
    ctx.data_mut(|d| {
        d.insert_temp(filter_id(), filter);
        d.insert_temp(keys::committed_id(), committed);
        d.insert_temp(selected_id(), selected);
    });
    if let Some((path, then, ask)) = request {
        ask_open(app, &ctx, path, then, ask);
    }
}

/// Open `path` as asked. Its marker is read again first: a project another process has open is
/// not opened by a plain Open (a click); its row shows where and offers Open as Copy (Return) and
/// Open Anyway.
fn ask_open(app: &mut FilmcraftApp, ctx: &egui::Context, path: String, then: Then, ask: Ask) {
    let ask = if ask == Ask::Open {
        let now = filmcraft_engine::autosave::unix_now();
        let live = app.session.markers.host().and_then(|h| filmcraft_engine::project_marker::open_elsewhere(std::path::Path::new(&path), h, now));
        let found = live.is_some();
        app.home_check.note_elsewhere(&path, live);
        if found {
            return;
        }
        Ask::Open
    } else {
        ask
    };
    if ask != Ask::Copy {
        begin_open(app, ctx, path, then);
        return;
    }
    match app.session.execute("file.openAsCopy", json!({"path": path, "open": false})) {
        Ok(r) => {
            if let Some(copy) = r["path"].as_str() {
                begin_open(app, ctx, copy.to_string(), then);
            }
        }
        Err(e) => app.ui.status = e.to_string(),
    }
}

/// Take the opening's result once its file is read: open it, or mark the row as one that cannot
/// open. While it reads, Home is drawn again to follow its progress.
fn follow_opening(app: &mut FilmcraftApp, ctx: &egui::Context) {
    if let Some(done) = app.home_open.poll() {
        match done.result {
            Ok(prepared) => {
                app.session.stage_open(prepared);
                finish_open(app, ctx, done.path, done.then);
                // a staged project the open did not use (a question came first) is not kept
                if app.ui.clip_dialog.is_none() {
                    app.session.unstage_open();
                }
            }
            Err(e) => {
                app.ui.status = e.clone();
                app.home_check.note_open(&done.path, Some(e));
            }
        }
    }
    if app.home_open.path().is_some() {
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(CHECK_POLL_S));
    }
}

/// Start opening `path` in the background: unsaved changes are asked about first (the project
/// then opens once the answer lets it); the same project already opening is left to finish.
pub(crate) fn begin_open(app: &mut FilmcraftApp, ctx: &egui::Context, path: String, then: Then) {
    if app.home_open.path() == Some(path.as_str()) {
        return;
    }
    // unsaved changes: Save / Don't Save / Cancel first, asked over the project they were made in;
    // Home switches to Edit once the chosen project opens, and stays after Cancel
    if crate::panels::clip_dialogs::ask_before_open(app, &path).is_some() {
        app.home_open.cancel();
        if let Some(info) = app.ui.clip_dialog.as_mut().and_then(|d| d.info.as_object_mut()) {
            info.insert("editAfterOpen".into(), json!(true));
        }
        return;
    }
    app.home_open.start(app.session.services.clone(), &path, then);
    ctx.request_repaint();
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
        begin_open(app, &ctx, path, Then::Edit);
    });
}

/// Open the read project (`file.open` installs what was staged), then go to the editor, and for
/// Locate… under the missing media, Link Media. With unsaved changes to answer first, the project
/// opens as from the list, and asks for its missing media itself.
fn finish_open(app: &mut FilmcraftApp, ctx: &egui::Context, path: String, then: Then) {
    // unsaved changes still there were answered with Don't Save before the opening started
    // (`begin_open` asks first), so they are not asked about again
    let r = if app.session.is_dirty() {
        app.session.execute("file.open", json!({"path": path})).map_err(|e| e.to_string())
    } else {
        crate::menus::invoke(app, ctx, "file.open", json!({"path": path}))
    };
    match r {
        Ok(_) if app.ui.clip_dialog.is_some() => {}
        Ok(_) => {
            app.home_check.note_open(&path, None);
            app.ui.mode = crate::state::Mode::Edit;
            if then == Then::LinkMedia && app.session.path.as_deref() == Some(path.as_str()) {
                let _ = crate::menus::invoke(app, ctx, "media.linkMedia", json!({}));
            }
        }
        Err(e) => app.home_check.note_open(&path, Some(e)),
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
                ("opening progress outline on the list", palette::track_outline(&t, &[t.panel_bg, t.hover, t.row_selected, t.tl_ruler_bg]), t.row_selected),
                ("opening progress outline on the detail", palette::track_outline(&t, &[t.panel_bg, t.hover, t.row_selected, t.tl_ruler_bg]), t.tl_ruler_bg),
                ("opening progress fill", t.accent, t.control_well),
            ] {
                need(palette::OUTLINE, role, fg, bg);
            }
        }
        assert!(low.is_empty(), "{low:#?}");
    }
}
