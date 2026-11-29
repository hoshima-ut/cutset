//! The selected project on Home's right: its last picture, large, then its name, the sequence and
//! playhead it was left at, missing media with Locate…, where it lives, and Open. A project that
//! cannot be opened shows its state word, with Locate…, Recovery Versions… (when it has readable
//! auto-saves; the primary button when the file is there but damaged) and Remove from List in
//! Open's place, and
//! assistive technology hears it at once (assertive); other changes are polite.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use super::RowState;
use crate::FilmcraftApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// What the pane was asked to do this pass.
pub(super) enum Action {
    Open(String),
    /// Open, then Link Media for the missing files.
    LocateMedia(String),
    /// Pick the project file where it is now.
    LocateProject(String),
    /// Remove from List.
    Forget(String),
    /// The project's recovery versions, to open one as a copy.
    RecoveryVersions(String),
    /// Call off the opening in flight.
    CancelOpen,
    /// Open a copy of a project open elsewhere.
    OpenCopy(String),
    /// Open a project although it is open elsewhere.
    OpenAnyway(String),
}

pub(super) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, path: &str, state: RowState) -> Option<Action> {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let x = rect.min.x + 64.0;
    let w = rect.width() - 128.0;
    let picture = picture(app, ui, rect, x, w, path);
    let name = super::display_name(path);
    let top = picture.max.y + 36.0;
    ui.painter().text(pos2(x, top), Align2::LEFT_CENTER, &name, Tokens::semibold(28.0), t.tab_text_active);
    let facts = crate::home_thumbs::facts(app, &ctx, path);
    let mut y = top + 34.0;
    let mut said = vec![name.clone()];
    let mut action = None;
    if state == RowState::Opening {
        let word = super::rows::opening_text(app);
        ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, &word, Tokens::semibold(14.0), t.text);
        super::rows::progress_bar(app, ui, Rect::from_min_size(pos2(x, y + 16.0), vec2(w.min(360.0), 4.0)), Some(egui::Id::unique("home-detail-progress")));
        said.push(word);
        y += 40.0;
    } else if let Some(text) = super::elsewhere_text(app, path).filter(|_| state == RowState::Elsewhere) {
        super::rows::lock_mark(ui.painter(), pos2(x + 7.0, y), t.text);
        ui.painter().text(pos2(x + 22.0, y), Align2::LEFT_CENTER, &text, Tokens::semibold(14.0), t.text);
        said.push(text);
        y += 30.0;
    } else if let Some(word) = state.word() {
        if state.cannot_open() {
            super::rows::warning(ui.painter(), pos2(x + 7.0, y), 14.0, super::palette::warning(&t, &[t.tl_ruler_bg]));
        }
        let at = if state.cannot_open() { x + 22.0 } else { x };
        ui.painter().text(pos2(at, y), Align2::LEFT_CENTER, crate::i18n::t(word), Tokens::semibold(14.0), t.text);
        said.push(crate::i18n::t(word).to_string());
        y += 30.0;
    } else if let Some(f) = facts.as_ref().filter(|f| !f.sequence.is_empty()) {
        let at = format!("{} · {}", f.sequence, f.playhead);
        ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, &at, Tokens::mono(13.0), t.text_dim);
        said.push(at);
        y += 26.0;
    }
    if let Some(n) = super::missing_media(app, &ctx, path).filter(|n| *n > 0 && state == RowState::Ready) {
        let missing = super::rows::missing_text(n);
        super::rows::warning(ui.painter(), pos2(x + 7.0, y), 14.0, super::palette::warning(&t, &[t.tl_ruler_bg]));
        ui.painter().text(pos2(x + 22.0, y), Align2::LEFT_CENTER, &missing, Tokens::semibold(14.0), t.text);
        said.push(missing);
        if locate_link(app, ui, pos2(x, y + 24.0)) {
            action = Some(Action::LocateMedia(path.to_string()));
        }
        y += 52.0;
    }
    let folder = super::folder_name(path);
    ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, &folder, Tokens::ui(13.0), t.text_dim);
    let live = if state.cannot_open() { egui::accesskit::Live::Assertive } else { egui::accesskit::Live::Polite };
    announce(ui, Rect::from_min_size(pos2(x, top - 16.0), vec2(w * 0.5, 32.0)), said.join(", "), live);
    let versions = state.cannot_open() && super::recovery_versions(app, &ctx, path) > 0;
    if let Some(pressed) = buttons(app, ui, pos2(picture.max.x, top), path, state, versions) {
        action = Some(pressed);
    }
    let legend = if state == RowState::Opening {
        format!("esc  {}", crate::i18n::t("Cancel"))
    } else if state == RowState::Elsewhere {
        format!("↑ ↓  {}    ↩  {}", crate::i18n::t("Select"), crate::i18n::t("Open as Copy"))
    } else {
        format!("↑ ↓  {}    ↩  {}", crate::i18n::t("Select"), crate::i18n::t("Open"))
    };
    ui.painter().text(pos2(x, rect.max.y - 32.0), Align2::LEFT_CENTER, legend, Tokens::ui(12.0), super::palette::quiet(&t, t.tl_ruler_bg));
    action
}

