//! Element keys and locations for report entries.
//!
//! The keys are the ones of the handoff element list (`docs/specs/workflow/編集ソフト間の引き継ぎ/
//! requirements.md`, 要素一覧) and of the handoff records (`docs/verification/handoff/`), so an
//! import or export report can be matched against those records without reading its wording.

use filmcraft_project::TrackKind;
use serde::{Deserialize, Serialize};

/// Where a reported loss happened. Every part is optional: a reader or writer fills in what it
/// knows. Exports name the place in the Cutset sequence; imports the place in the document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    /// Sequence (composition) name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<String>,
    /// Track kind and number: `V1`, `A2`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    /// Clip number on the track, from 1, in timeline order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<u32>,
    /// The clip's name, when the clip is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_name: Option<String>,
}

impl Location {
    /// A place in the sequence `name`.
    pub fn sequence(name: &str) -> Location {
        Location { sequence: Some(name.to_owned()), ..Location::default() }
    }
    /// This place on track `index` (from 0) of `kind`.
    #[must_use]
    pub fn on_track(self, kind: TrackKind, index: usize) -> Location {
        let letter = if kind == TrackKind::Video { 'V' } else { 'A' };
        Location { track: Some(format!("{letter}{}", index.saturating_add(1))), ..self }
    }
    /// This place at clip `index` (from 0) of its track, named `name`.
    #[must_use]
    pub fn at_clip(self, index: usize, name: &str) -> Location {
        let clip = u32::try_from(index.saturating_add(1)).unwrap_or(u32::MAX);
        Location { clip: Some(clip), clip_name: (!name.is_empty()).then(|| name.to_owned()), ..self }
    }
}

impl std::fmt::Display for Location {
    /// `Main Edit／V1／2`, the form of the handoff records' location column.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let clip = self.clip.map(|c| c.to_string());
        let parts: Vec<&str> = [self.sequence.as_deref(), self.track.as_deref(), clip.as_deref()].into_iter().flatten().collect();
        f.write_str(&parts.join("／"))
    }
}

// Keys of the element list (要素一覧) this crate reports.
pub const SKELETON_SEQUENCE: &str = "skeleton.sequence";
pub const SKELETON_START_TC: &str = "skeleton.start_tc";
pub const SKELETON_CUT: &str = "skeleton.cut";
pub const SKELETON_TRACKS: &str = "skeleton.tracks";
pub const SKELETON_LINK: &str = "skeleton.link";
pub const SKELETON_NEST: &str = "skeleton.nest";
pub const SKELETON_MEDIA: &str = "skeleton.media";
pub const SKELETON_CHANNELS: &str = "skeleton.channels";
pub const EDIT_SPEED: &str = "edit.speed";
pub const EDIT_TRANSITION: &str = "edit.transition";
pub const EDIT_MARKER: &str = "edit.marker";
pub const AUDIO_LEVEL: &str = "audio.level";
pub const PICTURE_MOTION: &str = "picture.motion";
pub const TEXT_TITLE: &str = "text.title";
pub const ORGANIZE_LABEL: &str = "organize.label";
/// An adjustment layer (相手側由来の要素: 調整レイヤー).
pub const ORIGIN_ADJUSTMENT_LAYER: &str = "origin.adjustment_layer";
/// An effect from the other application that Cutset does not have (相手側由来の要素).
pub const ORIGIN_EFFECT: &str = "origin.effect";

