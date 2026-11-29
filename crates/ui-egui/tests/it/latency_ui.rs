//! `perf.latency` (docs/architecture/editor-ux.md, 評価のしかた 3) on the headless app: a key that
//! steps the playhead gets a cue time and, once the Program monitor shows the new frame, a later
//! content time; a key that leaves the picture as it was gets no content time; reset forgets.

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use crate::support::{Drive, build, builder, demo_session, driver, start};
use filmcraft_ui_egui::FilmcraftApp;
use serde_json::{Value, json};

driver!(Driver);

impl Driver {
    fn demo() -> Self {
        let (tx, rx) = channel();
        let app = FilmcraftApp::new(demo_session()).with_control(rx);
        start(Driver { harness: build(builder().with_step_dt(1.0 / 60.0), app), tx })
    }

    /// Run frames until the report satisfies `done`, for at most two minutes.
    fn report_until(&mut self, what: &str, done: impl Fn(&Value) -> bool) -> Value {
        let t0 = Instant::now();
        loop {
            let r = self.harness.state().latency.report();
            if done(&r) {
                return r;
            }
            assert!(t0.elapsed() < Duration::from_secs(120), "timed out waiting for {what}: {r}");
            std::thread::sleep(Duration::from_millis(5));
            self.frames(1);
        }
    }
}

#[test]
fn a_step_is_timed_to_its_cue_and_to_its_picture() {
    let mut d = Driver::demo();
    d.exec("playhead.set", json!({"frame": 30}));
    d.report_until("the monitor at rest", |_| true);
    for _ in 0..100 {
        d.frames(1);
        std::thread::sleep(Duration::from_millis(5));
    }
    // Under a loaded machine the first decode of a frame can pass the recorder's content deadline
    // (wall time); step back and forth until a step is shown in time, so the test checks the
    // relation, not the machine's speed.
    let mut r = Value::Null;
    for attempt in 0..6 {
        d.ok("perf.latency", json!({"reset": true, "label": "step"}));
        d.ok("ui.key", json!({"key": if attempt % 2 == 0 { "Right" } else { "Left" }}));
        r = d.report_until("the stepped frame to be shown or given up", |r| {
            r["content"]["count"].as_u64() >= Some(1) || r["timedOut"].as_u64() >= Some(1) || r["unchanged"].as_u64() >= Some(1)
        });
        if r["content"]["count"].as_u64() >= Some(1) {
            break;
        }
    }
    assert!(r["content"]["count"].as_u64() >= Some(1), "a step got its picture in one of the tries: {r}");
    assert_eq!(r["label"], json!("step"));
    let (cue, content) = (r["byKind"]["key"]["cue"]["ms"]["p50"].as_f64().unwrap(), r["byKind"]["key"]["content"]["ms"]["p50"].as_f64().unwrap());
    assert!(cue > 0.0 && content >= cue, "the picture comes with or after the cue: {r}");
    assert!(r["cue"]["refreshes"]["p99"].as_u64() >= Some(1), "{r}");

    // reading with reset returns what was recorded, then clears it
    let read = d.ok("perf.latency", json!({"reset": true}));
    assert_eq!(read["samples"], r["samples"]);
    let after = d.ok("perf.latency", json!({}));
    assert_eq!(after["samples"], json!(0), "{after}");
    assert!(d.ok("perf.stats", json!({}))["latency"].is_object());
    assert!(!d.call("perf.latency", json!({"reset": "yes"}))["ok"].as_bool().unwrap_or(true), "a bad `reset` is refused");
}

/// A key that changes nothing the Program monitor shows is not waited on as a picture.
#[test]
fn a_key_that_keeps_the_picture_has_no_content_time() {
    let mut d = Driver::demo();
    d.exec("playhead.set", json!({"frame": 30}));
    for _ in 0..100 {
        d.frames(1);
        std::thread::sleep(Duration::from_millis(5));
    }
    d.ok("perf.latency", json!({"reset": true}));
    // the Timeline's zoom in key: the view changes, the picture due does not
    d.ok("ui.key", json!({"key": "="}));
    let r = d.report_until("the key to be counted as unchanged", |r| r["unchanged"].as_u64() >= Some(1) && r["waiting"] == json!(0));
    assert!(r["cue"]["count"].as_u64() >= Some(1) && r["content"]["count"] == json!(0), "{r}");
}

/// A playhead drag on the ruler: every move of the drag is an input of its own.
#[test]
fn every_move_of_a_drag_is_timed() {
    let mut d = Driver::demo();
    let r = d.element("timeline.ruler").expect("the ruler");
    let y = r[1] + r[3] / 2.0;
    d.ok("perf.latency", json!({"reset": true}));
    let steps = 12;
    d.ok("ui.drag", json!({"from": {"x": r[0] + r[2] * 0.2, "y": y}, "to": {"x": r[0] + r[2] * 0.8, "y": y}, "steps": steps}));
    let r = d.report_until("the drag's inputs to finish", |r| r["waiting"] == json!(0));
    assert!(r["byKind"]["pointer"]["cue"]["count"].as_u64() > Some(steps / 2), "the press and the moves: {r}");
}
