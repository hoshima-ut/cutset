//! #42: with nothing selected, Properties shows the active sequence's settings, changed in place
//! with the same `sequence.settings` the dialog runs, one undo step per change.

use crate::support::{Drive, Launch, builder, demo_session, driver};
use serde_json::{Value, json};

driver!(Driver);

impl Driver {
    fn nothing_selected() -> Self {
        let mut d = Driver::open(demo_session(), builder());
        d.exec("timeline.select", json!({"clips": []}));
        d.ok("ui.panel.show", json!({"panel": "Properties"}));
        d.frames(4);
        d
    }

    fn ids(&mut self, prefix: &str) -> Vec<String> {
        self.frames(2);
        let v = self.ok("ui.elements", json!({"prefix": prefix}));
        v.as_array().expect("elements").iter().filter_map(|e| e["id"].as_str().map(str::to_string)).collect()
    }

    fn settings(&mut self) -> Value {
        self.exec("sequence.settings", json!({}))["settings"].clone()
    }
}

#[test]
fn nothing_selected_shows_the_sequence_settings() {
    let mut d = Driver::nothing_selected();
    let shown = d.ids("properties.sequence.");
    for id in [
        "properties.sequence.width",
        "properties.sequence.height",
        "properties.sequence.orientation.portrait",
        "properties.sequence.fps",
        "properties.sequence.sampleRate",
    ] {
        assert!(shown.iter().any(|s| s == id), "{id} missing from Properties: {shown:?}");
    }
    let label = d.ok("ui.elements", json!({"prefix": "properties.sequence.width"}))[0]["label"].as_str().unwrap_or_default().to_string();
    assert!(label.starts_with("Width"), "the field is named by its label: {label}");
    // a clip selected: the clip's properties again
    let clip = d.exec("sequence.inspect", json!({}))["video"][0]["items"][0]["clip"].as_u64().expect("a clip");
    d.exec("timeline.select", json!({"clips": [clip]}));
    assert!(d.ids("properties.sequence.").is_empty(), "the sequence's settings give way to the clip's");
}

#[test]
fn turning_the_frame_portrait_is_sequence_settings_and_one_undo() {
    let mut d = Driver::nothing_selected();
    let before = d.settings();
    let (w, h) = (before["width"].as_u64().expect("width"), before["height"].as_u64().expect("height"));
    assert!(w > h, "the demo is landscape");
    let undo = d.exec("history.list", json!({}))["undo"].as_array().map_or(0, Vec::len);
    d.ok("ui.click", json!({"id": "properties.sequence.orientation.portrait"}));
    d.frames(3);
    let after = d.exec("sequence.inspect", json!({}));
    // the same change through the command the dialog runs
    let mut s = demo_session();
    s.execute("sequence.settings", json!({"width": h, "height": w, "scaleMotion": true})).expect("sequence.settings");
    let expected = s.execute("sequence.inspect", json!({})).expect("inspect");
    assert_eq!(after, expected, "the button changes what sequence.settings changes");
    assert_eq!(d.exec("history.list", json!({}))["undo"].as_array().map_or(0, Vec::len), undo + 1, "one undo step");
    d.exec("edit.undo", json!({}));
    d.frames(2);
    assert_eq!(d.settings(), before, "one undo brings the frame back");
}

#[test]
fn a_typed_width_changes_the_sequence() {
    let mut d = Driver::nothing_selected();
    let before = d.settings()["width"].as_u64().expect("width");
    d.ok("ui.click", json!({"id": "properties.sequence.width"}));
    d.frames(2);
    d.ok("ui.type", json!({"text": format!("{}", before / 2)}));
    d.ok("ui.key", json!({"key": "Enter"}));
    d.frames(3);
    let now = d.settings()["width"].as_u64().expect("width");
    assert!(now < before, "the typed width is the sequence's: {now} after {before} ({})", d.harness.state().ui.status);
}
