//! Places for the losses the shared readers and writers (`craft-timeline`) report without saying
//! where. Their report lines carry no location, so the bridge finds the clips each line is about:
//! in the document for an import (Final Cut Pro 7 XML), in the project for an export. A line whose
//! clips cannot be told apart keeps its key and stays without a place.

use std::collections::BTreeSet;

use filmcraft_project::{ItemId, ItemKind, Project, Sequence, TrackItem, TrackKind};
use roxmltree::Node;

use crate::common::{param, param_modified, uncarried_clip};
use crate::report_keys::{self as keys, Location};
use crate::{Report, ReportEntry};

/// Whether any entry from `from` on could be placed.
fn unplaced(report: &Report, from: usize) -> bool {
    report.entries.get(from..).is_some_and(|tail| tail.iter().any(|e| e.key.is_some() && e.location.is_none()))
}

// ---------------------------------------------------------------------------------------------
// Import: Final Cut Pro 7 XML
// ---------------------------------------------------------------------------------------------

/// A clip item, generator item or transition of an xmeml document, with its place.
struct XmlItem<'a, 'input> {
    node: Node<'a, 'input>,
    at: Location,
}

fn child<'a, 'input>(n: Node<'a, 'input>, tag: &str) -> Option<Node<'a, 'input>> {
    n.children().find(|c| c.has_tag_name(tag))
}

fn child_text<'a>(n: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    child(n, tag).and_then(|c| c.text()).map(str::trim)
}

/// Every timeline item of every sequence the document defines, numbered as the document orders
/// them: tracks `V1`, `A1`, … and clip items from 1 on each track.
fn xmeml_items<'a, 'input>(doc: &'a roxmltree::Document<'input>) -> Vec<XmlItem<'a, 'input>> {
    let mut out = Vec::new();
    for seq in doc.descendants().filter(|n| n.has_tag_name("sequence")) {
        let Some(media) = child(seq, "media") else { continue };
        let name = child_text(seq, "name").unwrap_or("");
        for (kind, tag) in [(TrackKind::Video, "video"), (TrackKind::Audio, "audio")] {
            let Some(m) = child(media, tag) else { continue };
            for (ti, track) in m.children().filter(|c| c.has_tag_name("track")).enumerate() {
                let at = Location::sequence(name).on_track(kind, ti);
                let mut clips = 0;
                for node in track.children().filter(Node::is_element) {
                    match node.tag_name().name() {
                        "clipitem" | "generatoritem" => {
                            out.push(XmlItem { node, at: at.clone().at_clip(clips, child_text(node, "name").unwrap_or("")) });
                            clips += 1;
                        }
                        "transitionitem" => out.push(XmlItem { node, at: at.clone() }),
                        _ => {}
                    }
                }
            }
        }
    }
    out
}

/// The `<effect>`s of a clip item's filters.
fn filter_effects<'a, 'input>(clip: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    clip.children().filter(|c| c.has_tag_name("filter")).filter_map(|f| child(f, "effect"))
}

/// A Time Remap that changes speed over time (what the shared reader flattens to one speed).
fn has_variable_speed(clip: Node<'_, '_>) -> bool {
    filter_effects(clip).filter(|e| child_text(*e, "effectid") == Some("timeremap")).any(|e| {
        e.children().filter(|p| p.has_tag_name("parameter")).any(|p| match child_text(p, "parameterid") {
            Some("speed") => child(p, "keyframe").is_some(),
            Some("variablespeed") => child_text(p, "value").is_some_and(|v| v.eq_ignore_ascii_case("true") || v.parse::<f64>().is_ok_and(|v| v != 0.0)),
            _ => false,
        })
    })
}

/// Whether the shared FCP7 reader's line `message` (filed under `key`) is about `item`.
fn xml_item_matches(item: Node<'_, '_>, key: &str, message: &str) -> bool {
    let tag = item.tag_name().name();
    let name = child_text(item, "name").unwrap_or("");
    if tag == "transitionitem" {
        let effect = child(item, "effect").and_then(|e| child_text(e, "name")).unwrap_or("");
        return key == keys::EDIT_TRANSITION && message.starts_with(&format!("transition \"{effect}\""));
    }
    if message.starts_with(&format!("clip \"{name}\"")) {
        return true;
    }
    match key {
        keys::EDIT_SPEED => tag == "clipitem" && message.starts_with("variable speed") && has_variable_speed(item),
        keys::ORIGIN_EFFECT => filter_effects(item).any(|e| message.starts_with(&format!("effect \"{}\"", child_text(e, "name").unwrap_or("")))),
        keys::PICTURE_MOTION => child_text(item, "compositemode").is_some_and(|m| message.starts_with(&format!("composite mode \"{m}\""))),
        keys::SKELETON_MEDIA => {
            let effect = child(item, "effect").and_then(|e| child_text(e, "name"));
            let file = child(item, "file").and_then(|f| child_text(f, "name"));
            effect.is_some_and(|g| tag == "generatoritem" && message.starts_with(&format!("generator \"{g}\"")))
                || file.is_some_and(|f| message.starts_with(&format!("file \"{f}\" has no pathurl")))
        }
        _ => false,
    }
}

