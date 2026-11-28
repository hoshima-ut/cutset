//! The panel rail: a narrow strip on the right edge of the editing workspace with one vertical tab
//! per panel that is not open by default. A click opens the panel where it belongs, brings it to
//! the front when it is hidden behind another tab, or closes it when it is showing — so the
//! workspace stays simple without hiding what it can do.

use egui::{Rect, Sense, Stroke, pos2, vec2};
use serde_json::json;

use crate::FilmcraftApp;
use crate::dock::{LayoutExt as _, PanelKind};
use crate::theme::Tokens;

/// Width of the rail, in points.
pub const WIDTH: f32 = 26.0;

/// The panels the rail offers, in order: the ones an editor reaches for now and then.
pub const PANELS: [PanelKind; 12] = [
    PanelKind::MediaBrowser,
    PanelKind::Markers,
    PanelKind::History,
    PanelKind::Metadata,
    PanelKind::AudioClipMixer,
    PanelKind::AudioTrackMixer,
    PanelKind::EssentialGraphics,
    PanelKind::EssentialSound,
    PanelKind::Text,
    PanelKind::LumetriColor,
    PanelKind::LumetriScopes,
    PanelKind::Info,
];

/// Whether the rail shows with `workspace`: the Simple workspace, whose closed panels it holds.
pub fn shown_in(workspace: &str) -> bool {
    workspace == "Simple"
}

/// What a click on a rail tab does to `panel`, given the current layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Open,
    BringToFront,
    Close,
}

pub fn click_for(app: &FilmcraftApp, panel: PanelKind) -> Click {
    if app.ui.dock.is_visible(panel) {
        Click::Close
    } else if app.ui.dock.contains(&panel) {
        Click::BringToFront
    } else {
        Click::Open
    }
}

/// Apply a click on the rail tab of `panel`.
pub fn activate(app: &mut FilmcraftApp, ctx: &egui::Context, panel: PanelKind) -> Result<(), String> {
    let params = json!({"panel": panel.id()});
    match click_for(app, panel) {
        Click::Open => {
            app.show_panel(panel);
            Ok(())
        }
        Click::BringToFront => app.run_panel_command(ctx, "window.panel.activate", &params),
        Click::Close => app.run_panel_command(ctx, "window.panel.close", &params),
    }
}

/// Draw the rail in `rect` and act on clicks.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    ui.painter().rect_filled(rect, 0.0, t.header_bg);
    let ctx = ui.ctx().clone();
    let mut y = rect.min.y + 8.0;
    let mut clicked = None;
    for panel in PANELS {
        let name = crate::i18n::t(panel.title()).to_string();
        let galley = ui.painter().layout_no_wrap(name.clone(), Tokens::ui(12.0), t.tab_text);
        let h = galley.size().x + 20.0;
        if y + h > rect.max.y {
            break;
        }
        let tab = Rect::from_min_size(pos2(rect.min.x + 2.0, y), vec2(rect.width() - 4.0, h));
        let resp = ui.interact(tab, egui::Id::unique(("panel-rail", panel.id())), Sense::click());
        let open = app.ui.dock.is_visible(panel);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, resp.enabled(), open, &name));
        app.auto.add(&format!("rail.{}", panel.id()), tab, &name);
        if resp.hovered() {
            ui.painter().rect_filled(tab, 6.0, t.hover);
        }
        if open {
            // the shown panel: a solid bar on the inner edge plus brighter text, not colour alone
            ui.painter().rect_filled(Rect::from_min_size(tab.min, vec2(3.0, tab.height())), 1.5, t.focus);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(tab, 6.0, Stroke::new(2.0, t.focus), egui::StrokeKind::Inside);
        }
        let colour = if open || resp.hovered() { t.tab_text_active } else { t.tab_text };
        let at = pos2(tab.max.x - 5.0, tab.min.y + 10.0);
        let text = egui::epaint::TextShape::new(at, galley, colour).with_angle(std::f32::consts::FRAC_PI_2);
        ui.painter().add(text);
        if resp.clicked() {
            clicked = Some(panel);
        }
        y += h + 4.0;
    }
    if let Some(panel) = clicked
        && let Err(e) = activate(app, &ctx, panel)
    {
        app.ui.status = e;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(workspace: &str) -> FilmcraftApp {
        let mut app = FilmcraftApp::new(filmcraft_engine::Session::default());
        app.ui.dock = crate::dock::workspace(workspace);
        app
    }

    #[test]
    fn the_rail_offers_only_panels_the_simple_workspace_keeps_closed() {
        let app = app_with("Simple");
        for panel in PANELS {
            assert!(!app.ui.dock.contains(&panel), "{panel:?} is already open in Simple");
        }
    }

    #[test]
    fn a_rail_tab_opens_then_closes_its_panel() {
        let ctx = egui::Context::default();
        let mut app = app_with("Simple");
        let panel = PanelKind::Markers;
        assert_eq!(click_for(&app, panel), Click::Open);
        activate(&mut app, &ctx, panel).unwrap();
        assert!(app.ui.dock.is_visible(panel));
        assert_eq!(click_for(&app, panel), Click::Close);
        activate(&mut app, &ctx, panel).unwrap();
        assert!(!app.ui.dock.contains(&panel));
    }
}
