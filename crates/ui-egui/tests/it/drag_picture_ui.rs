//! #51: while a drag moves the playhead, the Program monitor's frame due is asked for in the pass
//! that moved it, not a pass later when the monitor draws again (the monitor draws before the
//! Timeline); once the drag lets go, the monitor shows the exact frame where it rests, never a
//! draft one.

use std::time::{Duration, Instant};

use crate::support::{Drive, Launch, builder, demo_session, driver};
use filmcraft_ui_egui::control::ControlRequest;
use filmcraft_ui_egui::frames::FrameKey;
use serde_json::{Value, json};

driver!(Driver);

impl Driver {
    fn tall() -> Self {
        Driver::open(demo_session(), builder().with_size(egui::vec2(1600.0, 1100.0)).with_step_dt(1.0 / 60.0))
    }

    /// The Program monitor's frame due now: the playhead's frame at the project's revision, with
    /// the target and size of the picture it shows.
    fn due(&mut self) -> Option<FrameKey> {
        let app = self.app();
        let shown = app.program_picture()?;
        let rate = app.session.active_sequence()?.settings.frame_rate;
        Some(FrameKey { frame: rate.frame_at(app.session.playhead()), revision: app.session.revision, ..shown })
    }

    /// Sends `ui.drag` and runs it a frame at a time. After every pass that changed the frame due,
    /// counts whether that frame was already asked for (ready, queued or running). Returns
    /// (passes that changed it, of them the ones asked for).
    fn drag_watching(&mut self, params: Value) -> (usize, usize) {
        let (req, reply) = ControlRequest::new("ui.drag", params);
        self.tx.send(req).expect("control channel");
        let (mut changed, mut asked) = (0, 0);
        let mut last = self.due();
        for _ in 0..600 {
            self.frames(1);
            let due = self.due();
            if due.is_some() && due != last {
                changed += 1;
                asked += due.is_some_and(|k| self.app().frames.is_asked(&k)) as usize;
            }
            last = due;
            if let Ok(v) = reply.try_recv() {
                assert_eq!(v["ok"], json!(true), "{v}");
                return (changed, asked);
            }
        }
        panic!("the drag was not answered");
    }

    /// Runs frames until the monitor shows the frame due (two minutes at most); returns it.
    fn settled(&mut self) -> FrameKey {
        let t0 = Instant::now();
        loop {
            self.frames(1);
            let due = self.due();
            if let Some(k) = due.filter(|k| self.app().program_picture() == Some(*k)) {
                return k;
            }
            assert!(t0.elapsed() < Duration::from_secs(120), "the monitor never showed the frame due: {due:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn a_playhead_drag_asks_for_each_position_in_the_pass_that_reaches_it() {
    let mut d = Driver::tall();
    d.settled();
    let r = d.element("timeline.ruler").expect("the ruler");
    let y = r[1] + r[3] / 2.0;
    let (changed, asked) = d.drag_watching(json!({"from": {"x": r[0] + r[2] * 0.2, "y": y}, "to": {"x": r[0] + r[2] * 0.8, "y": y}, "steps": 12}));
    assert!(changed > 6, "the drag moved the picture due on most passes: {changed}");
    assert_eq!(asked, changed, "every position was asked for in the pass that reached it");
    let rest = d.settled();
    assert!(!rest.draft, "the frame where the drag rests is the exact one: {rest:?}");
}
