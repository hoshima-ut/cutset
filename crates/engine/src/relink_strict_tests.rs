//! Automatic relinking connects a file only when it is exactly the clip's media (issue #28).
//! Camera files repeat names card after card (`C0001.MXF`), so a file whose name matches but
//! whose duration, start timecode, frame size or reel name differs waits for confirmation.

use filmcraft_media::DemoScene;
use filmcraft_project::{ItemId, MediaRef};
use filmcraft_time::FrameRate;
use serde_json::{Value, json};

use crate::Session;
use crate::media_test_util::{make_movie_at, session_with, tmp_dir};

const W: u32 = 160;
const H: u32 = 90;
const FPS: FrameRate = FrameRate::FPS_24;

/// A saved project at `<root>/p.fcproj` using `<root>/Card1/{C0001,C0002}.mxf`, recorded without
/// a content fingerprint (as an older project or an interchange import is), so only the file's
/// own properties can tell one `C0001` from another.
fn camera_project(root: &std::path::Path) -> (String, Vec<ItemId>) {
    let card = root.join("Card1");
    std::fs::create_dir_all(&card).unwrap();
    let (a, b) = (card.join("C0001.mxf"), card.join("C0002.mxf"));
    make_movie_at(&a, DemoScene::Aurora, W, H, FPS, 12, 3600 * 24);
    make_movie_at(&b, DemoScene::CityNight, W, H, FPS, 12, 3600 * 24 + 12);
    let (mut s, items, _) = session_with(&[&a, &b]);
    let project = std::sync::Arc::make_mut(&mut s.project);
    for item in &items {
        project.item_mut(*item).unwrap().as_media_mut().unwrap().identity = None;
    }
    let path = root.join("p.fcproj").to_string_lossy().into_owned();
    s.execute("file.save", json!({"path": path})).unwrap();
    (path, items)
}

fn open(path: &str) -> Session {
    let mut s = Session::default();
    s.execute("file.open", json!({"path": path})).unwrap();
    s
}

fn linked_path(s: &Session, item: ItemId) -> std::path::PathBuf {
    let MediaRef::File { path } = &s.project.item(item).unwrap().as_media().unwrap().media else { panic!("file media stays file media") };
    std::path::PathBuf::from(path)
}

fn differs(row: &Value) -> Vec<&str> {
    row["differs"].as_array().unwrap().iter().filter_map(Value::as_str).collect()
}

/// `C0001` on another card: same name and picture size, `frames` long from another timecode.
fn other_card_c0001(dir: &std::path::Path, frames: i64) {
    std::fs::create_dir_all(dir).unwrap();
    make_movie_at(&dir.join("C0001.mxf"), DemoScene::Dunes, W, H, FPS, frames, 7200 * 24);
}

#[test]
fn same_name_with_other_duration_and_timecode_waits_for_confirmation() {
    // Another length and timecode; then the same length (the original is 12 frames), where only
    // the timecode tells the two files apart.
    for (frames, expected) in [(30, &["duration", "startTimecode"][..]), (12, &["startTimecode"][..])] {
        same_name_waits_for_confirmation(frames, expected);
    }
}

