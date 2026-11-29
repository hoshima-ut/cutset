//! The status bar's key chips (#43): the current tool's name, then each modifier key that changes
//! what the tool does, as a key cap and one word ("⇧ Add", "⌥ One Side"). A held key's cap fills in
//! and its word turns semibold, so the change is a shape and a weight, not a colour alone.
//! Assistive technology reads each chip as the key's name and the word, pressed while held.

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::FilmcraftApp;
use crate::panels::import_mode::palette;
use crate::state::Tool;
use crate::theme::Tokens;

/// A modifier key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Shift,
    Alt,
    Command,
}

impl Modifier {
    /// The key cap: the symbol on a Mac, the key's name elsewhere.
    fn cap(self, mac: bool) -> &'static str {
        match (self, mac) {
            (Self::Shift, true) => "⇧",
            (Self::Alt, true) => "⌥",
            (Self::Command, true) => "⌘",
            (Self::Shift, false) => "Shift",
            (Self::Alt, false) => "Alt",
            (Self::Command, false) => "Ctrl",
        }
    }

    /// The key's spoken name.
    fn name(self, mac: bool) -> &'static str {
        match (self, mac) {
            (Self::Shift, _) => tl!("Shift"),
            (Self::Alt, true) => tl!("Option"),
            (Self::Alt, false) => tl!("Alt"),
            (Self::Command, true) => tl!("Command"),
            (Self::Command, false) => tl!("Ctrl"),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Shift => "shift",
            Self::Alt => "alt",
            Self::Command => "command",
        }
    }

    fn held(self, m: egui::Modifiers) -> bool {
        match self {
            Self::Shift => m.shift,
            Self::Alt => m.alt,
            Self::Command => m.command,
        }
    }
}

/// The word for "add to the selection", which the catalog also has for blending ("Add").
fn add() -> &'static str {
    crate::i18n::tr_ctx("Modifier key", "Add")
}

/// The modifier keys that change what `tool` does in the Timeline, each with its one word.
pub fn chips(tool: Tool) -> Vec<(Modifier, &'static str)> {
    use Modifier::*;
    match tool {
        Tool::Selection => vec![(Shift, add()), (Alt, tl!("One Side")), (Command, tl!("Insert"))],
        Tool::TrackSelectForward | Tool::TrackSelectBackward => vec![(Shift, tl!("One Track")), (Alt, tl!("Copy")), (Command, tl!("Insert"))],
        Tool::Ripple => vec![(Shift, add()), (Alt, tl!("One Side"))],
        Tool::Rolling => vec![(Shift, add())],
        Tool::RateStretch => vec![(Alt, tl!("One Side"))],
        Tool::Razor => vec![(Shift, tl!("All Tracks"))],
        Tool::Zoom => vec![(Alt, tl!("Zoom Out"))],
        _ => Vec::new(),
    }
}

/// The colours of a chip: (cap fill, cap outline, cap text, word text).
fn colours(t: &Tokens, held: bool) -> (Option<Color32>, Color32, Color32, Color32) {
    if held { (Some(t.text), t.text, t.header_bg, t.text) } else { (None, palette::button_outline(t, t.header_bg), t.text_dim, t.text_dim) }
}

/// Draw the current tool's name and chips from `left` along the middle of `bar`.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, bar: Rect, left: f32) {
    let t = app.tokens;
    let mac = cfg!(target_os = "macos");
    let mods = ui.input(|i| i.modifiers);
    let tool = app.ui.tool;
    let y = bar.center().y;
    let name = crate::i18n::t(tool.label());
    let g = ui.painter().layout_no_wrap(name.to_string(), Tokens::ui(11.0), t.text_dim);
    let name_rect = Rect::from_min_size(pos2(left, y - g.size().y / 2.0), g.size());
    ui.painter().galley(name_rect.min, g, t.text_dim);
    // painted only: the Tools panel's selected button already names the tool for assistive technology
    app.auto.add("status.tool", name_rect, name);
    let mut x = name_rect.max.x + 14.0;
    for (key, word) in chips(tool) {
        let held = key.held(mods);
        let (fill, outline, cap_text, word_text) = colours(&t, held);
        let cap = ui.painter().layout_no_wrap(key.cap(mac).to_string(), Tokens::ui(11.0), cap_text);
        let cap_rect = Rect::from_min_size(pos2(x, y - 7.5), vec2((cap.size().x + 8.0).max(16.0), 15.0));
        if let Some(fill) = fill {
            ui.painter().rect_filled(cap_rect, 3.0, fill);
        }
        ui.painter().rect_stroke(cap_rect, 3.0, Stroke::new(1.0, outline), StrokeKind::Inside);
        ui.painter().galley(cap_rect.center() - cap.size() / 2.0, cap, cap_text);
        let font = if held { Tokens::semibold(11.0) } else { Tokens::ui(11.0) };
        let w = ui.painter().text(pos2(cap_rect.max.x + 4.0, y), Align2::LEFT_CENTER, word, font, word_text);
        let chip = cap_rect.union(w);
        let spoken = format!("{} {word}", key.name(mac));
        let resp = ui.interact(chip, egui::Id::unique(("status-key", key.id())), Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Label, true, held, &spoken));
        app.auto.add(&format!("status.key.{}", key.id()), chip, &spoken);
        x = chip.max.x + 12.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeKind;

    #[test]
    fn every_chip_word_is_one_word_or_two() {
        for tool in Tool::ALL {
            for (_, word) in chips(tool) {
                assert!(word.split_whitespace().count() <= 2, "{tool:?}: {word}");
            }
        }
    }

    /// Held and idle chips read on the status bar in every theme: text 4.5:1, the cap outline 3:1,
    /// and the held cap's text on its fill 4.5:1.
    #[test]
    fn chips_reach_the_contrast_in_every_theme() {
        for kind in [ThemeKind::Dark, ThemeKind::Medium, ThemeKind::Light] {
            let t = Tokens::for_kind(kind);
            for held in [false, true] {
                let (fill, outline, cap, word) = colours(&t, held);
                assert!(palette::contrast(word, t.header_bg) >= palette::TEXT, "{kind:?} held {held}: word");
                assert!(palette::contrast(outline, t.header_bg) >= palette::OUTLINE, "{kind:?} held {held}: cap outline");
                assert!(palette::contrast(cap, fill.unwrap_or(t.header_bg)) >= palette::TEXT, "{kind:?} held {held}: cap text");
            }
        }
    }
}