/// Place the shared FCP7 reader's lines from index `from` on at the clips of `text` they are about.
pub(crate) fn locate_fcp7_import(text: &str, report: &mut Report, from: usize) {
    if !unplaced(report, from) {
        return;
    }
    let opts = roxmltree::ParsingOptions { allow_dtd: true, ..roxmltree::ParsingOptions::default() };
    let Ok(doc) = roxmltree::Document::parse_with_options(text, opts) else { return };
    let items = xmeml_items(&doc);
    report.locate_from(from, |e: &ReportEntry| {
        let key = e.key.as_deref().unwrap_or("");
        items.iter().filter(|i| xml_item_matches(i.node, key, &e.message)).map(|i| i.at.clone()).collect()
    });
}

// ---------------------------------------------------------------------------------------------
// Export: the project being written
// ---------------------------------------------------------------------------------------------

/// Whether the shared writers' line `message` (filed under `key`) is about clip `c` of `seq`.
fn clip_matches(p: &Project, seq: &Sequence, kind: TrackKind, c: &TrackItem, key: &str, message: &str) -> bool {
    // `graphic clip "Title" at frame 12`, followed by what happened to it (not `… at frame 120`)
    let names_it = |named: String| message.strip_prefix(&named).is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', ':', ';', ',']));
    if uncarried_clip(p, c, seq.settings.frame_rate).is_some_and(names_it) {
        return true;
    }
    let m = message.to_lowercase();
    match key {
        keys::EDIT_SPEED if m.contains("speed ramps") => {
            (c.speed != 1.0 || c.reverse || c.frame_hold.is_some()) && param(c, "time_remap", "speed").is_some_and(|s| s.is_animated())
        }
        keys::AUDIO_LEVEL if m.contains("channel volume") => {
            kind == TrackKind::Audio && (param_modified(c, "channel_volume", "left") || param_modified(c, "channel_volume", "right"))
        }
        keys::PICTURE_MOTION if m.contains("non-uniform scale") => {
            let moved = ["position", "scale", "scale_width", "rotation", "anchor", "anti_flicker"].iter().any(|id| param_modified(c, "motion", id));
            let uneven = param_modified(c, "motion", "scale_width") || param(c, "motion", "uniform_scale").and_then(|u| u.value.as_bool()) == Some(false);
            kind == TrackKind::Video && moved && uneven
        }
        _ => false,
    }
}

/// Every clip of `root` and of the sequences nested in it, with its place.
fn project_clips(p: &Project, root: ItemId) -> Vec<(&Sequence, TrackKind, &TrackItem, Location)> {
    let mut out = Vec::new();
    let mut pending = vec![root];
    let mut seen = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let Some(item) = p.item(id) else { continue };
        let ItemKind::Sequence(seq) = &item.kind else { continue };
        for kind in [TrackKind::Video, TrackKind::Audio] {
            for (ti, t) in seq.tracks(kind).iter().enumerate() {
                let at = Location::sequence(&item.name).on_track(kind, ti);
                for (n, c) in t.items.iter().enumerate() {
                    out.push((seq.as_ref(), kind, c, at.clone().at_clip(n, &c.name)));
                    pending.push(crate::common::base_item(p, c.item));
                }
            }
        }
    }
    out
}

/// Place the shared writers' lines from index `from` on at the clips of `seq` they are about.
pub(crate) fn locate_export(p: &Project, seq: ItemId, report: &mut Report, from: usize) {
    if !unplaced(report, from) {
        return;
    }
    let clips = project_clips(p, seq);
    report.locate_from(from, |e: &ReportEntry| {
        let key = e.key.as_deref().unwrap_or("");
        clips.iter().filter(|(s, kind, c, _)| clip_matches(p, s, *kind, c, key, &e.message)).map(|(.., at)| at.clone()).collect()
    });
}