fn same_name_waits_for_confirmation(frames: i64, expected: &[&str]) {
    let root = tmp_dir(&format!("relink-strict-same-name-{frames}"));
    let (path, items) = camera_project(&root);
    std::fs::remove_dir_all(root.join("Card1")).unwrap();
    let card2 = root.join("Card2");
    other_card_c0001(&card2, frames);

    for params in [json!({"folder": card2.to_string_lossy()}), json!({"from": root.join("Card1").to_string_lossy(), "to": card2.to_string_lossy()})] {
        let mut s = open(&path);
        let r = s.execute("media.autoRelink", params).unwrap();
        assert_eq!(r["relinked"], json!([]), "{r}");
        let waiting = r["needsConfirmation"].as_array().unwrap();
        assert_eq!(waiting.len(), 1, "{r}");
        assert_eq!(waiting[0]["item"], json!(items[0].0));
        assert_eq!(std::path::PathBuf::from(waiting[0]["path"].as_str().unwrap()), card2.join("C0001.mxf"));
        assert_eq!(differs(&waiting[0]), expected, "{r}");
        assert!(r["remaining"].as_array().unwrap().contains(&json!(items[0].0)), "the clip stays missing: {r}");
        assert_eq!(linked_path(&s, items[0]), root.join("Card1").join("C0001.mxf"));
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn relink_others_does_not_take_a_same_named_file_from_another_card() {
    let root = tmp_dir("relink-strict-others");
    let (path, items) = camera_project(&root);
    // C0002 moved to Card2, where another card's C0001 also sits
    let card2 = root.join("Card2");
    other_card_c0001(&card2, 30);
    std::fs::rename(root.join("Card1").join("C0002.mxf"), card2.join("C0002.mxf")).unwrap();
    std::fs::remove_dir_all(root.join("Card1")).unwrap();

    let mut s = open(&path);
    let r = s.execute("media.relink", json!({"item": items[1].0, "path": card2.join("C0002.mxf").to_string_lossy()})).unwrap();
    assert_eq!(r["relinked"].as_array().unwrap().len(), 1, "only the chosen file: {r}");
    assert_eq!(r["needsConfirmation"][0]["item"], json!(items[0].0), "{r}");
    assert!(differs(&r["needsConfirmation"][0]).contains(&"duration"), "{r}");
    assert_eq!(r["remaining"], json!([items[0].0]));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn exact_match_relinks_and_one_undo_reverts_the_whole_batch() {
    let root = tmp_dir("relink-strict-exact");
    let (path, items) = camera_project(&root);
    let moved = root.join("Moved");
    std::fs::rename(root.join("Card1"), &moved).unwrap();

    let mut s = open(&path);
    let r = s.execute("media.autoRelink", json!({"folder": moved.to_string_lossy()})).unwrap();
    assert_eq!(r["relinked"].as_array().unwrap().len(), 2, "{r}");
    assert_eq!(r["needsConfirmation"], json!([]), "{r}");
    assert_eq!(r["remaining"], json!([]));
    assert_eq!(linked_path(&s, items[0]), moved.join("C0001.mxf"));
    assert_eq!(linked_path(&s, items[1]), moved.join("C0002.mxf"));

    s.execute("edit.undo", json!({})).unwrap();
    for (item, name) in items.iter().zip(["C0001.mxf", "C0002.mxf"]) {
        assert_eq!(linked_path(&s, *item), root.join("Card1").join(name), "one undo reverts every automatic relink");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_recorded_reel_name_the_file_cannot_confirm_waits_for_confirmation() {
    let root = tmp_dir("relink-strict-reel");
    let (path, items) = camera_project(&root);
    let mut s = open(&path);
    s.execute("metadata.set", json!({"item": items[0].0, "field": "Tape Name", "value": "A001"})).unwrap();
    s.execute("file.save", json!({"path": path})).unwrap();
    let moved = root.join("Moved");
    std::fs::rename(root.join("Card1"), &moved).unwrap();

    let mut s = open(&path);
    let r = s.execute("media.autoRelink", json!({"folder": moved.to_string_lossy()})).unwrap();
    assert_eq!(r["relinked"].as_array().unwrap().len(), 1, "{r}");
    assert_eq!(r["relinked"][0]["item"], json!(items[1].0));
    assert_eq!(r["needsConfirmation"][0]["item"], json!(items[0].0), "{r}");
    assert_eq!(differs(&r["needsConfirmation"][0]), ["reelName"], "{r}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn waiting_candidates_are_remembered_until_the_clip_is_linked() {
    let root = tmp_dir("relink-strict-remembered");
    let (path, items) = camera_project(&root);
    std::fs::remove_dir_all(root.join("Card1")).unwrap();
    let card2 = root.join("Card2");
    other_card_c0001(&card2, 30);

    let mut s = open(&path);
    s.execute("media.autoRelink", json!({"folder": card2.to_string_lossy()})).unwrap();
    assert_eq!(s.offline.confirm.len(), 1, "the Link Media dialog and the header can list it");
    assert_eq!(s.offline.confirm[0].item, items[0].0);
    let listed = s.execute("media.linkMedia", json!({})).unwrap();
    assert_eq!(listed["needsConfirmation"].as_array().map_or(0, Vec::len), 1, "{listed}");
    // searching again does not list the same file twice
    s.execute("media.autoRelink", json!({"folder": card2.to_string_lossy()})).unwrap();
    assert_eq!(s.offline.confirm.len(), 1);

    let file = card2.join("C0001.mxf").to_string_lossy().into_owned();
    s.execute("media.relink", json!({"item": items[0].0, "path": file, "force": true, "relinkOthers": false})).unwrap();
    assert!(s.offline.confirm.is_empty(), "accepted: nothing waits for that clip");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn accepting_several_waiting_files_is_one_undo_step() {
    let root = tmp_dir("relink-strict-accept-all");
    let (path, items) = camera_project(&root);
    std::fs::remove_dir_all(root.join("Card1")).unwrap();
    // other cards' files under the same names: each waits for confirmation
    let card2 = root.join("Card2");
    other_card_c0001(&card2, 30);
    make_movie_at(&card2.join("C0002.mxf"), DemoScene::Dunes, W, H, FPS, 30, 9000 * 24);

    let mut s = open(&path);
    let r = s.execute("media.autoRelink", json!({"folder": card2.to_string_lossy()})).unwrap();
    let waiting = r["needsConfirmation"].as_array().unwrap().clone();
    assert_eq!(waiting.len(), 2, "{r}");
    let links: Vec<Value> = waiting.iter().map(|w| json!({"item": w["item"], "path": w["path"]})).collect();
    let steps = s.history.undo.len();
    let r = s.execute("media.relinkAll", json!({"links": links})).unwrap();
    assert_eq!(r["relinked"].as_array().unwrap().len(), 2, "{r}");
    assert_eq!(s.history.undo.len(), steps + 1, "every accepted file in one step");
    for item in &items {
        assert!(linked_path(&s, *item).starts_with(&card2), "accepted");
    }
    s.execute("edit.undo", json!({})).unwrap();
    for item in &items {
        assert!(linked_path(&s, *item).starts_with(root.join("Card1")), "one undo reverts every accepted file");
    }
    let _ = std::fs::remove_dir_all(&root);
}
