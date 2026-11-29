//! Home's colours that are not plain theme tokens: each takes the theme's token when it reaches
//! the contrast Home needs on its surface (text 4.5:1, outlines and marks 3:1), else a stronger
//! token of the same theme. The inherited Medium and Light themes have quiet outlines and faint
//! text that read on their own panels but not on Home's.

use egui::Color32;

use crate::theme::Tokens;

/// Text contrast (WCAG 2 AA).
pub(crate) const TEXT: f32 = 4.5;
/// Outline and mark contrast.
pub(crate) const OUTLINE: f32 = 3.0;

/// WCAG 2 contrast ratio of two opaque colours.
pub(crate) fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `fg` when it reaches `min` against `bg`, else `fallback`.
fn legible(fg: Color32, bg: Color32, min: f32, fallback: Color32) -> Color32 {
    if contrast(fg, bg) >= min { fg } else { fallback }
}

/// Locate… under the missing media, on the detail pane.
pub(super) fn link(t: &Tokens) -> Color32 {
    legible(t.accent_hover, t.tl_ruler_bg, TEXT, t.hot_text)
}

/// The key legend and other small quiet text on `bg`.
pub(super) fn quiet(t: &Tokens, bg: Color32) -> Color32 {
    legible(t.text_faint, bg, TEXT, t.text_dim)
}

/// The filter field's outline, on the list column.
pub(super) fn field_outline(t: &Tokens) -> Color32 {
    legible(t.field_border, t.panel_bg, OUTLINE, t.text_dim)
}

/// A secondary button's outline on `bg`.
pub(crate) fn button_outline(t: &Tokens, bg: Color32) -> Color32 {
    legible(t.button_border, bg, OUTLINE, t.text_dim)
}

/// The warning mark, on every one of `bgs` (a row's plain, hovered and selected fills, or the
/// detail pane).
pub(crate) fn warning(t: &Tokens, bgs: &[Color32]) -> Color32 {
    if bgs.iter().all(|bg| contrast(t.danger, *bg) >= OUTLINE) { t.danger } else { t.text }
}

/// The outline of the opening's progress track, on every one of `bgs`.
pub(crate) fn track_outline(t: &Tokens, bgs: &[Color32]) -> Color32 {
    if bgs.iter().all(|bg| contrast(t.button_border, *bg) >= OUTLINE) { t.button_border } else { t.text_dim }
}

/// A row's fills: plain, hovered, selected.
pub(super) fn row_fills(t: &Tokens) -> [Color32; 3] {
    [t.panel_bg, t.hover, t.row_selected]
}