/// The actions beside the name, right-aligned to `right_top.x`, in Tab order: Open ↩, or for a
/// project that cannot open its next step as the primary button and the others under it. A
/// damaged file with readable versions leads with Recovery Versions… (the file is where it was,
/// so finding it again would not help); a missing file leads with Locate…. Remove from List last.
fn buttons(app: &mut FilmcraftApp, ui: &mut egui::Ui, right_top: egui::Pos2, path: &str, state: RowState, versions: bool) -> Option<Action> {
    let path = path.to_string();
    if state == RowState::Opening {
        return secondary(app, ui, pos2(right_top.x, right_top.y - 18.0), tl!("Cancel"), "home.cancelOpen").then_some(Action::CancelOpen);
    }
    if state == RowState::Elsewhere {
        // Return opens the copy; Open Anyway is a step away, never the default
        let mut action = button(app, ui, right_top, tl!("Open as Copy"), "home.openCopy", true).then(|| Action::OpenCopy(path.clone()));
        if secondary(app, ui, pos2(right_top.x, right_top.y + 40.0), tl!("Open Anyway"), "home.openAnyway") {
            action = Some(Action::OpenAnyway(path));
        }
        return action;
    }
    if !state.cannot_open() {
        // Return opens (or tries again)
        return button(app, ui, right_top, tl!("Open"), "home.open", true).then_some(Action::Open(path));
    }
    let locate = (tl!("Locate…"), "home.locateProject", Action::LocateProject(path.clone()));
    let recover = (tl!("Recovery Versions…"), "home.recoveryVersions", Action::RecoveryVersions(path.clone()));
    let forget = (tl!("Remove from List"), "home.forget", Action::Forget(path));
    let (primary, others) = match (state, versions) {
        (RowState::Broken, true) => (recover, vec![locate, forget]),
        (_, true) => (locate, vec![recover, forget]),
        _ => (locate, vec![forget]),
    };
    // neither shows the Return key, as Return tries to open again
    let mut action = button(app, ui, right_top, primary.0, primary.1, false).then_some(primary.2);
    for (i, (label, auto, pressed)) in others.into_iter().enumerate() {
        if secondary(app, ui, pos2(right_top.x, right_top.y + 40.0 + 44.0 * i as f32), label, auto) {
            action = Some(pressed);
        }
    }
    action
}

/// The project's last picture on black, as the Program monitor shows it, or an empty well.
fn picture(app: &FilmcraftApp, ui: &mut egui::Ui, rect: Rect, x: f32, w: f32, path: &str) -> Rect {
    let t = app.tokens;
    let picture = Rect::from_min_size(pos2(x, rect.min.y + 56.0), vec2(w, (w * 9.0 / 16.0).min(rect.height() * 0.55)));
    let picture = Rect::from_center_size(picture.center(), vec2(picture.height() * 16.0 / 9.0, picture.height()));
    let picture = Rect::from_min_size(pos2(x, picture.min.y), picture.size());
    if let Some(texture) = crate::home_thumbs::texture(app, ui.ctx(), path) {
        ui.painter().rect_filled(picture, 3.0, Color32::BLACK);
        let size = texture.size_vec2();
        let scale = (picture.width() / size.x).min(picture.height() / size.y);
        egui::Image::new(&texture).paint_at(ui, Rect::from_center_size(picture.center(), size * scale));
    } else {
        ui.painter().rect_filled(picture, 3.0, t.control_well);
        icons::paint(ui.painter(), Rect::from_center_size(picture.center(), vec2(40.0, 40.0)), Icon::Sequence, t.text_faint);
    }
    picture
}

