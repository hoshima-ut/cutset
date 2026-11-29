//! Input-to-picture latency (docs/architecture/editor-ux.md, 評価のしかた 3): for each input the
//! app takes (a key press, a pointer press or a move while a button is down, a wheel turn), two
//! times from the moment the app took it:
//!
//! - **cue** (合図の遅れ): until the frame drawn by the pass that handled it has been handed to
//!   the display (the next `raw_input_hook`, which eframe runs after it painted the frame); this is
//!   the frame with the playhead line, the value's digits or the selection box moved.
//! - **content** (中身の遅れ): until the frame on which the Program monitor shows the picture due
//!   (the playhead's frame at the project's revision, moving or at rest) has been handed to the
//!   display. Only inputs that change the picture due get one; others (a zoom) are counted as
//!   `unchanged`. The picture due is the input's own: the one due when the pass that handled it
//!   ended, or one due later (#51). A drag moves the picture on every pass, so the picture due
//!   now is never the one a frame job started for a pass earlier; an input is answered when the
//!   monitor shows its position, or a later one that replaced it. Starting or stopping the transport changes it (#46): Play is answered by the first
//!   frame on which the playback clock runs and the monitor shows the playhead's frame, not by the
//!   next frame of the media, which comes a frame period later whatever the app does.
//!
//! Time starts when the app takes the input (the `raw_input_hook` before the pass that handles it):
//! the OS's delivery and, for a real device, the wait for the next frame to start are not in it.
//! Readable through the control method `perf.latency` (and `perf.stats` `latency`). Every pass costs
//! a scan of its own input events and a walk of at most [`PENDING`] waiting inputs; samples go in a
//! ring of [`CAPACITY`] allocated once.

use std::collections::VecDeque;
use std::time::Duration;

use serde_json::{Value, json};
use web_time::Instant;

/// Samples kept (the oldest is overwritten).
pub const CAPACITY: usize = 2048;
/// Inputs waiting for their frames at once; more are counted as `dropped`.
pub const PENDING: usize = 64;
/// The refresh the counts are in (60 Hz: 16.7 ms is one refresh).
pub const REFRESH_HZ: f64 = 60.0;
/// The part of a refresh a present may be late by and still count in that refresh.
const REFRESH_JITTER: f64 = 0.1;
/// An input whose picture due has not changed by then does not change the picture.
const UNCHANGED_AFTER: Duration = Duration::from_millis(500);
/// The changes of the picture due kept to match a picture shown against (a few seconds of a drag).
const DUES: usize = 256;
/// An input whose picture changed but was not shown by then is counted as `timedOut`.
const CONTENT_TIMEOUT: Duration = Duration::from_secs(5);

/// What kind of input it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Key,
    Pointer,
    Wheel,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Key, Kind::Pointer, Kind::Wheel];

    fn name(self) -> &'static str {
        match self {
            Kind::Key => "key",
            Kind::Pointer => "pointer",
            Kind::Wheel => "wheel",
        }
    }
}

/// The Program monitor's picture: a frame of the active sequence at a project revision, and
/// whether the playback clock moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    pub frame: i64,
    pub revision: u64,
    pub moving: bool,
}

/// One finished input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub kind: Kind,
    pub cue_ms: f64,
    /// `None` when the input did not change the picture due.
    pub content_ms: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
struct Pending {
    kind: Kind,
    at: Instant,
    /// The picture due before the pass that handled it.
    due_before: Option<Picture>,
    /// The pass that handled it was drawn; its frame is presented at the next hook.
    cue_drawn: bool,
    cue_ms: Option<f64>,
    changed: bool,
    /// The pass that handled it ([`Latency::passes`] at its first [`Latency::pass_end`]): a
    /// picture due at this pass or later answers it.
    pass: Option<u64>,
    content_drawn: bool,
    /// No content time will come (unchanged, timed out, no sequence).
    content_done: bool,
}

