//! #41: clip names stay clear of the marks on a clip, transitions show their name only when all of
//! it fits, and the tracks take up the spare height of the Timeline unless their heights were set
//! by hand.

use crate::support::{Drive, Launch, builder, demo_session, driver, painted_texts};
use filmcraft_project::TrackKind;
use filmcraft_ui_egui::FilmcraftApp;
use serde_json::json;

driver!(Driver);

impl Driver {
    fn app(&self) -> &FilmcraftApp {
        self.harness.state()
    }

    fn try_rect(&mut self, id: &str) -> Option<egui::Rect> {
        let v = self.ok("ui.elements", json!({"prefix": id}));
        let e = v.as_array()?.iter().find(|e| e["id"] == json!(id))?.clone();
        let r: Vec<f32> = e["rect"].as_array()?.iter().filter_map(|n| n.as_f64()).map(|n| n as f32).collect();
        Some(egui::Rect::from_min_size(egui::pos2(r[0], r[1]), egui::vec2(r[2], r[3])))
    }

    fn rect(&mut self, id: &str) -> egui::Rect {
        self.try_rect(id).unwrap_or_else(|| panic!("no element {id}"))
    }

    /// The rows of the last frame: (kind, rect, the part its pane shows).
    fn rows(&self) -> Vec<(TrackKind, egui::Rect, egui::Rect)> {
        let layout = self.app().tl.layout.clone().expect("layout");
        layout.rows.iter().map(|r| (r.kind, r.rect, layout.shown(r))).collect()
    }

    fn row_height(&self, kind: TrackKind) -> f32 {
        self.rows().iter().find(|r| r.0 == kind).map(|r| r.1.height()).expect("a row of that kind")
    }
}

fn text_rect(t: &egui::epaint::TextShape) -> egui::Rect {
    t.galley.rect.translate(t.pos.to_vec2())
}

#[test]
fn a_long_clip_name_is_cut_short_of_the_fx_badge() {
    let mut d = Driver::demo();
    let clip = {
        let q = d.app().session.active_sequence().unwrap();
        q.video_tracks.iter().flat_map(|t| &t.items).find(|it| it.has_standard_effects()).expect("a demo clip with effects").id
    };
    let name = "とても長い日本語のクリップ名 Very long clip name that cannot fit";
    d.ok("engine.execute", json!({"command": "clip.rename", "params": {"clip": clip.0, "name": name}}));
    d.frames(3);
    let body = d.rect(&format!("timeline.clip.{}", clip.0));
    let texts = painted_texts(&d.harness);
    let inside = |t: &&egui::epaint::TextShape| body.contains(text_rect(t).center());
    let badge = texts.iter().filter(inside).find(|t| t.galley.text() == "fx").map(text_rect).expect("the fx badge is drawn");
    let label = texts.iter().filter(inside).find(|t| t.galley.text().starts_with("とても")).expect("the name is drawn");
    let label_rect = text_rect(label);
    assert!(label.galley.elided, "a name that does not fit is cut with an ellipsis");
    assert!(!label_rect.intersects(badge), "the name {label_rect:?} stays clear of the badge {badge:?}");
    assert!(label_rect.max.x < badge.min.x, "and ends left of it");
    assert!(body.contains_rect(label_rect.shrink(0.5)), "the name is inside its clip {body:?}: {label_rect:?}");
}

#[test]
fn a_transition_shows_its_name_whole_or_not_at_all() {
    let mut d = Driver::demo();
    let (ids, names): (Vec<u64>, Vec<String>) = d
        .app()
        .session
        .active_sequence()
        .unwrap()
        .all_tracks()
        .flat_map(|t| t.transitions.iter().map(|x| (x.id.0, x.effect.def().map_or_else(|| x.effect.effect.clone(), |d| d.name.to_string()))))
        .unzip();
    assert!(!ids.is_empty(), "the demo has transitions");
    // zoomed out, so some of them are too narrow for their name
    for pps in [8.0, 40.0, 200.0] {
        d.ok("ui.set", json!({"timeline": {"pps": pps}}));
        d.frames(30);
        let texts = painted_texts(&d.harness);
        for id in &ids {
            let Some(r) = d.ok("ui.elements", json!({"prefix": format!("timeline.transition.{id}")})).as_array().and_then(|a| a.first().cloned()) else {
                continue;
            };
            let v: Vec<f32> = r["rect"].as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect();
            let tr = egui::Rect::from_min_size(egui::pos2(v[0], v[1]), egui::vec2(v[2], v[3]));
            for t in texts.iter().filter(|t| tr.contains(t.pos) && names.iter().any(|n| n == t.galley.text())) {
                assert!(tr.contains_rect(text_rect(t)), "at {pps} pps, {:?} reaches out of its transition {tr:?}", t.galley.text());
            }
        }
    }
}

