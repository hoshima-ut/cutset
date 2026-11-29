//! Home, by the keyboard alone: Return opens the selected project, ↑↓ move the selection, typing
//! filters, Escape clears the filter before it leaves, and Return while an input method composes
//! belongs to the input method (`docs/architecture/editor-ux.md`, ホームの設計).

use std::path::PathBuf;

use crate::support::{Drive, Launch, driver, step};
use egui::accesskit::{Live, Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use filmcraft_ui_egui::state::Mode;
use serde_json::json;

driver!(Driver);

impl Driver {
    fn key(&mut self, key: &str) {
        self.ok("ui.key", json!({"key": key}));
        self.frames(3);
        self.settle();
    }

    /// Run passes until Home's opening in flight (read on a worker) has finished.
    fn settle(&mut self) {
        for _ in 0..2000 {
            if self.app().home_open.path().is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.frames(1);
        }
        panic!("the opening did not finish");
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

impl Driver {
    /// One frame with `key` pressed and released in it.
    fn key_frame(&mut self, key: egui::Key) {
        step(&mut self.harness, |raw| {
            for pressed in [true, false] {
                raw.events.push(egui::Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: egui::Modifiers::NONE });
            }
        });
    }

    /// What assistive technology hears for Home's row of `name` (a ListBoxOption).
    fn option(&mut self, name: &str) -> String {
        self.harness
            .query_all_by_role(Role::ListBoxOption)
            .map(|n| n.accesskit_node().label().unwrap_or_default())
            .find(|l| l.starts_with(name))
            .unwrap_or_else(|| panic!("no row {name}"))
    }

    /// The pin toggle of the row `name`: its toggled state.
    fn pinned(&mut self, name: &str) -> Option<Toggled> {
        let pins: Vec<(String, Option<Toggled>)> =
            self.harness.query_all_by_role(Role::CheckBox).map(|n| (n.accesskit_node().label().unwrap_or_default(), n.accesskit_node().toggled())).collect();
        pins.into_iter().find(|(l, _)| l.contains(name)).unwrap_or_else(|| panic!("no pin for {name}")).1
    }

    /// The id of the recent row labelled `name`.
    fn row_of(&mut self, name: &str) -> String {
        let rows = self.ok("ui.elements", json!({"prefix": "import.recent."}));
        rows.as_array().unwrap().iter().find(|e| e["label"] == name).and_then(|e| e["id"].as_str()).unwrap_or_else(|| panic!("no row {name}")).to_string()
    }
}

/// File services that hold every read of a project file until opened, so an opening stays in
/// flight for as long as a test needs.
#[derive(Clone, Default)]
struct Gate(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Gate {
    fn wait(&self, path: &str) {
        while path.ends_with(".fcproj") && !self.0.load(std::sync::atomic::Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    fn open(&self) {
        self.0.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

impl filmcraft_engine::Services for Gate {
    fn read_file(&self, path: &str) -> std::io::Result<Vec<u8>> {
        self.wait(path);
        filmcraft_engine::FsServices.read_file(path)
    }
    fn read_file_bounded(&self, path: &str, max: u64) -> std::io::Result<Vec<u8>> {
        self.wait(path);
        filmcraft_engine::FsServices.read_file_bounded(path, max)
    }
    fn read_range(&self, path: &str, offset: u64, len: usize) -> std::io::Result<Vec<u8>> {
        self.wait(path);
        filmcraft_engine::FsServices.read_range(path, offset, len)
    }
    fn file_size(&self, path: &str) -> std::io::Result<u64> {
        filmcraft_engine::FsServices.file_size(path)
    }
    fn write_file(&self, path: &str, data: &[u8]) -> std::io::Result<()> {
        filmcraft_engine::FsServices.write_file(path, data)
    }
}

#[test]
fn home_keeps_answering_while_a_project_opens_and_escape_or_cancel_call_it_off() {
    let mut d = Driver::demo();
    let (dir, _, beta) = two_projects(&mut d, "opening");
    let gate = Gate::default();
    let services = d.app().session.services.clone();
    d.app().session.services = std::sync::Arc::new(gate.clone());
    d.home();
    d.key_frame(egui::Key::Enter);
    d.frames(3);
    assert_eq!(d.app().home_open.path(), Some(beta.as_str()), "the file is read on a worker");
    assert_eq!((d.path(), d.app().ui.mode), (None, Mode::Import), "not open yet");
    assert!(d.option("beta cut").contains("Opening"), "{}", d.option("beta cut"));
    assert!(d.harness.query_by_role(Role::ProgressIndicator).is_some(), "the progress is a progress indicator");
    assert!(d.has("home.cancelOpen") && !d.has("home.open"), "{:?}", d.ids("home."));
    // Home keeps answering: typing still filters while the project opens
    d.type_text("beta");
    assert_eq!(d.rows(), ["beta cut.fcproj"]);
    assert_eq!(d.app().home_open.path(), Some(beta.as_str()));
    // Escape clears the filter first, then calls the opening off
    d.key_frame(egui::Key::Escape);
    d.frames(2);
    assert_eq!(d.app().home_open.path(), Some(beta.as_str()));
    d.key_frame(egui::Key::Escape);
    d.frames(2);
    assert!(d.app().home_open.path().is_none(), "Escape called the opening off");
    assert_eq!((d.path(), d.app().ui.mode), (None, Mode::Import));
    // once its read ends, a called-off opening still opens nothing
    gate.open();
    d.frames(5);
    assert_eq!(d.path(), None);
    assert!(!d.option("beta cut").contains("Opening"));
    // Cancel does the same
    let held = Gate::default();
    d.app().session.services = std::sync::Arc::new(held.clone());
    d.key_frame(egui::Key::Enter);
    d.frames(2);
    d.click("home.cancelOpen");
    d.frames(2);
    assert!(d.app().home_open.path().is_none(), "Cancel called it off");
    assert_eq!(d.path(), None);
    held.open();
    d.app().session.services = services;
    d.key("Enter");
    assert_eq!((d.path(), d.app().ui.mode), (Some(beta), Mode::Edit), "Return opens once the file is read");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_project_open_on_another_machine_is_marked_and_offers_a_copy_or_open_anyway() {
    use filmcraft_engine::project_marker::{self, Marker};
    let mut d = Driver::demo();
    let (dir, _, beta) = two_projects(&mut d, "elsewhere");
    let original = std::path::Path::new(&beta);
    assert!(!project_marker::marker_path(original).exists(), "this app's own marker went when it left the project");
    // another machine has beta open (a marker as its app writes it)
    let now = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let theirs = Marker { format: 1, app: "Cutset".into(), machine: "edit-bay-2".into(), pid: 4242, opened: now.clone(), refreshed: now };
    std::fs::write(project_marker::marker_path(original), serde_json::to_vec(&theirs).unwrap()).unwrap();
    d.home();
    for _ in 0..400 {
        if d.option("beta cut").contains("edit-bay-2") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        d.frames(1);
    }
    assert!(d.option("beta cut").contains("Open on edit-bay-2"), "{}", d.option("beta cut"));
    assert!(d.has("home.openCopy") && d.has("home.openAnyway") && !d.has("home.open"), "{:?}", d.ids("home."));
    // Return opens a copy beside it; the original and its marker are left alone
    let before = std::fs::read(&beta).unwrap();
    d.key("Enter");
    let copy = d.path().expect("the copy is open");
    assert!(copy != beta && std::path::Path::new(&copy).parent() == original.parent(), "{copy}");
    assert_eq!(d.app().ui.mode, Mode::Edit);
    assert_eq!(project_marker::read(std::path::Path::new(&copy)).map(|m| m.pid), Some(std::process::id()), "the copy is marked as ours");
    assert_eq!(std::fs::read(&beta).unwrap(), before);
    assert_eq!(project_marker::read(original), Some(theirs.clone()));
    // Open Anyway opens the original, and their marker stays theirs
    d.home();
    // the copy is the newest row now; beta is the next
    d.key("ArrowDown");
    let row = d.row_of("beta cut.fcproj");
    d.click(&row);
    d.frames(2);
    d.settle();
    assert_ne!(d.path().as_deref(), Some(beta.as_str()), "a click on a marked row does not open it");
    d.click("home.openAnyway");
    d.frames(2);
    d.settle();
    assert_eq!(d.path().as_deref(), Some(beta.as_str()));
    assert_eq!(project_marker::read(original), Some(theirs));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_project_that_cannot_open_offers_locate_and_remove_from_list() {
    let mut d = Driver::demo();
    let (dir, alpha, beta) = two_projects(&mut d, "cannot");
    let gamma = dir.join("gamma cut.fcproj").to_string_lossy().into_owned();
    std::fs::copy(&beta, &gamma).unwrap();
    std::fs::remove_file(&beta).unwrap();
    std::fs::write(&alpha, b"{ not a project").unwrap();
    d.home();
    // the missing file: a state word on the row, Locate and Remove from List instead of Open
    assert!(d.option("beta cut").contains("File not found"));
    assert!(d.has("home.locateProject") && d.has("home.forget") && !d.has("home.open"));
    // the broken file: Return tries it once, then the row says it cannot open, interrupting
    d.key("ArrowDown");
    d.key("Enter");
    d.frames(2);
    assert_eq!((d.path(), d.app().ui.mode), (None, Mode::Import));
    assert!(d.option("alpha cut").contains("Can't open"), "{}", d.option("alpha cut"));
    let loud = d.harness.query_all_by_label_contains("Can't open").any(|n| n.accesskit_node().live() == Live::Assertive);
    assert!(loud, "the state is announced assertively");
    d.click("home.forget");
    assert_eq!(d.rows(), ["beta cut.fcproj"], "Remove from List takes the row off");
    assert!(!d.app().session.prefs.general.recent_projects.contains(&alpha));
    // Locate… picks the moved file: it opens, and the stale row goes
    let picked = gamma.clone();
    d.app().hooks.pick_open_project = Some(Box::new(move || Some(picked.clone())));
    d.click("home.locateProject");
    d.frames(3);
    d.settle();
    assert_eq!((d.path(), d.app().ui.mode), (Some(gamma), Mode::Edit));
    assert!(!d.app().session.prefs.general.recent_projects.contains(&beta), "the old place is forgotten");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_media_check_runs_in_the_background_and_updates_the_row() {
    let mut d = Driver::demo();
    let dir = std::env::temp_dir().join(format!("fc-home-{}-check", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    d.app().session.prefs_path = Some(dir.join("preferences.json"));
    let (a, b) = (dir.join("a.mov"), dir.join("b.mov"));
    crate::media_ui::make_movie(&a, filmcraft_media::DemoScene::Aurora, 64, 36, 4);
    crate::media_ui::make_movie(&b, filmcraft_media::DemoScene::CityNight, 64, 36, 4);
    // the demo project (with its sequence) and two movie files
    d.exec("file.import", json!({"paths": [a.to_string_lossy(), b.to_string_lossy()]}));
    let project = dir.join("check cut.fcproj").to_string_lossy().into_owned();
    d.exec("file.saveAs", json!({"path": project}));
    // leaving keeps the facts: nothing missing then
    d.click("header.home");
    d.exec("file.newProject", json!({"name": "Scratch"}));
    assert_eq!(d.app().ui.mode, Mode::Edit);
    assert!(!d.app().home_check.running(), "leaving Home stops the check");
    std::fs::remove_file(&b).unwrap();
    d.home();
    for _ in 0..400 {
        if d.option("check cut").contains("missing") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        d.frames(1);
    }
    assert!(d.option("check cut").contains("1 media files missing"), "{}", d.option("check cut"));
    // the new result is kept, so the next Home shows it first
    let facts = filmcraft_ui_egui::home_thumbs::facts_file(d.app(), &project).unwrap();
    assert_eq!(filmcraft_ui_egui::home_facts::load(&facts).map(|f| f.missing_media), Some(1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pinned_projects_come_first_and_the_pin_is_a_toggle_by_keyboard() {
    let mut d = Driver::demo();
    let (dir, alpha, _) = two_projects(&mut d, "pin");
    d.home();
    assert_eq!(d.rows(), ["beta cut.fcproj", "alpha cut.fcproj"]);
    assert_eq!(d.pinned("alpha cut"), Some(Toggled::False));
    let pin = d.row_of("alpha cut.fcproj").replace("import.recent.", "home.pin.");
    d.click(&pin);
    assert_eq!(d.app().session.prefs.general.pinned_projects, std::slice::from_ref(&alpha), "kept in the preferences");
    assert_eq!(d.rows(), ["alpha cut.fcproj", "beta cut.fcproj"], "pinned first, then recent");
    assert_eq!(d.pinned("alpha cut"), Some(Toggled::True));
    // the selected row's pin is the next stop after the filter field; Space toggles it
    d.key("Tab");
    d.key("Space");
    assert!(d.app().session.prefs.general.pinned_projects.is_empty(), "unpinned by keyboard");
    assert_eq!(d.rows(), ["beta cut.fcproj", "alpha cut.fcproj"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `project`'s auto-save, as the auto-save worker names it, in the Auto-Save folder beside it.
fn auto_save_of(project: &str) -> PathBuf {
    let project = std::path::Path::new(project);
    let versions = project.parent().unwrap().join("Auto-Save");
    std::fs::create_dir_all(&versions).unwrap();
    let stem = project.file_stem().unwrap().to_string_lossy();
    let version = versions.join(format!("{stem}-2026-11-28_10-00-00-1795860000.fcproj"));
    std::fs::copy(project, &version).unwrap();
    version
}

#[test]
fn recovery_versions_are_offered_only_for_a_project_that_has_them_and_open_its_list() {
    let mut d = Driver::demo();
    let (dir, alpha, beta) = two_projects(&mut d, "recovery");
    let version = auto_save_of(&alpha);
    std::fs::write(&alpha, b"{ not a project").unwrap();
    std::fs::remove_file(&beta).unwrap();
    d.home();
    // beta cannot open either, but has no versions
    assert!(d.option("beta cut").contains("File not found"));
    assert!(d.has("home.forget") && !d.has("home.recoveryVersions"), "{:?}", d.ids("home."));
    d.key("ArrowDown");
    d.key("Enter");
    d.frames(2);
    assert!(d.option("alpha cut").contains("Can't open"));
    assert!(d.has("home.recoveryVersions"), "{:?}", d.ids("home."));
    assert!(d.harness.query_by_role_and_label(Role::Button, "Recovery Versions…").is_some(), "a button named as it reads");
    // by keyboard: the filter field, the row's pin, then Recovery Versions…, first for a damaged file
    for _ in 0..2 {
        d.key("Tab");
    }
    d.key("Space");
    d.frames(2);
    let rows = d.ids("recoveryVersions.row.");
    assert_eq!(rows.len(), 1, "the list of alpha's versions: {rows:?}");
    assert_eq!(d.app().file_dialogs.versions.project.as_deref(), Some(alpha.as_str()));
    let before = std::fs::read(&version).unwrap();
    d.click("recoveryVersions.openCopy");
    let opened = d.path().expect("a project is open");
    assert!(opened != alpha && std::path::Path::new(&opened).is_file(), "{opened}");
    assert_eq!(d.app().ui.mode, Mode::Edit, "from Home the copy opens for editing");
    assert_eq!(std::fs::read(&version).unwrap(), before, "the version is not written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The primary button of a project that cannot open: the big one at the top, beside the name.
fn primary_first(d: &mut Driver, primary: &str, other: &str) {
    let (p, o) = (d.expect_rect(primary), d.expect_rect(other));
    assert!(p[1] < o[1] && p[3] > o[3], "{primary} {p:?} is not the primary button above {other} {o:?}");
}

#[test]
fn a_damaged_file_leads_with_its_recovery_versions_and_a_missing_one_with_locate() {
    let mut d = Driver::demo();
    let (dir, alpha, beta) = two_projects(&mut d, "recovery-primary");
    auto_save_of(&alpha);
    auto_save_of(&beta);
    std::fs::write(&alpha, b"{ not a project").unwrap();
    std::fs::remove_file(&beta).unwrap();
    d.home();
    // beta's file is gone: finding it is the next step, its versions come after
    assert!(d.option("beta cut").contains("File not found"));
    primary_first(&mut d, "home.locateProject", "home.recoveryVersions");
    // alpha's file is there but damaged: its versions are the next step
    d.key("ArrowDown");
    d.key("Enter");
    d.frames(2);
    assert!(d.option("alpha cut").contains("Can't open"));
    primary_first(&mut d, "home.recoveryVersions", "home.locateProject");
    assert!(d.harness.query_by_role_and_label(Role::Button, "Recovery Versions…").is_some());
    // Return still tries the project again rather than pressing the primary button
    d.key("Enter");
    d.frames(2);
    assert!(d.app().file_dialogs.versions.project.is_none(), "Return opened the versions");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_recovery_action_goes_when_the_versions_go() {
    let mut d = Driver::demo();
    let (dir, alpha, beta) = two_projects(&mut d, "recovery-gone");
    let version = auto_save_of(&beta);
    std::fs::remove_file(&beta).unwrap();
    d.home();
    assert!(d.option("beta cut").contains("File not found"));
    assert!(d.has("home.recoveryVersions"));
    std::fs::remove_file(&version).unwrap();
    d.frames(3);
    assert!(!d.has("home.recoveryVersions"), "nothing to open, nothing offered");
    assert!(d.has("home.forget"));
    let _ = (alpha, std::fs::remove_dir_all(&dir));
}

/// #61: media imported while Home shows (here by the command, as Cmd+I or the command search
/// would) opens in Edit as a sequence holding it; before, the Project panel filled silently and
/// Edit showed "no sequence".
#[test]
fn media_imported_on_home_opens_in_edit_as_a_sequence() {
    let mut d = Driver::demo();
    let dir = std::env::temp_dir().join(format!("fc-home-{}-import", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.mov");
    crate::media_ui::make_movie(&a, filmcraft_media::DemoScene::Aurora, 64, 36, 4);
    d.exec("file.newProject", json!({"name": "Fresh"}));
    d.home();
    assert!(d.app().session.active_sequence().is_none(), "a new project has no sequence");
    d.exec("file.import", json!({"paths": [a.to_string_lossy()]}));
    d.frames(3);
    assert_eq!(d.app().ui.mode, Mode::Edit, "the import moves on to Edit");
    let seq = d.app().session.active_sequence().expect("a sequence was made from the import").clone();
    let placed: usize = seq.video_tracks.iter().map(|t| t.items.len()).sum();
    assert!(placed >= 1, "the imported clip is on the timeline");
    // coming back to Home with that project open does not make another sequence
    let sequences = d.app().session.project.sequences().count();
    d.home();
    d.frames(3);
    assert_eq!(d.app().session.project.sequences().count(), sequences);
    let _ = std::fs::remove_dir_all(&dir);
}
