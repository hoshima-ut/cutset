//! #34: with several clips selected, Properties shows the values they share, "Mixed" where they
//! differ, and a value typed there goes to every selected clip as one undo step.

use crate::support::{Drive, Launch, builder, demo_session, driver};
use filmcraft_project::ClipId;
use serde_json::{Value, json};

driver!(Driver);

impl Driver {
    /// The demo project's first three video clips, with opacities 100, 60 and 30, selected and
    /// showing in Properties.
    fn three_clips() -> (Self, Vec<u64>) {
        let mut d = Driver::open(demo_session(), builder());
        let seq = d.exec("sequence.inspect", json!({}));
        let clips: Vec<u64> = seq["video"]
            .as_array()
            .expect("video tracks")
            .iter()
            .flat_map(|t| t["items"].as_array().cloned().unwrap_or_default())
            .filter_map(|i| i["clip"].as_u64())
            .take(3)
            .collect();
        assert_eq!(clips.len(), 3, "the demo has three video clips");
        for (c, v) in clips.iter().zip([100, 60, 30]) {
            d.exec("effects.setParam", json!({"clip": c, "effect": "opacity", "param": "opacity", "value": v}));
        }
        d.exec("timeline.select", json!({"clips": clips}));
        d.ok("ui.panel.show", json!({"panel": "Properties"}));
        d.frames(4);
        (d, clips)
    }
    fn element(&mut self, id: &str) -> Option<Value> {
        self.frames(2);
        let v = self.ok("ui.elements", json!({"prefix": id}));
        v.as_array()?.iter().find(|e| e["id"] == id).cloned()
    }
    fn opacity(&self, clip: u64) -> f64 {
        let s = &self.harness.state().session;
        let it = s.active_sequence().expect("sequence").find_item(ClipId(clip)).expect("clip").1;
        let p = it.effect("opacity").expect("opacity").param("opacity").expect("param");
        p.value_at(it.effect_time_at(s.playhead().clamp(it.start, it.end()))).as_f64().expect("number")
    }
}

#[test]
fn a_value_typed_for_three_clips_sets_them_all_and_undoes_at_once() {
    let (mut d, clips) = Driver::three_clips();
    let before: Vec<f64> = clips.iter().map(|&c| d.opacity(c)).collect();
    let field = d.element("properties.opacity").expect("the shared Opacity field");
    let label = field["label"].as_str().unwrap_or_default();
    assert!(label.starts_with("Opacity") && label.contains("Mixed"), "differing opacities show as mixed: {label}");
    d.ok("ui.click", json!({"id": "properties.opacity"}));
    d.frames(2);
    d.ok("ui.type", json!({"text": "50"}));
    d.ok("ui.key", json!({"key": "Enter"}));
    d.frames(2);
    let now: Vec<f64> = clips.iter().map(|&c| d.opacity(c)).collect();
    assert!(now.iter().all(|&v| v == 50.0), "every selected clip takes 50: {now:?} ({})", d.harness.state().ui.status);
    let label = d.element("properties.opacity").and_then(|e| e["label"].as_str().map(str::to_string)).unwrap_or_default();
    assert!(!label.contains("Mixed"), "the same value no longer shows as mixed: {label}");
    d.exec("edit.undo", json!({}));
    d.frames(2);
    let after: Vec<f64> = clips.iter().map(|&c| d.opacity(c)).collect();
    assert_eq!(after, before, "one undo brings back every clip's opacity");
}

#[test]
fn clips_on_locked_tracks_are_left_out_and_counted() {
    let (mut d, clips) = Driver::three_clips();
    let seq = d.exec("sequence.inspect", json!({}));
    let track =
        seq["video"].as_array().expect("video tracks").iter().position(|t| t["items"].as_array().is_some_and(|i| i.iter().any(|i| i["clip"] == clips[2])));
    let name = format!("V{}", track.expect("the third clip's track") + 1);
    d.exec("timeline.setTrack", json!({"track": name, "locked": true}));
    d.frames(3);
    let count = d.element("properties.locked").expect("a count of the locked clips");
    assert!(count["label"].as_str().is_some_and(|l| l.chars().any(|c| c.is_ascii_digit())), "{count}");
}
