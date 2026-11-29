//! The header's sequence and project place (issue #31): the active sequence's settings in a few
//! characters (`1920×1080 · 29.97 · DF · 48k`), a button that opens Sequence Settings
//! (`sequence.settings`), and the folder the project is saved in, or for a new project the folder
//! it will be saved in.
//!
//! Automation ids: `header.sequenceSettings`, `header.location`.

use egui::{Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use filmcraft_project::SequenceSettings;

use crate::FilmcraftApp;
use crate::theme::Tokens;

/// Height of the settings button.
const PILL_H: f32 = 22.0;

/// The settings as the header shows them: frame size, rate, the timecode count of the rates that
/// have one, and the sample rate.
pub fn settings_text(st: &SequenceSettings) -> String {
    let mut parts = vec![format!("{}×{}", st.width, st.height), st.frame_rate.label()];
    if st.frame_rate.supports_drop_frame() {
        parts.push(if st.drop_frame { "DF" } else { "NDF" }.to_string());
    }
    let khz = format!("{:.1}", f64::from(st.sample_rate) / 1000.0);
    parts.push(format!("{}k", khz.trim_end_matches('0').trim_end_matches('.')));
    parts.join(" · ")
}

/// Draw the sequence settings button ending at `right` in the header `rect`; returns its left
/// edge (`right` when no sequence is open).
pub(crate) fn sequence(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, right: f32) -> f32 {
    let Some(text) = app.session.active_sequence().map(|q| settings_text(&q.settings)) else { return right };
    let t = app.tokens;
    let p = ui.painter().clone();
    let g = p.layout_no_wrap(text.clone(), Tokens::mono(12.0), t.text);
    let r = Rect::from_min_size(pos2(right - g.size().x - 20.0, rect.center().y - PILL_H / 2.0), vec2(g.size().x + 20.0, PILL_H));
    let tip = tl!("Sequence Settings…");
    let resp = ui.interact(r, egui::Id::unique("hdr-sequence-settings"), Sense::click()).on_hover_text(tip);
    let name = format!("{text}, {tip}");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &name));
    app.auto.add("header.sequenceSettings", r, &text);
    p.rect_filled(r, PILL_H / 2.0, if resp.hovered() { t.hover } else { t.header_bg });
    p.rect_stroke(r, PILL_H / 2.0, Stroke::new(1.0, t.button_border), StrokeKind::Inside);
    if resp.has_focus() {
        p.rect_stroke(r.expand(2.0), PILL_H / 2.0 + 2.0, Stroke::new(2.0, t.focus), StrokeKind::Outside);
    }
    p.galley(pos2(r.min.x + 10.0, r.center().y - g.size().y / 2.0), g, t.text);
    if resp.clicked() {
        let ctx = ui.ctx().clone();
        if let Err(e) = crate::menus::invoke(app, &ctx, "sequence.settings", serde_json::json!({})) {
            app.ui.status = e;
        }
    }
    r.min.x
}

/// The folder the project is in, or the one a new project's Save starts in, and its full path.
pub fn location(app: &FilmcraftApp) -> Option<(String, String)> {
    let home = app.session.services.home_dir();
    let dir = match app.session.path.as_deref() {
        Some(file) => std::path::Path::new(file).parent()?.to_path_buf(),
        None => crate::home_facts::default_project_dir(home.as_deref()?),
    };
    let full = app.session.path.clone().unwrap_or_else(|| dir.to_string_lossy().into_owned());
    Some((crate::home_facts::folder_text(home.as_deref(), &dir), full))
}

/// Draw the folder `text` from `at`; `full` is its hover text.
pub(crate) fn show_location(app: &mut FilmcraftApp, ui: &mut egui::Ui, at: egui::Pos2, galley: std::sync::Arc<egui::Galley>, full: &str, text: &str) {
    let r = Rect::from_min_size(at, galley.size());
    let resp = ui.interact(r, egui::Id::unique("hdr-location"), Sense::hover()).on_hover_text(full);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, text));
    app.auto.add("header.location", r, text);
    ui.painter().galley(r.min, galley, app.tokens.text_dim);
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmcraft_time::FrameRate;

    #[test]
    fn the_timecode_count_shows_only_for_rates_that_have_one() {
        let ntsc = SequenceSettings { frame_rate: FrameRate::FPS_29_97, drop_frame: true, ..Default::default() };
        let pal = SequenceSettings { frame_rate: FrameRate::FPS_25, sample_rate: 44_100, ..Default::default() };
        assert!(settings_text(&ntsc).contains("DF") && settings_text(&ntsc).contains("29.97"));
        assert!(!settings_text(&pal).contains("DF") && settings_text(&pal).contains("44.1k"));
    }
}
