//! The mouse buttons that control-channel input holds down, as the window system reports them to the runtime (#47).
//!
//! The runtime asks the window system which buttons are down and, in a frame with no button event, releases one that
//! egui holds but the system reports up: the window never received its release. Synthetic input from the control
//! channel never presses a real button, so on macOS the frame after a `ui.drag` press got that release and the drag
//! became a click. [`HoldingSystem`] wraps the platform's services and adds the buttons the app's synthetic queue
//! holds; the app's `raw_input_hook` keeps that set with [`follow`] and [`settle`].

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use craft_behavior::Monitor;
use craft_window::system::{HeldButtons, WindowSystem};
use egui::{Context, Id};

/// The bits of the buttons synthetic input holds, shared between the app's input hook and [`HoldingSystem`].
#[derive(Clone, Default)]
struct Held(Arc<AtomicU8>);

fn held_id() -> Id {
    Id::unique("cutset-control-held-buttons")
}

/// One bit per egui pointer button.
fn bit(button: egui::PointerButton) -> u8 {
    match button {
        egui::PointerButton::Primary => 1,
        egui::PointerButton::Secondary => 2,
        egui::PointerButton::Middle => 4,
        egui::PointerButton::Extra1 => 8,
        egui::PointerButton::Extra2 => 16,
    }
}

/// The window system's buttons for `bits`.
fn held_buttons(bits: u8) -> HeldButtons {
    [(1, HeldButtons::PRIMARY), (2, HeldButtons::SECONDARY), (4, HeldButtons::MIDDLE), (8, HeldButtons::EXTRA1), (16, HeldButtons::EXTRA2)]
        .into_iter()
        .filter(|(b, _)| bits & b != 0)
        .fold(HeldButtons::NONE, |mut all, (_, button)| {
            all.insert(button);
            all
        })
}

/// The platform's window services with the buttons control input holds added to those the system reports down.
pub struct HoldingSystem {
    inner: Arc<dyn WindowSystem>,
    held: Held,
}

/// Wraps `system` for `ctx`: the app's input hook on `ctx` tells it which buttons synthetic input holds.
pub fn holding(ctx: &Context, system: Arc<dyn WindowSystem>) -> Arc<dyn WindowSystem> {
    let held = ctx.data_mut(|data| data.get_temp_mut_or_default::<Held>(held_id()).clone());
    Arc::new(HoldingSystem { inner: system, held })
}

/// Follows the presses and releases of one synthetic step offered to the frame: the buttons it leaves down stay
/// held for the window system until a later step lets them go.
pub fn follow(ctx: &Context, step: &[egui::Event]) {
    let Some(held) = ctx.data(|data| data.get_temp::<Held>(held_id())) else { return };
    let mut bits = held.0.load(Ordering::Relaxed);
    for event in step {
        if let egui::Event::PointerButton { button, pressed, .. } = event {
            bits = if *pressed { bits | bit(*button) } else { bits & !bit(*button) };
        }
    }
    held.0.store(bits, Ordering::Relaxed);
}

/// With no synthetic input queued or in flight, nothing is held: a gesture that ended without its release must not
/// hide a real lost release from the runtime.
pub fn settle(ctx: &Context) {
    if let Some(held) = ctx.data(|data| data.get_temp::<Held>(held_id())) {
        held.0.store(0, Ordering::Relaxed);
    }
}

impl WindowSystem for HoldingSystem {
    fn desktop_pointer(&self) -> Option<[f32; 2]> {
        self.inner.desktop_pointer()
    }

    /// Where the platform does not tell, it still tells nothing.
    fn buttons_held(&self) -> Option<HeldButtons> {
        let synthetic = held_buttons(self.held.0.load(Ordering::Relaxed));
        self.inner.buttons_held().map(|mut held| {
            held.insert(synthetic);
            held
        })
    }

    fn discard_marked_text(&self) -> bool {
        self.inner.discard_marked_text()
    }

    fn command_held(&self) -> Option<bool> {
        self.inner.command_held()
    }

    fn warp_pointer(&self, to: [f32; 2]) -> bool {
        self.inner.warp_pointer(to)
    }

    fn monitors(&self) -> Vec<Monitor> {
        self.inner.monitors()
    }
}
