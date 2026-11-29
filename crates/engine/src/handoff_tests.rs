//! File ▸ Export ▸ For Handoff (`file.exportHandoff`, `file.handoffCheck`) and the audio
//! finishing handoff (`file.exportAudioFinishing`), end to end with real media.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Session;
use crate::media_test_util::{make_movie, session_with, tmp_dir};

/// Two short movies cut back to back on V1/A1 and a title above them.
fn setup(name: &str) -> (Session, PathBuf) {
    let dir = tmp_dir(name);
    let a = dir.join("a.mov");
    let b = dir.join("b.mov");
    make_movie(&a, filmcraft_media::DemoScene::Aurora, 64, 36, 24);
    make_movie(&b, filmcraft_media::DemoScene::Plasma, 64, 36, 24);
    let (mut s, _, _) = session_with(&[&a, &b]);
    s.execute("graphics.newText", json!({"text": "Opening line", "time": 0, "seconds": 1.0})).unwrap();
    (s, dir)
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// Rows of a TSV file as header → value maps.
fn tsv(path: &Path) -> (Vec<String>, Vec<Vec<String>>) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    let header: Vec<String> = lines.next().unwrap_or_default().split('\t').map(str::to_string).collect();
    let rows = lines.filter(|l| !l.is_empty()).map(|l| l.split('\t').map(str::to_string).collect()).collect();
    (header, rows)
}

fn column(header: &[String], name: &str) -> usize {
    header.iter().position(|h| h == name).unwrap_or_else(|| panic!("no column {name} in {header:?}"))
}

fn keys_of(entries: &Value) -> BTreeSet<String> {
    entries.as_array().unwrap().iter().filter_map(|e| e["key"].as_str().map(str::to_string)).collect()
}

