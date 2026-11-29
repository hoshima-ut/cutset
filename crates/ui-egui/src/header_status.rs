//! The header's project state (issues #28, #32): whether the project is saved or being saved, the
//! time of the last auto-save, and how many clips are missing their media or have a found file
//! waiting for confirmation. The count opens Link Media (`media.linkMedia`). All are live regions,
//! so a screen reader hears them change.
//!
//! Automation ids: `header.saveState`, `header.autoSave`, `header.mediaStatus`.

use egui::accesskit::Live;
use egui::{Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::FilmcraftApp;
use crate::theme::Tokens;

/// Gap before the first item and between items.
const GAP: f32 = 14.0;
/// Height of the media count button.
const PILL_H: f32 = 22.0;

/// The save state's words, or None for a new project with no changes and no file yet.
fn save_text(app: &FilmcraftApp) -> Option<&'static str> {
    let s = &app.session;
    if saving(app) {
        Some(tl!("Saving…"))
    } else if s.is_dirty() {
        Some(tl!("Unsaved"))
    } else {
        s.path.is_some().then(|| tl!("Saved"))
    }
}

fn saving(app: &FilmcraftApp) -> bool {
    app.session.persistence.as_ref().is_some_and(filmcraft_engine::autosave::Persistence::is_saving)
}

/// "Auto-saved 14:32", in local time, once this session has auto-saved.
fn auto_save_text(app: &FilmcraftApp) -> Option<String> {
    let p = app.session.persistence.as_ref()?;
    let unix = p.status.last_auto_save_unix?;
    let time = crate::home_facts::time_of_day(unix, (p.local_offset)(unix))?;
    Some(tlf!("Auto-saved {time}", time))
}

/// The media count's words, or None when every clip has its media and nothing waits.
fn media_text(app: &FilmcraftApp) -> Option<String> {
    let missing = app.session.offline.missing.len();
    let mut confirm: Vec<u64> = app.session.offline.confirm.iter().map(|c| c.item).collect();
    confirm.sort_unstable();
    confirm.dedup();
    let parts: Vec<String> =
        [(missing > 0).then(|| tlf!("{n} media missing", n = missing)), (!confirm.is_empty()).then(|| tlf!("{n} to confirm", n = confirm.len()))]
            .into_iter()
            .flatten()
            .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// The left half of a disc: the "saving" mark between the ring and the dot.
fn half_disc(c: egui::Pos2, r: f32) -> Vec<egui::Pos2> {
    (0..=12).map(|i| std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 12.0).map(|a| pos2(c.x + r * a.cos(), c.y - r * a.sin())).collect()
}

fn live(r: &egui::Response, role: egui::accesskit::Role, name: &str) {
    r.widget_info(|| egui::WidgetInfo::labeled(role, true, name));
    if r.ctx.has_accesskit_node(r.id) {
        r.ctx.accesskit_node_builder(r.id, |node| node.set_live(Live::Polite));
    }
}

/// Draw the project state from `x` in the header `rect`; returns where the next item may start.
pub(crate) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, x: f32) -> f32 {
    let t = app.tokens;
    let p = ui.painter().clone();
    let mut x = x + GAP;
    if let Some(text) = save_text(app) {
        let dirty = app.session.is_dirty();
        let g = p.layout_no_wrap(text.to_string(), Tokens::ui(12.0), t.text_dim);
        let dot = pos2(x + 4.0, rect.center().y);
        // a filled dot for unsaved changes, a ring when saved, a half ring while saving: the shape
        // says it, not only the colour
        if saving(app) {
            p.circle_stroke(dot, 3.5, Stroke::new(1.0, t.text_dim));
            p.add(egui::Shape::convex_polygon(half_disc(dot, 3.5), t.text, Stroke::NONE));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        } else if dirty {
            p.circle_filled(dot, 3.5, t.text);
        } else {
            p.circle_stroke(dot, 3.5, Stroke::new(1.0, t.text_dim));
        }
        let r = Rect::from_min_size(pos2(x, rect.center().y - 10.0), vec2(g.size().x + 14.0, 20.0));
        p.galley(pos2(x + 12.0, rect.center().y - g.size().y / 2.0), g, if dirty { t.text } else { t.text_dim });
        let resp = ui.interact(r, egui::Id::unique("hdr-save-state"), Sense::hover());
        live(&resp, egui::accesskit::Role::Label, text);
        app.auto.add("header.saveState", r, text);
        x = r.max.x + GAP;
    }
    if let Some(text) = auto_save_text(app) {
        let g = p.layout_no_wrap(text.clone(), Tokens::ui(12.0), t.text_dim);
        let r = Rect::from_min_size(pos2(x, rect.center().y - g.size().y / 2.0), g.size());
        p.galley(r.min, g, t.text_dim);
        let resp = ui.interact(r, egui::Id::unique("hdr-auto-save"), Sense::hover());
        live(&resp, egui::accesskit::Role::Label, &text);
        app.auto.add("header.autoSave", r, &text);
        x = r.max.x + GAP;
    }
    if let Some(text) = media_text(app) {
        let g = p.layout_no_wrap(text.clone(), Tokens::ui(12.0), t.text);
        let r = Rect::from_min_size(pos2(x, rect.center().y - PILL_H / 2.0), vec2(g.size().x + 26.0, PILL_H));
        let resp = ui.interact(r, egui::Id::unique("hdr-media-status"), Sense::click()).on_hover_text(tl!("Link Media…"));
        live(&resp, egui::accesskit::Role::Button, &text);
        app.auto.add("header.mediaStatus", r, &text);
        p.rect_filled(r, PILL_H / 2.0, if resp.hovered() { t.hover } else { t.header_bg });
        p.rect_stroke(r, PILL_H / 2.0, Stroke::new(1.0, t.danger), StrokeKind::Inside);
        if resp.has_focus() {
            p.rect_stroke(r.expand(2.0), PILL_H / 2.0 + 2.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
        }
        p.circle_filled(pos2(r.min.x + 11.0, r.center().y), 3.5, t.danger);
        p.galley(pos2(r.min.x + 19.0, r.center().y - g.size().y / 2.0), g, t.text);
        if resp.clicked() {
            let ctx = ui.ctx().clone();
            if let Err(e) = crate::menus::invoke(app, &ctx, "media.linkMedia", serde_json::json!({})) {
                app.ui.status = e;
            }
        }
        x = r.max.x;
    }
    x
}
