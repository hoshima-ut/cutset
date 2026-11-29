//! The panel rail: a strip on the right edge of the editing workspace with one icon per panel that
//! is not open by default. A click opens the panel where it belongs, brings it to the front when it
//! is hidden behind another tab, or closes it when it is showing — so the workspace stays simple
//! without hiding what it can do. Pointing at an icon, or reaching it with Tab, shows the panel's
//! name and key beside it at once; an open panel's icon stands on a plate with a bar on the inner
//! edge.

use egui::{Color32, Rect, Sense, Stroke, pos2, vec2};
use serde_json::json;

use crate::FilmcraftApp;
use crate::dock::{LayoutExt as _, PanelKind};
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// Width of the rail, in points.
pub const WIDTH: f32 = 44.0;
/// An item's square and the space between items, in points, when the rail is tall enough.
const ITEM: f32 = 36.0;
const GAP: f32 = 6.0;
/// The smallest item the rail shrinks to before it leaves the last panels off.
const MIN_ITEM: f32 = 26.0;

/// The panels the rail offers, in order, with their marks: the ones an editor reaches for now and
/// then.
pub const PANELS: [(PanelKind, Icon); 12] = [
    (PanelKind::MediaBrowser, Icon::BrowseMedia),
    (PanelKind::Markers, Icon::Marker),
    (PanelKind::History, Icon::History),
    (PanelKind::Metadata, Icon::Tag),
    (PanelKind::AudioClipMixer, Icon::ClipMixer),
    (PanelKind::AudioTrackMixer, Icon::TrackMixer),
    (PanelKind::EssentialGraphics, Icon::Graphics),
    (PanelKind::EssentialSound, Icon::SoundBars),
    (PanelKind::Text, Icon::Type),
    (PanelKind::LumetriColor, Icon::ColorWheel),
    (PanelKind::LumetriScopes, Icon::Scope),
    (PanelKind::Info, Icon::Info),
];

/// Whether the rail shows with `workspace`: the Simple workspace, whose closed panels it holds.
pub fn shown_in(workspace: &str) -> bool {
    workspace == "Simple"
}

/// What a click on a rail item does to `panel`, given the current layout.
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

/// Apply a click on the rail item of `panel`.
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

/// The item size and step that fit `count` items in `height`, if they fit at all.
fn spacing(height: f32, count: usize) -> Option<(f32, f32)> {
    let step = ((height - GAP) / count as f32).min(ITEM + GAP);
    let item = (step - 4.0).min(ITEM);
    (item >= MIN_ITEM).then_some((item, step))
}

/// The panel's key in this OS's notation, if it has one.
fn key_text(app: &FilmcraftApp, panel: PanelKind) -> Option<String> {
    app.session.shortcuts.primary(&crate::menus::panel_command_id(panel)).map(|keys| crate::menus::shortcut_text(&keys))
}

/// Draw the rail in `rect` and act on clicks.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    ui.painter().rect_filled(rect, 0.0, t.header_bg);
    let ctx = ui.ctx().clone();
    // too short for every item at the smallest size: the last ones wait for room
    let (count, (item, step)) = (1..=PANELS.len()).rev().find_map(|n| spacing(rect.height(), n).map(|s| (n, s))).unwrap_or((0, (ITEM, ITEM + GAP)));
    let mut clicked = None;
    for (i, (panel, icon)) in PANELS.into_iter().take(count).enumerate() {
        let name = crate::i18n::t(panel.title()).to_string();
        let centre = pos2(rect.center().x, rect.min.y + GAP + step * i as f32 + item / 2.0);
        let cell = Rect::from_center_size(centre, vec2(item, item));
        let resp = ui.interact(cell, egui::Id::unique(("panel-rail", panel.id())), Sense::click());
        let open = app.ui.dock.is_visible(panel);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, resp.enabled(), open, &name));
        app.auto.add(&format!("rail.{}", panel.id()), cell, &name);
        paint_item(ui.painter(), &t, cell, icon, open, resp.hovered(), resp.has_focus());
        if resp.hovered() || resp.has_focus() {
            name_tip(&t, &resp, &name, key_text(app, panel));
        }
        if resp.clicked() {
            clicked = Some(panel);
        }
    }
    if let Some(panel) = clicked
        && let Err(e) = activate(app, &ctx, panel)
    {
        app.ui.status = e;
    }
}