#[test]
fn handoff_folder_holds_the_six_parts() {
    let (mut s, dir) = setup("handoff-parts");
    let folder = dir.join("Handoff");
    let r = s.execute("file.exportHandoff", json!({"path": folder.to_string_lossy(), "format": "fcp7xml", "referenceVideo": true, "wait": true})).unwrap();
    let got = names(&folder);
    for prefix in ["00_", "01_", "02_", "03_", "04_", "05_"] {
        assert!(got.iter().any(|n| n.starts_with(prefix)), "{prefix} missing from {got:?}");
    }
    let exchange = names(&folder.join("01_exchange"));
    assert!(exchange.iter().any(|n| n.ends_with(".xml")), "{exchange:?}");
    let readme = std::fs::read_to_string(folder.join("00_README.txt")).unwrap();
    assert!(exchange.iter().all(|n| readme.contains(n.as_str())), "the README names every exchange file");
    let reference = folder.join(r["referenceVideo"]["path"].as_str().map(|p| Path::new(p).file_name().unwrap().to_owned()).unwrap());
    assert!(std::fs::metadata(&reference).is_ok_and(|m| m.len() > 0), "{r}");
    let fonts = std::fs::read_to_string(folder.join("05_fonts.txt")).unwrap();
    let used: Vec<String> = crate::graphic_templates::fonts_used(&s).into_iter().map(|f| f.0).collect();
    assert!(!used.is_empty() && used.iter().all(|f| fonts.contains(f.as_str())), "{fonts}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn media_list_paths_resolve_inside_the_folder() {
    let (mut s, dir) = setup("handoff-media");
    let folder = dir.join("Handoff");
    s.execute("file.exportHandoff", json!({"path": folder.to_string_lossy(), "format": "otio"})).unwrap();
    let (header, rows) = tsv(&folder.join("02_media.tsv"));
    let rel = column(&header, "relativePath");
    let original = column(&header, "originalPath");
    assert_eq!(rows.len(), 2, "one row per used file: {rows:?}");
    let root = folder.canonicalize().unwrap();
    for row in &rows {
        let copy = folder.join(&row[rel]).canonicalize().unwrap_or_else(|e| panic!("{}: {e}", row[rel]));
        assert!(copy.starts_with(&root), "{copy:?} is outside {root:?}");
        assert_eq!(std::fs::metadata(&copy).unwrap().len(), std::fs::metadata(&row[original]).unwrap().len());
    }
    // the exchange file points at the copies, not at the originals
    let otio = names(&folder.join("01_exchange")).into_iter().find(|n| n.ends_with(".otio")).unwrap();
    let text = std::fs::read_to_string(folder.join("01_exchange").join(otio)).unwrap();
    assert!(rows.iter().all(|r| text.contains(&r[rel])), "{text}");

    // left in place: nothing is copied and the list says so
    let kept = dir.join("Kept");
    s.execute("file.exportHandoff", json!({"path": kept.to_string_lossy(), "format": "xml", "copyMedia": false})).unwrap();
    let (header, rows) = tsv(&kept.join("02_media.tsv"));
    let rel = column(&header, "relativePath");
    assert!(!kept.join("02_media").exists());
    assert!(rows.iter().all(|r| !Path::new(&r[rel]).exists() && !kept.join(&r[rel]).exists()), "{rows:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn records_carry_the_report_keys() {
    let (mut s, dir) = setup("handoff-records");
    let folder = dir.join("Handoff");
    let r = s.execute("file.exportHandoff", json!({"path": folder.to_string_lossy(), "format": "xml"})).unwrap();
    let reported = keys_of(&r["reportEntries"]);
    assert!(reported.contains("text.title"), "{}", r["reportEntries"]);
    let json: Value = serde_json::from_slice(&std::fs::read(folder.join("04_handoff.json")).unwrap()).unwrap();
    assert_eq!(keys_of(&json["entries"]), reported);
    let (header, rows) = tsv(&folder.join("04_handoff.tsv"));
    let template = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/verification/handoff/TEMPLATE.csv")).unwrap();
    let template: Vec<String> = template.lines().next().unwrap().split(',').map(str::to_string).collect();
    assert_eq!(header, template, "the records use the handoff template's columns");
    let key = column(&header, "element_key");
    let in_rows: BTreeSet<String> = rows.iter().map(|r| r[key].clone()).collect();
    assert_eq!(in_rows, reported);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_lost_title_is_in_the_pre_export_list() {
    let dir = tmp_dir("handoff-check");
    let a = dir.join("a.mov");
    make_movie(&a, filmcraft_media::DemoScene::Aurora, 64, 36, 24);
    let (mut s, _, _) = session_with(&[&a]);
    let titled = |r: &Value| r["items"].as_array().unwrap().iter().find(|i| i["key"] == "text.title").cloned();
    let before = s.execute("file.handoffCheck", json!({"format": "xml"})).unwrap();
    assert!(titled(&before).is_none(), "{before}");
    s.execute("graphics.newText", json!({"text": "Opening line", "time": 0, "seconds": 1.0})).unwrap();
    let after = s.execute("file.handoffCheck", json!({"format": "xml"})).unwrap();
    let item = titled(&after).unwrap_or_else(|| panic!("{after}"));
    let choices: Vec<&str> = item["choices"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(choices.contains(&"omit") && choices.contains(&"separate"), "{item}");
    // burning in is not offered: it is listed as unavailable, with a reason
    assert!(!choices.contains(&"burnIn"), "{item}");
    assert!(item["unavailable"].as_array().unwrap().iter().any(|u| u["choice"] == "burnIn" && u["why"].as_str().is_some_and(|w| !w.is_empty())));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn choices_write_separate_files_or_are_refused() {
    let (mut s, dir) = setup("handoff-choices");
    s.execute("captions.add", json!({"text": "Hello", "time": 0, "durationSeconds": 0.5})).unwrap();
    let check = s.execute("file.handoffCheck", json!({"format": "xml"})).unwrap();
    assert!(check["items"].as_array().unwrap().iter().any(|i| i["key"] == "text.captions"), "{check}");
    let folder = dir.join("Separate");
    let p = json!({"path": folder.to_string_lossy(), "format": "xml", "choices": {"text.title": "separate", "text.captions": "separate"}});
    s.execute("file.exportHandoff", p).unwrap();
    let exchange = names(&folder.join("01_exchange"));
    assert!(exchange.iter().any(|n| n.ends_with(".srt")), "{exchange:?}");
    let titles = exchange.iter().find(|n| n.contains("titles")).unwrap_or_else(|| panic!("{exchange:?}"));
    assert!(std::fs::read_to_string(folder.join("01_exchange").join(titles)).unwrap().contains("Opening line"));
    let omitted = dir.join("Omitted");
    s.execute("file.exportHandoff", json!({"path": omitted.to_string_lossy(), "format": "xml", "choices": {"text.title": "omit", "text.captions": "omit"}}))
        .unwrap();
    assert!(names(&omitted.join("01_exchange")).len() < exchange.len());
    // what cannot be done is refused, not reported as done
    let refused = s.execute("file.exportHandoff", json!({"path": dir.join("BurnIn").to_string_lossy(), "format": "xml", "choices": {"text.title": "burnIn"}}));
    assert!(refused.is_err());
    // an existing folder that is not empty is not written into
    assert!(s.execute("file.exportHandoff", json!({"path": folder.to_string_lossy(), "format": "xml"})).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn audio_finishing_remembers_its_last_settings() {
    let (mut s, dir) = setup("audio-finishing");
    let first = dir.join("first.aaf");
    let r = s
        .execute("file.exportAudioFinishing", json!({"path": first.to_string_lossy(), "handles": 12, "bitDepth": 16, "guideVideo": true, "wait": true}))
        .unwrap();
    assert!(first.exists(), "{r}");
    let guide = r["guideVideo"]["path"].as_str().unwrap_or_else(|| panic!("{r}"));
    assert!(std::fs::metadata(guide).is_ok_and(|m| m.len() > 0), "{r}");
    // the next export with no settings uses the ones from last time
    let second = dir.join("second.aaf");
    let r = s.execute("file.exportAudioFinishing", json!({"path": second.to_string_lossy(), "guideVideo": false})).unwrap();
    assert!(second.exists());
    assert_eq!(r["settings"]["handles"], json!(12), "{r}");
    assert_eq!(r["settings"]["bitDepth"], json!(16), "{r}");
    assert!(r["guideVideo"].is_null(), "{r}");
    let third = dir.join("third.aaf");
    let r = s.execute("file.exportAudioFinishing", json!({"path": third.to_string_lossy()})).unwrap();
    assert_eq!(r["settings"]["guideVideo"], json!(false), "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}
