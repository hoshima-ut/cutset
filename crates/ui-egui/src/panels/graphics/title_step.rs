//! Tab / Shift+Tab while text is edited on the Program monitor (#45): the edit ends, and the next
//! or previous text layer on the timeline, in time order on any track, is edited with its whole
//! text selected, so typing replaces it. The playhead goes to that clip when it is not already
//! in it. Moving, selecting and the playhead go through the same commands the Text panel's
//! Graphics tab runs; each layer's typing is its own undo step (`graphics.setText` merges only
//! the same layer's typing).

use super::layer_identity::current_layer_uid;
use super::overlay::end_edit;
use super::{FilmcraftApp, GfxEdit, json};
use crate::panels::text::{GraphicText, graphic_texts};

/// The text layer after (`forward`) or before the one at `(clip, layer)` in `order`; `None` at
/// either end, so Tab on the last title keeps editing it.
fn neighbour(order: &[GraphicText], clip: u64, layer: usize, forward: bool) -> Option<&GraphicText> {
    let at = order.iter().position(|g| g.clip.0 == clip && g.layer == layer)?;
    if forward { order.get(at + 1) } else { at.checked_sub(1).and_then(|i| order.get(i)) }
}

/// The text layers Tab visits: those on unlocked tracks, in timeline order.
fn editable_texts(app: &FilmcraftApp) -> Vec<GraphicText> {
    let Some(seq) = app.session.active_sequence() else { return Vec::new() };
    let unlocked = |g: &GraphicText| seq.find_item(g.clip).and_then(|(tid, _)| seq.track(tid)).is_some_and(|t| !t.locked);
    graphic_texts(seq, app.session.playhead()).into_iter().filter(unlocked).collect()
}

/// End the edit of the current text and edit the next (`forward`) or previous one, its text
/// selected. Nothing changes when there is none in that direction.
pub(super) fn step(app: &mut FilmcraftApp, ui: &egui::Ui, forward: bool) {
    // the key is this edit's: nothing else (focus moves, shortcuts) sees it
    ui.input_mut(|i| {
        let _ = i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) || i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab);
    });
    let Some(ed) = app.ui.gfx_edit.clone() else { return };
    let order = editable_texts(app);
    let Some(next) = neighbour(&order, ed.clip, ed.layer, forward).cloned() else { return };
    end_edit(app, ui);
    let ctx = ui.ctx().clone();
    let inside = app
        .session
        .active_sequence()
        .and_then(|q| q.find_item(next.clip))
        .is_some_and(|(_, it)| it.start <= app.session.playhead() && app.session.playhead() < it.end());
    let mut commands = Vec::new();
    if !inside {
        commands.push(("playhead.set", json!({"time": next.start.0})));
    }
    commands.push(("timeline.select", json!({"clips": [next.clip.0]})));
    commands.push(("graphics.selectLayer", json!({"clip": next.clip.0, "layers": [next.layer]})));
    for (id, params) in commands {
        if let Err(e) = crate::menus::invoke(app, &ctx, id, params) {
            app.ui.status = e;
            return;
        }
    }
    app.restart_ime_target();
    let uid = current_layer_uid(&app.session, next.clip.0, next.layer).unwrap_or(0);
    // the whole text selected, the caret at its end: typing replaces it
    app.ui.gfx_edit = Some(GfxEdit { clip: next.clip.0, layer: next.layer, caret: next.text.len(), anchor: 0, uid, fingerprint: 0 });
    app.ui.focused = crate::dock::PanelKind::Program;
    // read out where the edit went: the text, else the layer's name (#50)
    let said = if next.text.trim().is_empty() { next.name.clone().unwrap_or_default() } else { next.text.clone() };
    if !said.is_empty() {
        app.ui.announcement = Some((said, ui.input(|i| i.time)));
    }
}
