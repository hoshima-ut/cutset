//! Link Media's confirmation list and the header's media and save state (issues #28, #32): a found
//! file that is not an exact match waits until the editor accepts it, row by row or all at once;
//! missing media on more than one volume is grouped by volume; the header counts what is missing
//! and says whether the project is saved, through live regions.

use std::path::Path;
use std::sync::Arc;

use crate::media_ui::{make_movie, tmp_dir};
use crate::support::{Drive, Launch, builder, demo_session, driver, save_snapshot, with_snapshots};
use egui::accesskit::{Live, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_engine::Session;
use filmcraft_engine::project::{ItemKind, Label, MediaRef};
use filmcraft_media::DemoScene;
use serde_json::{Value, json};

driver! {
    Driver;
    const CLICK_SETTLE: usize = 3;
}

/// `<root>/p.fcproj` using `<root>/Media/{Harbour,Night}.mov`. The folder is then replaced by
/// `<root>/Moved/Media` holding other footage under the same names, so the content fingerprint
/// recorded at import tells them apart and nothing may be linked without asking.
fn project_with_lookalikes(root: &Path) -> (String, Vec<u64>) {
    project_with_lookalikes_named(root, &["Harbour", "Night"])
}

/// [`project_with_lookalikes`] with a clip per name (at most three).
fn project_with_lookalikes_named(root: &Path, names: &[&str]) -> (String, Vec<u64>) {
    let (before, after) = ([DemoScene::OceanSunset, DemoScene::CityNight, DemoScene::Aurora], [DemoScene::Dunes, DemoScene::Aurora, DemoScene::OceanSunset]);
    let media = root.join("Media");
    std::fs::create_dir_all(&media).unwrap();
    let files: Vec<_> = names.iter().map(|n| media.join(format!("{n}.mov"))).collect();
    for (file, scene) in files.iter().zip(before) {
        make_movie(file, scene, 320, 180, 12);
    }
    let mut s = Session::default();
    let r = s.execute("file.import", json!({"paths": files.iter().map(|f| f.to_string_lossy()).collect::<Vec<_>>()})).unwrap();
    let items = r["items"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    let path = root.join("p.fcproj").to_string_lossy().into_owned();
    s.execute("file.save", json!({"path": path})).unwrap();
    drop(s); // Close decoder files before removing their directory on Windows.
    std::fs::remove_dir_all(&media).unwrap();
    let moved = root.join("Moved").join("Media");
    std::fs::create_dir_all(&moved).unwrap();
    for (name, scene) in names.iter().zip(after) {
        make_movie(&moved.join(format!("{name}.mov")), scene, 320, 180, 12);
    }
    (path, items)
}

fn open(path: &str) -> Driver {
    let mut s = Session::default();
    s.execute("file.open", json!({"path": path})).unwrap();
    let mut d = Driver::open(s, with_snapshots(builder()));
    d.frames(6);
    d
}

fn status_of(d: &mut Driver, item: u64) -> String {
    d.exec("media.status", json!({"item": item}))[0]["status"].as_str().unwrap_or_default().to_string()
}

fn auto_relink(d: &mut Driver, root: &Path) -> Value {
    let r = d.exec("media.autoRelink", json!({"from": root.join("Media").to_string_lossy(), "to": root.join("Moved/Media").to_string_lossy()}));
    d.frames(3);
    r
}

#[test]
fn lookalike_files_wait_in_link_media_until_accepted_one_by_one_or_all() {
    let root = tmp_dir("relink-review");
    let (path, items) = project_with_lookalikes(&root);
    let mut d = open(&path);
    let r = auto_relink(&mut d, &root);
    assert_eq!(r["relinked"], json!([]), "nothing is linked without asking: {r}");
    assert_eq!(r["needsConfirmation"].as_array().map_or(0, Vec::len), 2, "{r}");
    assert!(d.app().ui.link_media.is_some(), "Link Media is open");
    let rows: Vec<String> = d.ids("linkMedia.confirm.").into_iter().filter(|i| i.ends_with(".accept")).collect();
    assert_eq!(rows.len(), 2, "one row per candidate: {rows:?}");
    // each row names the clip, the candidate file and what differs, in words a reader can hear
    let _ = d.harness.get_by_role_and_label(Role::List, "Needs Confirmation");
    let harbour = d.harness.get_by(|n| n.role() == Role::ListItem && n.label().is_some_and(|l| l.starts_with("Harbour")));
    let name = harbour.accesskit_node().label().unwrap_or_default();
    assert!(name.contains("Moved") && name.contains("Clip ID"), "row name: {name}");
    // the buttons start with their visible label and name the clip they act on
    let accepts =
        d.harness.query_all_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Accept Harbour") || l.starts_with("Accept Night")));
    assert_eq!(accepts.count(), 2);
    assert_eq!(status_of(&mut d, items[0]), "missing", "listing is not accepting");

    // Accept one row: only that clip is linked, the other still waits
    save_snapshot(&mut d, 3, "relink-review-confirm.png");
    d.click("linkMedia.confirm.0.accept");
    assert_eq!(status_of(&mut d, items[0]), "online");
    assert_eq!(status_of(&mut d, items[1]), "missing");
    let left: Vec<String> = d.ids("linkMedia.confirm.").into_iter().filter(|i| i.ends_with(".accept")).collect();
    assert_eq!(left.len(), 1, "{left:?}");

    // Skip hides the row without linking it
    d.click("linkMedia.confirm.0.skip");
    assert!(d.ids("linkMedia.confirm.").iter().all(|i| !i.ends_with(".accept")), "skipped");
    assert_eq!(status_of(&mut d, items[1]), "missing");

    // run again and accept the rest at once
    d.app().ui.link_media = None;
    d.ok("ui.menu.invoke", json!({"id": "media.linkMedia"}));
    d.frames(3);
    assert_eq!(d.ids("linkMedia.confirm.").into_iter().filter(|i| i.ends_with(".accept")).count(), 1, "a new dialog lists it again");
    d.click("linkMedia.confirmAll");
    assert_eq!(status_of(&mut d, items[1]), "online");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn accept_all_links_every_waiting_file_and_one_undo_takes_them_all_back() {
    let root = tmp_dir("relink-review-accept-all");
    let (path, items) = project_with_lookalikes_named(&root, &["Harbour", "Night", "Sky"]);
    let mut d = open(&path);
    let r = auto_relink(&mut d, &root);
    assert_eq!(r["needsConfirmation"].as_array().map_or(0, Vec::len), 3, "{r}");
    // the dialog grows to its three rows over a few frames
    d.frames(3);
    save_snapshot(&mut d, 1, "relink-review-accept-all.png");
    d.click("linkMedia.confirmAll");
    for item in &items {
        assert_eq!(status_of(&mut d, *item), "online", "accepted");
    }
    d.exec("edit.undo", json!({}));
    d.frames(3);
    for item in &items {
        assert_eq!(status_of(&mut d, *item), "missing", "one undo takes every accepted file back");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn missing_media_on_two_volumes_is_grouped_by_volume() {
    let mut s = demo_session();
    let mut p = (*s.project).clone();
    let template = p.items.values().find_map(|i| i.as_media()).unwrap().clone();
    for (n, dir) in ["/Volumes/NAS-02/Show/A", "/Volumes/CARD-07/DCIM", "/Volumes/NAS-02/Show/B"].into_iter().enumerate() {
        let mut media = template.clone();
        media.media = MediaRef::File { path: format!("{dir}/clip-{n}.mov") };
        let id = p.add_item(&format!("clip {n}"), Label::Iris, ItemKind::Media(Box::new(media)), None);
        s.offline.missing.push(id);
    }
    s.project = Arc::new(p);
    let mut d = Driver::open(s, with_snapshots(builder()));
    d.app().ui.link_media = Some(Default::default());
    d.frames(4);
    save_snapshot(&mut d, 3, "relink-review-volumes.png");
    let groups = d.ids("linkMedia.volume.");
    assert_eq!(groups.len(), 2, "{groups:?}");
    let _ = d.harness.get_by_label("/Volumes/NAS-02");
    let _ = d.harness.get_by_label("/Volumes/CARD-07");
    assert_eq!(d.ids("linkMedia.row.").len(), 3, "every clip still has its row");
}

#[test]
fn header_counts_missing_media_says_saved_or_not_and_opens_link_media() {
    let root = tmp_dir("header-status");
    let (path, items) = project_with_lookalikes(&root);
    let mut d = open(&path);
    d.click("linkMedia.cancel");
    assert!(d.app().ui.link_media.is_none());
    // the count is a button, and assistive technology hears when it changes
    assert!(d.has("header.mediaStatus"), "missing media shows in the header");
    let count = d.harness.get_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.contains('2') && l.contains("missing")));
    assert_eq!(count.accesskit_node().live(), Live::Polite);
    let saved = d.harness.get_by_role_and_label(Role::Label, "Saved");
    assert_eq!(saved.accesskit_node().live(), Live::Polite);
    // candidates waiting for confirmation are counted too
    auto_relink(&mut d, &root);
    d.app().ui.link_media = None;
    d.frames(3);
    let _ = d.harness.get_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.contains("2 to confirm")));
    // clicking opens Link Media
    save_snapshot(&mut d, 3, "relink-review-header.png");
    d.click("header.mediaStatus");
    assert!(d.app().ui.link_media.is_some(), "the count opens Link Media");
    d.click("linkMedia.confirmAll");
    for item in &items {
        assert_eq!(status_of(&mut d, *item), "online");
    }
    d.frames(3);
    assert!(!d.has("header.mediaStatus"), "the count goes away when everything is online");
    let _ = d.harness.get_by_role_and_label(Role::Label, "Unsaved");
    let _ = std::fs::remove_dir_all(&root);
}