/// The recorder. Call [`Self::hook`] at every `raw_input_hook`, [`Self::take_inputs`] on the first
/// pass of a UI pass and [`Self::pass_end`] when a pass is accepted.
#[derive(Debug)]
pub struct Latency {
    pending: VecDeque<Pending>,
    ring: Vec<Sample>,
    next: usize,
    hook_at: Option<Instant>,
    last_due: Option<Picture>,
    /// Accepted passes so far.
    passes: u64,
    /// Each change of the picture due: the pass it became due at, oldest first.
    dues: VecDeque<(u64, Picture)>,
    pointer_down: bool,
    label: String,
    dropped: u64,
    unchanged: u64,
    timed_out: u64,
}

impl Default for Latency {
    fn default() -> Self {
        Self {
            pending: VecDeque::with_capacity(PENDING),
            ring: Vec::with_capacity(CAPACITY),
            next: 0,
            hook_at: None,
            last_due: None,
            passes: 0,
            dues: VecDeque::with_capacity(DUES),
            pointer_down: false,
            label: String::new(),
            dropped: 0,
            unchanged: 0,
            timed_out: 0,
        }
    }
}

impl Latency {
    /// The window system's (or the control channel's) input is about to be fed to egui: the frame
    /// the previous pass drew has been handed to the display.
    pub fn hook(&mut self, now: Instant) {
        for p in self.pending.iter_mut() {
            if p.cue_drawn && p.cue_ms.is_none() {
                p.cue_ms = Some(ms(now, p.at));
            }
        }
        while let Some(i) = self.pending.iter().position(|p| p.cue_ms.is_some() && (p.content_drawn || p.content_done)) {
            let Some(p) = self.pending.remove(i) else { break };
            let content_ms = (p.content_drawn && !p.content_done).then(|| ms(now, p.at));
            self.push(Sample { kind: p.kind, cue_ms: p.cue_ms.unwrap_or_default(), content_ms });
        }
        self.hook_at = Some(now);
    }

    /// The input events of a UI pass (its first pass): at most one input of each kind per pass,
    /// since every event of a pass waits for the same frame.
    pub fn take_inputs(&mut self, events: &[egui::Event]) {
        let Some(at) = self.hook_at else { return };
        let mut seen = [false; 3];
        for e in events {
            let kind = match e {
                egui::Event::Key { pressed: true, .. } => Some(Kind::Key),
                egui::Event::PointerButton { pressed, button: egui::PointerButton::Primary | egui::PointerButton::Secondary, .. } => {
                    self.pointer_down = *pressed;
                    pressed.then_some(Kind::Pointer)
                }
                egui::Event::PointerMoved(_) if self.pointer_down => Some(Kind::Pointer),
                egui::Event::PointerGone => {
                    self.pointer_down = false;
                    None
                }
                egui::Event::MouseWheel { .. } => Some(Kind::Wheel),
                _ => None,
            };
            if let Some(kind) = kind.filter(|k| !std::mem::replace(&mut seen[*k as usize], true)) {
                self.input(kind, at);
            }
        }
    }

    /// One input the app took at `at`.
    pub fn input(&mut self, kind: Kind, at: Instant) {
        // A picture that changes from here on is this input's: an earlier one whose pass left the
        // picture as it was (a Stop after playback already ended) did not change it (#46).
        for p in self.pending.iter_mut().filter(|p| p.cue_drawn && !p.changed && !p.content_drawn && !p.content_done) {
            p.content_done = true;
            self.unchanged += 1;
        }
        if self.pending.len() >= PENDING {
            self.pending.pop_front();
            self.dropped += 1;
        }
        self.pending.push_back(Pending {
            kind,
            at,
            due_before: self.last_due,
            cue_drawn: false,
            cue_ms: None,
            changed: false,
            pass: None,
            content_drawn: false,
            content_done: false,
        });
    }

