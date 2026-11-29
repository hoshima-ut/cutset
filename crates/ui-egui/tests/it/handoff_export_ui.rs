//! Export mode's handoff destinations: Audio finishing (AAF + guide video) starts in two
//! operations with the settings from last time, and For Handoff writes the handoff folder after
//! its pre-export list.

use std::path::{Path, PathBuf};

use crate::support::{Drive, Launch, driver};
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

driver!(Driver);

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/export-tests").join(format!("ui-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn files_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir).map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default()
}

fn cancel_jobs(d: &mut Driver) {
    for j in d.exec("jobs.list", json!({})).as_array().cloned().unwrap_or_default() {
        if j["finished"] != json!(true) {
            let _ = d.call("engine.execute", json!({"command": "jobs.cancel", "params": {"job": j["id"]}}));
        }
    }
}

#[test]
fn audio_finishing_starts_in_two_operations() {
    let dir = scratch("audio-finishing");
    let mut d = Driver::demo();
    // the settings from last time: this folder
    d.exec("prefs.set", json!({"key": "handoff.audioFinishing.folder", "value": dir.to_string_lossy()}));
    d.ok("ui.set", json!({"mode": "export"}));
    d.frames(3);
    let jobs_before = d.exec("jobs.list", json!({})).as_array().map_or(0, Vec::len);

    // 1: the destination, 2: Export
    d.click("export.destination.audioFinishing");
    d.click("export.button");

    let written = files_in(&dir);
    assert!(written.iter().any(|f| f.ends_with(".aaf")), "{written:?}: {}", d.app().ui.status);
    let jobs: Vec<Value> = d.exec("jobs.list", json!({})).as_array().cloned().unwrap_or_default();
    assert!(jobs.len() > jobs_before && jobs.iter().any(|j| j["label"].as_str().is_some_and(|l| l.contains("Guide"))), "{jobs:?}");
    cancel_jobs(&mut d);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn for_handoff_lists_what_does_not_carry_and_writes_the_folder() {
    let dir = scratch("for-handoff");
    let mut d = Driver::demo();
    d.exec("graphics.newText", json!({"text": "Opening line", "time": 0, "seconds": 1.0}));
    d.ok("ui.set", json!({"mode": "export", "export": {"location": dir.to_string_lossy()}}));
    d.frames(3);
    d.click("export.destination.handoff");
    assert!(d.has("export.handoff.kind.text.title"), "{:?}", d.ids("export.handoff"));
    // burning in is shown but cannot be chosen
    let burn = d.find_element("export.handoff.choice.text.title.burnIn").expect("burn-in option");
    assert_ne!(burn["enabled"], json!(true), "{burn}");
    d.click("export.handoff.choice.text.title.separate");
    d.click("export.button");
    let folders = files_in(&dir);
    let folder = folders.iter().find(|f| f.contains("Handoff")).unwrap_or_else(|| panic!("{folders:?}: {}", d.app().ui.status));
    let inside = files_in(&dir.join(folder));
    assert!(inside.iter().any(|f| f.starts_with("00_")) && inside.iter().any(|f| f.starts_with("04_")), "{inside:?}");
    assert!(files_in(&dir.join(folder).join("01_exchange")).iter().any(|f| f.contains("titles")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_folder_parts_turn_on_and_off_and_the_export_follows() {
    let dir = scratch("parts");
    let mut d = Driver::demo();
    d.ok("ui.set", json!({"mode": "export", "export": {"location": dir.to_string_lossy()}}));
    d.frames(3);
    d.click("export.destination.handoff");
    let reference = |d: &mut Driver| d.harness.get_by_role_and_label(Role::CheckBox, "Reference video").accesskit_node().toggled();
    assert_eq!(reference(&mut d), Some(Toggled::False), "off by default, and said so");
    d.click("export.handoff.referenceVideo");
    assert_eq!(reference(&mut d), Some(Toggled::True));
    d.click("export.handoff.copyMedia");
    assert!(!d.app().ui.export.handoff.copy_media && d.app().ui.export.handoff.reference_video);
    let jobs_before = d.exec("jobs.list", json!({})).as_array().map_or(0, Vec::len);
    d.click("export.button");
    let folders = files_in(&dir);
    let folder = folders.iter().find(|f| f.contains("Handoff")).unwrap_or_else(|| panic!("{folders:?}: {}", d.app().ui.status));
    let inside = files_in(&dir.join(folder));
    assert!(!inside.iter().any(|f| f == "02_media"), "media left out: {inside:?}");
    let jobs = d.exec("jobs.list", json!({})).as_array().map_or(0, Vec::len);
    assert!(jobs > jobs_before || inside.iter().any(|f| f.starts_with("03_")), "the reference video was asked for: {inside:?}");
    cancel_jobs(&mut d);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_check_summary_says_whether_everything_carries() {
    let mut d = Driver::demo();
    d.ok("ui.set", json!({"mode": "export"}));
    d.frames(3);
    d.click("export.destination.handoff");
    let summary = |d: &mut Driver| d.find_element("export.handoff.check").expect("the check summary")["label"].as_str().unwrap_or_default().to_string();
    let before = summary(&mut d);
    d.exec("graphics.newText", json!({"text": "Opening line", "time": 0, "seconds": 1.0}));
    d.frames(3);
    let after = summary(&mut d);
    assert_ne!(before, after, "a title the format cannot carry changes the summary");
    assert!(after.contains("not carried"), "{after}");
}
