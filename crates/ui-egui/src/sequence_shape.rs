//! The shape of the first sequence: Home's first run lets the editor choose it before any media is
//! in (General ▸ `newSequenceShape`), and the sequence made from media dropped on an empty timeline
//! takes it through `file.newSequence`'s `width` and `height`.

use serde_json::Value;

use crate::FilmcraftApp;

/// The shapes, by preference value, with their names (English keys of the translation).
pub const SHAPES: [(&str, &str); 4] =
    [("matchMedia", "Match Media"), ("landscape", "Horizontal 16:9"), ("portrait", "Vertical 9:16"), ("square", "Square 1:1")];

/// The frame size for `shape` from media of `media` pixels (its short side is kept; 1080 without
/// a picture). `None`: the media's own size (`matchMedia`, or an unknown value).
pub fn frame_size(shape: &str, media: Option<(u32, u32)>) -> Option<(u32, u32)> {
    let short = even(media.map(|(w, h)| u64::from(w.min(h))).filter(|s| *s > 0).unwrap_or(1080));
    let long = even(short * 16 / 9);
    let (short, long) = (u32::try_from(short).ok()?, u32::try_from(long).ok()?);
    match shape {
        "landscape" => Some((long, short)),
        "portrait" => Some((short, long)),
        "square" => Some((short, short)),
        _ => None,
    }
}

/// Video sizes are even.
fn even(n: u64) -> u64 {
    n + n % 2
}

/// `params` of a `file.newSequence` made from `item`, with the chosen shape's size added.
pub fn with_shape(app: &FilmcraftApp, item: u64, mut params: Value) -> Value {
    let media = app
        .session
        .project
        .item(filmcraft_engine::project::ItemId(item))
        .and_then(|i| i.as_media())
        .and_then(|m| m.info.video.as_ref())
        .map(|v| (v.width, v.height));
    if let (Some((w, h)), Some(p)) = (frame_size(&app.session.prefs.general.new_sequence_shape, media), params.as_object_mut()) {
        p.insert("width".into(), w.into());
        p.insert("height".into(), h.into());
    }
    params
}

/// Choose the shape (saved in the preferences).
pub fn choose(app: &mut FilmcraftApp, shape: &str) {
    if app.session.prefs.general.new_sequence_shape == shape {
        return;
    }
    let mut next = app.session.prefs.clone();
    next.general.new_sequence_shape = shape.to_string();
    if let Err(e) = app.session.set_prefs(next) {
        log::warn!("could not save the sequence shape: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_keeps_the_short_side_of_the_media() {
        assert_eq!(frame_size("matchMedia", Some((1920, 1080))), None);
        assert_eq!(frame_size("portrait", Some((1920, 1080))), Some((1080, 1920)));
        assert_eq!(frame_size("landscape", Some((1080, 1920))), Some((1920, 1080)));
        assert_eq!(frame_size("square", Some((3840, 2160))), Some((2160, 2160)));
        assert_eq!(frame_size("portrait", None), Some((1080, 1920)), "sound alone: 1080 wide");
        assert_eq!(frame_size("landscape", Some((720, 405))), Some((722, 406)), "sizes stay even");
    }

    #[test]
    fn the_chosen_shape_sizes_the_sequence_made_from_media() {
        let mut s = filmcraft_engine::Session::default();
        s.execute("file.openDemoProject", serde_json::json!({})).unwrap();
        let mut app = FilmcraftApp::new(s);
        let item = app.session.project.items.values().find(|i| i.as_media().is_some_and(|m| m.info.video.is_some())).map(|i| i.id.0).unwrap();
        choose(&mut app, "portrait");
        let params = with_shape(&app, item, serde_json::json!({"fromItem": item}));
        let r = app.session.execute("file.newSequence", params).unwrap();
        let q = app.session.active_sequence().unwrap();
        assert!(q.settings.height > q.settings.width, "a vertical sequence: {r}");
        choose(&mut app, "matchMedia");
        assert_eq!(with_shape(&app, item, serde_json::json!({"fromItem": item})), serde_json::json!({"fromItem": item}));
    }
}
