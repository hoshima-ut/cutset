//! Effect Controls shows which property belongs to which effect (hoshima-ut/cutset#37, upstream
//! storytold/filmcraft#4282): an effect's properties and masks sit one level in from its name, and
//! the Video and Audio headings are bands across the whole list.

use crate::support::{Drive, Launch, builder, demo_session, driver};
use serde_json::json;

driver!(Driver);

impl Driver {
    fn rect(&mut self, id: &str) -> [f64; 4] {
        self.frames(2);
        self.element_rect(id).unwrap_or_else(|| panic!("no element {id}"))
    }
}

#[test]
fn properties_sit_in_from_their_effect_and_the_headings_span_the_list() {
    let mut d = Driver::open(demo_session(), builder().with_size(egui::vec2(1600.0, 1100.0)));
    d.ok("ui.set", json!({"workspace": "Effects"}));
    d.ok("ui.panel.show", json!({"panel": "EffectControls"}));
    let seq = d.exec("sequence.inspect", json!({}));
    let video = seq["video"][0]["items"][0]["clip"].as_u64().unwrap();
    d.exec("timeline.select", json!({"clips": [video]}));

    let motion = d.rect("effectControls.effect.motion.name");
    let position = d.rect("effectControls.motion.0.position.name");
    assert!(position[0] > motion[0] + 8.0, "Position sits in from Motion: {position:?} {motion:?}");
    let opacity = d.rect("effectControls.effect.opacity.name");
    let ellipse = d.rect("effectControls.opacity.mask.ellipse");
    assert!(ellipse[0] > opacity[0], "the mask tools sit in from Opacity: {ellipse:?} {opacity:?}");

    let row = d.rect("effectControls.effect.motion");
    for heading in ["effectControls.heading.video", "effectControls.heading.audio"] {
        let band = d.rect(heading);
        assert!(band[0] <= row[0] + 0.5 && band[0] + band[2] >= row[0] + row[2] - 0.5, "{heading} spans the list: {band:?} {row:?}");
    }
}