    /// A UI pass was accepted at `now`, with `due` the picture due and `shown` the one the Program
    /// monitor drew. Returns how soon another pass is needed to finish the waiting inputs (`ZERO`:
    /// the next frame, to stamp a present), or `None` when nothing waits.
    pub fn pass_end(&mut self, now: Instant, due: Option<Picture>, shown: Option<Picture>) -> Option<Duration> {
        self.passes += 1;
        let pass = self.passes;
        if let Some(d) = due
            && self.dues.back().is_none_or(|(_, last)| *last != d)
        {
            if self.dues.len() >= DUES {
                self.dues.pop_front();
            }
            self.dues.push_back((pass, d));
        }
        let shown_due_until = shown.and_then(|s| self.due_until(s, pass));
        let mut soonest: Option<Duration> = None;
        let mut sooner = |d: Duration| soonest = Some(soonest.map_or(d, |s| s.min(d)));
        for p in self.pending.iter_mut() {
            p.cue_drawn = true;
            let own = *p.pass.get_or_insert(pass);
            let age = now.saturating_duration_since(p.at);
            if !p.content_drawn && !p.content_done {
                p.changed |= due.is_some() && due != p.due_before;
                if due.is_none() {
                    p.content_done = true;
                } else if p.changed && shown_due_until.is_some_and(|until| until >= own) {
                    p.content_drawn = true;
                } else if p.changed && age >= CONTENT_TIMEOUT {
                    p.content_done = true;
                    self.timed_out += 1;
                } else if !p.changed && age >= UNCHANGED_AFTER {
                    p.content_done = true;
                    self.unchanged += 1;
                } else if p.cue_ms.is_some() {
                    // the cue is stamped: only the picture (or the deadline) is left to wait for
                    sooner(if p.changed { CONTENT_TIMEOUT } else { UNCHANGED_AFTER }.saturating_sub(age));
                    continue;
                }
            }
            // the next frame stamps a present
            sooner(Duration::ZERO);
        }
        self.last_due = due;
        soonest
    }

    /// The last pass (up to `now`) at which `shown` was the picture due, among the changes kept.
    fn due_until(&self, shown: Picture, now: u64) -> Option<u64> {
        let mut until = now;
        for (from, d) in self.dues.iter().rev() {
            if *d == shown {
                return Some(until);
            }
            until = from.saturating_sub(1);
        }
        None
    }

    /// Name the samples that follow (a gesture of a measuring script); empty for none.
    pub fn set_label(&mut self, label: &str) {
        label.clone_into(&mut self.label);
    }

    /// Forget every sample and waiting input (keeps the label).
    pub fn reset(&mut self) {
        self.pending.clear();
        self.ring.clear();
        self.dues.clear();
        self.next = 0;
        self.dropped = 0;
        self.unchanged = 0;
        self.timed_out = 0;
    }

    fn push(&mut self, s: Sample) {
        if self.ring.len() < CAPACITY {
            self.ring.push(s);
        } else {
            self.ring[self.next] = s;
        }
        self.next = (self.next + 1) % CAPACITY;
    }

    /// The samples kept, in ring order (the oldest is not always first).
    pub fn samples(&self) -> &[Sample] {
        &self.ring
    }

    /// The report: overall and by kind, cue and content in ms and in refreshes.
    pub fn report(&self) -> Value {
        let section = |kind: Option<Kind>| {
            let of = |s: &&Sample| kind.is_none_or(|k| s.kind == k);
            let cue: Vec<f64> = self.ring.iter().filter(of).map(|s| s.cue_ms).collect();
            let content: Vec<f64> = self.ring.iter().filter(of).filter_map(|s| s.content_ms).collect();
            json!({"cue": summary(cue), "content": summary(content)})
        };
        let mut by_kind = serde_json::Map::new();
        for k in Kind::ALL {
            if self.ring.iter().any(|s| s.kind == k) {
                by_kind.insert(k.name().into(), section(Some(k)));
            }
        }
        let mut v = section(None);
        v["label"] = json!(self.label);
        v["samples"] = json!(self.ring.len());
        v["capacity"] = json!(CAPACITY);
        v["waiting"] = json!(self.pending.len());
        v["dropped"] = json!(self.dropped);
        v["unchanged"] = json!(self.unchanged);
        v["timedOut"] = json!(self.timed_out);
        v["refreshHz"] = json!(REFRESH_HZ);
        v["byKind"] = Value::Object(by_kind);
        v
    }
}

