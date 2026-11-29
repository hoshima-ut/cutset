//! The Program monitor's frame due, asked for when the UI pass ends (#51).
//!
//! The monitor draws before the panels that move what it shows: the Timeline moves the playhead
//! and Effect Controls change a value after the monitor asked for its frame in the same pass. The
//! frame due at the end of a pass was therefore asked for only when the next pass drew the monitor,
//! and was shown a pass later still. Asking for it when the pass ends gives the frame workers the
//! time until the next pass, so a drag's picture is on screen one pass after the move, and the
//! request replaces the one the monitor made for the position the drag has already left.

use filmcraft_time::{FrameRate, Tick};

use crate::FilmcraftApp;
use crate::frames::{FrameKey, Target, scrub_keep};

/// What the paused Program monitor asked for on this pass: its key (target, size, draft flag) and
/// output scale.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProgramAsk {
    pub key: FrameKey,
    pub scale: f32,
}

/// The margin a paused monitor's request for `key` keeps ([`scrub_keep`]), given the frame it
/// asked for before (`before`) and whether a button is held.
pub(crate) fn keep_for(key: FrameKey, before: Option<FrameKey>, held: bool) -> Tick {
    let moved = before.filter(|b| b.target == key.target).map_or(0, |b| key.frame.saturating_sub(b.frame));
    scrub_keep(moved, held)
}

/// A paused monitor (`prefix`) asks for the frame on screen: a fast drag skips the pictures it
/// jumps over ([`keep_for`]). The Program monitor remembers what it asked for, for [`ask_due`].
pub(crate) fn ask_paused(app: &mut FilmcraftApp, ctx: &egui::Context, program: bool, prefix: &str, key: FrameKey, rate: FrameRate, scale: f32) {
    let held = ctx.input(|i| i.pointer.any_down());
    let before = app.monitor_asked.get(prefix).and_then(|a| a.back().copied());
    let project = app.session.project.clone();
    app.frames.request_scrub(key, rate.tick_of(key.frame), scale, &project, keep_for(key, before, held));
    if program {
        app.program_ask = Some(ProgramAsk { key, scale });
    }
}

/// The key the Program monitor will ask for on the next pass, if the pass moved the playhead or
/// changed the project after the monitor drew: `None` when it asked for that key already, while
/// playing, or for a picture that is not the active sequence's.
pub(crate) fn due_key(app: &FilmcraftApp, ask: ProgramAsk) -> Option<FrameKey> {
    if app.playback.playing {
        return None;
    }
    let seq = app.session.state.active_sequence?;
    let rate = app.session.active_sequence()?.settings.frame_rate;
    if !matches!(ask.key.target, Target::Sequence(s) | Target::SequencePlan(s, _) | Target::SequenceLive(s) if s == seq) {
        return None;
    }
    let key = FrameKey { frame: rate.frame_at(app.session.playhead()), revision: app.session.revision, ..ask.key };
    (key != ask.key).then_some(key)
}

/// At the end of an accepted pass: ask for the Program monitor's frame due now, if this pass
/// changed it after the monitor drew.
pub(crate) fn ask_due(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let Some(ask) = app.program_ask.take() else { return };
    let Some(key) = due_key(app, ask) else { return };
    let Some(rate) = app.session.active_sequence().map(|q| q.settings.frame_rate) else { return };
    let held = ctx.input(|i| i.pointer.any_down());
    let project = app.session.project.clone();
    app.frames.request_scrub(key, rate.tick_of(key.frame), ask.scale, &project, keep_for(key, Some(ask.key), held));
}
