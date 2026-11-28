//! Report entries carry the element key of the handoff element list (`edit.speed`, `text.title`, …)
//! and where the loss happened (sequence, track, clip), so an import or export report can be
//! matched against the handoff records without reading its wording.

use crate::support;

use filmcraft_interchange::aaf::{self, AafOptions};
use filmcraft_interchange::{ExportOptions, Format, ImportOptions, Location, Report, export, import};
use filmcraft_project::{ItemId, ItemKind, Keyframe, Label, ParamValue, Project, TrackKind, TransitionAlign, find_effect};
use filmcraft_time::FrameRate;
use support::*;

const RATE: FrameRate = FrameRate::FPS_24;
const XML_RATE: &str = "<rate><timebase>24</timebase><ntsc>FALSE</ntsc></rate>";

/// Locations of the entries filed under `key`.
fn located<'a>(report: &'a Report, key: &str) -> Vec<&'a Location> {
    report.entries.iter().filter(|e| e.key.as_deref() == Some(key)).filter_map(|e| e.location.as_ref()).collect()
}

fn names(loc: &Location, sequence: &str, track: &str, clip: u32) -> bool {
    loc.sequence.as_deref() == Some(sequence) && loc.track.as_deref() == Some(track) && loc.clip == Some(clip)
}

fn clipitem(name: &str, start: i64, end: i64, file: &str, extra: &str) -> String {
    format!(
        "<clipitem><name>{name}</name>{XML_RATE}<start>{start}</start><end>{end}</end><in>0</in><out>{}</out>\
         <file id=\"{file}\"><name>{file}.mov</name><pathurl>file:///m/{file}.mov</pathurl>{XML_RATE}<duration>2400</duration>\
         <media><video><samplecharacteristics><width>1920</width><height>1080</height></samplecharacteristics></video>\
         <audio><channelcount>2</channelcount></audio></media></file>{extra}</clipitem>",
        end - start
    )
}

/// "Main Edit": V1 holds a plain clip and then a clip with a speed ramp (time remap keyframes);
/// A2 holds a clip with an audio effect Cutset does not have.
fn premiere_doc() -> String {
    let ramp = "<filter><effect><name>Time Remap</name><effectid>timeremap</effectid><mediatype>video</mediatype>\
        <parameter><parameterid>variablespeed</parameterid><value>1</value></parameter>\
        <parameter><parameterid>speed</parameterid><value>100</value>\
        <keyframe><when>0</when><value>100</value></keyframe><keyframe><when>24</when><value>50</value></keyframe></parameter>\
        </effect></filter>";
    let foreign = "<filter><effect><name>Vendor Shimmer</name><effectid>vendor.shimmer</effectid><effecttype>filter</effecttype>\
        <mediatype>audio</mediatype></effect></filter>";
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE xmeml>
<xmeml version="4"><sequence><name>Main Edit</name>{XML_RATE}<media>
<video><track>{}{}</track></video>
<audio><track>{}</track><track>{}</track></audio>
</media></sequence></xmeml>"#,
        clipitem("plain", 0, 24, "a", ""),
        clipitem("ramped", 24, 72, "b", ramp),
        clipitem("plain", 0, 24, "a", ""),
        clipitem("shimmer", 0, 48, "c", foreign),
    )
}

#[test]
fn fcp7_import_files_a_speed_ramp_under_edit_speed_at_its_clip() {
    let (_, report) = import(premiere_doc().as_bytes(), Format::Fcp7Xml, None).unwrap();
    let speed = located(&report, "edit.speed");
    assert!(speed.iter().any(|l| names(l, "Main Edit", "V1", 2)), "{speed:?}\n{report}");
    assert!(!speed.iter().any(|l| l.clip == Some(1)), "the plain clip lost nothing: {speed:?}");
}

#[test]
fn fcp7_import_files_a_foreign_effect_at_its_audio_track() {
    let (_, report) = import(premiere_doc().as_bytes(), Format::Fcp7Xml, None).unwrap();
    let effects = located(&report, "origin.effect");
    assert!(effects.iter().any(|l| names(l, "Main Edit", "A2", 1)), "{effects:?}\n{report}");
}

