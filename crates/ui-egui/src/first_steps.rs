//! The next-step strip of the first launches (#30): one line above the status bar that names the
//! four steps to a first cut (put media in, play, split, delete what is not wanted), each with the
//! key that runs it in the current keymap, and marks the one to do next. It moves on as the user
//! does each step, is shown on the first [`LAUNCHES_SHOWN`] launches only, and never again once
//! closed with its × or once every step is done. It is never a dialog or a series of popups.

use egui::{Rect, Sense, pos2, vec2};

use crate::FilmcraftApp;
use crate::theme::Tokens;

/// How many launches show the strip.
pub const LAUNCHES_SHOWN: u32 = 3;
/// The strip's height, taken from the bottom of the editor above the status bar.
pub const HEIGHT: f32 = 24.0;

/// Undoable commands that count as the split step.
const SPLIT_COMMANDS: &[&str] = &["sequence.addEdit", "sequence.addEditAllTracks", "timeline.razor"];
/// Undoable commands that count as deleting the part that is not wanted.
const DELETE_COMMANDS: &[&str] = &["edit.clear", "timeline.delete", "edit.rippleDelete", "sequence.lift", "sequence.extract"];

/// One step of the strip, in the order they are done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Place,
    Play,
    Split,
    Delete,
}

impl Step {
    pub const ALL: [Step; 4] = [Step::Place, Step::Play, Step::Split, Step::Delete];

    /// The action's name, translated.
    fn label(self) -> &'static str {
        match self {
            Step::Place => tl!("Import"),
            Step::Play => tl!("Play"),
            Step::Split => tl!("Split"),
            Step::Delete => tl!("Delete"),
        }
    }

    /// The command whose key the strip shows.
    fn command(self) -> &'static str {
        match self {
            Step::Place => "file.import",
            Step::Play => "playback.toggle",
            Step::Split => "sequence.addEdit",
            Step::Delete => "edit.clear",
        }
    }

    fn index(self) -> usize {
        Step::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// The strip's state for this run of the app. Steps once done stay done.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub shown: bool,
    done: [bool; 4],
}

impl State {
    /// The first step not done yet.
    pub fn current(&self) -> Option<Step> {
        Step::ALL.into_iter().find(|s| !self.done[s.index()])
    }
}

/// Whether a launch with these preferences (already counting it) shows the strip.
pub fn shows_on(general: &filmcraft_engine::settings::GeneralPrefs) -> bool {
    !general.first_steps_closed && (1..=LAUNCHES_SHOWN).contains(&general.first_steps_launches)
}

impl FilmcraftApp {
    /// Count this launch in the preferences and show the strip if it is one of the first
    /// [`LAUNCHES_SHOWN`] and the strip was never closed. Call once, when the app starts.
    pub fn count_launch(&mut self) {
        let mut next = self.session.prefs.clone();
        // counting stops past the launches that show the strip
        next.general.first_steps_launches = next.general.first_steps_launches.saturating_add(1).min(LAUNCHES_SHOWN + 1);
        self.ui.first_steps.shown = shows_on(&next.general);
        if next != self.session.prefs
            && let Err(e) = self.session.set_prefs(next)
        {
            log::warn!("could not save the launch count: {e}");
        }
    }
}

/// Close the strip for good (its ×, or every step done).
fn close(app: &mut FilmcraftApp) {
    app.ui.first_steps.shown = false;
    let mut next = app.session.prefs.clone();
    next.general.first_steps_closed = true;
    if let Err(e) = app.session.set_prefs(next) {
        log::warn!("could not save that the next-step strip was closed: {e}");
    }
}

/// Mark the steps the user has done since the last frame; closes the strip once all are.
pub(crate) fn follow(app: &mut FilmcraftApp) {
    if !app.ui.first_steps.shown {
        return;
    }
    let placed = app.session.active_sequence().is_some_and(|s| s.all_tracks().any(|t| !t.items.is_empty()));
    let ran = |ids: &[&str]| app.session.history.undo.iter().any(|h| h.2.as_deref().is_some_and(|id| ids.contains(&id)));
    let now = [placed, app.playback.playing, ran(SPLIT_COMMANDS), ran(DELETE_COMMANDS)];
    let state = &mut app.ui.first_steps;
    state.done = std::array::from_fn(|i| state.done[i] || now[i]);
    if state.current().is_none() {
        close(app);
    }
}

