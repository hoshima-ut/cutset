//! IO-57 P1–P2: a synthetic project with the structure of the sample saved by the editor (one
//! sequence, a 30 fps 1920×1080 clip on V1 and its stereo audio split over A1 and A2, linked, A2
//! muted), written by hand under the shared path so no personal detail enters the repository.

use filmcraft_interchange::{Format, ImportOptions, detect, import_with, report_keys};
use filmcraft_project::{Label, TrackKind};
use filmcraft_time::{FrameRate, TICKS_PER_SECOND, Tick};
use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::Write;

const MEDIA: &str = "/Users/Shared/cutset-handoff/media/bars.mp4";
/// 15 s, as in the sample.
const LEN: i64 = 15 * TICKS_PER_SECOND;
const FRAME: i64 = TICKS_PER_SECOND / 30;
const SAMPLE: i64 = TICKS_PER_SECOND / 48_000;

/// The project text with `version` and the V1 clip at `start`..`end` playing from `in_point`.
fn project(version: &str, start: Option<i64>, end: i64, in_point: i64) -> String {
    let start = start.map(|s| format!("<Start>{s}</Start>")).unwrap_or_default();
    let out = in_point + (end - start_value(&start));
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" ?>
<PremiereData Version="3">
<Project ObjectRef="1"/>
<Project ObjectID="1" Version="{version}"><RootProjectItem ObjectURef="root"/></Project>
<RootProjectItem ObjectUID="root" Version="1"><ProjectItem><Name>Root Bin</Name></ProjectItem>
  <ProjectItemContainer><Items><Item Index="0" ObjectURef="bin"/><Item Index="1" ObjectURef="seqitem"/></Items></ProjectItemContainer></RootProjectItem>
<BinProjectItem ObjectUID="bin"><ProjectItem><Name>素材</Name></ProjectItem>
  <ProjectItemContainer><Items><Item Index="0" ObjectURef="clipitem"/></Items></ProjectItemContainer></BinProjectItem>
<ClipProjectItem ObjectUID="clipitem"><ProjectItem><Node><Properties><Column.PropertyText.Label>BE.Prefs.LabelColors.5</Column.PropertyText.Label></Properties></Node><Name>bars.mp4</Name></ProjectItem><MasterClip ObjectURef="master"/></ClipProjectItem>
<ClipProjectItem ObjectUID="seqitem"><ProjectItem><Name>本編</Name></ProjectItem><MasterClip ObjectURef="seqmaster"/></ClipProjectItem>
<MasterClip ObjectUID="master"><Clips><Clip Index="0" ObjectRef="10"/></Clips><Name>bars.mp4</Name></MasterClip>
<MasterClip ObjectUID="seqmaster"><Clips><Clip Index="0" ObjectRef="11"/></Clips></MasterClip>
<VideoClip ObjectID="10"><Clip><Source ObjectRef="20"/><ClipID>a</ClipID></Clip></VideoClip>
<VideoClip ObjectID="11"><Clip><Source ObjectRef="21"/></Clip></VideoClip>
<VideoMediaSource ObjectID="20"><MediaSource><Media ObjectURef="media"/></MediaSource></VideoMediaSource>
<AudioMediaSource ObjectID="22"><MediaSource><Media ObjectURef="media"/></MediaSource></AudioMediaSource>
<VideoSequenceSource ObjectID="21"><SequenceSource><Sequence ObjectURef="seq"/></SequenceSource></VideoSequenceSource>
<Media ObjectUID="media"><AudioStream ObjectRef="30"/><VideoStream ObjectRef="31"/><FilePath>{MEDIA}</FilePath><Title>bars.mp4</Title></Media>
<AudioStream ObjectID="30"><AudioChannelLayout>[{{"channellabel":100}},{{"channellabel":101}}]</AudioChannelLayout><Duration>{LEN}</Duration><FrameRate>{SAMPLE}</FrameRate></AudioStream>
<VideoStream ObjectID="31"><Duration>{LEN}</Duration><FrameRect>0,0,1920,1080</FrameRect><FrameRate>{FRAME}</FrameRate></VideoStream>
<Sequence ObjectUID="seq"><PersistentGroupContainer><LinkContainer><Links><Link Index="0" ObjectRef="40"/></Links></LinkContainer></PersistentGroupContainer>
  <TrackGroups><TrackGroup Index="0"><Second ObjectRef="50"/></TrackGroup><TrackGroup Index="1"><Second ObjectRef="51"/></TrackGroup></TrackGroups><Name>本編</Name></Sequence>
<Link ObjectID="40"><TrackItemGroup><TrackItems><TrackItem Index="0" ObjectRef="70"/><TrackItem Index="1" ObjectRef="71"/><TrackItem Index="2" ObjectRef="72"/></TrackItems></TrackItemGroup></Link>
<VideoTrackGroup ObjectID="50"><TrackGroup><Tracks><Track Index="0" ObjectURef="v1"/><Track Index="1" ObjectURef="v2"/></Tracks><FrameRate>{FRAME}</FrameRate></TrackGroup><FrameRect>0,0,1920,1080</FrameRect></VideoTrackGroup>
<AudioTrackGroup ObjectID="51"><TrackGroup><Tracks><Track Index="0" ObjectURef="a1"/><Track Index="1" ObjectURef="a2"/></Tracks><FrameRate>{SAMPLE}</FrameRate></TrackGroup></AudioTrackGroup>
<VideoClipTrack ObjectUID="v1"><ClipTrack><ClipItems><TrackItems><TrackItem Index="0" ObjectRef="70"/></TrackItems></ClipItems><TransitionItems/></ClipTrack></VideoClipTrack>
<VideoClipTrack ObjectUID="v2"><ClipTrack><ClipItems/></ClipTrack></VideoClipTrack>
<AudioClipTrack ObjectUID="a1"><ClipTrack><ClipItems><TrackItems><TrackItem Index="0" ObjectRef="71"/></TrackItems></ClipItems></ClipTrack></AudioClipTrack>
<AudioClipTrack ObjectUID="a2"><ClipTrack><ClipItems><TrackItems><TrackItem Index="0" ObjectRef="72"/></TrackItems></ClipItems></ClipTrack></AudioClipTrack>
<VideoClipTrackItem ObjectID="70"><ClipTrackItem><ComponentOwner><Components ObjectRef="90"/></ComponentOwner><TrackItem>{start}<End>{end}</End></TrackItem><SubClip ObjectRef="80"/></ClipTrackItem></VideoClipTrackItem>
<AudioClipTrackItem ObjectID="71"><ClipTrackItem><TrackItem><End>{LEN}</End></TrackItem><SubClip ObjectRef="81"/></ClipTrackItem></AudioClipTrackItem>
<AudioClipTrackItem ObjectID="72"><ClipTrackItem><TrackItem><End>{LEN}</End></TrackItem><SubClip ObjectRef="82"/><IsMuted>true</IsMuted></ClipTrackItem></AudioClipTrackItem>
<VideoComponentChain ObjectID="90"><DefaultMotion>true</DefaultMotion><DefaultOpacity>true</DefaultOpacity><ComponentChain/></VideoComponentChain>
<SubClip ObjectID="80"><Clip ObjectRef="100"/><MasterClip ObjectURef="master"/><Name>bars.mp4</Name></SubClip>
<SubClip ObjectID="81"><Clip ObjectRef="101"/><MasterClip ObjectURef="master"/><Name>bars.mp4</Name></SubClip>
<SubClip ObjectID="82"><Clip ObjectRef="102"/><MasterClip ObjectURef="master"/><Name>bars.mp4</Name></SubClip>
<VideoClip ObjectID="100"><Clip><Node><Properties><asl.clip.label.name>BE.Prefs.LabelColors.1</asl.clip.label.name></Properties></Node><Source ObjectRef="20"/><InPoint>{in_point}</InPoint><OutPoint>{out}</OutPoint></Clip></VideoClip>
<AudioClip ObjectID="101"><Clip><Source ObjectRef="22"/><InPoint>0</InPoint><OutPoint>{LEN}</OutPoint></Clip><SecondaryContents><SecondaryContentItem Index="0" ObjectRef="110"/></SecondaryContents></AudioClip>
<AudioClip ObjectID="102"><Clip><Source ObjectRef="22"/><InPoint>0</InPoint><OutPoint>{LEN}</OutPoint></Clip><SecondaryContents><SecondaryContentItem Index="0" ObjectRef="111"/></SecondaryContents></AudioClip>
<SecondaryContent ObjectID="110"><Content ObjectRef="22"/><ChannelIndex>0</ChannelIndex></SecondaryContent>
<SecondaryContent ObjectID="111"><Content ObjectRef="22"/><ChannelIndex>1</ChannelIndex></SecondaryContent>
</PremiereData>"#
    )
}

