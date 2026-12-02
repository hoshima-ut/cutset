//! File ▸ New ▸ Project and Home's New Project name and place the project first, then write its
//! file there at once (as an editor's New Project dialog does). Cancelling the save dialog changes
//! nothing; unsaved changes are asked about once the place is chosen.

use std::path::PathBuf;

use crate::support::{Drive, Launch, driver};
use filmcraft_ui_egui::state::Mode;
use serde_json::json;

driver! {
    Driver;
    const CLICK_SETTLE: usize = 3;
}

fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fc-new-project-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

impl Driver {
    /// Answer the next save dialog with `path` (None = cancelled), recording the suggested name.
    fn answer_save(&mut self, path: Option<String>) -> std::sync::Arc<std::sync::Mutex<String>> {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let seen = asked.clone();
        self.app().hooks.pick_save = Some(Box::new(move |name| {
            *seen.lock().unwrap() = name.to_string();
            path.clone()
        }));
        asked
    }
}

#[test]
fn new_project_writes_its_file_where_it_was_placed() {
    let mut d = Driver::demo();
    d.exec("file.saveAs", json!({"path": folder("written").join("before.fcproj").to_string_lossy()}));
    let target = folder("written").join("Interview.fcproj");
    let asked = d.answer_save(Some(target.to_string_lossy().into_owned()));
    d.menu("file.newProject");
    assert!(asked.lock().unwrap().starts_with("Untitled"), "the dialog suggests an untitled name");
    assert!(target.is_file(), "the project file exists as soon as the project is created");
    assert_eq!(d.app().session.path.as_deref(), Some(target.to_string_lossy().as_ref()));
    assert_eq!(d.app().session.project.name, "Interview");
    assert!(!d.app().session.is_dirty());
    let _ = std::fs::remove_dir_all(target.parent().unwrap());
}

#[test]
fn cancelling_the_save_dialog_keeps_the_open_project() {
    let mut d = Driver::demo();
    let before = d.app().session.project.name.clone();
    d.answer_save(None);
    d.menu("file.newProject");
    assert_eq!(d.app().session.project.name, before);
    assert!(d.app().ui.clip_dialog.is_none());
}

#[test]
fn unsaved_changes_are_asked_about_before_the_new_project_replaces_them() {
    let mut d = Driver::demo();
    let dir = folder("asked");
    d.exec("file.saveAs", json!({"path": dir.join("old.fcproj").to_string_lossy()}));
    let c = d.app().session.active_sequence().unwrap().video_tracks[0].items[0].id;
    d.exec("timeline.select", json!({"clips": [c.0]}));
    d.menu("edit.label.yellow");
    assert!(d.app().session.is_dirty());
    let target = dir.join("next.fcproj");
    d.answer_save(Some(target.to_string_lossy().into_owned()));
    d.menu("file.newProject");
    assert!(!target.exists(), "nothing is created before the question is answered");
    assert_eq!(d.app().ui.clip_dialog.as_ref().map(|c| c.command.as_str()), Some("file.newProject"));
    d.click("newProject.dontSave");
    assert!(target.is_file());
    assert_eq!(d.app().session.project.name, "next");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn home_new_project_goes_to_edit_only_once_the_project_exists() {
    let mut d = Driver::demo();
    d.click("header.home");
    d.answer_save(None);
    d.click("home.newProject");
    assert_eq!(d.app().ui.mode, Mode::Import, "a cancelled dialog stays on Home");
    let dir = folder("home");
    let target = dir.join("Home.fcproj");
    d.answer_save(Some(target.to_string_lossy().into_owned()));
    d.click("home.newProject");
    assert_eq!(d.app().ui.mode, Mode::Edit);
    assert!(target.is_file());
    let _ = std::fs::remove_dir_all(&dir);
}