/// How a message is recognised, checked in order on its lower-case text.
enum Form {
    /// The message starts with this.
    Starts(&'static str),
    /// The message contains this.
    Has(&'static str),
    /// The message starts with the first and contains the second.
    StartsHas(&'static str, &'static str),
}

/// Message forms of this crate, the shared timeline readers and writers (`craft-timeline`) and the
/// shared AAF / OMF codec (`craft-aaf`), with their element. `None` marks forms that name no
/// element (structure the reader skipped, budgets) and keeps a later, broader form from taking them.
const FORMS: &[(Form, Option<&str>)] = &[
    // a lost title or layer is named with words the later forms also match (media, gap)
    (Form::Has("graphic clip \""), Some(TEXT_TITLE)),
    (Form::Has("graphics, titles"), Some(TEXT_TITLE)),
    (Form::Has("adjustment layer \""), Some(ORIGIN_ADJUSTMENT_LAYER)),
    (Form::Has("custom-color palette"), Some(ORGANIZE_LABEL)),
    (Form::Has("saved palettes"), Some(ORGANIZE_LABEL)),
    (Form::Has("marker"), Some(EDIT_MARKER)),
    (Form::Has("variable speed"), Some(EDIT_SPEED)),
    (Form::Has("speed ramps"), Some(EDIT_SPEED)),
    (Form::Has("speed changes"), Some(EDIT_SPEED)),
    (Form::Has("unusable speed"), Some(EDIT_SPEED)),
    (Form::Has("transition"), Some(EDIT_TRANSITION)),
    (Form::Has("wipe"), Some(EDIT_TRANSITION)),
    (Form::Has("channel volume"), Some(AUDIO_LEVEL)),
    (Form::Has("audio levels"), Some(AUDIO_LEVEL)),
    (Form::Has("volume keyframes"), Some(AUDIO_LEVEL)),
    (Form::Has("effects other than audio gain"), Some(ORIGIN_EFFECT)),
    (Form::Has("audio gain"), Some(AUDIO_LEVEL)),
    (Form::Has("non-uniform scale"), Some(PICTURE_MOTION)),
    (Form::Has("blend mode"), Some(PICTURE_MOTION)),
    (Form::Has("composite mode"), Some(PICTURE_MOTION)),
    (Form::Has("adjust-conform"), Some(PICTURE_MOTION)),
    (Form::StartsHas("sequence \"", "start timecode"), Some(SKELETON_START_TC)),
    (Form::StartsHas("sequence \"", "frame rate"), Some(SKELETON_SEQUENCE)),
    (Form::Starts("media \""), Some(SKELETON_MEDIA)),
    (Form::Has("is not a frame rate"), Some(SKELETON_SEQUENCE)),
    (Form::Has("invalid frameduration"), Some(SKELETON_SEQUENCE)),
    (Form::Has("has no frame rate"), Some(SKELETON_SEQUENCE)),
    (Form::Has("xml elements are nested"), None),
    (Form::Has("storylines are nested"), None),
    (Form::Has("nested"), Some(SKELETON_NEST)),
    (Form::Has("recursive"), Some(SKELETON_NEST)),
    (Form::Has("link group"), Some(SKELETON_LINK)),
    (Form::Has("clip groups"), Some(SKELETON_LINK)),
    (Form::Has("tracks beyond"), Some(SKELETON_TRACKS)),
    (Form::Has("-track import limit"), Some(SKELETON_TRACKS)),
    (Form::Has("overlapping clip items"), Some(SKELETON_TRACKS)),
    (Form::Has("lane"), Some(SKELETON_TRACKS)),
    (Form::Has("video tracks are not written"), Some(SKELETON_TRACKS)),
    (Form::Has("picture slots are not imported"), Some(SKELETON_TRACKS)),
    (Form::Has("hold one video track"), Some(SKELETON_TRACKS)),
    (Form::Has("audio channels"), Some(SKELETON_CHANNELS)),
    (Form::Has("audio streams"), Some(SKELETON_CHANNELS)),
    (Form::Has("pathurl"), Some(SKELETON_MEDIA)),
    (Form::Has("media reference"), Some(SKELETON_MEDIA)),
    (Form::Has("does not define"), Some(SKELETON_MEDIA)),
    (Form::Has("media location"), Some(SKELETON_MEDIA)),
    (Form::Has("has no media"), Some(SKELETON_MEDIA)),
    (Form::Has("without media"), Some(SKELETON_MEDIA)),
    (Form::Has("not in the file"), Some(SKELETON_MEDIA)),
    (Form::Has("embedded"), Some(SKELETON_MEDIA)),
    (Form::Has("synthetic media"), Some(SKELETON_MEDIA)),
    (Form::Has("colour mattes"), Some(SKELETON_MEDIA)),
    (Form::Starts("generator \""), Some(SKELETON_MEDIA)),
    (Form::Starts("otio generator"), Some(SKELETON_MEDIA)),
    (Form::Has("source timecodes"), Some(SKELETON_MEDIA)),
    (Form::Has("sub-frame clip positions"), Some(SKELETON_CUT)),
    (Form::Has("neither start nor end"), Some(SKELETON_CUT)),
    (Form::Has("cut short"), Some(SKELETON_CUT)),
    (Form::Has("before the start of its"), Some(SKELETON_CUT)),
    (Form::Has("32-bit positions"), Some(SKELETON_CUT)),
    (Form::Has("not on whole"), Some(SKELETON_CUT)),
    (Form::Has("could not be attached"), Some(SKELETON_CUT)),
    (Form::Has("imported as separate cuts"), Some(SKELETON_CUT)),
    (Form::Has("disabled clips"), Some(SKELETON_CUT)),
    // effects of the other application that Cutset has no counterpart for (on import)
    (Form::Has("is not supported and was skipped"), Some(ORIGIN_EFFECT)),
    (Form::StartsHas("otio effect", "not supported"), Some(ORIGIN_EFFECT)),
];

/// The element key for a message, from its form. `None` when it maps to no element of the list
/// (the message still stands in the report, without a key).
pub fn element_key(message: &str) -> Option<&'static str> {
    let m = message.to_lowercase();
    FORMS
        .iter()
        .find(|(form, _)| match form {
            Form::Starts(s) => m.starts_with(s),
            Form::Has(s) => m.contains(s),
            Form::StartsHas(s, h) => m.starts_with(s) && m.contains(h),
        })
        .and_then(|(_, key)| *key)
}
