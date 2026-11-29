//! Recovery versions (#36): each auto-save of a project is described from its file, and one opens
//! as a separately named project without writing to the original or to the version.

use super::*;
use serde_json::json;
use sha2::{Digest, Sha256};

fn demo() -> Session {
    let mut s = Session::default();
    s.execute("file.openDemoProject", json!({})).unwrap();
    s
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("fc-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sha256(path: &str) -> Vec<u8> {
    Sha256::digest(std::fs::read(path).unwrap()).to_vec()
}

fn clips(p: &filmcraft_project::Project) -> usize {
    p.sequences().filter_map(|i| p.sequence(i.id)).flat_map(|q| q.all_tracks()).map(|t| t.items.len()).sum()
}

/// Write the session's project as an auto-save of `project` at `unix`, as the worker does.
fn write_version(s: &Session, project: &str, unix: i64) -> String {
    let dir = filmcraft_format::autosave::auto_save_dir(std::path::Path::new(project));
    let bytes = filmcraft_format::encode_with_view(&s.project, Some(&s.project_view()), false);
    filmcraft_format::autosave::write_auto_save(&dir, "cut", unix, 0, &bytes, 10).unwrap().to_string_lossy().into_owned()
}

/// A saved project with two auto-saves: the older one before an edit, the newer one after it.
fn fixture(tag: &str) -> (Session, std::path::PathBuf, String, String, String) {
    let d = temp_dir(tag);
    let project = d.join("cut.fcproj").to_string_lossy().into_owned();
    let mut s = demo();
    s.execute("file.saveAs", json!({"path": project})).unwrap();
    let older = write_version(&s, &project, 1_790_000_000);
    s.execute("sequence.addEdit", json!({"seconds": 1.0})).unwrap();
    let newer = write_version(&s, &project, 1_790_000_600);
    (s, d, project, older, newer)
}

#[test]
fn each_version_is_described_from_its_file() {
    let (mut s, d, project, older, newer) = fixture("rv-facts");
    let r = s.execute("file.recoveryVersions", json!({ "project": project })).unwrap();
    let v = r["versions"].as_array().unwrap();
    assert_eq!(v.len(), 2, "{r}");
    assert_eq!(v[0]["path"], newer.as_str(), "newest first");
    assert_eq!(v[1]["path"], older.as_str());
    assert!(v[0]["savedUnix"].as_i64() > v[1]["savedUnix"].as_i64());
    assert!(v[0]["clips"].as_u64() > v[1]["clips"].as_u64(), "the version after the edit has more clips: {r}");
    let seqs = s.project.sequences().count() as u64;
    assert_eq!(v[0]["sequences"].as_u64(), Some(seqs));
    assert!(v[0]["lastSequence"].as_str().is_some_and(|n| !n.is_empty()), "{r}");
    assert!(v[0]["savedAt"].as_str().is_some_and(|t| !t.is_empty()), "{r}");
    // the open project is the one asked about when none is named
    let same = s.execute("file.recoveryVersions", json!({})).unwrap();
    assert_eq!(same["versions"], r["versions"]);
    // describing does not replace the open project
    assert_eq!(s.path.as_deref(), Some(project.as_str()));
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn an_unreadable_version_is_listed_with_its_reason() {
    let (mut s, d, project, _, _) = fixture("rv-broken");
    let dir = filmcraft_format::autosave::auto_save_dir(std::path::Path::new(&project));
    filmcraft_format::autosave::write_auto_save(&dir, "cut", 1_790_001_200, 0, b"{ not a project", 10).unwrap();
    let r = s.execute("file.recoveryVersions", json!({ "project": project })).unwrap();
    let v = r["versions"].as_array().unwrap();
    assert_eq!(v.len(), 3);
    assert!(v[0]["error"].as_str().is_some_and(|e| !e.is_empty()), "{r}");
    assert!(v[0]["clips"].is_null());
    assert!(v[1]["error"].is_null() && v[1]["clips"].as_u64().is_some());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn opening_a_version_as_a_copy_leaves_the_original_and_the_version_unchanged() {
    let (mut s, d, project, older, _) = fixture("rv-open");
    let expected = {
        let mut t = Session::default();
        t.execute("file.open", json!({"path": older})).unwrap();
        clips(&t.project)
    };
    let (original_hash, version_hash) = (sha256(&project), sha256(&older));
    let r = s.execute("file.openRecoveryAs", json!({ "version": older })).unwrap();
    let copy = r["path"].as_str().unwrap().to_string();
    assert_ne!(copy, project);
    assert_ne!(copy, older);
    assert_eq!(sha256(&project), original_hash, "the original project file is not written");
    assert_eq!(sha256(&older), version_hash, "the version file is not written");
    assert_eq!(s.path.as_deref(), Some(copy.as_str()), "the copy is the open project");
    assert!(!s.is_dirty());
    assert_eq!(clips(&s.project), expected, "the copy holds the version's content");
    let mut t = Session::default();
    t.execute("file.open", json!({"path": copy})).unwrap();
    assert_eq!(clips(&t.project), expected, "the copy on disk holds the version's content");
    // a second copy of the same version gets its own name
    let again = s.execute("file.openRecoveryAs", json!({ "version": older })).unwrap();
    assert_ne!(again["path"].as_str(), Some(copy.as_str()));
    assert_eq!(sha256(&project), original_hash);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_copy_is_never_written_over_the_original_or_the_version() {
    let (mut s, d, project, older, _) = fixture("rv-refuse");
    let (original_hash, version_hash) = (sha256(&project), sha256(&older));
    assert!(s.execute("file.openRecoveryAs", json!({ "version": older, "path": project })).is_err());
    assert!(s.execute("file.openRecoveryAs", json!({ "version": older, "path": older })).is_err());
    assert_eq!(sha256(&project), original_hash);
    assert_eq!(sha256(&older), version_hash);
    assert_eq!(s.path.as_deref(), Some(project.as_str()), "a refused copy leaves the open project as it was");
    let _ = std::fs::remove_dir_all(d);
}
