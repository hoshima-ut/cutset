//! Bins, media and sequences from the object table (IO-57 P2, parts of P3).
//!
//! Paths below were learned from a sample saved by the editor (2026-12-02, project version 45):
//!
//! - project tree: `RootProjectItem/ProjectItemContainer/Items/Item` → `ClipProjectItem`
//!   (`ProjectItem/Name`, `MasterClip` → `Clips/Clip` → clip) or a bin (an item that has its own
//!   `ProjectItemContainer`);
//! - clip: `VideoClip|AudioClip/Clip/{InPoint, OutPoint, Source}`; `Source` →
//!   `VideoMediaSource|AudioMediaSource/MediaSource/Media` (a file) or
//!   `VideoSequenceSource/SequenceSource/Sequence` (a nested sequence);
//! - media: `Media/{FilePath, Title, VideoStream, AudioStream}`; streams carry `Duration`,
//!   `FrameRect` and `FrameRate` as ticks per frame or per sample;
//! - sequence: `Sequence/{Name, TrackGroups/TrackGroup/Second}` → `VideoTrackGroup` (frame size
//!   and frame duration) or `AudioTrackGroup` (sample duration), each with `TrackGroup/Tracks/Track`
//!   → `ClipTrack/ClipItems/TrackItems/TrackItem` → `VideoClipTrackItem|AudioClipTrackItem`
//!   (`ClipTrackItem/TrackItem/{Start, End}`, `ClipTrackItem/SubClip`, `ClipTrackItem/IsMuted`);
//! - links: `Sequence/PersistentGroupContainer/LinkContainer/Links/Link` → `TrackItemGroup/TrackItems`.
//!
//! Time is in ticks of 1/254 016 000 000 s, the unit of [`Tick`]: a clip of the sample spans
//! `End` = `OutPoint` − `InPoint` = 3 810 240 000 000 (15 s of 30 fps media). A track item without
//! `Start` begins at 0 (the sample's only clip on each track starts there and its `End` equals its
//! length). What these paths do not cover is reported with its element key and place.

use std::collections::{HashMap, HashSet};

use filmcraft_project::{BinId, ItemId, Label, Sequence, TrackItem, TrackKind};
use filmcraft_time::{FrameRate, TICKS_PER_SECOND, Tick};
use roxmltree::{Node, NodeId};

use super::objects::{Objects, child, int, items, path, text};
use crate::common::{Builder, MAX_IMPORTED_TRACKS, MediaSpec, empty_sequence, file_name, settings_for};
use crate::{Error, Imported, Location, MAX_NESTING_DEPTH, Report, report_keys as keys};

/// Track items a document may create in all, so a document of millions of tiny clips fails
/// instead of exhausting memory (IO-57 design: a bound on the clips generated).
pub(crate) const MAX_CLIPS: usize = 1_000_000;
/// The label property a clip and a project item carry: `BE.Prefs.LabelColors.<index>`, where the
/// index follows the order of the sixteen default labels ([`Label::ALL`]).
const LABEL_PREFIX: &str = "BE.Prefs.LabelColors.";

/// What a clip plays.
enum Source<'a, 'i> {
    Media(Node<'a, 'i>),
    Sequence(&'a str),
}

struct Ctx<'o, 'a, 'i> {
    o: &'o Objects<'a, 'i>,
    b: Builder,
    report: &'o mut Report,
    /// Sequence `ObjectUID` → its item.
    sequences: HashMap<&'a str, ItemId>,
    /// Sequence `ObjectUID` → the bin its project item is in.
    sequence_bins: HashMap<&'a str, Option<BinId>>,
    clips: usize,
}