#[test]
fn on_compact_tracks_the_clip_names_keep_clear_of_the_transitions() {
    let mut d = Driver::demo();
    // compact tracks: the transitions cover the whole height, the name band included
    d.ok("ui.set", json!({"timeline": {"videoTrackHeight": 30.0, "audioTrackHeight": 30.0, "pps": 60.0}}));
    d.frames(30);
    let (names, transitions): (Vec<String>, Vec<u64>) = {
        let q = d.app().session.active_sequence().unwrap();
        (
            q.all_tracks().flat_map(|t| t.items.iter().map(|it| it.name.clone())).collect(),
            q.all_tracks().flat_map(|t| t.transitions.iter().map(|x| x.id.0)).collect(),
        )
    };
    let covers: Vec<egui::Rect> = transitions.iter().filter_map(|id| d.try_rect(&format!("timeline.transition.{id}"))).collect();
    assert!(!covers.is_empty(), "transitions are in view");
    let texts = painted_texts(&d.harness);
    let drawn: Vec<_> = texts.iter().filter(|t| names.iter().any(|n| n == t.galley.text())).collect();
    assert!(!drawn.is_empty(), "clip names are drawn");
    for t in drawn {
        let r = text_rect(t);
        for c in &covers {
            assert!(!r.intersects(c.shrink(0.5)), "{:?} at {r:?} runs under the transition {c:?}", t.galley.text());
        }
    }
}

/// The heights the tracks are set to and the ones they are shown at.
fn set_and_shown(d: &Driver) -> ((f32, f32), (f32, f32)) {
    let v = &d.app().ui.timeline;
    ((v.video_track_h, v.audio_track_h), (d.row_height(TrackKind::Video), d.row_height(TrackKind::Audio)))
}

#[test]
fn the_tracks_take_up_the_spare_height_keeping_their_ratio() {
    let mut d = Driver::open(demo_session(), builder().with_size(egui::vec2(1600.0, 1400.0)));
    d.frames(3);
    let ((vh, ah), (v, a)) = set_and_shown(&d);
    assert!(v > vh && a > ah, "the tracks grow into the spare height: video {vh} -> {v}, audio {ah} -> {a}");
    assert!(((v / a) - (vh / ah)).abs() < 0.01, "video and audio keep their ratio: {} vs {}", v / a, vh / ah);
    let mix = d.rect("timeline.mix.volume");
    let last = d.rows().iter().filter(|r| r.0 == TrackKind::Audio).map(|r| r.1.max.y).fold(f32::MIN, f32::max);
    assert!(last <= mix.min.y && mix.min.y - last < a / 2.0, "no empty band between the last audio track ({last}) and the Mix row ({})", mix.min.y);
}

