//! The sequence's settings and where the project is saved, in the header (issue #31), and the
//! save state while saving and after an auto-save (#28): the first media dropped on an empty
//! timeline shapes the sequence; the header shows the active sequence's settings and opens Sequence
//! Settings; a default sequence preset chosen in Settings ▸ General sets new sequences; the
//! header names the folder the project is (or will be) saved in and the time of the last
//! auto-save, which a screen reader hears change.

use std::path::{Path, PathBuf};

use crate::support::{Drive, Launch, builder, demo_session, driver, save_snapshot, with_snapshots};
use egui::accesskit::{Live, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_engine::Session;
use filmcraft_ui_egui::{Dialog, state::Mode};
use serde_json::json;

driver! {
    Driver;
    const CLICK_SETTLE: usize = 3;
}

/// A file the OS dropped on the window, as the native integration hands it to egui.
#[derive(Debug)]
struct OsFile(PathBuf);

impl egui::DroppedFile for OsFile {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fc-seq-header-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn edit_mode(d: &mut Driver) {
    d.app().ui.mode = Mode::Edit;
    d.frames(4);
}

/// The accessible name of the header element `id`.
fn name_of(d: &mut Driver, role: Role, starts: &str) -> String {
    let node = d.harness.get_by(|n| n.role() == role && n.label().is_some_and(|l| l.starts_with(starts)));
    node.accesskit_node().label().unwrap_or_default().to_string()
}

fn header_text(d: &mut Driver, id: &str) -> String {
    d.find_element(id).and_then(|e| e["label"].as_str().map(str::to_string)).unwrap_or_else(|| panic!("no {id}"))
}

#[test]
fn vertical_media_dropped_on_an_empty_timeline_makes_a_vertical_sequence() {
    let dir = tmp("vertical");
    let still = dir.join("phone.png");
    image::RgbaImage::from_pixel(72, 128, image::Rgba([120, 60, 200, 255])).save(&still).unwrap();
    let mut d = Driver::open(Session::default(), builder());
    assert_eq!(d.app().session.prefs.general.new_sequence_shape, "matchMedia", "the default shape follows the media");
    edit_mode(&mut d);
    assert!(d.app().session.active_sequence().is_none());
    let [x, y, w, h] = d.element("panel.Timeline").expect("the timeline");
    let at = egui::pos2(x + w / 2.0, y + h / 2.0);
    d.harness.input_mut().events.push(egui::Event::PointerMoved(at));
    d.frames(1);
    d.harness.input_mut().dropped_files.push(std::sync::Arc::new(OsFile(still.clone())));
    d.frames(1);
    d.harness.input_mut().dropped_files.clear();
    d.frames(3);
    let status = d.app().ui.status.clone();
    let q = d.app().session.active_sequence().unwrap_or_else(|| panic!("a sequence was made: {status}"));
    assert!(q.settings.height > q.settings.width, "a vertical sequence from vertical media: {}×{}", q.settings.width, q.settings.height);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn header_shows_the_sequence_settings_and_opens_them_by_click_or_key() {
    let mut d = Driver::open(demo_session(), with_snapshots(builder()));
    edit_mode(&mut d);
    let st = d.app().session.active_sequence().unwrap().settings.clone();
    let shown = header_text(&mut d, "header.sequenceSettings");
    assert!(shown.contains(&st.width.to_string()) && shown.contains(&st.height.to_string()), "frame size in {shown}");
    assert!(shown.contains(&st.frame_rate.label()), "frame rate in {shown}");
    // a button whose name starts with what it shows
    let name = name_of(&mut d, Role::Button, &shown);
    assert!(name.starts_with(&shown), "{name}");
    save_snapshot(&mut d, 3, "sequence-header.png");
    d.click("header.sequenceSettings");
    assert_eq!(d.app().dialog, Some(Dialog::SequenceSettings), "the click opens Sequence Settings");
    d.app().dialog = None;
    d.frames(3);
    // the keyboard reaches it too
    d.harness.get_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(&shown))).focus();
    d.frames(3);
    d.harness.input_mut().events.push(egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    d.frames(3);
    assert_eq!(d.app().dialog, Some(Dialog::SequenceSettings), "Return on the focused settings opens them");
    d.app().dialog = None;
    // the header follows a change of the settings
    d.exec("sequence.settings", json!({"width": st.height, "height": st.width}));
    d.frames(3);
    let after = header_text(&mut d, "header.sequenceSettings");
    assert_ne!(after, shown, "the header follows the sequence");
}

#[test]
fn a_default_sequence_preset_chosen_in_settings_sets_new_sequences() {
    let mut d = Driver::open(demo_session(), builder());
    edit_mode(&mut d);
    d.menu("app.settings.general");
    assert!(d.has("settings.general.defaultSequence.enabled"), "the preset is in Settings ▸ General");
    d.app().ui.settings = None;
    d.frames(2);
    let before = d.app().session.active_sequence().unwrap().settings.clone();
    for (key, value) in [
        ("general.defaultSequence.width", json!(1080)),
        ("general.defaultSequence.height", json!(1920)),
        ("general.defaultSequence.timebase", json!("25")),
        ("general.defaultSequence.sampleRate", json!("44100")),
        ("general.defaultSequence.enabled", json!(true)),
    ] {
        d.exec("prefs.set", json!({"key": key, "value": value}));
    }
    d.exec("file.newSequence", json!({}));
    let made = d.app().session.active_sequence().unwrap().settings.clone();
    assert!(made.height > made.width, "the preset's vertical size: {}×{}", made.width, made.height);
    assert_ne!(made.frame_rate, before.frame_rate, "the preset's rate");
    assert!(made.sample_rate < before.sample_rate, "the preset's sample rate");
    // New Sequence… starts from the preset too
    d.menu("file.newSequence");
    let draft = d.app().ui.sequence_settings.clone();
    assert!(draft.new_sequence && draft.height > draft.width, "the dialog starts from the preset");
    // media still makes its own shape
    d.click("sequenceSettings.cancel");
}

#[test]
fn header_names_the_save_folder_and_the_last_auto_save_time() {
    let data = tmp("autosave");
    let mut s = Session::default();
    s.start_autosave(filmcraft_engine::autosave::AutosaveConfig::new(&data)).unwrap();
    s.execute("file.newProject", json!({"name": "Harbour cut"})).unwrap();
    let mut d = Driver::open(s, with_snapshots(builder()));
    edit_mode(&mut d);
    // an unsaved project shows the folder it will be saved in
    let folder = header_text(&mut d, "header.location");
    assert!(!folder.is_empty());
    assert!(!d.has("header.autoSave"), "no auto-save yet");
    d.exec("file.newSequence", json!({}));
    d.exec("file.autoSaveNow", json!({}));
    d.frames(3);
    let saved = header_text(&mut d, "header.autoSave");
    assert!(saved.chars().any(|c| c.is_ascii_digit()) && saved.contains(':'), "the time of the auto-save: {saved}");
    let node = d.harness.get_by_role_and_label(Role::Label, &saved);
    assert_eq!(node.accesskit_node().live(), Live::Polite, "a screen reader hears it change");
    save_snapshot(&mut d, 3, "sequence-header-autosave.png");
    // a saved project shows its own folder
    let project = data.join("Elsewhere");
    std::fs::create_dir_all(&project).unwrap();
    d.exec("file.saveAs", json!({"path": project.join("Harbour cut.fcproj").to_string_lossy()}));
    d.frames(3);
    let now = header_text(&mut d, "header.location");
    assert!(now.contains("Elsewhere") && now != folder, "{now}");
    d.app().session.shutdown();
    let _ = std::fs::remove_dir_all(&data);
}
