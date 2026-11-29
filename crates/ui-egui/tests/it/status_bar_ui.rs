//! The status bar (#2295): its message is a label, so it can be selected and copied (painted text
//! could not), a click beside the text still dismisses a message, and a long message ends before
//! the running job's progress instead of running under it. With no message it shows the current
//! tool's modifier keys as chips (#43).

use std::sync::atomic::Ordering;

use crate::support::{Drive, builder, demo_session, driver, launch, save_shot, start, step, with_shots};
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_engine::Job;
use serde_json::json;

const MESSAGE: &str = "Could not open /media/day 2/A012C003.mov: unsupported codec";

driver! {
    Driver {
        /// Text the app put on the system clipboard.
        copied: Vec<String>,
    };
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            step(&mut self.harness, |_| {});
            let out = &self.harness.output().platform_output.commands;
            self.copied.extend(out.iter().filter_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None }));
        }
    }
}

impl Driver {
    fn new() -> Self {
        let (harness, tx) = launch(demo_session(), builder().with_step_dt(1.0 / 60.0));
        start(Driver { harness, tx, copied: Vec::new() })
    }
    /// The rect and label of the automation element `id`.
    fn element(&mut self, id: &str) -> (Rect, String) {
        let v = self.call("ui.elements", json!({"prefix": id}));
        let e = v["result"].as_array().unwrap().iter().find(|e| e["id"] == id).cloned().unwrap_or_else(|| panic!("no {id} in {v}"));
        let r: Vec<f32> = e["rect"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
        (Rect::from_min_size(pos2(r[0], r[1]), egui::vec2(r[2], r[3])), e["label"].as_str().unwrap().to_string())
    }
    fn press(&mut self, at: Pos2, pressed: bool) {
        self.harness.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        self.frames(1);
    }
    fn click(&mut self, at: Pos2) {
        self.harness.hover_at(at);
        self.frames(1);
        self.press(at, true);
        self.press(at, false);
        self.frames(2);
    }
    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.harness.hover_at(from);
        self.frames(1);
        self.press(from, true);
        for k in 1..=8 {
            self.harness.hover_at(from + (to - from) * (k as f32 / 8.0));
            self.frames(1);
        }
        self.press(to, false);
        self.frames(2);
    }
    /// Ctrl+C, as egui-winit reports it: a Copy event with Ctrl held, in one frame. (The harness
    /// runs a pass per queued event and keeps only the last one's output, so this goes straight
    /// into the frame's input.)
    fn ctrl_c(&mut self) {
        self.harness.input_mut().events.extend([Event::ModifiersChanged(Modifiers::COMMAND), Event::Copy]);
        self.frames(1);
        self.harness.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
        self.frames(1);
    }
    /// The rect of painted text starting with `prefix`.
    fn painted(&self, prefix: &str) -> Option<Rect> {
        self.harness.output().shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text().starts_with(prefix) => Some(t.visual_bounding_rect()),
            _ => None,
        })
    }
}

#[test]
fn a_status_message_can_be_selected_and_copied() {
    let mut d = Driver::new();
    // with clips selected too, Ctrl+C belongs to the selected text
    d.app().session.execute("edit.selectAll", json!({})).unwrap();
    assert!(!d.app().session.state.selection.is_empty());
    d.app().ui.status = MESSAGE.into();
    d.frames(2);
    // a widget with the message as its text: painted text was neither in the accessibility tree
    // nor an automation element
    assert!(d.harness.query_by_label(MESSAGE).is_some(), "the message is not a label");
    let (text, label) = d.element("status.text");
    assert_eq!(label, MESSAGE);
    // drag across it and copy
    d.copied.clear();
    d.drag(pos2(text.min.x + 1.0, text.center().y), pos2(text.max.x - 0.5, text.center().y));
    assert_eq!(d.app().ui.status, MESSAGE, "selecting the text dismissed it");
    d.ctrl_c();
    assert_eq!(d.copied, vec![MESSAGE.to_string()], "Ctrl+C did not copy the message");
    assert!(d.app().session.state.clipboard.is_empty(), "Ctrl+C copied the clips as well");
    assert_eq!(d.app().ui.status, MESSAGE, "copying the message replaced it");
}

