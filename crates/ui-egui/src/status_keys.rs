//! The status bar's key chips (#43): the current tool's key (#50) and name, then each modifier key that changes
//! what the tool does, as a key cap and one word ("⇧ Add", "⌥ One Side"). A held key's cap fills in
//! and its word turns semibold, so the change is a shape and a weight, not a colour alone.
//! Assistive technology reads each chip as the key's name and the word, pressed while held.
//! While text is edited (on the Program monitor or a caption's text in Properties), the chips are
//! the keys of that edit instead (#50): "Tab Next", "⇧Tab Previous", "Esc Done".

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

/// A key that moves on or ends while text is edited (#45): Tab, Shift+Tab, Esc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKey {
    Next,
    Previous,
    Done,
}

impl TextKey {
    pub const ALL: [Self; 3] = [Self::Next, Self::Previous, Self::Done];

    fn cap(self, mac: bool) -> &'static str {
        match (self, mac) {
            (Self::Next, _) => "Tab",
            (Self::Previous, true) => "⇧Tab",
            (Self::Previous, false) => "Shift+Tab",
            (Self::Done, _) => "Esc",
        }
    }

    fn name(self) -> String {
        match self {
            Self::Next => "Tab".into(),
            Self::Previous => format!("{} Tab", tl!("Shift")),
            Self::Done => "Escape".into(),
        }
    }

    /// The word, in the words of the text being edited: "Next", "Previous", "Done".
    pub fn word(self) -> &'static str {
        let w = match self {
            Self::Next => "Next",
            Self::Previous => "Previous",
            Self::Done => "Done",
        };
        crate::i18n::tr_ctx("Text editing key", w)
    }

    fn id(self) -> &'static str {
        match self {
            Self::Next => "tab",
            Self::Previous => "shiftTab",
            Self::Done => "escape",
        }
    }
}

/// Whether text is being edited where Tab goes on to the next text: on the Program monitor, or in
/// a selected caption's text in Properties.
fn editing_text(app: &FilmcraftApp, ctx: &egui::Context) -> bool {
    app.ui.gfx_edit.is_some() || ctx.memory(|m| app.session.state.caption_selection.iter().any(|c| m.has_focus(crate::panels::caption_step::field_id(c.0))))
}

/// How long an announcement outlives the edit, in seconds: after Tab in a caption's text, the next
/// caption's field takes the keyboard a pass later, so the edit seems to end for a moment.
const ANNOUNCE_GRACE: f64 = 2.0;

/// The text Tab moved to (#50), for assistive technology: a polite live region at the status bar's
/// end, so a screen reader reads the new title or caption without the focus leaving the text. It
/// is nothing on screen (the text itself is in front of the editor) and goes when the edit ends.
pub fn announce(app: &mut FilmcraftApp, ui: &mut egui::Ui, bar: Rect) {
    let Some((text, at)) = app.ui.announcement.clone() else { return };
    let now = ui.input(|i| i.time);
    if !editing_text(app, ui.ctx()) && now - at > ANNOUNCE_GRACE {
        app.ui.announcement = None;
        return;
    }
    let rect = Rect::from_min_size(pos2(bar.max.x - 1.0, bar.min.y), vec2(1.0, bar.height()));
    let resp = ui.interact(rect, egui::Id::unique("status-announcement"), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    if ui.ctx().has_accesskit_node(resp.id) {
        ui.ctx().accesskit_node_builder(resp.id, |node| node.set_live(egui::accesskit::Live::Polite));
    }
    app.auto.add("status.announcement", rect, &text);
}

/// Paint a key cap with `text` from `at` (its left edge, on the bar's middle), filled when held.
fn key_cap(t: &Tokens, ui: &egui::Ui, at: egui::Pos2, text: &str, held: bool) -> Rect {
    let (fill, outline, cap_text, _) = colours(t, held);
    let g = ui.painter().layout_no_wrap(text.to_string(), Tokens::ui(11.0), cap_text);
    let rect = Rect::from_min_size(pos2(at.x, at.y - 7.5), vec2((g.size().x + 8.0).max(16.0), 15.0));
    if let Some(fill) = fill {
        ui.painter().rect_filled(rect, 3.0, fill);
    }
    ui.painter().rect_stroke(rect, 3.0, Stroke::new(1.0, outline), StrokeKind::Inside);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, cap_text);
    rect
}

