//! #34: one `effects.setParam` with a `clips` array sets the parameter on every listed clip as one
//! undo step, and leaves clips on locked tracks alone.

use super::*;
use filmcraft_project::ClipId;
use serde_json::json;

const SECOND: i64 = 254_016_000_000;

/// Three one-second clips on V1 with opacities 100, 60 and 30, and a fourth on V2.
fn fixture() -> (Session, Vec<u64>) {
    let mut s = Session::default();
    s.execute("file.newProject", json!({"name": "Multi"})).unwrap();
    s.execute("file.newSequence", json!({"name": "Sequence", "fps": 25, "video": 2, "audio": 0, "width": 16, "height": 16})).unwrap();
    s.execute("file.newOfflineFile", json!({"name": "Media", "seconds": 10, "fps": 25, "video": true, "audio": false, "width": 16, "height": 16})).unwrap();
    let item = s.project.items.values().find(|i| i.as_media().is_some()).map(|i| i.id.0).unwrap();
    for (track, k) in [("V1", 0), ("V1", 1), ("V1", 2), ("V2", 0)] {
        s.execute("timeline.place", json!({"item": item, "track": track, "time": k * SECOND, "sourceIn": 0, "duration": SECOND})).unwrap();
    }
    let q = s.active_sequence().unwrap();
    let mut clips: Vec<u64> = q.video_tracks[0].items.iter().map(|i| i.id.0).collect();
    clips.push(q.video_tracks[1].items[0].id.0);
    for (c, v) in clips.iter().zip([100.0, 60.0, 30.0]) {
        s.execute("effects.setParam", json!({"clip": c, "effect": "opacity", "param": "opacity", "value": v})).unwrap();
    }
    (s, clips)
}

fn opacity(s: &Session, clip: u64) -> f64 {
    let it = s.active_sequence().unwrap().find_item(ClipId(clip)).unwrap().1;
    it.effect("opacity").unwrap().param("opacity").unwrap().value_at(it.effect_time_at(it.start)).as_f64().unwrap()
}

#[test]
fn one_command_sets_every_clip_and_one_undo_restores_them() {
    let (mut s, clips) = fixture();
    let three = &clips[..3];
    let before: Vec<f64> = three.iter().map(|&c| opacity(&s, c)).collect();
    let other = opacity(&s, clips[3]);
    s.execute("effects.setParam", json!({"clips": three, "effect": "opacity", "param": "opacity", "value": 50})).unwrap();
    assert!(three.iter().all(|&c| opacity(&s, c) == 50.0), "every listed clip takes the value");
    assert_eq!(opacity(&s, clips[3]), other, "a clip not listed keeps its value");
    s.undo();
    let after: Vec<f64> = three.iter().map(|&c| opacity(&s, c)).collect();
    assert_eq!(after, before, "one undo brings back every clip's value");
}

fn position(s: &Session, clip: u64) -> (f64, f64) {
    let it = s.active_sequence().unwrap().find_item(ClipId(clip)).unwrap().1;
    let v = it.effect("motion").unwrap().param("position").unwrap().value_at(it.effect_time_at(it.start)).as_vec2().unwrap();
    (v.x, v.y)
}

/// Position X typed for clips whose Y differ: every clip gets that X and keeps its own Y.
#[test]
fn one_axis_of_a_point_keeps_each_clips_other_axis() {
    let (mut s, clips) = fixture();
    for (c, y) in clips.iter().zip([10.0, 20.0]) {
        s.execute("effects.setParam", json!({"clip": c, "param": "position", "value": [1.0, y]})).unwrap();
    }
    s.execute("effects.setParam", json!({"clips": &clips[..2], "param": "position", "axis": "x", "value": 7})).unwrap();
    assert_eq!(position(&s, clips[0]), (7.0, 10.0));
    assert_eq!(position(&s, clips[1]), (7.0, 20.0));
}

#[test]
fn clips_on_a_locked_track_are_skipped_and_reported() {
    let (mut s, clips) = fixture();
    s.execute("timeline.setTrack", json!({"track": "V2", "locked": true})).unwrap();
    let locked_before = opacity(&s, clips[3]);
    let r = s.execute("effects.setParam", json!({"clips": [clips[0], clips[3]], "effect": "opacity", "param": "opacity", "value": 40})).unwrap();
    assert_eq!(opacity(&s, clips[0]), 40.0);
    assert_eq!(opacity(&s, clips[3]), locked_before, "the locked clip is left alone");
    assert_eq!(r["skipped"], json!([clips[3]]), "the result names the skipped clip: {r}");
    let e = s.execute("effects.setParam", json!({"clips": [clips[3]], "effect": "opacity", "param": "opacity", "value": 40})).unwrap_err();
    assert!(e.to_string().contains("locked"), "{e}");
}
