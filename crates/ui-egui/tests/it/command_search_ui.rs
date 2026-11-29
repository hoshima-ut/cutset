//! The command search (Cmd+Shift+P, also Cmd+J), driven by the keyboard alone: open, type, choose,
//! run, close (`docs/architecture/editor-ux.md`, 命令を探す入口).

use std::sync::mpsc::channel;

use crate::support::{Drive, build, builder, demo_session, driver, start};
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_ui_egui::FilmcraftApp;
use filmcraft_ui_egui::dock::PanelKind;
use filmcraft_ui_egui::state::Tool;
use serde_json::json;

driver!(Driver);

impl Driver {
    fn new() -> Self {
        let (tx, rx) = channel();
        let harness = build(builder(), FilmcraftApp::new(demo_session()).with_control(rx));
        start(Driver { harness, tx })
    }

    fn key(&mut self, key: &str) {
        self.ok("ui.key", json!({"key": key}));
        self.frames(3);
    }

    fn type_text(&mut self, text: &str) {
        self.ok("ui.type", json!({"text": text}));
        self.frames(3);
    }

    fn app(&self) -> &FilmcraftApp {
        self.harness.state()
    }

    fn is_open(&self) -> bool {
        self.app().ui.command_search.is_some()
    }
}

#[test]
fn command_search_opens_with_its_key_runs_the_chosen_command_and_gives_focus_back() {
    let mut d = Driver::new();
    d.ok("ui.set", json!({"focused": "Project"}));
    d.frames(2);
    assert_eq!(d.app().ui.tool, Tool::Selection);
    d.key("Cmd+Shift+P");
    assert!(d.is_open(), "Cmd+Shift+P opens the command search");
    let _ = d.harness.get_by_role_and_label(Role::Dialog, "Find Command");
    d.type_text("razor");
    let _ = d.harness.get_by_role_and_label(Role::ListBox, "Commands");
    let _ = d.harness.get_by_role_and_label(Role::ListBoxOption, "Razor Tool");
    assert_eq!(d.app().ui.tool, Tool::Selection, "typing a name runs nothing");
    d.key("Enter");
    assert_eq!(d.app().ui.tool, Tool::Razor, "Return runs the command");
    assert!(!d.is_open(), "Return closes the search");
    assert_eq!(d.app().ui.focused, PanelKind::Project, "the panel that had focus keeps it");
    assert_eq!(d.app().session.prefs.general.recent_commands.first().map(String::as_str), Some("tool.razor"));
}

#[test]
fn the_alias_key_opens_it_on_the_recent_commands_and_escape_closes_it() {
    let mut d = Driver::new();
    // a command run from its key counts as recent too
    d.key("C");
    assert_eq!(d.app().ui.tool, Tool::Razor);
    d.key("V");
    assert_eq!(d.app().ui.tool, Tool::Selection);
    d.key("Cmd+J");
    assert!(d.is_open(), "Cmd+J opens the command search");
    let _ = d.harness.get_by_role_and_label(Role::ListBoxOption, "Selection Tool");
    let _ = d.harness.get_by_role_and_label(Role::ListBoxOption, "Razor Tool");
    // the newest is selected first; one down is the Razor Tool, and Cmd+Return keeps the search open
    d.key("ArrowDown");
    d.key("Cmd+Enter");
    assert_eq!(d.app().ui.tool, Tool::Razor);
    assert!(d.is_open(), "Cmd+Return runs the command and keeps the search open");
    d.key("Escape");
    assert!(!d.is_open(), "Escape closes the search");
    assert_eq!(d.app().ui.tool, Tool::Razor, "Escape runs nothing");
}

#[test]
fn a_command_that_cannot_run_shows_why_and_return_does_not_run_it() {
    let mut d = Driver::new();
    assert!(!d.app().session.history.can_redo());
    let project = d.app().session.project.clone();
    d.key("Cmd+Shift+P");
    d.type_text("Redo");
    let order = filmcraft_ui_egui::command_search::results(d.app());
    let at = order.iter().position(|it| it.id == "edit.redo").expect("Redo is listed");
    let redo = &order[at];
    assert_eq!(redo.unavailable.as_deref(), Some("nothing to redo"), "it says why it cannot run");
    assert!(at < 8, "its name typed in full lists it near the top ({at})");
    assert!(order[..at].iter().all(|it| it.unavailable.is_none()), "it comes after the ones that can");
    for _ in 0..at {
        d.key("ArrowDown");
    }
    let option = d.harness.get_by_role_and_label(Role::ListBoxOption, "Redo");
    assert!(option.accesskit_node().is_disabled(), "assistive technology hears it is unavailable");
    assert_eq!(option.accesskit_node().is_selected(), Some(true), "the arrows selected it ({at} rows down)");
    let before = d.app().session.prefs.general.recent_commands.clone();
    d.key("Enter");
    assert!(d.is_open(), "Return on an unavailable command leaves the search open");
    assert_eq!(d.app().session.prefs.general.recent_commands, before, "nothing ran");
    assert_eq!(*d.app().session.project, *project);
}

