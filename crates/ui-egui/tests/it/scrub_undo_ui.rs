//! Scrubbing a value (dragging its hot text) from press to release is one undo step (#33,
//! upstream #4577): one Undo brings back the value from before the press, however many mouse
//! moves the drag was made of and however slowly it went.

use crate::support::{Drive, Launch, builder, demo_session, driver, reveal_in_effect_controls};
use filmcraft_project::ClipId;
use serde_json::json;

driver!(Driver);

impl Driver {
    /// The demo project with its first video clip selected and Effect Controls showing.
    fn demo_clip() -> (Self, u64) {
        let mut d = Driver::open(demo_session(), builder().with_step_dt(1.0 / 60.0));
        let seq = d.exec("sequence.inspect", json!({}));
        let clip = seq["video"][0]["items"][0]["clip"].as_u64().expect("clip id");
        d.exec("timeline.select", json!({"clips": [clip]}));
        d.ok("ui.panel.show", json!({"panel": "EffectControls"}));
        d.frames(3);
        (d, clip)
    }
    fn rect(&mut self, id: &str) -> [f64; 4] {
        self.frames(2);
        self.element_rect(id).unwrap_or_else(|| panic!("no element {id}"))
    }
    fn send(&mut self, e: egui::Event, frames: usize) {
        self.harness.input_mut().events.push(e);
        self.frames(frames);
    }
    /// A slow left-button drag: `moves` small mouse moves, with a few idle frames after each.
    fn slow_drag(&mut self, from: egui::Pos2, to: egui::Pos2, moves: usize) {
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.send(egui::Event::PointerMoved(from), 1);
        self.send(button(from, true), 1);
        for k in 1..=moves {
            self.send(egui::Event::PointerMoved(from.lerp(to, k as f32 / moves as f32)), 3);
        }
        self.send(button(to, false), 4);
    }
    fn scale(&self, clip: u64) -> f64 {
        let s = &self.harness.state().session;
        let it = s.active_sequence().expect("sequence").find_item(ClipId(clip)).expect("clip").1;
        it.effect("motion").expect("motion").param("scale").expect("scale").f64_at(it.source_time_at(s.playhead()))
    }
}

#[test]
fn scrubbing_an_effect_controls_value_is_one_undo_step() {
    let (mut d, clip) = Driver::demo_clip();
    let name = "effectControls.motion.0.scale.name";
    reveal_in_effect_controls(&mut d, name, Driver::rect);
    let [x, y, w, h] = d.rect(name);
    // the value's hot text starts just right of the name
    let from = egui::pos2((x + w) as f32 + 14.0, (y + h / 2.0) as f32);
    let before = d.scale(clip);
    d.slow_drag(from, from + egui::vec2(60.0, 0.0), 30);
    assert!(d.scale(clip) > before, "the drag changed the scale");
    d.exec("edit.undo", json!({}));
    d.frames(2);
    assert_eq!(d.scale(clip), before, "one undo brings back the value from before the drag");
}

#[test]
fn scrubbing_a_properties_value_is_one_undo_step() {
    let mut d = Driver::open(demo_session(), builder().with_step_dt(1.0 / 60.0));
    let clip = d.exec("graphics.newText", json!({"text": "Hi"}))["clip"].as_u64().expect("graphic clip");
    d.exec("timeline.select", json!({"clips": [clip]}));
    d.exec("graphics.selectLayer", json!({"clip": clip, "layers": []}));
    d.ok("ui.panel.show", json!({"panel": "Properties"}));
    d.frames(3);
    let intro = |d: &Driver| {
        let s = &d.harness.state().session;
        s.active_sequence().expect("sequence").find_item(ClipId(clip)).expect("clip").1.graphic.as_ref().map_or(0, |m| m.intro.0)
    };
    let [x, y, w, h] = d.rect("graphics.time.intro");
    let from = egui::pos2((x + w / 2.0) as f32, (y + h / 2.0) as f32);
    let before = intro(&d);
    d.slow_drag(from, from + egui::vec2(60.0, 0.0), 30);
    assert!(intro(&d) > before, "the drag lengthened the intro");
    d.exec("edit.undo", json!({}));
    d.frames(2);
    assert_eq!(intro(&d), before, "one undo brings back the intro from before the drag");
}
