//! #45: Tab / Shift+Tab while text is edited on the Program monitor go on to the next or previous
//! text on the timeline with its text selected, the playhead following; the input method keeps
//! Tab while it composes; each title's typing is one undo step. Tab in a caption's text in
//! Properties goes on to the next caption the same way.
//!
//! With `FILMCRAFT_UI_SHOTS=<dir>` the first test also saves the monitor before and after Tab.

use crate::support::{Drive, Launch, builder, demo_session, driver, save_shot, with_shots};
use filmcraft_project::{ClipId, ParamValue};
use filmcraft_time::Tick;
use serde_json::json;

driver!(Driver);

impl Driver {
    /// Two titles, created out of time order on the demo, and the earlier one being edited with
    /// the caret at its start. Returns (earlier, later).
    fn two_titles() -> (Self, u64, u64) {
        let mut d = Driver::open(demo_session(), with_shots(builder().with_step_dt(1.0 / 60.0)));
        let mut clips = Vec::new();
        for (sec, text) in [(6.0, "Closing credits"), (1.0, "Opening title")] {
            d.exec("playhead.set", json!({"seconds": sec}));
            clips.push(d.exec("graphics.newText", json!({"text": text, "seconds": 2}))["clip"].as_u64().expect("clip"));
        }
        let (later, earlier) = (clips[0], clips[1]);
        d.exec("playhead.set", json!({"seconds": 1.5}));
        d.ok("ui.set", json!({"gfxEdit": {"clip": earlier, "layer": 0, "caret": 0, "anchor": 0}}));
        d.frames(3);
        (d, earlier, later)
    }

    fn editing(&self) -> Option<u64> {
        self.harness.state().ui.gfx_edit.as_ref().map(|e| e.clip)
    }

    fn text(&self, clip: u64) -> String {
        let s = &self.harness.state().session;
        let it = s.active_sequence().expect("sequence").find_item(ClipId(clip)).expect("clip").1;
        let e = it.effects.iter().find(|e| e.param("text").is_some()).expect("a text layer");
        match e.param("text").map(|p| p.value_at(Tick::ZERO)) {
            Some(ParamValue::Text(t)) => t,
            other => panic!("no text: {other:?}"),
        }
    }

    fn clip_span(&self, clip: u64) -> (Tick, Tick) {
        let it = self.harness.state().session.active_sequence().expect("sequence").find_item(ClipId(clip)).expect("clip").1.clone();
        (it.start, it.end())
    }

    fn undo_len(&mut self) -> usize {
        self.exec("history.list", json!({}))["undo"].as_array().map_or(0, Vec::len)
    }
}

#[test]
fn tab_edits_the_next_title_with_its_text_selected_and_the_playhead_follows() {
    let (mut d, earlier, later) = Driver::two_titles();
    save_shot(&mut d, 8, "title-tab-before.png");
    d.ok("ui.key", json!({"key": "Tab"}));
    d.frames(3);
    assert_eq!(d.editing(), Some(later), "Tab edits the later title");
    save_shot(&mut d, 8, "title-tab-after.png");
    let (start, end) = d.clip_span(later);
    let ph = d.harness.state().session.playhead();
    assert!(start <= ph && ph < end, "the playhead is in the title being edited");
    assert_eq!(d.harness.state().session.state.selection, vec![ClipId(later)], "the title's clip is selected");
    let ed = d.harness.state().ui.gfx_edit.clone().expect("editing");
    let len = d.text(later).len();
    assert_eq!((ed.caret.min(ed.anchor), ed.caret.max(ed.anchor)), (0, len), "its whole text is selected");
    d.ok("ui.type", json!({"text": "End"}));
    d.frames(2);
    assert_eq!(d.text(later), "End", "typing replaces the selected text");
    d.ok("ui.key", json!({"key": "Shift+Tab"}));
    d.frames(3);
    assert_eq!(d.editing(), Some(earlier), "Shift+Tab goes back");
    let (start, end) = d.clip_span(earlier);
    let ph = d.harness.state().session.playhead();
    assert!(start <= ph && ph < end, "the playhead goes back with it");
}

#[test]
fn tab_while_the_input_method_composes_stays_in_the_text() {
    let (mut d, earlier, _) = Driver::two_titles();
    let ph = d.harness.state().session.playhead();
    d.harness.input_mut().events.extend([
        egui::Event::Ime(egui::ImeEvent::Preedit { text: "にほ".into(), active_range_chars: None }),
        egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
    ]);
    d.frames(3);
    assert_eq!(d.editing(), Some(earlier), "the composing text keeps the keyboard");
    assert_eq!(d.harness.state().session.playhead(), ph, "the playhead stays");
}

#[test]
fn each_title_typed_after_tab_is_its_own_undo_step() {
    let (mut d, earlier, later) = Driver::two_titles();
    let (first, second) = (d.text(earlier), d.text(later));
    let before = d.undo_len();
    d.ok("ui.type", json!({"text": "AB"}));
    d.ok("ui.key", json!({"key": "Tab"}));
    d.frames(3);
    d.ok("ui.type", json!({"text": "CD"}));
    d.ok("ui.key", json!({"key": "Escape"}));
    d.frames(3);
    assert!(d.editing().is_none(), "Esc ends the edit");
    assert_eq!(d.undo_len(), before + 2, "one step per title");
    d.exec("edit.undo", json!({}));
    d.frames(2);
    assert_eq!(d.text(later), second, "one undo brings back the later title");
    assert_ne!(d.text(earlier), first, "and leaves the earlier title's typing");
    d.exec("edit.undo", json!({}));
    d.frames(2);
    assert_eq!(d.text(earlier), first);
}

#[test]
fn tab_in_a_captions_text_goes_on_to_the_next_caption() {
    let dir = std::env::temp_dir().join(format!("cutset-caption-tab-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let srt = dir.join("two.srt");
    std::fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,500\nFirst line\n\n2\n00:00:03,000 --> 00:00:04,000\nSecond line\n").expect("write srt");
    let mut d = Driver::open(demo_session(), builder());
    d.exec("captions.import", json!({"path": srt.to_string_lossy()}));
    let _ = std::fs::remove_dir_all(&dir);
    let caps = d.exec("captions.list", json!({}))["tracks"][0]["captions"].clone();
    let ids: Vec<u64> = caps.as_array().expect("captions").iter().filter_map(|c| c["id"].as_u64()).collect();
    d.ok("ui.panel.show", json!({"panel": "Properties"}));
    d.ok("ui.click", json!({"id": format!("timeline.caption.{}", ids[0])}));
    d.frames(3);
    d.ok("ui.click", json!({"id": "properties.caption.text"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "One"}));
    d.ok("ui.key", json!({"key": "Tab"}));
    d.frames(3);
    let s = &d.harness.state().session;
    assert_eq!(s.state.caption_selection, vec![ClipId(ids[1])], "the next caption is selected");
    let next = s.active_sequence().and_then(|q| q.find_caption(ClipId(ids[1]))).map(|(_, c)| c.start).expect("caption");
    assert_eq!(s.playhead(), next, "the playhead goes to its start");
    d.ok("ui.type", json!({"text": "Two"}));
    d.ok("ui.click", json!({"id": "timeline.ruler"}));
    d.frames(3);
    let texts: Vec<String> = d.exec("captions.list", json!({}))["tracks"][0]["captions"]
        .as_array()
        .expect("captions")
        .iter()
        .filter_map(|c| c["text"].as_str().map(str::to_string))
        .collect();
    assert_eq!(texts, ["One", "Two"], "the first is kept and typing replaced the second");
}
