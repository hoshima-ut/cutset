//! The first minute (#30): a labelled Split button on the timeline that shows the current key of
//! Add Edit and cuts at the playhead, and a one-line next-step strip that the first three launches
//! show, that moves on as the user does each step and that stays away once closed.

use crate::support::{AppHarness, Drive, build, builder, demo_session, driver, start};
use filmcraft_engine::Session;
use filmcraft_ui_egui::FilmcraftApp;
use serde_json::json;

driver!(Driver);

impl Driver {
    /// The demo project, on the `launches`th launch of a user who closed the strip or not.
    fn launch(launches: u32, closed: bool) -> Self {
        let mut session = demo_session();
        session.prefs.general.first_steps_launches = launches - 1;
        session.prefs.general.first_steps_closed = closed;
        Self::launch_session(session)
    }

    fn launch_session(session: Session) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut app = FilmcraftApp::new(session).with_control(rx);
        app.count_launch();
        let harness: AppHarness = build(builder(), app);
        start(Driver { harness, tx })
    }

    fn clips(&mut self) -> usize {
        self.app().session.active_sequence().unwrap().all_tracks().map(|t| t.items.len()).sum()
    }

    fn label(&mut self, id: &str) -> String {
        let e = self.find_element(id).unwrap_or_else(|| panic!("no {id}"));
        e["label"].as_str().unwrap().to_string()
    }

    fn key_of(&mut self, command: &str) -> String {
        let keys = self.app().session.shortcuts.primary(command).expect("a key");
        filmcraft_ui_egui::menus::shortcut_text(&keys)
    }

    /// The strip's current step, as its label.
    fn step(&mut self) -> String {
        self.label("firstSteps.current")
    }
}

#[test]
fn the_split_button_cuts_the_clip_under_the_playhead_and_shows_the_current_key() {
    let mut d = Driver::launch(5, false);
    let tr = |d: &mut Driver, s: &str| d.app().ui.language.tr(s).to_owned();
    let split = tr(&mut d, "Split");
    let key = d.key_of("sequence.addEdit");
    let label = d.label("timeline.split");
    assert!(label.starts_with(&split), "the name starts with the visible label: {label}");
    assert!(label.contains(&key), "and shows the key: {label}");

    d.exec("shortcuts.set", json!({"command": "sequence.addEdit", "keys": "Cmd+Shift+X"}));
    d.frames(2);
    let rebound = d.key_of("sequence.addEdit");
    assert_ne!(rebound, key);
    assert!(d.label("timeline.split").contains(&rebound), "the label follows the keymap");

    d.exec("playhead.set", json!({"seconds": 1.0}));
    d.frames(2);
    let before = d.clips();
    d.click("timeline.split");
    d.frames(2);
    // the clip under the playhead and its linked audio each become two
    assert!(d.clips() > before, "the clips under the playhead were cut: {before} -> {}", d.clips());
}

#[test]
fn the_next_step_strip_shows_on_the_first_three_launches_only() {
    for launch in 1..=3 {
        let mut d = Driver::launch(launch, false);
        assert!(d.has("firstSteps.current"), "launch {launch} shows the strip");
        assert_eq!(d.app().session.prefs.general.first_steps_launches, launch, "the launch is counted");
    }
    let mut d = Driver::launch(4, false);
    assert!(!d.has("firstSteps.current"), "the fourth launch does not");
}

#[test]
fn the_strip_moves_on_after_a_split_and_stays_away_once_closed() {
    let mut d = Driver::launch(1, false);
    // the demo already has clips on its timeline, so the first step is playing
    let play = d.key_of("playback.toggle");
    assert!(d.step().contains(&play), "{}", d.step());
    d.ok("ui.key", json!({"key": "Space"}));
    d.frames(2);
    d.ok("ui.key", json!({"key": "Space"}));
    d.frames(2);
    let split = d.key_of("sequence.addEdit");
    assert!(d.step().contains(&split), "after playing: {}", d.step());

    d.exec("playhead.set", json!({"seconds": 1.0}));
    d.click("timeline.split");
    d.frames(2);
    let delete = d.key_of("edit.clear");
    let step = d.step();
    assert!(step.contains(&delete) && !step.contains(&split), "after the split: {step}");

    d.click("firstSteps.close");
    d.frames(2);
    assert!(!d.has("firstSteps.current"), "× closes it");
    assert!(d.app().session.prefs.general.first_steps_closed);
    let prefs = d.app().session.prefs.clone();
    let mut session = demo_session();
    session.prefs = prefs;
    let mut next = Driver::launch_session(session);
    assert!(!next.has("firstSteps.current"), "and the next launch does not show it again");
}