/// What the detail pane says, for assistive technology, announced when it changes.
fn announce(ui: &mut egui::Ui, rect: Rect, text: String, live: egui::accesskit::Live) {
    let resp = ui.interact(rect, egui::Id::unique("home-detail"), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_live(live));
}

/// "Locate…" under the missing media: opens the project, then Link Media.
fn locate_link(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2) -> bool {
    let t = app.tokens;
    let label = crate::i18n::t("Locate…");
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::ui(13.0), super::palette::link(&t));
    let r = Rect::from_min_size(pos2(at.x, at.y - g.size().y / 2.0), g.size());
    let resp = ui.interact(r.expand(4.0), egui::Id::unique("home-locate"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, label));
    app.auto.add("home.locate", r, label);
    ui.painter().galley(r.min, g, super::palette::link(&t));
    if resp.hovered() || resp.has_focus() {
        ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, super::palette::link(&t)));
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r.expand(4.0), 4.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    resp.clicked()
}

/// The primary button (Open ↩, or Locate… for a project that cannot open), right-aligned to
/// `right_top.x` beside the name, with the Return key cap when `keycap`. True when pressed.
fn button(app: &mut FilmcraftApp, ui: &mut egui::Ui, right_top: egui::Pos2, label: &str, auto: &str, keycap: bool) -> bool {
    let t = app.tokens;
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::semibold(17.0), Color32::WHITE);
    let width = g.size().x + if keycap { 76.0 } else { 52.0 };
    let button = Rect::from_min_size(pos2(right_top.x - width, right_top.y - 24.0), vec2(width, 48.0));
    let resp = ui.interact(button, egui::Id::unique("home-primary"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add(auto, button, label);
    ui.painter().rect_filled(button, 24.0, if resp.hovered() { t.accent_hover } else { t.accent });
    if resp.has_focus() {
        ui.painter().rect_stroke(button.expand(3.0), 27.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    ui.painter().galley(pos2(button.min.x + 26.0, button.center().y - g.size().y / 2.0), g, Color32::WHITE);
    if keycap {
        let key = Rect::from_min_size(pos2(button.max.x - 42.0, button.center().y - 10.0), vec2(22.0, 20.0));
        ui.painter().rect_stroke(key, 5.0, Stroke::new(1.0, Color32::from_white_alpha(140)), StrokeKind::Inside);
        ui.painter().text(key.center(), Align2::CENTER_CENTER, "↩", Tokens::mono(12.0), Color32::WHITE);
    }
    resp.clicked()
}

/// An outlined button under the primary one (Recovery Versions…, Remove from List), right-aligned
/// to `right_top.x`; `auto` is its automation id. True when pressed.
fn secondary(app: &mut FilmcraftApp, ui: &mut egui::Ui, right_top: egui::Pos2, label: &str, auto: &str) -> bool {
    let t = app.tokens;
    let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::ui(14.0), t.text);
    let button = Rect::from_min_size(pos2(right_top.x - (g.size().x + 40.0), right_top.y), vec2(g.size().x + 40.0, 36.0));
    let resp = ui.interact(button, egui::Id::unique(("home-secondary", auto)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add(auto, button, label);
    if resp.hovered() {
        ui.painter().rect_filled(button, 18.0, t.hover);
    }
    ui.painter().rect_stroke(button, 18.0, Stroke::new(1.0, super::palette::button_outline(&t, t.tl_ruler_bg)), StrokeKind::Inside);
    if resp.has_focus() {
        ui.painter().rect_stroke(button.expand(3.0), 21.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    ui.painter().galley(pos2(button.min.x + 20.0, button.center().y - g.size().y / 2.0), g, t.text);
    resp.clicked()
}
