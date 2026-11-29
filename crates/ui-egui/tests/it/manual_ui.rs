//! Open the embedded manual through the real entry points, then return to the editor.

use std::sync::Arc;
use std::sync::mpsc::channel;

use crate::support::{Drive, build, builder, demo_session, driver, start};
use filmcraft_ui_egui::FilmcraftApp;
use filmcraft_ui_egui::state::Mode;
use serde_json::json;

driver!(Driver);

const HELP: &str = "help.filmcraftHelp";

impl Driver {
    fn new() -> Self {
        let (tx, rx) = channel();
        let mut app = FilmcraftApp::new(demo_session()).with_control(rx);
        app.count_launch();
        app.hooks.open_url = Some(Box::new(|url| panic!("opening the embedded manual requested {url}")));
        start(Self { harness: build(builder(), app), tx })
    }

    fn key(&mut self, key: &str) {
        self.ok("ui.key", json!({"key": key}));
        self.frames(3);
    }

    fn type_text(&mut self, text: &str) {
        self.ok("ui.type", json!({"text": text}));
        self.frames(3);
    }

    fn manual_title(&mut self) -> String {
        self.find_element("manual.page").expect("manual article")["label"].as_str().unwrap().to_owned()
    }

    fn focused(&self) -> Option<egui::Id> {
        self.harness.ctx.memory(|m| m.focused())
    }
}

#[test]
fn home_and_first_steps_open_the_intro_and_close_back_to_where_they_started() {
    let mut d = Driver::new();
    assert!(d.has("firstSteps.gettingStarted"));
    d.click("firstSteps.gettingStarted");
    assert!(d.manual_title().contains("はじめての動画編集"));
    d.key("Escape");
    assert!(!d.has("manual.search"));
    assert!(d.has("firstSteps.gettingStarted"));

    d.exec("mode.import", json!({}));
    d.frames(3);
    d.click("home.gettingStarted");
    assert!(d.manual_title().contains("はじめての動画編集"));
    d.click("manual.reference");
    assert!(d.manual_title().contains("機能リファレンス"));
    d.click("manual.close");
    assert_eq!(d.app().ui.mode, Mode::Import);
    assert_eq!(d.focused(), Some(egui::Id::unique(("home-action", HELP))));
    d.key("Enter");
    assert!(d.manual_title().contains("はじめての動画編集"), "Return activates the restored Home button");
}

#[test]
fn help_f1_command_search_and_key_sheet_open_the_same_reader() {
    let mut d = Driver::new();
    let menus = d.ok("ui.menu.list", json!({}));
    let item = menus.as_array().unwrap().iter().find(|m| m["id"] == HELP).expect("Help menu entry");
    assert_eq!(item["path"], json!(["Help"]));
    assert_eq!(item["shortcut"], "F1");
    d.menu(HELP);
    assert!(d.has("manual.search"));
    assert!(d.manual_title().contains("はじめての動画編集"));
    d.click("manual.reference");
    d.key("Escape");
    d.menu(HELP);
    assert!(d.manual_title().contains("機能リファレンス"), "Help resumes the article");
    d.key("Escape");

    d.exec("mode.import", json!({}));
    d.frames(3);
    d.key("F1");
    assert!(d.manual_title().contains("はじめての動画編集"), "F1 on Home opens the same guide as the Home button");
    d.click("manual.reference");
    d.key("F1");
    assert!(!d.has("manual.search"), "the same F1 closes the reader");
    assert_eq!(d.app().ui.mode, Mode::Import);
    d.exec("shortcuts.set", json!({"command": HELP, "keys": "F2"}));
    d.key("F2");
    assert!(d.manual_title().contains("はじめての動画編集"), "Home follows the remapped key");
    d.key("F1");
    assert!(d.has("manual.search"), "the old key no longer closes the reader");
    d.key("F2");
    assert!(!d.has("manual.search"), "the remapped key also closes the reader");

    d.exec("mode.edit", json!({}));
    d.frames(3);
    d.key("Cmd+Shift+P");
    d.type_text("User Manual");
    d.key("Cmd+Enter");
    assert!(d.has("manual.search"));
    assert!(!d.has("commandSearch.field"), "the reader owns the keyboard after a command search");
    d.key("Escape");

    d.key("Shift+/");
    d.type_text("User Manual");
    d.key("Enter");
    assert!(d.has("manual.search"));
}

