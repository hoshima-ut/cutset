//! Home's keys: ↑↓ move the selection, Return opens, Escape clears the filter or goes back. While
//! an input method composes in the filter field (from its first pre-edit to its commit), every one
//! of them is the input method's: Home does not act on them, and drops a copy that reaches the app
//! so the field does not end the composition early.

use egui::{Key, Modifiers};

use crate::FilmcraftApp;

/// The keys Home acts on in this pass.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Keys {
    pub up: bool,
    pub down: bool,
    pub enter: bool,
    pub escape: bool,
}

fn composing_id() -> egui::Id {
    egui::Id::unique("home-filter-composing")
}

/// The filter's committed text (what the list follows while an input method composes).
pub(super) fn committed_id() -> egui::Id {
    egui::Id::unique("home-filter-committed")
}

/// Whether an input method is composing in `field`: its own record from the input method's events,
/// or the field's pre-edit text.
pub(super) fn composing(ctx: &egui::Context, field: egui::Id) -> bool {
    ctx.data(|d| d.get_temp::<bool>(composing_id())).unwrap_or(false) || egui::TextEdit::load_state(ctx, field).is_some_and(|s| s.preedit().is_some())
}

/// Note this pass's input method events; true when any arrived (its keys are the input method's).
fn note_ime(ctx: &egui::Context) -> bool {
    let before = ctx.data(|d| d.get_temp::<bool>(composing_id())).unwrap_or(false);
    let (seen, now) = ctx.input(|i| {
        i.events.iter().fold((false, before), |(seen, now), e| match e {
            egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => (true, !text.is_empty()),
            egui::Event::Ime(egui::ImeEvent::Commit(_)) => (true, false),
            egui::Event::Ime(_) => (true, now),
            _ => (seen, now),
        })
    });
    ctx.data_mut(|d| d.insert_temp(composing_id(), now));
    seen
}

/// Take Home's keys from this pass's input, unless the input method has them or something else
/// (a dialog, another focused control) has the keyboard.
pub(super) fn take(app: &FilmcraftApp, ctx: &egui::Context, field: egui::Id) -> Keys {
    let was_composing = composing(ctx, field);
    let ime = note_ime(ctx);
    let focus = ctx.memory(|m| m.focused());
    let ours = focus.is_none() || focus == Some(field);
    if !ours || app.dialog.is_some() || app.ui.clip_dialog.is_some() || app.ui.command_search.is_some() || app.ui.key_sheet.is_some() {
        return Keys::default();
    }
    let keys = ctx.input_mut(|i| Keys {
        up: i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp) > 0,
        down: i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown) > 0,
        enter: i.consume_key(Modifiers::NONE, Key::Enter),
        escape: i.consume_key(Modifiers::NONE, Key::Escape),
    });
    // while composing, a copy of these keys that reaches the app is dropped: acting on it would
    // open or move, and the field would end the composition early
    if was_composing || ime { Keys::default() } else { keys }
}
