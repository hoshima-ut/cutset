//! The key cheat sheet (Help ▸ Key Cheat Sheet, `?`), driven by the keyboard alone: it is built from
//! the live key set, filters by everyday words, runs a row, and closes (#49,
//! `docs/architecture/editor-ux.md`).

use std::sync::mpsc::channel;

use crate::support::{Drive, build, builder, demo_session, driver, start};
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_ui_egui::FilmcraftApp;
use filmcraft_ui_egui::dock::PanelKind;
use filmcraft_ui_egui::key_sheet::{self, DEFAULT_KEYS};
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
        self.app().ui.key_sheet.is_some()
    }

    /// The keys the open sheet shows for `command`, in canonical notation.
    fn keys_of(&self, command: &str) -> Option<Vec<String>> {
        let sections = key_sheet::sections(self.app(), "");
        sections.iter().flat_map(|s| &s.rows).find(|r| r.id == command).map(|r| r.chips.iter().map(|c| c.keys.clone()).collect())
    }

    fn listed(&self, query: &str) -> Vec<String> {
        key_sheet::sections(self.app(), query).into_iter().flat_map(|s| s.rows).map(|r| r.id).collect()
    }
}

/// A sheet row's spoken name: its keys, then `name` (the Tools panel's own button is just the name,
/// and the row's pencil starts with Change Key).
fn is_sheet_row(label: &str, name: &str) -> bool {
    label.ends_with(&format!(" {name}")) && !label.starts_with("Change Key")
}

#[test]
fn changing_a_key_changes_the_sheet() {
    let mut d = Driver::new();
    d.key(DEFAULT_KEYS);
    assert!(d.is_open(), "its key opens the sheet");
    let _ = d.harness.get_by_role_and_label(Role::Dialog, "Key Cheat Sheet");
    let before = d.keys_of("tool.razor").expect("the Razor Tool has a key in the default set");
    d.ok("engine.execute", json!({"command": "shortcuts.set", "params": {"command": "tool.razor", "keys": "Alt+Shift+R"}}));
    d.frames(2);
    let after = d.keys_of("tool.razor").expect("still listed");
    assert_ne!(after, before, "the sheet follows the changed key");
    assert!(after.iter().any(|k| k == "Alt+Shift+R"));
    // what assistive technology reads changes with it: the key, then the command
    let spoken = d.harness.query_all_by_role(Role::Button).filter_map(|n| n.accesskit_node().label()).find(|l| is_sheet_row(l, "Razor Tool"));
    let spoken = spoken.expect("the row is read out");
    assert!(spoken.starts_with(&filmcraft_ui_egui::menus::shortcut_text("Alt+Shift+R")), "{spoken}");
    // a command left without a key leaves the sheet
    d.ok("engine.execute", json!({"command": "shortcuts.clear", "params": {"command": "tool.razor"}}));
    d.frames(2);
    assert_eq!(d.keys_of("tool.razor"), None, "a command without a key is not listed");
}

#[test]
fn the_filter_finds_a_command_by_an_everyday_word() {
    let mut d = Driver::new();
    d.ok("ui.menu.invoke", json!({"command": "app.keyCheatSheet"}));
    d.frames(2);
    assert!(d.is_open(), "Help ▸ Key Cheat Sheet opens it");
    let all = d.listed("");
    d.type_text("カット");
    let query = d.app().ui.key_sheet.as_ref().map(|o| o.query.clone()).unwrap_or_default();
    let found = d.listed(&query);
    assert!(found.iter().any(|id| id == "sequence.addEdit"), "the word editors say finds Add Edit: {found:?}");
    assert!(found.len() < all.len(), "and narrows the sheet");
}

#[test]
fn return_runs_the_focused_row_and_gives_the_focus_back() {
    let mut d = Driver::new();
    d.ok("ui.set", json!({"focused": "Project"}));
    d.frames(2);
    d.key(DEFAULT_KEYS);
    d.type_text("razor");
    assert_eq!(d.app().ui.tool, Tool::Selection, "typing runs nothing");
    // ↓ moves egui's focus from the field onto the first row
    d.key("ArrowDown");
    let row = d.harness.query_all_by_role(Role::Button).find(|n| n.accesskit_node().label().is_some_and(|l| is_sheet_row(&l, "Razor Tool")));
    assert!(row.expect("the Razor Tool row").accesskit_node().is_focused(), "the row has the focus");
    d.key("Enter");
    assert_eq!(d.app().ui.tool, Tool::Razor, "Return runs the row");
    assert!(!d.is_open(), "and closes the sheet");
    assert_eq!(d.app().ui.focused, PanelKind::Project, "the panel that had focus keeps it");
}

#[test]
fn escape_or_its_own_key_closes_it() {
    let mut d = Driver::new();
    d.key(DEFAULT_KEYS);
    assert!(d.is_open());
    d.key("Escape");
    assert!(!d.is_open(), "Escape closes it");
    d.key(DEFAULT_KEYS);
    assert!(d.is_open());
    d.key(DEFAULT_KEYS);
    assert!(!d.is_open(), "its own key closes it again");
    assert_eq!(d.app().ui.tool, Tool::Selection, "closing runs nothing");
}

#[test]
fn the_pencil_opens_keyboard_shortcuts_on_that_command() {
    let mut d = Driver::new();
    d.key(DEFAULT_KEYS);
    d.type_text("razor");
    d.key("ArrowDown");
    d.key("Tab");
    d.key("Enter");
    assert!(!d.is_open(), "the sheet gives way to the dialog");
    assert_eq!(d.app().dialog, Some(filmcraft_ui_egui::Dialog::Shortcuts));
    assert_eq!(d.app().shortcut_editor.selected.as_deref(), Some("tool.razor"));
}

/// Its default key reaches the sheet in the default key set and in the Premiere Pro compatible one,
/// with any panel focused, on a Mac and where Ctrl is the command key.
#[test]
fn its_key_is_free_in_the_default_and_premiere_key_sets() {
    use filmcraft_engine::shortcuts::{Chord, PREMIERE_PRESET, Platform};
    let mut shortcuts = FilmcraftApp::new(filmcraft_engine::Session::default()).session.shortcuts;
    let chord = Chord::parse(DEFAULT_KEYS).unwrap();
    for preset in [None, Some(PREMIERE_PRESET)] {
        if let Some(name) = preset {
            shortcuts.load_preset(name).expect("built-in preset");
        }
        for platform in [Platform::Mac, Platform::Windows] {
            for panel in PanelKind::ALL.into_iter().map(|p| Some(p.title())).chain([None]) {
                let to = shortcuts.resolve(&chord, panel, platform).map(|b| b.command.as_str());
                assert_eq!(to, Some(key_sheet::COMMAND), "{preset:?} {platform:?} {panel:?}");
            }
        }
    }
}
