//! `file.newProject` with a path writes the project there at once, and `file.open` of another
//! editor's project (`.prproj`, IO-57) opens it as a new, unsaved project, leaving the file as it
//! was and the open project untouched when the file cannot be read.

use std::io::Write;

use serde_json::json;

use crate::Session;
use crate::media_test_util::tmp_dir;

/// A minimal project file: one empty 1280×720 30 fps sequence named `Cut`.
fn prproj(version: &str) -> Vec<u8> {
    let text = format!(
        r#"<PremiereData Version="3"><Project ObjectID="1" Version="{version}"/><Sequence ObjectUID="s"><TrackGroups><TrackGroup><Second ObjectRef="2"/></TrackGroup></TrackGroups><Name>Cut</Name></Sequence><VideoTrackGroup ObjectID="2"><TrackGroup><Tracks/><FrameRate>8467200000</FrameRate></TrackGroup><FrameRect>0,0,1280,720</FrameRect></VideoTrackGroup></PremiereData>"#
    );
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(text.as_bytes()).unwrap();
    e.finish().unwrap()
}

#[test]
fn a_new_project_with_a_path_is_written_there_and_named_after_it() {
    let dir = tmp_dir("new-project-path");
    let path = dir.join("Interview.fcproj");
    let mut s = Session::default();
    let r = s.execute("file.newProject", json!({"path": path.to_string_lossy()})).unwrap();
    assert!(path.is_file(), "{r}");
    assert_eq!(s.project.name, "Interview");
    assert_eq!(s.path.as_deref(), Some(path.to_string_lossy().as_ref()));
    assert!(!s.is_dirty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn opening_a_prproj_makes_a_new_unsaved_project_and_leaves_the_file_unchanged() {
    let dir = tmp_dir("open-prproj");
    let path = dir.join("案件.prproj");
    std::fs::write(&path, prproj("45")).unwrap();
    let before = (std::fs::read(&path).unwrap(), std::fs::metadata(&path).unwrap().modified().unwrap());
    let mut s = Session::default();
    let r = s.execute("file.open", json!({"path": path.to_string_lossy()})).unwrap();
    assert_eq!(r["openedAs"], "newProject");
    assert_eq!(s.project.name, "案件");
    assert!(s.path.is_none(), "saving asks where to write the Cutset project");
    let seq = s.active_sequence().expect("the sequence is open");
    assert_eq!((seq.settings.width, seq.settings.height), (1280, 720));
    assert_eq!(before, (std::fs::read(&path).unwrap(), std::fs::metadata(&path).unwrap().modified().unwrap()));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_prproj_that_cannot_be_read_keeps_the_open_project() {
    let dir = tmp_dir("open-prproj-refused");
    let path = dir.join("future.prproj");
    std::fs::write(&path, prproj("999")).unwrap();
    let mut s = Session::default();
    s.execute("file.newProject", json!({"name": "Keep"})).unwrap();
    let err = s.execute("file.open", json!({"path": path.to_string_lossy()})).unwrap_err().to_string();
    assert!(err.contains("999"), "{err}");
    assert_eq!(s.project.name, "Keep");
    let _ = std::fs::remove_dir_all(dir);
}

/// #63: a first Save offers the first imported video's name; a named, saved or video-less
/// project keeps its own.
#[test]
fn a_first_save_offers_the_first_imported_video_name() {
    use crate::media_test_util::make_movie;
    use filmcraft_media::DemoScene;
    let dir = tmp_dir("save-name");
    let (first, second) = (dir.join("インタビュー.mp4"), dir.join("B-roll.mp4"));
    make_movie(&first, DemoScene::Aurora, 64, 36, 4);
    make_movie(&second, DemoScene::Aurora, 64, 36, 4);
    let mut s = Session::default();
    assert_eq!(s.suggested_project_name(), crate::DEFAULT_PROJECT_NAME, "no video yet");
    s.execute("file.import", json!({"paths": [first.to_string_lossy()]})).unwrap();
    s.execute("file.import", json!({"paths": [second.to_string_lossy()]})).unwrap();
    assert_eq!(s.suggested_project_name(), "インタビュー", "the first video, without its extension");

    let saved = dir.join("インタビュー.fcproj");
    s.execute("file.saveAs", json!({"path": saved.to_string_lossy()})).unwrap();
    s.execute("file.import", json!({"paths": [second.to_string_lossy()]})).unwrap();
    assert_eq!(s.suggested_project_name(), "インタビュー", "a saved project keeps its name");

    let mut named = Session::default();
    named.execute("file.newProject", json!({"name": "決勝"})).unwrap();
    named.execute("file.import", json!({"paths": [first.to_string_lossy()]})).unwrap();
    assert_eq!(named.suggested_project_name(), "決勝", "a name the editor gave wins");
    let _ = std::fs::remove_dir_all(dir);
}