/// Build the project fragment named `name`.
pub(crate) fn build(o: &Objects<'_, '_>, name: &str, report: &mut Report) -> crate::Result<Imported> {
    let mut ctx = Ctx { o, b: Builder::new(name), report, sequences: HashMap::new(), sequence_bins: HashMap::new(), clips: 0 };
    ctx.walk_bins();
    let sequences: Vec<_> = o.all("Sequence").filter_map(|s| s.attribute("ObjectUID").map(|uid| (uid, s))).collect();
    for (uid, seq) in &sequences {
        let name = text(*seq, &["Name"]).unwrap_or("Sequence").to_string();
        let settings = ctx.settings(*seq, &name);
        let bin = ctx.sequence_bins.get(uid).copied().flatten();
        let id = ctx.b.reserve_sequence(&name, settings, bin);
        ctx.sequences.insert(uid, id);
        ctx.b.top.push(id);
    }
    for (uid, seq) in &sequences {
        ctx.fill_sequence(uid, *seq)?;
    }
    if ctx.b.top.is_empty() {
        return Err(Error::Empty);
    }
    Ok(ctx.b.finish())
}

impl<'a, 'i> Ctx<'_, 'a, 'i> {
    /// Walk the project tree from the root bin: bins, media and where each sequence lives.
    fn walk_bins(&mut self) {
        let Some(root) = self.o.all("RootProjectItem").next() else {
            self.report.warn("the project has no root bin; its media appear in the project root");
            return;
        };
        let mut seen = HashSet::new();
        let mut pending: Vec<(Node<'a, 'i>, Option<BinId>, usize)> = vec![(root, None, 0)];
        while let Some((bin, parent, depth)) = pending.pop() {
            if !seen.insert(bin.id()) {
                continue;
            }
            for entry in items(bin, &["ProjectItemContainer", "Items"]) {
                let Some(item) = self.o.target(entry) else {
                    self.report.warn("a project item refers to an object that is not in the file");
                    continue;
                };
                let name = text(item, &["ProjectItem", "Name"]).unwrap_or("");
                if child(item, "ProjectItemContainer").is_some() {
                    if depth + 1 > MAX_NESTING_DEPTH {
                        self.report.warn(format!("bins nested deeper than {MAX_NESTING_DEPTH} levels were not read"));
                        continue;
                    }
                    let id = self.b.bin(name, parent);
                    pending.push((item, Some(id), depth + 1));
                } else if item.has_tag_name("ClipProjectItem") {
                    self.project_clip(item, name, parent);
                } else {
                    self.report.info(format!("project item \"{name}\" ({}) was not read", item.tag_name().name()));
                }
            }
        }
    }

    /// A clip in a bin: a media file, or the project item of a sequence.
    fn project_clip(&mut self, item: Node<'a, 'i>, name: &str, bin: Option<BinId>) {
        let master = self.o.follow(item, "MasterClip");
        let clip = master.and_then(|m| items(m, &["Clips"]).into_iter().find_map(|c| self.o.target(c)));
        match clip.and_then(|c| self.source(c)) {
            Some(Source::Sequence(uid)) => {
                self.sequence_bins.insert(uid, bin);
            }
            Some(Source::Media(media)) => {
                if let Some(id) = self.media(media, bin) {
                    let label = text(item, &["ProjectItem", "Node", "Properties", "Column.PropertyText.Label"]).and_then(label_of);
                    if let (Some(label), Some(it)) = (label, self.b.p.item_mut(id)) {
                        it.label = label;
                    }
                }
            }
            None => self.report.warn_at(keys::SKELETON_MEDIA, Location::default(), format!("project item \"{name}\" has no media the importer can read")),
        }
    }

    /// What `clip` (a `VideoClip` or `AudioClip` object) plays.
    fn source(&self, clip: Node<'a, 'i>) -> Option<Source<'a, 'i>> {
        let source = self.o.follow(child(clip, "Clip")?, "Source")?;
        if let Some(media) = child(source, "MediaSource").and_then(|m| self.o.follow(m, "Media")) {
            return Some(Source::Media(media));
        }
        path(source, &["SequenceSource", "Sequence"]).and_then(|s| s.attribute("ObjectURef")).map(Source::Sequence)
    }

    /// The media item for a `Media` object, created once per file.
    fn media(&mut self, media: Node<'a, 'i>, bin: Option<BinId>) -> Option<ItemId> {
        let Some(file) = text(media, &["FilePath"]).filter(|p| !p.is_empty()) else {
            self.report.warn_at(keys::SKELETON_MEDIA, Location::default(), "a media item has no file path");
            return None;
        };
        if let Some(id) = self.b.find_media(file) {
            return Some(id);
        }
        let title = text(media, &["Title"]).filter(|t| !t.is_empty()).unwrap_or_else(|| file_name(file));
        let spec = self.media_spec(media);
        Some(self.b.file_media(file, title, file, &spec, bin))
    }

    fn media_spec(&self, media: Node<'a, 'i>) -> MediaSpec {
        let video = self.o.follow(media, "VideoStream");
        let audio = self.o.follow(media, "AudioStream");
        let video_spec = video.and_then(|v| Some((frame_size(v)?, rate_of(int(v, &["FrameRate"])?)?)));
        let audio_spec = audio.and_then(|a| Some((sample_rate(int(a, &["FrameRate"])?)?, channel_count(a).unwrap_or(2))));
        let duration = [video, audio].into_iter().flatten().filter_map(|s| int(s, &["Duration"])).filter(|d| *d > 0).max().map(Tick);
        MediaSpec { duration, video: video_spec.map(|((w, h), r)| (w, h, r)), audio: audio_spec, start_tc: None, kind: None }
    }

    /// Sequence settings from its video and audio track groups.
    fn settings(&mut self, seq: Node<'a, 'i>, name: &str) -> filmcraft_project::SequenceSettings {
        let video = self.group(seq, "VideoTrackGroup");
        let rate = video.and_then(|g| int(g, &["TrackGroup", "FrameRate"])).and_then(rate_of);
        let size = video.and_then(frame_size);
        if rate.is_none() || size.is_none() {
            self.report.warn_at(
                keys::SKELETON_SEQUENCE,
                Location::sequence(name),
                format!("sequence \"{name}\" has no frame rate or frame size the importer can read; defaults were used"),
            );
        }
        let (w, h) = size.unwrap_or((1920, 1080));
        let mut settings = settings_for(rate.unwrap_or_default(), w, h, false);
        if let Some(sr) = self.group(seq, "AudioTrackGroup").and_then(|g| int(g, &["TrackGroup", "FrameRate"])).and_then(sample_rate) {
            settings.sample_rate = sr;
        }
        settings
    }

    /// The track group object of type `tag` in `seq`.
    fn group(&self, seq: Node<'a, 'i>, tag: &str) -> Option<Node<'a, 'i>> {
        items(seq, &["TrackGroups"]).into_iter().filter_map(|g| self.o.follow(g, "Second")).find(|g| g.has_tag_name(tag))
    }

    /// Tracks and clips of the sequence `uid`.
    fn fill_sequence(&mut self, uid: &'a str, seq_node: Node<'a, 'i>) -> crate::Result<()> {
        let Some(&id) = self.sequences.get(uid) else { return Ok(()) };
        let name = self.b.p.item(id).map(|i| i.name.clone()).unwrap_or_default();
        let settings = self.b.p.sequence(id).map(|s| s.settings.clone()).unwrap_or_default();
        let mut seq = empty_sequence(settings);
        let links = self.links(seq_node);
        for (kind, tag) in [(TrackKind::Video, "VideoTrackGroup"), (TrackKind::Audio, "AudioTrackGroup")] {
            let Some(group) = self.group(seq_node, tag) else { continue };
            let tracks: Vec<_> = items(group, &["TrackGroup", "Tracks"]).into_iter().filter_map(|t| self.o.target(t)).collect();
            if tracks.len() > MAX_IMPORTED_TRACKS {
                self.report.warn_at(keys::SKELETON_TRACKS, Location::sequence(&name), format!("tracks beyond {MAX_IMPORTED_TRACKS} were not imported"));
            }
            for (index, track) in tracks.into_iter().take(MAX_IMPORTED_TRACKS).enumerate() {
                self.b.ensure_tracks(&mut seq, kind, index + 1);
                let at = Location::sequence(&name).on_track(kind, index);
                self.fill_track(&mut seq, kind, index, track, (uid, id), &links, &at)?;
            }
        }
        self.b.put_sequence(id, seq);
        Ok(())
    }

    /// Track item element → link group id, from the sequence's links.
    fn links(&mut self, seq: Node<'a, 'i>) -> HashMap<NodeId, u64> {
        let mut out = HashMap::new();
        for link in items(seq, &["PersistentGroupContainer", "LinkContainer", "Links"]).into_iter().filter_map(|l| self.o.target(l)) {
            let id = self.b.link_id();
            for member in items(link, &["TrackItemGroup", "TrackItems"]).into_iter().filter_map(|t| self.o.target(t)) {
                out.insert(member.id(), id);
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_track(
        &mut self,
        seq: &mut Sequence,
        kind: TrackKind,
        index: usize,
        track: Node<'a, 'i>,
        (uid, id): (&'a str, ItemId),
        links: &HashMap<NodeId, u64>,
        at: &Location,
    ) -> crate::Result<()> {
        let clip_track = child(track, "ClipTrack");
        if clip_track.is_some_and(|t| !items(t, &["TransitionItems", "TrackItems"]).is_empty()) {
            self.report.warn_at(keys::EDIT_TRANSITION, at.clone(), "transitions are not read yet");
        }
        let entries = clip_track.map(|t| items(t, &["ClipItems", "TrackItems"])).unwrap_or_default();
        for (n, entry) in entries.into_iter().enumerate() {
            self.clips += 1;
            if self.clips > MAX_CLIPS {
                return Err(Error::parse(crate::Format::Prproj, format!("the project has more than {MAX_CLIPS} clips")));
            }
            let Some(item) = self.o.target(entry) else {
                self.report.warn_at(keys::SKELETON_CUT, at.clone(), "a clip refers to an object that is not in the file");
                continue;
            };
            if let Some(mut clip) = self.track_item(item, kind, (uid, id), &at.clone().at_clip(n, "")) {
                clip.link = links.get(&item.id()).copied();
                seq.tracks_mut(kind)[index].items.push(clip);
            }
        }
        Ok(())
    }

    /// One clip on a track.
    fn track_item(&mut self, item: Node<'a, 'i>, kind: TrackKind, (uid, seq_id): (&'a str, ItemId), at: &Location) -> Option<TrackItem> {
        let cti = child(item, "ClipTrackItem")?;
        let start = int(cti, &["TrackItem", "Start"]).unwrap_or(0);
        let end = int(cti, &["TrackItem", "End"]);
        let sub = self.o.follow(cti, "SubClip");
        let name = sub.and_then(|s| text(s, &["Name"])).unwrap_or("").to_string();
        let at = Location { clip_name: (!name.is_empty()).then(|| name.clone()), ..at.clone() };
        let clip = sub.and_then(|s| self.o.follow(s, "Clip"));
        let (Some(end), Some(clip)) = (end, clip) else {
            self.report.warn_at(keys::SKELETON_CUT, at, "a clip without an end or a source was skipped");
            return None;
        };
        let target = match self.source(clip) {
            Some(Source::Media(media)) => self.media(media, None),
            Some(Source::Sequence(nested)) if nested == uid => {
                self.report.warn_at(keys::SKELETON_NEST, at, "a sequence that contains itself is left as a gap");
                return None;
            }
            Some(Source::Sequence(nested)) => self.sequences.get(nested).copied(),
            None => None,
        };
        let Some(target) = target.filter(|t| *t != seq_id) else {
            self.report.warn_at(keys::SKELETON_MEDIA, at, "a clip's media is not in the file; it is left as a gap");
            return None;
        };
        let source_in = int(clip, &["Clip", "InPoint"]).unwrap_or(0);
        let source_out = int(clip, &["Clip", "OutPoint"]);
        let duration = end.saturating_sub(start);
        if duration <= 0 || start < 0 {
            self.report.warn_at(keys::SKELETON_CUT, at, "a clip with no length was skipped");
            return None;
        }
        if source_out.is_some_and(|out| out.saturating_sub(source_in) != duration) {
            self.report.warn_at(keys::EDIT_SPEED, at.clone(), "a speed or time change is not read; the clip plays at 100%");
        }
        let mut ti = self.b.clip(target, kind, &name, Tick(start), Tick(duration), Tick(source_in.max(0)));
        if let Some(label) = text(clip, &["Clip", "Node", "Properties", "asl.clip.label.name"]).and_then(label_of) {
            ti.label = label;
        }
        if text(cti, &["IsMuted"]) == Some("true") {
            ti.enabled = false;
        }
        if kind == TrackKind::Audio {
            ti.source_channels = self.channels(clip);
        }
        self.report_components(cti, &at);
        Some(ti)
    }

    /// Source channels an audio clip plays: `SecondaryContents/SecondaryContentItem` →
    /// `SecondaryContent/ChannelIndex`.
    fn channels(&self, clip: Node<'a, 'i>) -> Vec<u16> {
        items(clip, &["SecondaryContents"])
            .into_iter()
            .filter_map(|c| self.o.target(c))
            .filter_map(|c| int(c, &["ChannelIndex"]))
            .filter_map(|i| u16::try_from(i).ok())
            .collect()
    }

    /// Effects beyond the default motion and opacity, which this reader does not take yet (P4).
    fn report_components(&mut self, cti: Node<'a, 'i>, at: &Location) {
        let Some(chain) = path(cti, &["ComponentOwner", "Components"]).and_then(|c| self.o.target(c)) else { return };
        let changed = ["DefaultMotion", "DefaultOpacity"].iter().any(|d| text(chain, &[d]).is_some_and(|v| v != "true"));
        let extra = !items(chain, &["ComponentChain", "Components"]).is_empty();
        if changed || extra {
            self.report.warn_at(keys::ORIGIN_EFFECT, at.clone(), "effects and motion changes are not read yet");
        }
    }
}

/// `FrameRect` = `left,top,right,bottom` → (width, height).
fn frame_size(node: Node<'_, '_>) -> Option<(u32, u32)> {
    let parts: Vec<i64> = text(node, &["FrameRect"])?.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
    let [l, t, r, b] = parts[..] else { return None };
    Some((u32::try_from(r - l).ok().filter(|w| *w > 0)?, u32::try_from(b - t).ok().filter(|h| *h > 0)?))
}

/// A frame duration in ticks → the frame rate.
fn rate_of(per_frame: i64) -> Option<FrameRate> {
    (per_frame > 0).then(|| FrameRate::new(TICKS_PER_SECOND, per_frame))
}

/// A sample duration in ticks → the sample rate, when it is a whole number of hertz.
fn sample_rate(per_sample: i64) -> Option<u32> {
    (per_sample > 0 && TICKS_PER_SECOND % per_sample == 0).then(|| u32::try_from(TICKS_PER_SECOND / per_sample).ok()).flatten()
}

/// Channels in a stream's `AudioChannelLayout` (a JSON array with one object per channel).
fn channel_count(stream: Node<'_, '_>) -> Option<u32> {
    let layout: serde_json::Value = serde_json::from_str(text(stream, &["AudioChannelLayout"])?).ok()?;
    layout.as_array().and_then(|a| u32::try_from(a.len()).ok()).filter(|n| *n > 0)
}

/// `BE.Prefs.LabelColors.<index>` → the label at that index.
fn label_of(name: &str) -> Option<Label> {
    let index: usize = name.strip_prefix(LABEL_PREFIX)?.parse().ok()?;
    Label::ALL.get(index).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_come_from_tick_durations() {
        assert_eq!(rate_of(TICKS_PER_SECOND / 30), Some(FrameRate::new(30, 1)));
        assert_eq!(rate_of(TICKS_PER_SECOND / 30000 * 1001), Some(FrameRate::new(30000, 1001)));
        assert_eq!(rate_of(0), None);
        assert_eq!(sample_rate(TICKS_PER_SECOND / 48_000), Some(48_000));
        assert_eq!(sample_rate(7), None, "not a whole number of hertz");
    }

    #[test]
    fn labels_follow_the_default_order() {
        assert_eq!(label_of("BE.Prefs.LabelColors.1"), Some(Label::Iris));
        assert_eq!(label_of("BE.Prefs.LabelColors.99"), None);
        assert_eq!(label_of("Iris"), None);
    }
}