fn start_value(tag: &str) -> i64 {
    tag.trim_start_matches("<Start>").trim_end_matches("</Start>").parse().unwrap_or(0)
}

pub(super) fn gzip(text: &str) -> Vec<u8> {
    let mut e = GzEncoder::new(Vec::new(), Compression::default());
    e.write_all(text.as_bytes()).unwrap();
    e.finish().unwrap()
}

pub(super) fn sample() -> Vec<u8> {
    gzip(&project("45", None, LEN, 0))
}

fn open(bytes: &[u8]) -> filmcraft_interchange::Result<(filmcraft_interchange::Imported, filmcraft_interchange::Report)> {
    import_with(bytes, Format::Prproj, &ImportOptions { name: Some("案件".into()), ..Default::default() })
}

#[test]
fn the_gzip_header_and_extension_identify_a_project() {
    let bytes = sample();
    assert_eq!(detect(&bytes, Some("prproj")), Some(Format::Prproj));
    assert_ne!(detect(&bytes, Some("gz")), Some(Format::Prproj), "the extension is required");
    assert!(!Format::Prproj.can_export());
}

#[test]
fn the_sequence_keeps_its_settings_tracks_cuts_and_media() {
    let (imported, report) = open(&sample()).unwrap();
    let p = &imported.project;
    assert_eq!(imported.sequences.len(), 1);
    let seq_item = p.item(imported.sequences[0]).unwrap();
    assert_eq!(seq_item.name, "本編");
    let seq = p.sequence(imported.sequences[0]).unwrap();
    assert_eq!((seq.settings.width, seq.settings.height), (1920, 1080));
    assert_eq!(seq.settings.frame_rate, FrameRate::new(30, 1));
    assert_eq!(seq.settings.sample_rate, 48_000);
    assert_eq!((seq.video_tracks.len(), seq.audio_tracks.len()), (2, 2), "empty tracks are kept");
    let v = &seq.video_tracks[0].items[0];
    assert_eq!((v.start, v.duration, v.source_in), (Tick::ZERO, Tick(LEN), Tick::ZERO));
    assert_eq!(v.label, Label::Iris);
    let media = p.item(v.item).and_then(|i| i.as_media()).unwrap();
    assert!(matches!(&media.media, filmcraft_project::MediaRef::File { path } if path == MEDIA));
    assert!(report.warnings().next().is_none(), "nothing lost: {report}");
}

