//! The Simple workspace's panel rail (#44): icons named for assistive technology, the panel's name
//! beside an icon as soon as the pointer is on it, the open panel marked, and whole tab names in
//! the default layout.

use crate::support::{Drive, Launch, builder, demo_session, driver, painted_texts};
use egui::accesskit::{Action, Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

driver!(Driver);

impl Driver {
    fn simple(size: egui::Vec2) -> Self {
        let mut d = Driver::open(demo_session(), builder().with_size(size));
        d.ok("ui.set", json!({"workspace": "Simple"}));
        d.frames(3);
        d
    }

    fn rail_rect(&mut self, panel: &str) -> egui::Rect {
        let [x, y, w, h] = self.expect_rect(&format!("rail.{panel}"));
        egui::Rect::from_min_size(egui::pos2(x as f32, y as f32), egui::vec2(w as f32, h as f32))
    }
}

const RAIL: [(&str, &str); 4] =
    [("MediaBrowser", "Media Browser"), ("AudioTrackMixer", "Audio Track Mixer"), ("EssentialGraphics", "Essential Graphics"), ("Info", "Info")];

#[test]
fn rail_items_are_buttons_named_for_their_panels_and_reached_by_keyboard() {
    let mut d = Driver::simple(egui::vec2(1600.0, 980.0));
    for (id, name) in RAIL {
        assert!(d.has(&format!("rail.{id}")), "no rail item for {id}");
        let node = d.harness.query_by_role_and_label(Role::Button, name).unwrap_or_else(|| panic!("no button named {name}"));
        assert!(node.accesskit_node().data().supports_action(Action::Focus), "{name} is not reached by Tab");
        assert_ne!(node.accesskit_node().toggled(), Some(Toggled::True), "{name} is closed");
    }
}

#[test]
fn pointing_at_an_item_shows_its_name_beside_it_at_once() {
    let mut d = Driver::simple(egui::vec2(1600.0, 980.0));
    for (id, name) in RAIL {
        let item = d.rail_rect(id);
        let beside = |d: &mut Driver| painted_texts(&d.harness).iter().any(|t| t.galley.text() == name && t.visual_bounding_rect().max.x <= item.min.x);
        assert!(!beside(&mut d), "{name} shows before the pointer is on it");
        d.harness.hover_at(item.center());
        // the frame that measures it, then the one that shows it: well inside the usual hover delay
        d.frames(2);
        assert!(beside(&mut d), "{name} is not shown beside its item at once");
        d.harness.hover_at(egui::pos2(10.0, 10.0));
        d.frames(1);
    }
}

#[test]
fn the_open_panel_is_marked_selected() {
    let mut d = Driver::simple(egui::vec2(1600.0, 980.0));
    d.click("rail.Markers");
    d.frames(2);
    // the rail's button, not the opened panel's tab of the same name
    let selected = |d: &mut Driver, id: &str, name: &str| {
        let rail = d.rail_rect(id);
        d.harness
            .query_all_by_role_and_label(Role::Button, name)
            .find(|n| n.accesskit_node().bounding_box().is_some_and(|b| b.x0 as f32 >= rail.min.x - 1.0))
            .map(|n| n.accesskit_node().toggled() == Some(Toggled::True))
    };
    assert_eq!(selected(&mut d, "Markers", "Markers"), Some(true));
    assert_eq!(selected(&mut d, "History", "History"), Some(false));
    d.click("rail.Markers");
    d.frames(2);
    assert_eq!(selected(&mut d, "Markers", "Markers"), Some(false), "a second click closes it");
}

/// The default layout's tab names are drawn whole, inside their tab strip, in English and in
/// Japanese, on the default window and on a laptop-sized one.
#[test]
fn tab_names_are_whole_in_the_default_layout() {
    use filmcraft_ui_egui::i18n::{self, Language};
    for (menu, lang) in [("app.language.english", Language::En), ("app.language.japanese", Language::Ja)] {
        for size in [egui::vec2(1600.0, 980.0), egui::vec2(1440.0, 900.0)] {
            let mut d = Driver::simple(size);
            d.ok("ui.menu.invoke", json!({"id": menu}));
            d.frames(3);
            let shapes = d.harness.output().shapes.clone();
            for name in ["Project", "Source", "Effects", "Program", "Properties", "Effect Controls"].map(|n| lang.tr(n).to_owned()) {
                let whole = shapes.iter().any(|c| match &c.shape {
                    // a cut label keeps its text but lays out fewer glyphs
                    egui::Shape::Text(t) if t.galley.text() == name => {
                        t.galley.rows.iter().map(|r| r.glyphs.len()).sum::<usize>() == name.chars().count()
                            && c.clip_rect.expand(0.5).contains_rect(t.visual_bounding_rect())
                    }
                    _ => false,
                });
                assert!(whole, "the {name} tab is cut at {size:?}");
            }
        }
    }
    i18n::set_current(Language::En);
}