/// Cmd+Shift+P and Cmd+J reach the command search in the default keys and in the Premiere Pro
/// compatible ones, with any panel focused, on a Mac and where Ctrl is the command key.
#[test]
fn its_keys_are_free_in_the_default_and_premiere_key_sets() {
    use filmcraft_engine::shortcuts::{Chord, PREMIERE_PRESET, Platform};
    let mut shortcuts = FilmcraftApp::new(filmcraft_engine::Session::default()).session.shortcuts;
    for preset in [None, Some(PREMIERE_PRESET)] {
        if let Some(name) = preset {
            shortcuts.load_preset(name).expect("built-in preset");
        }
        for keys in ["Cmd+Shift+P", "Cmd+J"] {
            let chord = Chord::parse(keys).unwrap();
            for platform in [Platform::Mac, Platform::Windows] {
                for panel in PanelKind::ALL.into_iter().map(|p| Some(p.title())).chain([None]) {
                    let to = shortcuts.resolve(&chord, panel, platform).map(|b| b.command.as_str());
                    assert_eq!(to, Some("app.commandSearch"), "{preset:?} {keys} {platform:?} {panel:?}");
                }
            }
        }
    }
}

/// A command that needs one typed value asks for it inside the search (issue #29): choosing Set
/// Playhead opens a timecode field, Return runs the command with what was typed, and Escape goes
/// back to the list instead of closing.
#[test]
fn a_command_with_one_value_asks_for_it_in_the_search() {
    let mut d = Driver::new();
    let start = d.app().session.playhead();
    d.key("Cmd+Shift+P");
    d.type_text("Set Playhead");
    d.key("Enter");
    assert!(d.is_open(), "choosing it does not close the search");
    assert!(d.has("commandSearch.argument"), "it asks for the value");
    let _ = d.harness.get_by_role_and_label(Role::TextInput, "Timecode");
    assert_eq!(d.app().session.playhead(), start, "nothing ran yet");

    // Escape goes back to the list, with the query kept
    d.key("Escape");
    assert!(d.is_open() && !d.has("commandSearch.argument"), "back to the list");
    assert_eq!(d.app().ui.command_search.as_ref().map(|o| o.query.as_str()), Some("Set Playhead"));
    assert!(d.harness.query_all_by_role_and_label(Role::ListBoxOption, "Set Playhead").next().is_some(), "the list is back");

    // an empty value leaves the stage open and runs nothing
    d.key("Enter");
    d.key("Enter");
    assert!(d.has("commandSearch.argument"), "an empty value runs nothing");
    d.type_text("00:00:02:00");
    d.key("Enter");
    assert!(!d.is_open(), "Return runs it and closes");
    let now = d.app().session.playhead();
    let second = filmcraft_time::TICKS_PER_SECOND;
    assert!(now != start && (now.0 - 2 * second).abs() < second / 10, "the playhead went to the typed timecode: {now:?}");
    assert_eq!(d.app().session.prefs.general.recent_commands.first().map(String::as_str), Some("playhead.set"));
}

/// #29: Japanese input. While the IME composes, Return confirms the conversion and runs nothing;
/// the committed word then finds the command and the next Return runs it.
#[test]
fn return_while_the_ime_composes_runs_nothing_and_the_committed_word_finds_the_command() {
    let mut d = Driver::new();
    d.ok("ui.set", json!({"focused": "Timeline"}));
    d.frames(2);
    d.key("Cmd+Shift+P");
    assert!(d.is_open());
    let ime = |d: &mut Driver, e: egui::ImeEvent| {
        d.harness.input_mut().events.push(egui::Event::Ime(e));
        d.frames(1);
    };
    ime(&mut d, egui::ImeEvent::Preedit { text: "かっと".into(), active_range_chars: None });
    let recent_before = d.app().session.prefs.general.recent_commands.clone();
    // the Return that confirms the conversion reaches the app while the preedit is still there
    d.harness.input_mut().events.push(egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: Some(egui::Key::Enter),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    d.frames(1);
    assert!(d.is_open(), "Return during the conversion does not run or close anything");
    assert_eq!(d.app().session.prefs.general.recent_commands, recent_before, "nothing ran");
    ime(&mut d, egui::ImeEvent::Commit("カット".into()));
    d.frames(2);
    d.key("Enter");
    assert!(!d.is_open(), "the second Return runs the command and closes the search");
    assert_eq!(d.app().session.prefs.general.recent_commands.first().map(String::as_str), Some("sequence.addEdit"), "the committed カット found Add Edit");
}