/// One item: an open panel on a plate with a bar on the inner edge (a shape, not colour alone), the
/// hovered one on a lighter plate, the focused one ringed.
fn paint_item(p: &egui::Painter, t: &Tokens, cell: Rect, icon: Icon, open: bool, hovered: bool, focused: bool) {
    if open {
        p.rect_filled(cell, 8.0, t.row_selected);
        p.rect_filled(Rect::from_min_size(pos2(cell.min.x - 4.0, cell.min.y + 6.0), vec2(3.0, cell.height() - 12.0)), 1.5, t.focus);
    } else if hovered {
        p.rect_filled(cell, 8.0, t.hover);
    }
    if focused {
        p.rect_stroke(cell.expand(1.0), 9.0, Stroke::new(2.0, t.focus), egui::StrokeKind::Outside);
    }
    let colour = if open || hovered { t.tab_text_active } else { mark(t) };
    let side = (cell.width() * 0.6).round();
    icons::paint(p, Rect::from_center_size(cell.center(), vec2(side, side)), icon, colour);
}

/// A closed panel's mark: the theme's icon colour, or the dimmed text where that is too faint on
/// the rail (3:1).
pub(crate) fn mark(t: &Tokens) -> Color32 {
    use crate::panels::import_mode::palette::{OUTLINE, contrast};
    if contrast(t.icon, t.header_bg) >= OUTLINE { t.icon } else { t.text_dim }
}

/// The name and key beside the item, at once (no hover delay), as the marks are not all clear
/// alone.
fn name_tip(t: &Tokens, resp: &egui::Response, name: &str, key: Option<String>) {
    let mut tip = egui::Tooltip::for_widget(resp);
    tip.popup = tip.popup.align(egui::RectAlign::LEFT).gap(8.0);
    tip.show(|ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(name).font(Tokens::semibold(13.0)).color(t.text));
            if let Some(key) = key {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(key).font(Tokens::mono(12.0)).color(t.text_dim));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::import_mode::palette::{OUTLINE, contrast};
    use crate::theme::ThemeKind;

    fn app_with(workspace: &str) -> FilmcraftApp {
        let mut app = FilmcraftApp::new(filmcraft_engine::Session::default());
        app.ui.dock = crate::dock::workspace(workspace);
        app
    }

    #[test]
    fn the_rail_offers_only_panels_the_simple_workspace_keeps_closed() {
        let app = app_with("Simple");
        for (panel, _) in PANELS {
            assert!(!app.ui.dock.contains(&panel), "{panel:?} is already open in Simple");
        }
    }

    #[test]
    fn every_panel_has_a_mark_of_its_own() {
        for (i, (panel, icon)) in PANELS.iter().enumerate() {
            assert!(PANELS[..i].iter().all(|(_, other)| other != icon), "{panel:?} shares its mark");
        }
    }

    #[test]
    fn a_rail_item_opens_then_closes_its_panel() {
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

    /// A shorter rail shrinks its items before it leaves any panel off, and never below the
    /// smallest size.
    #[test]
    fn a_short_rail_shrinks_its_items_first() {
        let n = PANELS.len();
        let (tall, _) = spacing(2000.0, n).unwrap();
        let (short, step) = spacing(n as f32 * (MIN_ITEM + 4.0) + GAP, n).unwrap();
        assert!(short < tall && short >= MIN_ITEM && step * n as f32 + GAP <= n as f32 * (MIN_ITEM + 4.0) + GAP + 0.01);
        assert!(spacing(n as f32 * MIN_ITEM, n).is_none());
    }

    /// The marks read on the rail, on the open plate and on the hover plate in every theme.
    #[test]
    fn marks_reach_three_to_one_in_every_theme() {
        for kind in [ThemeKind::Dark, ThemeKind::Medium, ThemeKind::Light] {
            let t = Tokens::for_kind(kind);
            for (what, fg, bg) in [("closed", mark(&t), t.header_bg), ("open", t.tab_text_active, t.row_selected), ("hovered", t.tab_text_active, t.hover)] {
                let got = contrast(fg, bg);
                assert!(got >= OUTLINE, "{kind:?} {what}: {got:.2}:1");
            }
            assert!(contrast(t.focus, t.header_bg) >= OUTLINE, "{kind:?}: the open bar and focus ring");
        }
    }
}
