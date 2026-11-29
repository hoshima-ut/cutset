use super::{DIVIDER_H, FilmcraftApp, MASTER_H, Rect, Sequence, Tick, TimelineView, TrackId, TrackKind, pos2};

/// Geometry of one visible track row.
#[derive(Clone, Debug)]
pub struct Row {
    pub track: TrackId,
    pub kind: TrackKind,
    pub index: usize,
    pub rect: Rect,
    /// An audio track showing a track keyframe lane, which hides its clips' Volume lines.
    pub lane: bool,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub content: Rect,
    pub ruler: Rect,
    pub rows: Vec<Row>,
    pub pps: f64,
    pub scroll: f64,
    /// The y of the divider between the video tracks (above) and the audio tracks (below).
    pub split_y: f32,
    /// The vertical scrolls the rows were laid out at; a wheel turn changes the view's own values
    /// before the next frame lays the rows out again (and clamps them).
    pub v_scroll: f32,
    pub a_scroll: f32,
}

impl Layout {
    pub fn x_of(&self, t: Tick) -> f32 {
        self.content.min.x + ((t.seconds() - self.scroll) * self.pps) as f32
    }
    pub fn tick_at(&self, x: f32) -> Tick {
        Tick::from_seconds_f64(self.scroll + (x - self.content.min.x) as f64 / self.pps)
    }
    /// The track row under `y`. Rows are not clipped to their pane: a scrolled video track
    /// reaches below the divider and a scrolled audio track above it or over the Mix row, so a
    /// row only counts inside its own pane (video above the divider, audio between the divider
    /// and the Mix row). Without this a press on an audio track hit the hidden V1 row.
    pub fn row_at(&self, y: f32) -> Option<&Row> {
        self.rows.iter().find(|r| {
            let s = self.shown(r);
            s.min.y <= y && y < s.max.y
        })
    }

    /// The part of `row` its own pane shows (see `row_at`); empty when it is scrolled out.
    pub fn shown(&self, row: &Row) -> Rect {
        let mut r = row.rect;
        match row.kind {
            TrackKind::Video => r.max.y = r.max.y.min(self.split_y),
            TrackKind::Audio => {
                r.min.y = r.min.y.max(self.split_y + DIVIDER_H);
                r.max.y = r.max.y.min(self.content.max.y - MASTER_H);
            }
        }
        r
    }
}

/// #483: where a drop at `y` adds a track: the empty space above the top video track (a video
/// track) or below the last audio track (an audio track), never over a track, the caption tracks
/// or the Mix row. Gives the kind and the band the new track would take (`vh` / `ah` high).
pub(super) fn new_track_at(seq: &Sequence, layout: &Layout, y: f32, vh: f32, ah: f32) -> Option<(TrackKind, Rect)> {
    if layout.row_at(y).is_some() {
        return None;
    }
    let cap_n = seq.caption_tracks.len();
    let tracks_top = layout.content.min.y + if cap_n > 0 { cap_n as f32 * crate::panels::timeline_captions::ROW_H + DIVIDER_H } else { 0.0 };
    let band = |y0: f32, y1: f32| Rect::from_min_max(pos2(layout.content.min.x, y0), pos2(layout.content.max.x, y1));
    if y < layout.split_y {
        let top = layout.rows.iter().filter(|r| r.kind == TrackKind::Video).map(|r| r.rect.min.y).fold(layout.split_y, f32::min);
        (y >= tracks_top && y < top).then(|| (TrackKind::Video, band((top - vh).max(tracks_top), top)))
    } else {
        let bottom = layout.rows.iter().filter(|r| r.kind == TrackKind::Audio).map(|r| r.rect.max.y).fold(layout.split_y + DIVIDER_H, f32::max);
        let mix = layout.content.max.y - MASTER_H;
        (y >= bottom && y < mix).then(|| (TrackKind::Audio, band(bottom, (bottom + ah).min(mix))))
    }
}

/// The top of each of `n` video rows `vh` high, V1 first: V1 sits at the bottom of `area` and the
/// tracks stack upward; `v_scroll` (clamped here) shifts them up. Also gives the largest `v_scroll`.
/// The scroll range includes one empty track's height above the top track: without it, tracks that
/// fill the area leave no space where a drop adds a new one (#1522).
pub(super) fn video_row_tops(area: Rect, n: usize, vh: f32, v_scroll: &mut f32) -> (Vec<f32>, f32) {
    let total = (n + 1) as f32 * vh;
    let v_off = (area.height() - total).max(0.0);
    let max_vs = (total - area.height()).max(0.0);
    *v_scroll = v_scroll.clamp(0.0, max_vs);
    let tops = (0..n).map(|i| area.min.y + v_off + (n - i) as f32 * vh - (max_vs - *v_scroll)).collect();
    (tops, max_vs)
}

/// The track heights and the video share of the track area (`split`) the Timeline shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackFit {
    pub video_h: f32,
    pub audio_h: f32,
    pub split: f32,
}

/// The tallest a track grows to while it takes up spare height; the rest of the space stays above
/// the video tracks, where a drop adds a track.
pub const MAX_FITTED_TRACK_H: f32 = 160.0;
/// The least a track shrinks to so that the tracks with clips fit, with its name band and header
/// controls still usable. Beyond it the halves scroll.
pub const MIN_FITTED_TRACK_H: f32 = 36.0;

/// How many tracks of a kind the fit counts: `n` in all, and `used`, up to the outermost one that
/// holds a clip (empty tracks beyond it may scroll out of view when room is short).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackCount {
    pub n: usize,
    pub used: usize,
}

