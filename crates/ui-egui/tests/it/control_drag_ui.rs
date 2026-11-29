//! #47: a control-channel `ui.drag` stays a drag in the live app.
//!
//! On macOS the window system tells the runtime which mouse buttons are down. A drag sent through
//! the control channel never presses the real button, so the runtime took the frame after the
//! press for a release the window never got and added one: the drag became a click at its start.
//! The headless harness reports no buttons at all, so it never saw this. Here the OS stand-in
//! reports every button up, as the real system does while an agent drags.

use std::sync::Arc;
use std::sync::mpsc::channel;

use crate::support::{Drive, builder, demo_session, driver, start};
use craft_window::system::{FakeSystem, HeldButtons};
use filmcraft_ui_egui::FilmcraftApp;
use serde_json::json;

driver!(Driver);

impl Driver {
    /// The demo project on a window system that reports no mouse button held.
    fn buttons_up() -> Self {
        let (tx, rx) = channel();
        let app = FilmcraftApp::new(demo_session()).with_control(rx);
        let system = Arc::new(FakeSystem::new());
        system.set_buttons_held(Some(HeldButtons::NONE));
        let harness = builder().with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
            filmcraft_ui_egui::framework::install_headless_with(&cc.egui_ctx, system);
            app
        });
        start(Driver { harness, tx })
    }

    /// Drags along the ruler from `a` to `b` (fractions of its width) and returns the playhead.
    fn drag_ruler(&mut self, a: f32, b: f32) -> i64 {
        let r = self.element("timeline.ruler").expect("the ruler");
        let y = r[1] + r[3] / 2.0;
        self.ok("ui.drag", json!({"from": {"x": r[0] + r[2] * a, "y": y}, "to": {"x": r[0] + r[2] * b, "y": y}, "steps": 12}));
        self.frames(3);
        self.harness.state().session.playhead().0
    }
}

/// Each drag leaves the playhead where it was dropped, not where it was pressed, and the button
/// it held is let go: the next drag drags too.
#[test]
fn a_control_drag_holds_the_button_on_a_system_that_reports_it_up() {
    let mut d = Driver::buttons_up();
    let right = d.drag_ruler(0.2, 0.6);
    let left = d.drag_ruler(0.6, 0.2);
    assert!(right > left, "the rightward drag ends right of the leftward one: {right} vs {left}");
    let again = d.drag_ruler(0.2, 0.6);
    assert!(again > left, "the button came up after the drag, so the next one drags: {again} vs {left}");
}