/// Whether the status bar's chip for `key` (`shift`, `alt`, `command`) reads as selected, by its
/// spoken name.
fn chip_selected(d: &mut Driver, key: &str) -> bool {
    let (_, name) = d.element(&format!("status.key.{key}"));
    d.harness.query_by_label(&name).unwrap_or_else(|| panic!("no chip named {name}")).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

fn hold(d: &mut Driver, modifiers: Modifiers) {
    d.harness.input_mut().events.push(Event::ModifiersChanged(modifiers));
    d.frames(2);
}

/// With no message the bar names the tool and its modifier keys (#43): short chips in one line,
/// no sentence, each named for assistive technology.
#[test]
fn the_bar_shows_the_tools_modifier_keys_in_one_line() {
    let mut d = Driver::new();
    assert!(d.app().ui.status.is_empty());
    assert!(!d.has("status.text"), "no hint sentence");
    let (tool, name) = d.element("status.tool");
    assert_eq!(name, "Selection Tool");
    let keys: Vec<(Rect, String)> = ["shift", "alt", "command"].map(|k| d.element(&format!("status.key.{k}"))).into();
    for (rect, spoken) in &keys {
        assert!((rect.center().y - tool.center().y).abs() < 1.0 && rect.min.x > tool.max.x, "{spoken} is not on the tool's line after it");
        assert!(d.harness.query_by_label(spoken).is_some(), "{spoken} is not in the accessibility tree");
    }
    assert!(keys[0].1.starts_with("Shift"), "{}", keys[0].1);
    // another tool, other keys: the Razor's Shift cuts every track and nothing else changes it
    d.app().ui.tool = filmcraft_ui_egui::state::Tool::Razor;
    d.frames(2);
    assert!(d.element("status.key.shift").1.ends_with("All Tracks"));
    assert!(!d.has("status.key.alt") && !d.has("status.key.command"));
    // a tool no key changes shows its name alone
    d.app().ui.tool = filmcraft_ui_egui::state::Tool::Hand;
    d.frames(2);
    assert_eq!(d.element("status.tool").1, "Hand Tool");
    assert!(d.ids("status.key.").is_empty());
}

/// The tool's own key leads the line (#50): the key the current keymap has for it, as a cap
/// before the name, following a rebinding; a tool with no key shows its name alone.
#[test]
fn the_bar_leads_with_the_tools_key_from_the_keymap() {
    let (harness, tx) = launch(demo_session(), with_shots(builder().with_step_dt(1.0 / 60.0)));
    let mut d = start(Driver { harness, tx, copied: Vec::new() });
    save_shot(&mut d, 4, "status-bar-tool-key.png");
    let shown = |d: &Driver, id: &str| d.harness.state().session.shortcuts.primary(id).map(|k| filmcraft_ui_egui::menus::shortcut_text(&k));
    let (cap, key) = d.element("status.toolKey");
    let (name, _) = d.element("status.tool");
    assert_eq!(Some(key), shown(&d, "tool.selection"), "the Selection Tool's key");
    assert!((cap.center().y - name.center().y).abs() < 1.0 && cap.max.x <= name.min.x, "the key is on the name's line before it");
    d.app().session.execute("shortcuts.set", json!({"command": "tool.selection", "keys": "Alt+Q"})).unwrap();
    d.frames(2);
    let rebound = d.element("status.toolKey").1;
    assert_eq!(Some(rebound), shown(&d, "tool.selection"), "the cap follows the keymap");
    d.app().ui.tool = filmcraft_ui_egui::state::Tool::Rectangle;
    d.frames(2);
    assert!(d.has("status.tool") && !d.has("status.toolKey"), "a tool with no key shows no cap");
}

#[test]
fn holding_a_modifier_selects_its_chip_and_only_its_chip() {
    let mut d = Driver::new();
    assert_eq!((chip_selected(&mut d, "shift"), chip_selected(&mut d, "alt")), (false, false));
    hold(&mut d, Modifiers::SHIFT);
    assert_eq!((chip_selected(&mut d, "shift"), chip_selected(&mut d, "alt")), (true, false));
    hold(&mut d, Modifiers::ALT);
    assert_eq!((chip_selected(&mut d, "shift"), chip_selected(&mut d, "alt")), (false, true));
    hold(&mut d, Modifiers::NONE);
    assert!(!chip_selected(&mut d, "alt"));
}

/// A message takes the line and the chips come back when it is dismissed.
#[test]
fn a_message_takes_the_place_of_the_keys() {
    let mut d = Driver::new();
    d.app().ui.status = MESSAGE.into();
    d.frames(2);
    assert!(d.has("status.text") && !d.has("status.tool") && d.ids("status.key.").is_empty());
    d.app().ui.status.clear();
    d.frames(2);
    assert!(!d.has("status.text") && d.has("status.key.shift"));
}

#[test]
fn a_click_beside_the_text_dismisses_the_message() {
    let mut d = Driver::new();
    d.app().ui.status = MESSAGE.into();
    d.frames(2);
    let (text, _) = d.element("status.text");
    // on the text, a click places the selection and leaves the message
    d.click(text.center());
    assert_eq!(d.app().ui.status, MESSAGE);
    // beside it, it dismisses the message as before
    d.click(pos2(text.max.x + 200.0, text.center().y));
    assert!(d.app().ui.status.is_empty(), "{}", d.app().ui.status);
}

#[test]
fn a_long_message_ends_before_the_job_progress() {
    let mut d = Driver::new();
    let job = Job { id: 901, label: "Exporting".into(), progress: Default::default(), result: Default::default() };
    job.progress.total.store(1000, Ordering::Relaxed);
    job.progress.done.store(250, Ordering::Relaxed);
    d.app().session.jobs.push(job);
    let long = format!("Could not write {}", "/very/long/folder/name".repeat(40));
    d.app().ui.status = long.clone();
    d.frames(3);
    let (text, label) = d.element("status.text");
    assert_eq!(label, long, "agents read the whole message");
    let progress = d.painted("Exporting…").expect("the job's progress text");
    assert!(text.max.x <= progress.min.x, "the message {text:?} runs under the progress {progress:?}");
    // and the cancel button still takes its own click
    let (cancel, _) = d.element("status.job.cancel");
    d.click(cancel.center());
    let cancelled = d.app().session.jobs.iter().find(|j| j.id == 901).map(|j| j.progress.cancel.load(Ordering::Relaxed));
    assert_eq!(cancelled, Some(true));
}