/// The step's name and its key in the current keymap (the name alone when it has no key).
fn step_text(app: &FilmcraftApp, step: Step) -> String {
    match app.session.shortcuts.primary(step.command()) {
        Some(keys) => format!("{}  {}", step.label(), crate::menus::shortcut_text(&keys)),
        None => step.label().to_owned(),
    }
}

/// Draw the strip in `rect`: the steps left to right, done ones struck through, the next one on
/// a filled chip, and the × at the right end.
pub(crate) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let Some(current) = app.ui.first_steps.current() else { return };
    let t = app.tokens;
    ui.painter().rect_filled(rect, 0.0, t.panel_bg);
    ui.painter().line_segment([rect.left_top(), rect.right_top()], egui::Stroke::new(1.0, t.separator));
    let font = Tokens::ui(12.0);
    let mut x = rect.min.x + 12.0;
    for step in Step::ALL {
        let text = step_text(app, step);
        let done = app.ui.first_steps.done[step.index()];
        let is_current = step == current;
        let color = if is_current {
            t.text
        } else if done {
            t.text_faint
        } else {
            t.text_dim
        };
        let galley = ui.painter().layout_no_wrap(text.clone(), font.clone(), color);
        let chip = Rect::from_min_size(pos2(x, rect.center().y - 9.0), vec2(galley.size().x + 16.0, 18.0));
        if is_current {
            ui.painter().rect_filled(chip, 9.0, t.pressed);
            ui.painter().rect_stroke(chip, 9.0, egui::Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
        }
        let at = pos2(chip.min.x + 8.0, rect.center().y - galley.size().y / 2.0);
        if done {
            let y = rect.center().y;
            ui.painter().line_segment([pos2(at.x, y), pos2(at.x + galley.size().x, y)], egui::Stroke::new(1.0, t.text_faint));
        }
        ui.painter().galley(at, galley, color);
        app.auto.add(&format!("firstSteps.step.{}", step.index()), chip, &text);
        if is_current {
            announce(ui, chip, &text);
            app.auto.add("firstSteps.current", chip, &text);
        }
        x = chip.max.x + 6.0;
        if step != Step::Delete {
            let g = ui.painter().layout_no_wrap("›".to_owned(), font.clone(), t.text_faint);
            ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g.clone(), t.text_faint);
            x += g.size().x + 6.0;
        }
    }
    let label = tl!("Getting Started");
    let right = rect.max.x - 30.0;
    let width = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), t.text).size().x + 16.0;
    if right - width >= x {
        let link = Rect::from_min_size(pos2(right - width, rect.center().y - 9.0), vec2(width, 18.0));
        let resp = ui.interact(link, egui::Id::unique("first-steps-manual"), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        app.auto.add_response("firstSteps.gettingStarted", &resp, label);
        if resp.hovered() {
            ui.painter().rect_filled(link, 4.0, t.hover);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(link, 4.0, egui::Stroke::new(1.5, t.focus), egui::StrokeKind::Inside);
        }
        ui.painter().text(link.center(), egui::Align2::CENTER_CENTER, label, font, t.text);
        if resp.clicked() {
            resp.request_focus();
            if let Err(error) = crate::menus::invoke(app, ui.ctx(), crate::menus::MANUAL_COMMAND, serde_json::json!({"gettingStarted": true})) {
                app.ui.status = error;
            }
        }
    }
    close_button(app, ui, rect);
}

/// The next step, for assistive technology: politely announced when it changes.
fn announce(ui: &mut egui::Ui, rect: Rect, text: &str) {
    let resp = ui.interact(rect, egui::Id::unique("first-steps-current"), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    if ui.ctx().has_accesskit_node(resp.id) {
        ui.ctx().accesskit_node_builder(resp.id, |node| node.set_live(egui::accesskit::Live::Polite));
    }
}

fn close_button(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let r = Rect::from_center_size(pos2(rect.max.x - 14.0, rect.center().y), vec2(18.0, 18.0));
    let label = tl!("Close");
    let resp = ui.interact(r, egui::Id::unique("first-steps-close"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add_response("firstSteps.close", &resp, label);
    if resp.hovered() {
        ui.painter().rect_filled(r, 4.0, t.hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(1.5, t.focus), egui::StrokeKind::Inside);
    }
    let c = if resp.hovered() { t.text } else { t.text_dim };
    crate::icons::paint(ui.painter(), r.shrink(5.0), crate::icons::Icon::Close, c);
    if resp.on_hover_text(label).clicked() {
        close(app);
    }
}
