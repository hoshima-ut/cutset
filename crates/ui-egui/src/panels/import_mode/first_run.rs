//! Home with no recent project: the empty timeline is the drop target and Import one key away,
//! with the shape of the first sequence and the folder projects are saved in. Also the parts both
//! states share: the logo, the other ways to start and the links.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2};
use serde_json::json;

use crate::FilmcraftApp;
use crate::theme::Tokens;

pub(super) const ACTIONS_HEIGHT: f32 = 216.0;

pub(super) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    tape_logo(ui, pos2(rect.center().x - 150.0, rect.min.y + 110.0), 64.0);
    let w = (rect.width() - 160.0).min(1040.0);
    let x0 = rect.center().x - w / 2.0;
    let track = Rect::from_min_size(pos2(x0, rect.min.y + 300.0), vec2(w, 120.0));
    let resp = ui.interact(track, egui::Id::unique("home-drop"), Sense::click());
    let label = crate::i18n::t("Import Media");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.auto.add("import.file.import", track, label);
    ui.painter().rect_filled(track, 10.0, if resp.hovered() { t.hover } else { t.panel_bg });
    ui.painter().rect_stroke(track, 10.0, Stroke::new(2.0, super::palette::button_outline(&t, t.tl_ruler_bg)), StrokeKind::Inside);
    if resp.has_focus() {
        ui.painter().rect_stroke(track.expand(3.0), 12.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    let keys = app.session.shortcuts.primary("file.import").map(|k| crate::menus::shortcut_text(&k)).unwrap_or_default();
    ui.painter().text(track.center(), Align2::CENTER_CENTER, format!("{label}   {keys}"), Tokens::semibold(16.0), t.tab_text_active);
    let mut lanes_end = track.max.y;
    for (i, name) in ["V1", "A1", "A2"].iter().enumerate() {
        let y = if i == 0 { track.center().y } else { track.max.y + 26.0 + (i as f32 - 1.0) * 46.0 };
        ui.painter().text(pos2(x0 - 16.0, y), Align2::RIGHT_CENTER, *name, Tokens::mono(12.0), t.text_dim);
        if i > 0 {
            let lane = Rect::from_min_size(pos2(x0, y - 20.0), vec2(w, 40.0));
            ui.painter().rect_filled(lane, 10.0, t.control_surface);
            lanes_end = lane.max.y;
        }
    }
    if resp.clicked() {
        // what was imported opens in Edit as a sequence (home_import); a cancelled dialog stays here
        let _ = crate::menus::invoke(app, &ctx, "file.import", json!({}));
    }
    let shapes_end = shapes(app, ui, pos2(x0, lanes_end + 24.0));
    save_folder(app, ui, pos2(shapes_end + 24.0, lanes_end + 24.0 + SEGMENT_H / 2.0));
    actions(app, ui, Rect::from_min_max(pos2(x0, rect.max.y - ACTIONS_HEIGHT), pos2(x0 + 360.0, rect.max.y)));
}

const SEGMENT_H: f32 = 30.0;

/// The shape of the first sequence, a segmented radio group; returns its right edge.
fn shapes(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2) -> f32 {
    let t = app.tokens;
    let current = app.session.prefs.general.new_sequence_shape.clone();
    let current = if crate::sequence_shape::SHAPES.iter().any(|(v, _)| *v == current) { current } else { "matchMedia".to_string() };
    let galleys: Vec<_> = crate::sequence_shape::SHAPES
        .iter()
        .map(|(value, name)| (*value, crate::i18n::t(name), ui.painter().layout_no_wrap(crate::i18n::t(name).to_string(), Tokens::ui(13.0), t.text)))
        .collect();
    let width: f32 = galleys.iter().map(|(_, _, g)| g.size().x + 28.0).sum::<f32>() + 8.0;
    let outer = Rect::from_min_size(at, vec2(width, SEGMENT_H + 8.0));
    let mut chosen = None;
    let builder = UiBuilder::new().max_rect(outer).accessibility_role(egui::accesskit::Role::RadioGroup).accessibility_label(crate::i18n::t("Sequence Shape"));
    ui.scope_builder(builder, |ui| {
        ui.painter().rect_stroke(outer, outer.height() / 2.0, Stroke::new(1.0, super::palette::button_outline(&t, t.tl_ruler_bg)), StrokeKind::Inside);
        let mut x = outer.min.x + 4.0;
        for (value, name, g) in galleys {
            let seg = Rect::from_min_size(pos2(x, outer.min.y + 4.0), vec2(g.size().x + 28.0, SEGMENT_H));
            let on = value == current;
            let resp = ui.interact(seg, egui::Id::unique(("home-shape", value)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
            app.auto.add(&format!("home.shape.{value}"), seg, name);
            // the chosen one carries the selection mark
            let (fill, text) = if on {
                (t.playhead, t.app_bg)
            } else if resp.hovered() {
                (t.hover, t.text)
            } else {
                (Color32::TRANSPARENT, t.text)
            };
            ui.painter().rect_filled(seg, SEGMENT_H / 2.0, fill);
            if resp.has_focus() {
                ui.painter().rect_stroke(seg.expand(2.0), SEGMENT_H / 2.0 + 2.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
            }
            ui.painter().galley_with_override_text_color(pos2(seg.center().x - g.size().x / 2.0, seg.center().y - g.size().y / 2.0), g, text);
            if resp.clicked() {
                chosen = Some(value);
            }
            x = seg.max.x;
        }
    });
    if let Some(value) = chosen {
        crate::sequence_shape::choose(app, value);
    }
    outer.max.x
}

/// "Save to  Documents › Cutset": the folder the Save dialog starts in for a new project.
fn save_folder(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2) {
    let t = app.tokens;
    let Some(home) = app.session.services.home_dir() else { return };
    let dir = crate::home_facts::default_project_dir(&home);
    let shown = crate::home_facts::folder_text(Some(&home), &dir);
    let text = format!("{}  {shown}", crate::i18n::t("Save to"));
    let g = ui.painter().layout_no_wrap(text.clone(), Tokens::ui(13.0), t.text_dim);
    let r = Rect::from_min_size(pos2(at.x, at.y - g.size().y / 2.0), g.size());
    let resp = ui.interact(r, egui::Id::unique("home-save-folder"), Sense::hover()).on_hover_text(dir.to_string_lossy());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    app.auto.add("home.saveFolder", r, &text);
    ui.painter().galley(r.min, g, t.text_dim);
}

/// The other ways to start, each with its key from the current shortcuts.
pub(super) fn actions(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, t.separator));
    let rows = [
        ("file.open", crate::i18n::t("Open Another Project"), "home.openOther"),
        ("file.newProject", crate::i18n::t("New Project"), "home.newProject"),
        ("file.import", crate::i18n::t("Import Media"), "import.file.import"),
        ("file.openDemoProject", crate::i18n::t("Demo Project"), "import.file.openDemoProject"),
        (crate::menus::MANUAL_COMMAND, tl!("Getting Started"), "home.gettingStarted"),
    ];
    let mut y = rect.min.y + 18.0;
    for (cmd, label, id) in rows {
        let row = Rect::from_min_size(pos2(rect.min.x + 24.0, y), vec2(rect.width() - 48.0, 30.0));
        let resp = ui.interact(row, egui::Id::unique(("home-action", cmd)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        app.auto.add_response(id, &resp, label);
        if resp.hovered() {
            ui.painter().rect_filled(row, 6.0, t.hover);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(row.expand(2.0), 8.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
        }
        ui.painter().text(pos2(row.min.x + 8.0, row.center().y), Align2::LEFT_CENTER, label, Tokens::ui(13.0), t.text);
        if let Some(keys) = app.session.shortcuts.primary(cmd) {
            ui.painter().text(pos2(row.max.x - 8.0, row.center().y), Align2::RIGHT_CENTER, crate::menus::shortcut_text(&keys), Tokens::mono(12.0), t.text_dim);
        }
        if resp.clicked() {
            let params = if cmd == crate::menus::MANUAL_COMMAND {
                resp.request_focus();
                json!({"gettingStarted": true})
            } else {
                json!({})
            };
            if let Err(error) = crate::menus::invoke(app, &ctx, cmd, params) {
                app.ui.status = error;
            }
            // New Project goes to Edit once its file is created (the save dialog may be cancelled)
            if matches!(cmd, "file.openDemoProject" | "file.import") {
                app.ui.mode = crate::state::Mode::Edit;
            }
        }
        y += 32.0;
    }
    debug_assert!(y <= rect.max.y - 24.0, "the actions overlap the links");
    links(app, ui, pos2(rect.min.x + 32.0, rect.max.y - 16.0));
}

/// Source code and handbook, small, at the foot of the list.
fn links(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let mut x = at.x;
    for (id, label, url) in crate::links::ALL.iter() {
        let label = crate::i18n::t(label);
        let g = ui.painter().layout_no_wrap(label.to_string(), Tokens::ui(11.5), super::palette::quiet(&t, t.panel_bg));
        let r = Rect::from_min_size(pos2(x, at.y - g.size().y), g.size());
        let resp = ui.interact(r.expand(4.0), egui::Id::unique(("home-link", *id)), Sense::click()).on_hover_text(*url);
        app.auto.add(&format!("import.link.{}", id.trim_start_matches("help.")), r, label);
        let colour = if resp.hovered() { t.text } else { super::palette::quiet(&t, t.panel_bg) };
        ui.painter().galley_with_override_text_color(r.min, g, colour);
        if resp.clicked() {
            crate::links::open(app, &ctx, url);
        }
        x = r.max.x + 18.0;
    }
}

/// The wordmark on a slightly turned paper tape, as on the installer: the brand's one playful touch.
pub(super) fn tape_logo(ui: &mut egui::Ui, at: egui::Pos2, height: f32) {
    let Some(texture) = crate::panels::dialogs::wordmark_texture(ui.ctx()) else { return };
    let size = texture.size_vec2() * (height / texture.size_vec2().y);
    let pad = vec2(height * 0.55, height * 0.3);
    let rect = Rect::from_min_size(at, size + pad * 2.0);
    let angle: f32 = -2.0_f32.to_radians();
    let c = rect.center();
    let turn = |p: egui::Pos2| {
        let d = p - c;
        c + vec2(d.x * angle.cos() - d.y * angle.sin(), d.x * angle.sin() + d.y * angle.cos())
    };
    let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()].map(turn);
    ui.painter().add(egui::Shape::convex_polygon(corners.to_vec(), Color32::from_rgb(0xf6, 0xf5, 0xf2), Stroke::NONE));
    let image = egui::Image::new(&texture).rotate(angle, vec2(0.5, 0.5)).alt_text("Cutset");
    image.paint_at(ui, Rect::from_center_size(c, size));
}