fn ms(now: Instant, at: Instant) -> f64 {
    now.saturating_duration_since(at).as_secs_f64() * 1e3
}

/// Refreshes a latency takes: a frame presented within the first refresh is 1. A tenth of a refresh
/// is jitter: a pass that starts after one vertical blank and presents at the next measures a hair
/// over 16.7 ms, and that is one refresh.
pub fn refreshes(ms: f64) -> u64 {
    let one = 1e3 / REFRESH_HZ;
    // `as` saturates; latencies are far below u64::MAX refreshes
    ((ms / one - REFRESH_JITTER).ceil() as u64).max(1)
}

/// The nearest-rank percentile `p` (0–100) of sorted values.
pub fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (p / 100.0 * sorted.len() as f64).ceil() as usize;
    sorted.get(rank.clamp(1, sorted.len()) - 1).copied()
}

/// Count, p50/p95/p99/max in ms and refreshes, and the refreshes missed (beyond the first).
fn summary(mut v: Vec<f64>) -> Value {
    v.sort_by(f64::total_cmp);
    let at = |p| percentile(&v, p);
    let r = |p| at(p).map(refreshes);
    json!({
        "count": v.len(),
        "ms": {"p50": at(50.0), "p95": at(95.0), "p99": at(99.0), "max": v.last()},
        "refreshes": {"p50": r(50.0), "p95": r(95.0), "p99": r(99.0)},
        "missed": v.iter().map(|&m| refreshes(m) - 1).sum::<u64>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIC: Picture = Picture { frame: 10, revision: 1, moving: false };
    const NEXT: Picture = Picture { frame: 11, revision: 1, moving: false };

    fn press() -> egui::Event {
        egui::Event::Key { key: egui::Key::ArrowRight, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }
    }

    /// An input handled by one pass, whose picture is ready on a later pass.
    #[test]
    fn a_stamped_input_is_matched_to_the_presents_after_it() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        l.hook(t0);
        l.pass_end(t0, Some(PIC), Some(PIC));
        l.hook(t0);
        l.take_inputs(&[press()]);
        // the pass moves the playhead; the monitor still shows the old frame
        let again = l.pass_end(t0 + Duration::from_millis(4), Some(NEXT), Some(PIC));
        assert_eq!(again, Some(Duration::ZERO), "a present is still to be stamped");
        l.hook(t0 + Duration::from_millis(10));
        assert!(l.samples().is_empty(), "the picture is not shown yet");
        l.pass_end(t0 + Duration::from_millis(30), Some(NEXT), Some(NEXT));
        l.hook(t0 + Duration::from_millis(40));
        let [s] = l.samples() else { panic!("one sample: {:?}", l.samples()) };
        assert!(s.cue_ms > 0.0 && s.content_ms.is_some_and(|c| c > s.cue_ms), "{s:?}");
        assert_eq!(l.pass_end(t0 + Duration::from_millis(41), Some(NEXT), Some(NEXT)), None, "nothing waits");
    }

    /// Hover moves are not inputs; many events of one pass are one input.
    #[test]
    fn only_presses_drags_and_wheels_count_once_a_pass() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        l.hook(t0);
        let moved = egui::Event::PointerMoved(egui::pos2(1.0, 1.0));
        l.take_inputs(&[moved.clone(), moved.clone()]);
        assert_eq!(l.pass_end(t0, None, None), None, "a hover is no input");
        let down = egui::Event::PointerButton { pos: egui::Pos2::ZERO, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() };
        l.take_inputs(&[down, moved.clone(), moved, press(), press()]);
        l.pass_end(t0, None, None);
        l.hook(t0 + Duration::from_millis(5));
        assert_eq!(l.samples().len(), 2, "a pointer and a key: {:?}", l.samples());
        assert!(l.samples().iter().all(|s| s.content_ms.is_none()), "no sequence, no content time");
    }

    /// An input that leaves the picture due as it was gets no content time once it has waited.
    #[test]
    fn an_input_that_does_not_change_the_picture_has_no_content_time() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        l.hook(t0);
        l.pass_end(t0, Some(PIC), Some(PIC));
        l.take_inputs(&[press()]);
        let wait = l.pass_end(t0, Some(PIC), Some(PIC));
        l.hook(t0 + Duration::from_millis(5));
        assert!(l.samples().is_empty() && wait == Some(Duration::ZERO));
        let later = l.pass_end(t0 + Duration::from_millis(10), Some(PIC), Some(PIC));
        assert!(later.is_some_and(|d| d > Duration::ZERO), "waits to see whether the picture changes: {later:?}");
        l.pass_end(t0 + UNCHANGED_AFTER, Some(PIC), Some(PIC));
        l.hook(t0 + UNCHANGED_AFTER);
        assert!(matches!(l.samples(), [Sample { content_ms: None, .. }]));
        assert_eq!(l.report()["unchanged"], json!(1));
    }

    /// #46: Play is answered by the first frame shown with the clock running on the playhead's
    /// frame, before the media's next frame is due.
    #[test]
    fn starting_the_transport_changes_the_picture_due() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        l.hook(t0);
        l.pass_end(t0, Some(PIC), Some(PIC));
        l.take_inputs(&[press()]);
        // the pass that took the key waits for the first frames: the clock has not started
        l.pass_end(t0 + Duration::from_millis(2), Some(PIC), Some(PIC));
        l.hook(t0 + Duration::from_millis(5));
        let playing = Picture { moving: true, ..PIC };
        l.pass_end(t0 + Duration::from_millis(8), Some(playing), Some(playing));
        l.hook(t0 + Duration::from_millis(12));
        let [s] = l.samples() else { panic!("one sample: {:?}", l.samples()) };
        assert!(s.content_ms.is_some_and(|c| c >= s.cue_ms), "{s:?}");
        assert_eq!(l.report()["unchanged"], json!(0));
    }

    /// #46: a key that changed nothing does not take the picture of the key after it.
    #[test]
    fn a_later_input_s_picture_is_not_an_earlier_input_s() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        l.hook(t0);
        l.pass_end(t0, Some(PIC), Some(PIC));
        l.take_inputs(&[press()]);
        l.pass_end(t0 + Duration::from_millis(2), Some(PIC), Some(PIC));
        l.hook(t0 + Duration::from_millis(100));
        l.take_inputs(&[press()]);
        l.pass_end(t0 + Duration::from_millis(102), Some(NEXT), Some(NEXT));
        l.hook(t0 + Duration::from_millis(110));
        let mut contents: Vec<Option<f64>> = l.samples().iter().map(|s| s.content_ms).collect();
        contents.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        assert!(matches!(contents[..], [None, Some(c)] if c < 100.0), "{:?}", l.samples());
        assert_eq!(l.report()["unchanged"], json!(1));
    }

    /// #51: a drag moves the picture due on every pass; a monitor one pass behind the mouse shows
    /// each move's own picture a pass later, and that answers the move, though a newer one is due.
    #[test]
    fn each_move_of_a_drag_is_answered_by_its_own_picture() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        let pass = |i: u64| t0 + Duration::from_millis(17 * i);
        let at = |frame: i64| Picture { frame, revision: 1, moving: false };
        l.hook(t0);
        l.pass_end(t0, Some(at(0)), Some(at(0)));
        for i in 1..=10 {
            l.hook(pass(i));
            l.take_inputs(&[egui::Event::Key { key: egui::Key::ArrowRight, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
            // the picture due moves on; the monitor shows the one due a pass earlier
            l.pass_end(pass(i) + Duration::from_millis(2), Some(at(i as i64 * 30)), Some(at((i as i64 - 1) * 30)));
        }
        l.hook(pass(11));
        let answered: Vec<f64> = l.samples().iter().filter_map(|s| s.content_ms).collect();
        assert_eq!(answered.len(), 9, "every move but the last was shown while the drag went on: {:?}", l.samples());
        assert!(answered.iter().all(|c| *c < 17.0 * 3.0), "each within the pass after its own: {answered:?}");
        assert_eq!(l.report()["waiting"], json!(1), "the last move waits for its picture");
    }

    /// #51: a move whose picture was never shown, because a later move replaced it, is answered
    /// by the later move's picture; an older picture answers nothing.
    #[test]
    fn a_replaced_picture_is_answered_by_the_later_one_and_not_by_an_older_one() {
        let mut l = Latency::default();
        let t0 = Instant::now();
        let at = |frame: i64| Picture { frame, revision: 1, moving: false };
        l.hook(t0);
        l.pass_end(t0, Some(at(0)), Some(at(0)));
        l.take_inputs(&[press()]);
        l.pass_end(t0 + Duration::from_millis(2), Some(at(30)), Some(at(0)));
        l.hook(t0 + Duration::from_millis(17));
        l.take_inputs(&[press()]);
        l.pass_end(t0 + Duration::from_millis(19), Some(at(60)), Some(at(0)));
        l.hook(t0 + Duration::from_millis(34));
        assert!(l.samples().is_empty(), "the picture before the drag answers no move: {:?}", l.samples());
        l.pass_end(t0 + Duration::from_millis(36), Some(at(60)), Some(at(60)));
        l.hook(t0 + Duration::from_millis(51));
        assert_eq!(l.samples().iter().filter(|s| s.content_ms.is_some()).count(), 2, "{:?}", l.samples());
    }

    #[test]
    fn percentiles_rise_with_p_and_stay_within_the_values() {
        let v: Vec<f64> = (1..=200).map(f64::from).collect();
        let (p50, p95, p99) = (percentile(&v, 50.0).unwrap(), percentile(&v, 95.0).unwrap(), percentile(&v, 99.0).unwrap());
        assert!(v[0] <= p50 && p50 < p95 && p95 < p99 && p99 <= v[199]);
        assert_eq!(percentile(&[], 50.0), None);
        assert!(refreshes(1.0) <= 1 && refreshes(1.0) < refreshes(20.0) && refreshes(20.0) < refreshes(40.0));
        let one = 1e3 / REFRESH_HZ;
        assert_eq!(refreshes(one * 1.01), refreshes(one * 0.5), "a present a hair after the refresh is that refresh");
    }

    /// The ring keeps the newest samples, reports over them and forgets them on reset.
    #[test]
    fn the_ring_keeps_the_newest_and_reset_forgets() {
        let mut l = Latency::default();
        for i in 0..CAPACITY + 10 {
            // the 10 oldest are slow; they are overwritten
            let cue_ms = if i < 10 { 1000.0 } else { 1.0 };
            l.push(Sample { kind: Kind::Key, cue_ms, content_ms: None });
        }
        let r = l.report();
        assert_eq!(r["samples"], json!(CAPACITY));
        assert!(r["cue"]["ms"]["max"].as_f64() < Some(1000.0), "{r}");
        assert_eq!(r["cue"]["missed"], json!(0));
        l.push(Sample { kind: Kind::Wheel, cue_ms: 50.0, content_ms: Some(70.0) });
        let r = l.report();
        assert!(r["cue"]["missed"].as_u64() > Some(0) && r["byKind"]["wheel"]["content"]["count"] == json!(1), "{r}");
        l.reset();
        let r = l.report();
        assert_eq!((r["samples"].clone(), r["cue"]["count"].clone(), r["cue"]["ms"]["p95"].clone()), (json!(0), json!(0), Value::Null));
    }
}