#[test]
fn reader_keyboard_and_native_menu_inputs_preserve_the_project_and_restore_editor_focus() {
    let mut d = Driver::new();
    d.exec("playhead.set", json!({"seconds": 1.0}));
    d.exec("sequence.addEdit", json!({}));
    let sequence = d.exec("sequence.inspect", json!({}));
    let clip = sequence["video"][0]["items"][0]["clip"].as_u64().unwrap();
    d.exec("timeline.select", json!({"clips": [clip]}));
    d.ok("ui.panel.show", json!({"panel": "Project"}));
    d.frames(3);
    d.click("project.search");
    let focus = d.focused().expect("Project search has focus");
    let panel = d.app().ui.focused;
    let project = d.app().session.project.clone();
    let selection = d.app().session.state.selection.clone();
    assert!(!selection.is_empty());
    let playhead = d.app().session.playhead();
    let undo = d.app().session.undo_mark();
    assert!(d.app().session.history.can_undo());

    let (native, inbox) = channel();
    d.app().command_inbox = Some(inbox);
    native.send(HELP.to_owned()).unwrap();
    d.frames(3);
    assert!(d.has("manual.search"));
    d.type_text("字幕");
    assert!(d.has("manual.result.0"));
    d.key("Enter");
    assert!(d.has("manual.page"), "Return opens a manual search result");
    d.key("Cmd+F");
    d.type_text("トリム");
    assert!(d.has("manual.result.0"));
    d.key("Cmd+A");
    d.type_text("nosuchcutsetmanualpage");
    assert!(d.has("manual.noResults"));
    d.click("manual.noResults.reference");
    assert!(d.manual_title().contains("機能リファレンス"));
    d.key("Delete");
    d.key("Space");
    d.key("ArrowRight");
    d.key("Cmd+Z");
    native.send("edit.undo".to_owned()).unwrap();
    d.frames(3);
    d.harness.input_mut().events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: Some(egui::Key::Escape),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    d.frames(1);
    // A native command can arrive before the first editor pass restores the widget.
    native.send("edit.undo".to_owned()).unwrap();
    d.frames(3);

    assert!(!d.has("manual.search"));
    assert_eq!(d.focused(), Some(focus));
    assert_eq!(d.app().ui.focused, panel);
    assert_eq!(d.app().session.state.selection, selection);
    assert_eq!(d.app().session.playhead(), playhead);
    assert_eq!(d.app().session.undo_mark(), undo);
    assert!(Arc::ptr_eq(&d.app().session.project, &project));
}

#[test]
fn native_quit_while_reading_shows_the_unsaved_project_prompt() {
    let mut d = Driver::new();
    d.exec("playhead.set", json!({"seconds": 1.0}));
    d.exec("sequence.addEdit", json!({}));
    assert!(d.app().session.is_dirty());
    d.menu(HELP);
    assert!(d.has("manual.search"));

    let (native, inbox) = channel();
    d.app().command_inbox = Some(inbox);
    native.send("app.quit".into()).unwrap();
    d.frames(1);
    let root = egui::ViewportId::ROOT;
    assert!(d.harness.output().viewport_output.get(&root).is_some_and(|v| v.commands.contains(&egui::ViewportCommand::Close)));
    // A native window sends this event when it receives the close command.
    d.harness.input_mut().viewports.entry(root).or_default().events.push(egui::ViewportEvent::Close);
    d.frames(3);
    assert!(!d.has("manual.search"));
    assert!(d.has("quit.save") && d.has("quit.cancel"));
    d.click("quit.cancel");
    assert!(d.app().session.is_dirty());
}

#[test]
fn help_key_waits_for_ime_composition_and_does_not_take_typing() {
    let mut d = Driver::new();
    d.key("F1");
    d.harness.input_mut().events.push(egui::Event::Ime(egui::ImeEvent::Preedit { text: "じまく".into(), active_range_chars: None }));
    d.frames(2);
    d.key("F1");
    assert!(d.has("manual.search"), "the reader stays open during composition");
    d.harness.input_mut().events.push(egui::Event::Ime(egui::ImeEvent::Commit("字幕".into())));
    d.frames(3);
    assert!(d.has("manual.result.0"), "the IME result reaches the search");

    d.exec("shortcuts.set", json!({"command": HELP, "keys": "J"}));
    let search_focus = d.focused().expect("the search still has focus after composition");
    d.key("Cmd+A");
    d.key("J");
    assert_eq!(d.focused(), Some(search_focus), "the printable remap leaves focus in the search field");
    d.type_text("nosuchcutsetmanualpage");
    assert!(d.has("manual.noResults"), "typing still updates the query");
    d.click("manual.gettingStarted");
    d.key("J");
    assert!(!d.has("manual.search"), "the live remap closes the focused article");
}

#[test]
fn pinned_manual_keeps_the_editor_available_and_its_article_owns_navigation() {
    let mut d = Driver::new();
    d.exec("playhead.set", json!({"seconds": 1.0}));
    d.exec("sequence.addEdit", json!({}));
    d.exec("playhead.set", json!({"seconds": 0.5}));
    let undo = d.app().session.undo_mark();
    let playhead = d.app().session.playhead();
    d.key("F1");
    d.click("manual.pin");
    assert!(d.has("manual.search"));
    assert!(d.has("timeline.split"), "the editor stays on screen beside the docked reader");
    assert!(!d.has("manual.pin"));

    d.click("manual.goals");
    assert_eq!(d.app().ui.focused, filmcraft_ui_egui::dock::PanelKind::UserManual);
    d.key("ArrowRight");
    let (native, inbox) = channel();
    d.app().command_inbox = Some(inbox);
    for command in ["edit.undo", "sequence.addEdit"] {
        native.send(command.into()).unwrap();
        d.frames(3);
        assert_eq!(d.app().session.undo_mark(), undo, "{command} stays out of the editor while reading");
    }
    assert_eq!(d.app().session.playhead(), playhead, "the focused manual's navigation does not step the playhead");

    d.click("timeline.ruler");
    assert_eq!(d.app().ui.focused, filmcraft_ui_egui::dock::PanelKind::Timeline);
    assert!(d.has("manual.search"), "returning to the timeline leaves the docked article open");
    d.exec("playhead.set", json!({"seconds": 0.5}));
    native.send("sequence.addEdit".into()).unwrap();
    d.frames(3);
    assert_ne!(d.app().session.undo_mark(), undo, "native Add Edit works again in the timeline");
    d.key("F1");
    assert!(!d.has("manual.search"), "F1 closes the visible docked reader");
    assert!(d.has("timeline.split"));
}
