//! The panel layout survives a quit and a relaunch with the same data directory (hoshima-ut/cutset#37):
//! the workspace in use, the panels open and in front (the Simple workspace's rail included), the
//! split sizes, a floating panel's place, where a closed floating panel comes back, and the width of
//! Effect Controls' effect list.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::support::{Drive, Launch, builder, demo_session, driver};
use craft_behavior::dock::{Action, SplitSize};
use filmcraft_ui_egui::dock::{self, LayoutExt as _, PanelKind};
use serde_json::json;

driver!(Driver);

impl Driver {
    fn launch(data: &Path) -> Self {
        let mut session = demo_session();
        session.prefs_path = Some(data.join("preferences.json"));
        let mut d = Self::open(session, builder());
        d.frames(3);
        d
    }

    fn dock_action(&mut self, action: Action<PanelKind>) {
        self.ok("ui.menu.invoke", json!({"id": "window.dockAction", "params": {"action": action}}));
        self.frames(2);
    }

    /// Quit as the app does: eframe's exit path, then the window goes away.
    fn quit(mut self) {
        eframe::App::on_exit(self.app());
    }

    fn open_panels(&mut self) -> BTreeSet<String> {
        PanelKind::ALL.iter().filter(|p| self.app().ui.dock.contains(p)).map(|p| p.id()).collect()
    }

    fn visible_panels(&mut self) -> BTreeSet<String> {
        PanelKind::ALL.iter().filter(|p| self.app().ui.dock.is_visible(**p)).map(|p| p.id()).collect()
    }

    /// Each visible panel's drawn rect, by panel id.
    fn panel_rects(&mut self) -> Vec<(String, [f64; 4])> {
        let elements = self.ok("ui.elements", json!({"prefix": "panel."}));
        let mut out: Vec<(String, [f64; 4])> = elements
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| {
                let id = e["id"].as_str()?;
                let panel = id.strip_prefix("panel.").filter(|rest| !rest.contains('.'))?;
                Some((panel.to_string(), crate::support::rect_of(e)))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

fn data_dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cutset-layout-restart-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn root_ratio(d: &mut Driver) -> f32 {
    match &d.app().ui.dock.root {
        Some(craft_behavior::dock::Node::Split { size: SplitSize::Ratio(r), .. }) => *r,
        other => panic!("the root is not a ratio split: {other:?}"),
    }
}

fn close_to(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1.0)
}

/// Change the Simple workspace's layout (open a rail panel, close a panel, resize the split between
/// the monitors and the Timeline, float a panel), quit, relaunch: the same layout comes back.
#[test]
fn the_simple_layout_comes_back_after_a_relaunch() {
    let data = data_dir("simple");
    let mut d = Driver::launch(&data);
    d.ok("ui.set", json!({"workspace": "Simple"}));
    d.frames(2);
    d.click("rail.Markers");
    assert!(d.app().ui.dock.is_visible(PanelKind::Markers), "the rail opens Markers");
    d.ok("ui.panel.close", json!({"panel": "Effects"}));
    let before_ratio = root_ratio(&mut d);
    d.dock_action(Action::resize_split(vec![], SplitSize::Ratio(before_ratio - 0.12)));
    d.ok("ui.panel.show", json!({"panel": "History"}));
    d.dock_action(Action::float(PanelKind::History, dock::rect_of([120.0, 140.0, 320.0, 240.0])));
    d.frames(2);
    let (workspace, open, visible, ratio, rects) = (d.app().ui.workspace.clone(), d.open_panels(), d.visible_panels(), root_ratio(&mut d), d.panel_rects());
    assert!((ratio - before_ratio).abs() > 0.1, "the split moved");
    d.quit();

    let mut d = Driver::launch(&data);
    assert_eq!(d.app().ui.workspace, workspace, "the same workspace");
    assert_eq!(d.open_panels(), open, "the same panels are open");
    assert_eq!(d.visible_panels(), visible, "the same panels are in front");
    assert!((root_ratio(&mut d) - ratio).abs() < 0.01, "the split keeps its size");
    let after = d.panel_rects();
    assert_eq!(after.iter().map(|r| &r.0).collect::<Vec<_>>(), rects.iter().map(|r| &r.0).collect::<Vec<_>>());
    for ((name, a), (_, b)) in after.iter().zip(&rects) {
        assert!(close_to(a, b), "{name} moved: {a:?} → {b:?}");
    }
    assert!(d.has("rail.Markers"), "the rail is back with the Simple workspace");
    let _ = std::fs::remove_dir_all(&data);
}

/// A floating panel closed before quitting floats again where it was when it is reopened after the
/// relaunch, as it does within one session (#1985).
#[test]
fn a_closed_floating_panel_floats_where_it_was_after_a_relaunch() {
    let data = data_dir("floating");
    let mut d = Driver::launch(&data);
    let rect = [160.0, 120.0, 340.0, 260.0];
    d.dock_action(Action::float(PanelKind::History, dock::rect_of(rect)));
    d.ok("ui.panel.close", json!({"panel": "History"}));
    assert!(!d.app().ui.dock.contains(&PanelKind::History));
    d.quit();

    let mut d = Driver::launch(&data);
    d.ok("ui.panel.show", json!({"panel": "History"}));
    d.frames(2);
    let floating = d.app().ui.dock.floating.iter().find(|w| w.groups().iter().any(|g| g.panels.contains(&PanelKind::History))).map(|w| dock::array_of(w.rect));
    let floating = floating.expect("History floats again");
    assert!(floating.iter().zip(rect).all(|(a, b)| (a - b).abs() <= 1.0_f32), "History floats where it was: {floating:?}");
    let _ = std::fs::remove_dir_all(&data);
}

/// The width given to Effect Controls' effect list (the divider beside the keyframe area) comes
/// back after a relaunch.
#[test]
fn the_effect_list_width_comes_back_after_a_relaunch() {
    let data = data_dir("effect-list");
    let mut d = Driver::launch(&data);
    d.app().ui.effect_controls_split = 333.0;
    d.quit();
    let mut d = Driver::launch(&data);
    let width = d.app().ui.effect_controls_split;
    assert!((width - 333.0).abs() < 0.5, "the effect list keeps its width: {width}");
    let _ = std::fs::remove_dir_all(&data);
}
