//! File ▸ Open Recovery Version as Copy… (#36): the project's auto-saves are listed as rows with
//! their facts, and Open as Copy opens the chosen one as a separately named project, leaving the
//! original file as it was.

use std::path::PathBuf;

use crate::support::{Drive, Launch, driver};
use serde_json::json;

driver! {
    Driver;
    const CLICK_SETTLE: usize = 3;
}

/// The demo project saved as `cut.fcproj` with two auto-saves (the newer after an edit); the
/// session is left on the saved project with nothing unsaved.
fn project_with_versions(d: &mut Driver, test: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("fc-recovery-versions-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let versions = dir.join("Auto-Save");
    std::fs::create_dir_all(&versions).unwrap();
    let project = dir.join("cut.fcproj").to_string_lossy().into_owned();
    d.exec("file.saveAs", json!({"path": project}));
    let older = versions.join("cut-2026-11-28_10-00-00-1795860000.fcproj");
    d.exec("file.saveCopy", json!({"path": older.to_string_lossy()}));
    d.exec("sequence.addEdit", json!({"seconds": 1.0}));
    let newer = versions.join("cut-2026-11-28_10-10-00-1795860600.fcproj");
    d.exec("file.saveCopy", json!({"path": newer.to_string_lossy()}));
    d.exec("file.open", json!({"path": project}));
    assert!(!d.app().session.is_dirty());
    (dir, project)
}

#[test]
fn the_recovery_list_shows_each_version_and_opens_one_as_a_copy() {
    let mut d = Driver::demo();
    let (dir, project) = project_with_versions(&mut d, "open");
    let before = std::fs::read(&project).unwrap();
    d.menu("file.openRecoveryAs");
    d.frames(3);
    let rows = d.ids("recoveryVersions.row.");
    assert_eq!(rows.len(), 2, "one row per version: {rows:?}");
    assert!(d.has("recoveryVersions.openCopy"));
    d.click("recoveryVersions.row.1");
    d.click("recoveryVersions.openCopy");
    let opened = d.app().session.path.clone().unwrap();
    assert_ne!(opened, project, "the version opens as another project");
    assert!(std::path::Path::new(&opened).is_file());
    assert_eq!(std::fs::read(&project).unwrap(), before, "the original project file is not written");
    assert!(!d.has("recoveryVersions.openCopy"), "the list closes once the copy is open");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn with_unsaved_changes_open_as_copy_asks_to_save_first() {
    let mut d = Driver::demo();
    let (dir, project) = project_with_versions(&mut d, "dirty");
    d.exec("sequence.addEdit", json!({"seconds": 2.0}));
    d.menu("file.openRecoveryAs");
    d.frames(3);
    d.click("recoveryVersions.openCopy");
    assert_eq!(d.app().session.path.as_deref(), Some(project.as_str()), "nothing replaces the project before the answer");
    d.click("openProject.dontSave");
    assert_ne!(d.app().session.path.as_deref(), Some(project.as_str()));
    let _ = std::fs::remove_dir_all(&dir);
}