#[test]
fn no_track_with_clips_is_hidden_in_the_usual_window() {
    let mut d = Driver::demo();
    let ((vh, ah), (v, a)) = set_and_shown(&d);
    assert!(((v / a) - (vh / ah)).abs() < 0.01, "video and audio keep their ratio: {} vs {}", v / a, vh / ah);
    // every track that holds clips is in view (empty ones past them may scroll out when room is
    // short), the last audio one down to the Mix row
    let layout = d.app().tl.layout.clone().expect("layout");
    let seq = d.app().session.active_sequence().unwrap().clone();
    let used: Vec<_> = layout.rows.iter().filter(|r| seq.track(r.track).is_some_and(|t| !t.items.is_empty())).collect();
    assert!(used.iter().filter(|r| r.kind == TrackKind::Audio).count() >= 2, "the demo has two audio tracks with clips");
    for r in &used {
        let shown = layout.shown(r);
        assert!((shown.height() - r.rect.height()).abs() < 0.5, "a {:?} track is hidden: {:?} shows {shown:?}", r.kind, r.rect);
    }
    let mix = d.rect("timeline.mix.volume");
    let last = used.iter().filter(|r| r.kind == TrackKind::Audio).map(|r| r.rect.max.y).fold(f32::MIN, f32::max);
    assert!(last <= mix.min.y && mix.min.y - last < a / 2.0, "no empty band between the last audio track ({last}) and the Mix row ({})", mix.min.y);
}

#[test]
fn heights_set_by_hand_are_kept_and_start_from_what_is_shown() {
    let mut d = Driver::open(demo_session(), builder().with_size(egui::vec2(1600.0, 1400.0)));
    d.frames(3);
    let fitted = d.row_height(TrackKind::Audio);
    // a drag on the bottom edge of the last audio track starts from the height on screen
    let last = format!("timeline.track.A{}.resize", d.app().session.active_sequence().unwrap().audio_tracks.len());
    let edge = d.rect(&last);
    d.ok("ui.drag", json!({"from": {"x": edge.center().x, "y": edge.center().y}, "to": {"x": edge.center().x, "y": edge.center().y - 10.0}}));
    d.frames(3);
    let dragged = d.row_height(TrackKind::Audio);
    assert!(dragged < fitted && dragged > fitted - 20.0, "the drag changes the shown height a little: {fitted} -> {dragged}");
    // heights set by hand are shown as set, though space is left
    d.ok("ui.set", json!({"timeline": {"videoTrackHeight": 40.0, "audioTrackHeight": 30.0}}));
    d.frames(3);
    assert_eq!((d.row_height(TrackKind::Video), d.row_height(TrackKind::Audio)), (40.0, 30.0), "the heights set by hand are kept");
    // and fitting again gives the spare height back
    d.ok("ui.set", json!({"timeline": {"fitHeights": true}}));
    d.frames(3);
    assert!(d.row_height(TrackKind::Audio) > 30.0, "fitted again, the tracks grow");
}

/// #50: Fit Track Heights, by its key in the Timeline and from the panel menu, gives the spare
/// height back to tracks whose heights were set by hand.
#[test]
fn fit_track_heights_gives_the_spare_height_back_by_key_and_menu() {
    let mut d = Driver::open(demo_session(), builder().with_size(egui::vec2(1600.0, 1400.0)));
    d.frames(3);
    let fitted = d.row_height(TrackKind::Audio);
    let set_by_hand = |d: &mut Driver| {
        d.ok("ui.set", json!({"timeline": {"videoTrackHeight": 40.0, "audioTrackHeight": 30.0}}));
        d.frames(3);
        assert!(d.row_height(TrackKind::Audio) < fitted, "set by hand, the tracks are lower than fitted");
    };
    set_by_hand(&mut d);
    let key = d.harness.state().session.shortcuts.for_command("timeline.fitTrackHeights").first().map(|b| b.keys.clone()).expect("a key");
    d.ok("ui.set", json!({"focused": "Timeline"}));
    d.ok("ui.key", json!({"key": key}));
    d.frames(3);
    assert!(d.row_height(TrackKind::Audio) > 30.0, "{key} fits the tracks to the panel again: they grow");
    // the panel menu has it too, with the key
    set_by_hand(&mut d);
    let seq = d.app().session.state.active_sequence.expect("a sequence").0;
    d.ok("ui.click", json!({"id": format!("timeline.tab.{seq}"), "button": "right"}));
    d.frames(3);
    d.ok("ui.click", json!({"id": "panel.menu.Timeline.fitTrackHeights"}));
    d.frames(3);
    assert!(d.row_height(TrackKind::Audio) > 30.0, "the menu item fits the tracks again");
    assert!(!d.has("panel.menu.Timeline.fitTrackHeights"), "and closes the menu");
}