/// One chip: a key cap and its word, read as `spoken`. `held` is `Some` for a modifier key.
struct Chip<'a> {
    cap: &'a str,
    word: &'a str,
    held: Option<bool>,
    id: &'a str,
    spoken: String,
}

/// Draw `c` at `at` (its left edge, on the bar's middle): the key cap, then its word; held, the
/// cap fills in and the word turns semibold. Returns where the next chip starts.
fn chip(app: &mut FilmcraftApp, ui: &egui::Ui, at: egui::Pos2, c: &Chip<'_>) -> f32 {
    let t = app.tokens;
    let Chip { cap, word, held, id, ref spoken } = *c;
    let (x, y) = (at.x, at.y);
    let held_now = held == Some(true);
    let word_text = colours(&t, held_now).3;
    let cap_rect = key_cap(&t, ui, pos2(x, y), cap, held_now);
    let font = if held_now { Tokens::semibold(11.0) } else { Tokens::ui(11.0) };
    let w = ui.painter().text(pos2(cap_rect.max.x + 4.0, y), Align2::LEFT_CENTER, word, font, word_text);
    let rect = cap_rect.union(w);
    let resp = ui.interact(rect, egui::Id::unique(("status-key", id)), Sense::hover());
    // a modifier chip is pressed while its key is held; the other keys are labels
    resp.widget_info(|| match held {
        Some(h) => egui::WidgetInfo::selected(egui::Role::Label, true, h, spoken),
        None => egui::WidgetInfo::labeled(egui::Role::Label, true, spoken),
    });
    app.auto.add(&format!("status.key.{id}"), rect, spoken);
    rect.max.x + 12.0
}

/// Draw the current tool's name and chips from `left` along the middle of `bar`; while text is
/// edited, the keys that go on to the next or previous text and end the edit instead.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, bar: Rect, left: f32) {
    let t = app.tokens;
    let mac = cfg!(target_os = "macos");
    let y = bar.center().y;
    if editing_text(app, ui.ctx()) {
        let mut x = left;
        for key in TextKey::ALL {
            let word = key.word();
            let c = Chip { cap: key.cap(mac), word, held: None, id: key.id(), spoken: format!("{} {word}", key.name()) };
            x = chip(app, ui, pos2(x, y), &c);
        }
        return;
    }
    let mods = ui.input(|i| i.modifiers);
    let tool = app.ui.tool;
    let name = crate::i18n::t(tool.label());
    // the tool's own key in the current keymap first (#50), as a cap like the modifier chips
    let mut left = left;
    if let Some(keys) = tool.command_id().and_then(|id| app.session.shortcuts.primary(id)) {
        let keys = crate::menus::shortcut_text(&keys);
        let cap = key_cap(&t, ui, pos2(left, y), &keys, false);
        app.auto.add("status.toolKey", cap, &keys);
        left = cap.max.x + 4.0;
    }
    let g = ui.painter().layout_no_wrap(name.to_string(), Tokens::ui(11.0), t.text_dim);
    let name_rect = Rect::from_min_size(pos2(left, y - g.size().y / 2.0), g.size());
    ui.painter().galley(name_rect.min, g, t.text_dim);
    // painted only: the Tools panel's selected button already names the tool for assistive
    // technology, and its hint gives the key
    app.auto.add("status.tool", name_rect, name);
    let mut x = name_rect.max.x + 14.0;
    for (key, word) in chips(tool) {
        let c = Chip { cap: key.cap(mac), word, held: Some(key.held(mods)), id: key.id(), spoken: format!("{} {word}", key.name(mac)) };
        x = chip(app, ui, pos2(x, y), &c);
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
