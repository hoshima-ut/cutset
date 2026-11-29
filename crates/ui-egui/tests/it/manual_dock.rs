//! Keeping Help open uses the same saved layout and commands as editing panels.

use std::sync::mpsc::channel;

use filmcraft_ui_egui::FilmcraftApp;
use filmcraft_ui_egui::dock::{LayoutExt as _, PanelKind};
use serde_json::{Value, json};

use crate::support::{Drive, build, builder, demo_session, driver, start};

driver!(Driver);

const MANUAL: PanelKind = PanelKind::UserManual;

impl Driver {
    fn new() -> Self {
        let (tx, rx) = channel();
        let app = FilmcraftApp::new(demo_session()).with_control(rx);
        start(Self { harness: build(builder(), app), tx })
    }

    fn panel_command(&mut self, id: &str, params: Value) {
        self.ok("ui.menu.invoke", json!({"id": id, "params": params}));
        self.frames(3);
    }

    fn title(&mut self) -> String {
        self.find_element("manual.page").expect("manual is visible")["label"].as_str().unwrap().to_owned()
    }
}

#[test]
fn pinning_keeps_the_article_beside_the_editor_and_reopening_keeps_the_article() {
    let mut d = Driver::new();
    d.exec("playhead.set", json!({"seconds": 1.0}));
    let project = d.app().session.project.clone();
    let playhead = d.app().session.playhead();
    let undo = d.app().session.undo_mark();
    d.menu("help.filmcraftHelp");
    d.click("manual.reference");
    let title = d.title();

    d.click("manual.pin");
    assert!(d.app().ui.dock.is_docked(MANUAL));
    let manual = d.element("panel.UserManual").expect("the docked reader is visible");
    let program = d.element("panel.Program").expect("the Program remains visible");
    assert!(manual[0] > program[0]);
    assert!(d.has("panel.Timeline"));
    assert_eq!(d.title(), title);

    d.click("manual.close");
    assert!(!d.app().ui.dock.contains(&MANUAL));
    assert!(!d.has("manual.search"));
    d.menu("window.panel.UserManual");
    assert!(d.app().ui.dock.is_docked(MANUAL));
    assert_eq!(d.title(), title);
    assert_eq!(d.app().session.project, project);
    assert_eq!(d.app().session.playhead(), playhead);
    assert_eq!(d.app().session.undo_mark(), undo);
}

#[test]
fn user_manual_can_float_reopen_and_dock_again_as_a_saved_panel() {
    let mut d = Driver::new();
    d.menu("window.panel.UserManual");
    assert!(d.app().ui.dock.is_docked(MANUAL));

    d.panel_command("window.floatPanel", json!({"panel": "UserManual", "rect": [50, 90, 480, 500]}));
    assert!(d.app().ui.dock.floating.iter().any(|window| window.contains(&MANUAL)));
    d.panel_command("window.closePanel", json!({"panel": "UserManual"}));
    assert!(!d.app().ui.dock.contains(&MANUAL));
    assert_ne!(d.app().ui.focused, MANUAL);

    d.menu("window.panel.UserManual");
    assert!(d.app().ui.dock.floating.iter().any(|window| window.contains(&MANUAL)));
    d.panel_command("window.dockPanel", json!({"panel": "UserManual", "anchor": "Program", "zone": "right"}));
    assert!(d.app().ui.dock.is_docked(MANUAL));
    assert!(d.has("panel.Program") && d.has("panel.UserManual"));

    let layout = d.app().ui.dock.clone();
    let prefs = filmcraft_ui_egui::dock::WorkspacePrefs {
        saved: vec![filmcraft_ui_egui::dock::SavedWorkspace::new("Manual test", &layout).unwrap()],
        ..Default::default()
    };
    assert_eq!(filmcraft_ui_egui::dock::saved_docking(&prefs, "Manual test"), layout);
}