/// "Cut": V1 a clip with a speed ramp, V2 a title.
fn project_with_losses() -> (Project, ItemId) {
    let mut p = Project::new("Losses");
    let s = sequence(&mut p, "Cut", RATE, false);
    let a = media(&mut p, "/m/a.mov", true, true, RATE);
    let graphic = p.add_item("Graphic", Label::Rose, ItemKind::Graphic { width: 1920, height: 1080, rate: RATE }, None);
    let ramped = clip(&mut p, s, TrackKind::Video, 0, a, 0..48, 0);
    let title = clip(&mut p, s, TrackKind::Video, 1, graphic, 12..36, 0);
    let q = p.sequence_mut(s).unwrap();
    let (_, t) = q.find_item_mut(title).unwrap();
    t.name = "Opening".into();
    t.effects.push(find_effect("graphic_text").unwrap().instance());
    let (_, c) = q.find_item_mut(ramped).unwrap();
    c.speed = 2.0;
    let mut remap = find_effect("time_remap").unwrap().instance();
    let speed = remap.params.get_mut("speed").unwrap();
    speed.keyframes.push(Keyframe::new(f(RATE, 0), ParamValue::Float(100.0)));
    speed.keyframes.push(Keyframe::new(f(RATE, 24), ParamValue::Float(200.0)));
    c.effects.retain(|e| e.effect != "time_remap");
    c.effects.push(remap);
    (p, s)
}

#[test]
fn fcp7_export_files_the_title_and_the_speed_ramp_at_their_clips() {
    let (p, s) = project_with_losses();
    let (_, report) = export(&p, s, Format::Fcp7Xml, &ExportOptions::default()).unwrap();
    assert!(located(&report, "text.title").iter().any(|l| names(l, "Cut", "V2", 1)), "{report}");
    assert!(located(&report, "edit.speed").iter().any(|l| names(l, "Cut", "V1", 1)), "{report}");
}

#[test]
fn aaf_export_files_the_title_and_the_speed_change_at_their_clips() {
    let (p, s) = project_with_losses();
    let (_, report) = aaf::export(&p, s, &AafOptions::default()).unwrap();
    assert!(located(&report, "text.title").iter().any(|l| names(l, "Cut", "V2", 1)), "{report}");
    assert!(located(&report, "edit.speed").iter().any(|l| names(l, "Cut", "V1", 1)), "{report}");
}

#[test]
fn aaf_import_files_an_unknown_transition_at_its_track() {
    let mut p = Project::new("Wipes");
    let s = sequence(&mut p, "Cut", RATE, false);
    let a = media(&mut p, "/m/a.mov", true, true, RATE);
    let b = media(&mut p, "/m/b.mov", true, true, RATE);
    let first = clip(&mut p, s, TrackKind::Video, 0, a, 0..48, 0);
    let second = clip(&mut p, s, TrackKind::Video, 0, b, 48..96, 24);
    // a document from another application names a transition Cutset does not have
    transition(&mut p, s, (TrackKind::Video, 0), "cross_dissolve", (Some(first), Some(second)), 36..60, TransitionAlign::CenterAtCut);
    p.sequence_mut(s).unwrap().video_tracks[0].transitions[0].effect.effect = "vendor_page_curl".into();
    let (bytes, _) = aaf::export(&p, s, &AafOptions::default()).unwrap();
    let (_, _, report) = aaf::import(&bytes, &ImportOptions::default()).unwrap();
    let transitions = located(&report, "edit.transition");
    assert!(transitions.iter().any(|l| l.sequence.as_deref() == Some("Cut") && l.track.as_deref() == Some("V1")), "{transitions:?}\n{report}");
}

#[test]
fn entries_without_a_key_serialize_as_before() {
    let mut report = Report::default();
    report.push_n(filmcraft_interchange::Level::Info, "further diagnostics omitted", 1);
    let json = serde_json::to_value(&report).unwrap();
    let entry = json["entries"][0].as_object().unwrap();
    assert!(!entry.contains_key("key") && !entry.contains_key("location"), "{json}");
    // and a report written before the fields existed still reads
    let old: Report = serde_json::from_str(r#"{"entries":[{"level":"Warning","message":"m","count":2}]}"#).unwrap();
    assert!(old.entries[0].key.is_none() && old.entries[0].location.is_none());
}
