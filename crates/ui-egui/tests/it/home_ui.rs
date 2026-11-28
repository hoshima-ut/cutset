//! Home, by the keyboard alone: Return opens the selected project, ↑↓ move the selection, typing
//! filters, Escape clears the filter before it leaves, and Return while an input method composes
//! belongs to the input method (`docs/architecture/editor-ux.md`, ホームの設計).

use std::path::PathBuf;

use crate::support::{Drive, Launch, driver, step};
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_ui_egui::state::Mode;
use serde_json::json;

driver!(Driver);

impl Driver {
    fn key(&mut self, key: &str) {
        self.ok("ui.key", json!({"key": key}));
        self.frames(3);
    }

    fn type_text(&mut self, text: &str) {
        self.ok("ui.type", json!({"text": text}));
        self.frames(3);
    }

    fn raw(&mut self, event: egui::Event) {
        step(&mut self.harness, |raw| raw.events.push(event));
        self.frames(2);
    }

    fn path(&mut self) -> Option<String> {
        self.app().session.path.clone()
    }

    fn home(&mut self) {
        self.exec("mode.import", json!({}));
        self.frames(3);
        assert_eq!(self.app().ui.mode, Mode::Import);
    }

    /// The labels of Home's recent rows, top to bottom.
    fn rows(&mut self) -> Vec<String> {
        let rows = self.ok("ui.elements", json!({"prefix": "import.recent."}));
        let mut rows: Vec<(f64, String)> =
            rows.as_array().unwrap().iter().map(|e| (e["rect"][1].as_f64().unwrap_or_default(), e["label"].as_str().unwrap().to_string())).collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        rows.into_iter().map(|(_, l)| l).collect()
    }
}