#[test]
fn split_audio_keeps_its_channels_link_and_mute() {
    let (imported, _) = open(&sample()).unwrap();
    let seq = imported.project.sequence(imported.sequences[0]).unwrap();
    let (a1, a2) = (&seq.audio_tracks[0].items[0], &seq.audio_tracks[1].items[0]);
    assert_eq!((a1.source_channels.as_slice(), a2.source_channels.as_slice()), ([0].as_slice(), [1].as_slice()));
    assert!(a1.enabled && !a2.enabled, "the muted clip is off");
    let v = &seq.video_tracks[0].items[0];
    assert!(v.link.is_some() && v.link == a1.link && a1.link == a2.link, "the three clips stay linked");
    assert_eq!(seq.tracks(TrackKind::Audio).len(), 2);
}

#[test]
fn media_and_sequence_land_in_their_bins_with_labels() {
    let (imported, _) = open(&sample()).unwrap();
    let p = &imported.project;
    let media = p.items.values().find(|i| i.as_media().is_some()).unwrap();
    assert_eq!(media.label, Label::Forest);
    let bin = p.root.children.iter().find_map(|e| match e {
        filmcraft_project::BinEntry::Bin(b) if b.name == "素材" => Some(b),
        _ => None,
    });
    assert!(bin.is_some_and(|b| b.children.iter().any(|c| matches!(c, filmcraft_project::BinEntry::Item(id) if *id == media.id))), "the media is in its bin");
}

#[test]
fn a_clip_whose_length_differs_from_its_source_reports_a_speed_change() {
    let (imported, report) = open(&gzip(
        &project("45", Some(FRAME * 10), FRAME * 40, FRAME * 5)
            .replace(&format!("<OutPoint>{}</OutPoint>", FRAME * 35), &format!("<OutPoint>{}</OutPoint>", FRAME * 65)),
    ))
    .unwrap();
    let seq = imported.project.sequence(imported.sequences[0]).unwrap();
    let v = &seq.video_tracks[0].items[0];
    assert_eq!((v.start, v.end(), v.source_in), (Tick(FRAME * 10), Tick(FRAME * 40), Tick(FRAME * 5)));
    let speed: Vec<_> = report.keyed(report_keys::EDIT_SPEED).collect();
    assert!(speed.iter().any(|e| e.location.as_ref().and_then(|l| l.track.as_deref()) == Some("V1")), "reported at V1: {report}");
}

#[test]
fn an_unchecked_version_is_refused_by_name() {
    let err = open(&gzip(&project("46", None, LEN, 0))).unwrap_err().to_string();
    assert!(err.contains("\"46\""), "{err}");
}

#[test]
fn an_unexpected_root_is_refused() {
    let err = open(&gzip("<Other/>")).unwrap_err().to_string();
    assert!(err.contains("Other"), "{err}");
}
