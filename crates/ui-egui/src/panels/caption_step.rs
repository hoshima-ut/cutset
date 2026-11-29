//! Tab / Shift+Tab in a caption's text in Properties (#45): the text typed so far is kept, and the
//! next or previous caption on the same caption track is selected, the playhead goes to its start
//! and its text field takes the keyboard with the whole text selected, so typing replaces it.
//! Each caption's text is its own `captions.setText` (one undo step). While the input method
//! composes, Tab is the input method's.

use serde_json::{Value, json};

/// The id of the `TextEdit` of `caption`'s text in Properties.
pub(crate) fn field_id(caption: u64) -> egui::Id {
    egui::Id::unique(("props-cap-text", caption)).with("te")
}

/// Where the caption field that takes the keyboard next is remembered between passes: the
/// field does not exist until Properties shows that caption.
fn pending_id() -> egui::Id {
    egui::Id::unique("props-cap-text-next")
}

/// Call before the caption's `TextEdit` (`field`) is added: when Tab moved here, the field takes
/// the keyboard with `text` selected.
pub(crate) fn take_focus(ui: &egui::Ui, caption: u64, field: egui::Id, text: &str) {
    if ui.data(|d| d.get_temp::<u64>(pending_id())) != Some(caption) {
        return;
    }
    ui.data_mut(|d| d.remove::<u64>(pending_id()));
    ui.memory_mut(|m| m.request_focus(field));
    let mut st = egui::text_edit::TextEditState::load(ui.ctx(), field).unwrap_or_default();
    let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()));
    st.cursor.set_char_range(Some(all));
    st.store(ui.ctx(), field);
}

/// Call before the caption's `TextEdit` (`field`) is added: Tab or Shift+Tab pressed in it, not
/// composing, is taken here (`Some(forward)`) so the field neither moves focus nor types it.
pub(crate) fn tab_pressed(ui: &egui::Ui, field: egui::Id) -> Option<bool> {
    if !ui.memory(|m| m.has_focus(field)) {
        return None;
    }
    let composing = egui::text_edit::TextEditState::load(ui.ctx(), field).is_some_and(|st| st.preedit().is_some());
    if composing {
        return None;
    }
    ui.input_mut(|i| {
        if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
            Some(true)
        } else if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab) {
            Some(false)
        } else {
            None
        }
    })
}

/// The commands that move from `caption` to its neighbour on `track` (by start time); the
/// neighbour's field takes the keyboard when Properties next shows it, and the neighbour's text,
/// to read out (#50). `None` at either end.
pub(crate) fn step(
    ui: &egui::Ui,
    track: &filmcraft_project::CaptionTrack,
    caption: filmcraft_project::ClipId,
    forward: bool,
) -> Option<(Vec<(String, Value)>, String)> {
    let mut order: Vec<&filmcraft_project::Caption> = track.captions.iter().collect();
    order.sort_by_key(|c| c.start);
    let at = order.iter().position(|c| c.id == caption)?;
    let next = if forward { order.get(at + 1) } else { at.checked_sub(1).and_then(|i| order.get(i)) }?;
    ui.data_mut(|d| d.insert_temp(pending_id(), next.id.0));
    let moves = vec![("captions.select".into(), json!({"captions": [next.id.0]})), ("playhead.set".into(), json!({"time": next.start.0}))];
    Some((moves, next.text.clone()))
}