/// #41: the heights the tracks are shown at in a track area `height` points high (divider and Mix
/// row included), for `video` and `audio` tracks of the heights `base` (video, audio).
/// Heights set by hand (`by_hand`) are shown as they are, at the `split` the divider was left at.
/// Otherwise spare height goes to the tracks, video and audio by one factor so their ratio stays,
/// and the divider moves so the audio tracks end at the Mix row: no empty band above it, and no
/// audio track hidden while space is left. When not all tracks fit as set, the ones that hold
/// clips are kept whole, shrinking by one factor if they must, down to [`MIN_FITTED_TRACK_H`];
/// the room left goes to the empty tracks beyond them in both halves, which scroll. Past the
/// least height each half gets its share and scrolls.
pub fn fit_tracks(height: f32, video: TrackCount, audio: TrackCount, base: (f32, f32), split: f32, by_hand: bool) -> TrackFit {
    let as_set = TrackFit { video_h: base.0, audio_h: base.1, split };
    let halves = height - DIVIDER_H;
    let room = halves - MASTER_H;
    let need_of = |nv: usize, na: usize| nv as f32 * base.0 + na as f32 * base.1;
    let need_all = need_of(video.n, audio.n);
    if by_hand || !(room > 0.0 && need_all > 0.0 && base.0 > 0.0 && base.1 > 0.0) || audio.n == 0 {
        return as_set;
    }
    // (the factor on the heights, the height of the audio half)
    let (scale, audio_pane) = if room >= need_all {
        let scale = (room / need_all).min((MAX_FITTED_TRACK_H / base.0.max(base.1)).max(1.0));
        (scale, audio.n as f32 * base.1 * scale)
    } else {
        let (vu, au) = (video.used.max(1).min(video.n), audio.used.max(1).min(audio.n));
        let need = need_of(vu, au);
        let scale = (room / need).clamp((MIN_FITTED_TRACK_H / base.0.min(base.1)).min(1.0), 1.0);
        let spare = room - need * scale;
        // the room left, shared by the empty tracks beyond the used ones in either half
        let extra = ((video.n - vu) as f32 * base.0, (audio.n - au) as f32 * base.1);
        let audio_pane = match spare {
            s if s < 0.0 => room * au as f32 * base.1 / need,
            s if extra.0 + extra.1 > 0.0 => au as f32 * base.1 * scale + s * extra.1 / (extra.0 + extra.1),
            _ => au as f32 * base.1 * scale,
        };
        (scale, audio_pane)
    };
    let (video_h, audio_h) = (base.0 * scale, base.1 * scale);
    let split = (1.0 - (audio_pane + MASTER_H) / halves).clamp(MIN_FIT_SPLIT, 1.0 - MIN_FIT_SPLIT);
    TrackFit { video_h, audio_h, split }
}

/// The least share of the track area either half keeps while the heights are fitted.
const MIN_FIT_SPLIT: f32 = 0.05;

/// How far the Timeline reaches, in seconds: ten minutes past the end of the sequence. Premiere
/// Pro's Timeline does the same (on a 6 s sequence its view stops with 00:10:06 at the right
/// edge). The view cannot be scrolled past it and the scroll bar spans it.
pub fn timeline_extent(sequence_seconds: f64) -> f64 {
    sequence_seconds.max(0.0) + 600.0
}

/// The least `pps` (points a second) the Timeline zooms out to: its whole extent fits a view
/// `width` points wide, and no farther, so the clips of a short sequence stay in sight. A zero or
/// invalid width gives a tiny positive floor, never zero.
pub fn min_pps(sequence_seconds: f64, width: f32) -> f64 {
    (f64::from(width.max(0.0)) / timeline_extent(sequence_seconds)).clamp(1e-6, 24_000.0)
}

/// The latest time the left edge of a view `width` points wide can show at `pps` points a second.
pub fn max_scroll(sequence_seconds: f64, width: f32, pps: f64) -> f64 {
    if pps <= 0.0 || !pps.is_finite() {
        return 0.0;
    }
    (timeline_extent(sequence_seconds) - width as f64 / pps).max(0.0)
}

/// Where the left edge goes so the playhead at `ph` seconds shows in a view `width` points wide
/// (the page-scroll margin from the left), or `None` when it is in view already.
pub fn scroll_to_reveal(ph: f64, scroll: f64, pps: f64, width: f64) -> Option<f64> {
    if !(ph.is_finite() && scroll.is_finite() && pps > 0.0 && pps.is_finite()) {
        return None;
    }
    let px = (ph - scroll) * pps;
    (px < 0.0 || px > width).then(|| (ph - width * 0.05 / pps).max(0.0))
}

/// Explicit navigation reveals the playhead even when its time has not changed (#1188).
pub(crate) fn reveal_playhead(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let ph = app.session.playhead().seconds();
    let v = &mut app.ui.timeline;
    if let Some(scroll) = scroll_to_reveal(ph, v.target_scroll, v.target_pps, f64::from(app.last_timeline_width)) {
        v.scroll = scroll;
        v.target_scroll = scroll;
        app.tl.zoom_anchor = None;
        ctx.request_repaint();
    }
}

/// Zoom about a time (keeps it under the same screen x).
pub fn zoom_about(v: &mut TimelineView, factor: f64, anchor_secs: f64, width: f32, sequence_seconds: f64) {
    let old = v.target_pps;
    let new = (old * factor).clamp(min_pps(sequence_seconds, width), 24_000.0);
    let x = ((anchor_secs - v.target_scroll) * old) as f32;
    let x = if (0.0..=width).contains(&x) { x } else { width / 2.0 };
    v.target_pps = new;
    v.target_scroll = (anchor_secs - x as f64 / new).max(0.0);
}