/// The demo project saved as `alpha cut.fcproj` then `beta cut.fcproj` in a folder of its own, so
/// Home lists beta then alpha; the session is left on an unsaved new project.
fn two_projects(d: &mut Driver, test: &str) -> (PathBuf, String, String) {
    let dir = std::env::temp_dir().join(format!("fc-home-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    d.app().session.prefs_path = Some(dir.join("preferences.json"));
    let alpha = dir.join("alpha cut.fcproj").to_string_lossy().into_owned();
    let beta = dir.join("beta cut.fcproj").to_string_lossy().into_owned();
    d.exec("file.saveAs", json!({"path": alpha}));
    d.exec("file.saveAs", json!({"path": beta}));
    d.exec("file.newProject", json!({"name": "Scratch"}));
    assert!(!d.app().session.is_dirty());
    (dir, alpha, beta)
}

#[test]
fn return_opens_the_selected_project_and_down_return_the_second() {
    let mut d = Driver::demo();
    let (dir, alpha, beta) = two_projects(&mut d, "return");
    d.home();
    assert_eq!(d.rows(), ["beta cut.fcproj", "alpha cut.fcproj"]);
    // the demo project is not a recent row; it stays one of the ways to start
    assert!(d.has("import.file.openDemoProject"));
    d.key("Enter");
    assert_eq!((d.path(), d.app().ui.mode), (Some(beta.clone()), Mode::Edit), "Return opens the selected (last) project");
    d.home();
    d.key("ArrowDown");
    d.key("Enter");
    assert_eq!((d.path(), d.app().ui.mode), (Some(alpha), Mode::Edit), "↓ then Return opens the second");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn typing_filters_and_escape_clears_the_filter_before_leaving() {
    let mut d = Driver::demo();
    let (dir, alpha, beta) = two_projects(&mut d, "filter");
    d.exec("file.open", json!({"path": beta}));
    d.home();
    d.type_text("ALPHA");
    assert_eq!(d.rows(), ["alpha cut.fcproj"], "typing filters, ignoring case");
    d.key("Escape");
    assert_eq!(d.app().ui.mode, Mode::Import, "the first Escape clears the filter and stays");
    assert_eq!(d.rows(), ["beta cut.fcproj", "alpha cut.fcproj"]);
    d.key("Escape");
    assert_eq!((d.path(), d.app().ui.mode), (Some(beta), Mode::Edit), "with the filter empty, Escape returns to the open project");
    // katakana and hiragana match each other
    std::fs::copy(&alpha, dir.join("インタビュー.fcproj")).unwrap();
    d.exec("file.open", json!({"path": dir.join("インタビュー.fcproj").to_string_lossy()}));
    d.home();
    d.type_text("いんた");
    assert_eq!(d.rows(), ["インタビュー.fcproj"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn return_while_an_input_method_composes_does_not_open() {
    let mut d = Driver::demo();
    let (dir, alpha, _) = two_projects(&mut d, "ime");
    d.home();
    d.raw(egui::Event::Ime(egui::ImeEvent::Preedit { text: "cut".into(), active_range_chars: None }));
    d.key("Enter");
    d.key("ArrowDown");
    d.key("Escape");
    assert_eq!((d.path(), d.app().ui.mode), (None, Mode::Import), "the keys went to the input method");
    d.raw(egui::Event::Ime(egui::ImeEvent::Commit("alpha".into())));
    assert_eq!(d.rows(), ["alpha cut.fcproj"], "the committed text filters");
    d.key("Enter");
    assert_eq!((d.path(), d.app().ui.mode), (Some(alpha), Mode::Edit), "after the commit Return opens again");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rows_are_list_options_named_with_the_facts_saved_when_leaving_a_project() {
    let mut d = Driver::demo();
    let (dir, alpha, _) = two_projects(&mut d, "facts");
    d.exec("file.open", json!({"path": alpha}));
    // leaving for Home keeps the project's facts beside its picture
    d.click("header.home");
    let facts = filmcraft_ui_egui::home_thumbs::facts_file(d.app(), &alpha).expect("a facts file");
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&facts).expect("facts saved")).unwrap();
    assert!(saved["sequence"].as_str().is_some_and(|s| !s.is_empty()), "{saved}");
    assert!(saved["durationSeconds"].as_f64().is_some_and(|s| s > 0.0), "{saved}");
    assert!(saved["lastOpened"].as_str().is_some_and(|s| s.ends_with('Z')), "UTC: {saved}");
    assert_eq!(saved["missingMedia"], 0);
    let list = d.harness.get_by_role(Role::ListBox);
    assert_eq!(list.accesskit_node().label().as_deref(), Some("Recent Projects"));
    let options: Vec<(String, Option<bool>)> =
        d.harness.query_all_by_role(Role::ListBoxOption).map(|n| (n.accesskit_node().label().unwrap_or_default(), n.accesskit_node().is_selected())).collect();
    let (name, selected) = options.iter().find(|(l, _)| l.starts_with("alpha cut")).cloned().expect("alpha is listed");
    assert_eq!(selected, Some(true), "the project just left is selected");
    // name, duration, folder, last opened, in the order they are seen
    let folder = dir.file_name().unwrap().to_string_lossy().into_owned();
    let at = |part: &str| name.find(part).unwrap_or_else(|| panic!("{part} in {name}"));
    assert!(at("alpha cut") < at(" s") && at(" s") < at(&folder), "{name}");
    assert!(options.iter().any(|(_, s)| *s == Some(false)), "the others are not selected: {options:?}");
    // the selected project's sequence and playhead are under its name
    let sequence = saved["sequence"].as_str().unwrap().to_string();
    let _ = d.harness.get_by_label_contains(&sequence);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn first_run_offers_the_shape_of_the_first_sequence() {
    let mut d = Driver::demo();
    let dir = std::env::temp_dir().join(format!("fc-home-{}-shape", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    d.app().session.prefs_path = Some(dir.join("preferences.json"));
    d.home();
    let group = d.harness.get_by_role(Role::RadioGroup);
    assert!(group.accesskit_node().label().is_some());
    let match_media = d.harness.get_by_role_and_label(Role::RadioButton, "Match Media");
    assert_eq!(match_media.accesskit_node().toggled(), Some(Toggled::True), "matching the media is the default");
    d.click("home.shape.portrait");
    assert_eq!(d.app().session.prefs.general.new_sequence_shape, "portrait");
    let portrait = d.harness.get_by_role_and_label(Role::RadioButton, "Vertical 9:16");
    assert_eq!(portrait.accesskit_node().toggled(), Some(Toggled::True));
    assert!(d.has("home.saveFolder"), "the save folder is shown");
    let _ = std::fs::remove_dir_all(&dir);
}
