//! IO-57 P1: hostile and broken project files. Every case either fails with an error or imports
//! with a report; none panics. Broken inputs are made here from the synthetic sample.

use super::skeleton::{gzip, sample};
use filmcraft_interchange::{Format, ImportOptions, import_with};
use proptest::prelude::*;

fn open(bytes: &[u8]) -> filmcraft_interchange::Result<(filmcraft_interchange::Imported, filmcraft_interchange::Report)> {
    import_with(bytes, Format::Prproj, &ImportOptions::default())
}

fn plain() -> String {
    let bytes = sample();
    let mut d = flate2::read::GzDecoder::new(&bytes[..]);
    let mut s = String::new();
    std::io::Read::read_to_string(&mut d, &mut s).unwrap();
    s
}

#[test]
fn broken_containers_and_documents_are_refused() {
    let good = sample();
    let mut crc = good.clone();
    let at = crc.len() - 8;
    crc[at] ^= 0x55;
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", Vec::new()),
        ("plain XML", plain().into_bytes()),
        ("truncated", good[..good.len() / 2].to_vec()),
        ("checksum", crc),
        ("two members", [good.clone(), good.clone()].concat()),
        ("not XML", gzip("not xml at all")),
        ("doctype", gzip(&plain().replacen("<PremiereData", "<!DOCTYPE PremiereData [<!ENTITY x \"y\">]><PremiereData", 1))),
        ("duplicate id", gzip(&plain().replacen("<Link ObjectID=\"40\">", "<Link ObjectID=\"30\">", 1))),
        ("utf-16", gzip(&String::from_utf8_lossy(&[0xff, 0xfe, b'<', 0]))),
        ("no sequence", gzip(&plain().replace("<Sequence ObjectUID", "<Unused ObjectUID"))),
    ];
    for (name, bytes) in cases {
        assert!(open(&bytes).is_err(), "{name} was accepted");
    }
}

#[test]
fn missing_and_circular_references_import_with_a_report() {
    let missing = gzip(&plain().replacen(
        "<Media ObjectURef=\"media\"/></MediaSource></VideoMediaSource>",
        "<Media ObjectURef=\"gone\"/></MediaSource></VideoMediaSource>",
        1,
    ));
    let (imported, report) = open(&missing).unwrap();
    let seq = imported.project.sequence(imported.sequences[0]).unwrap();
    assert!(seq.video_tracks[0].items.is_empty(), "the clip without media is a gap");
    assert!(report.keyed(filmcraft_interchange::report_keys::SKELETON_MEDIA).next().is_some(), "{report}");

    let itself = gzip(&plain().replacen("<Source ObjectRef=\"20\"/><InPoint>", "<Source ObjectRef=\"21\"/><InPoint>", 1));
    let (imported, report) = open(&itself).unwrap();
    let seq = imported.project.sequence(imported.sequences[0]).unwrap();
    assert!(seq.video_tracks[0].items.is_empty(), "a sequence that contains itself is a gap");
    assert!(report.keyed(filmcraft_interchange::report_keys::SKELETON_NEST).next().is_some(), "{report}");
}

#[test]
fn zero_and_negative_lengths_are_skipped_and_reported() {
    let len = 15 * filmcraft_time::TICKS_PER_SECOND;
    for end in ["0", "-5"] {
        let text = plain().replacen(
            &format!("<End>{len}</End></TrackItem><SubClip ObjectRef=\"80\"/>"),
            &format!("<End>{end}</End></TrackItem><SubClip ObjectRef=\"80\"/>"),
            1,
        );
        let (imported, report) = open(&gzip(&text)).unwrap();
        let seq = imported.project.sequence(imported.sequences[0]).unwrap();
        assert!(seq.video_tracks[0].items.is_empty(), "end {end}");
        assert!(report.keyed(filmcraft_interchange::report_keys::SKELETON_CUT).next().is_some(), "{report}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    #[test]
    fn flipped_or_cut_bytes_never_panic(at in 0usize..4096, bit in 0u8..8, cut in 0usize..4096) {
        let mut bytes = sample();
        let i = at % bytes.len();
        bytes[i] ^= 1 << bit;
        let _ = open(&bytes);
        let plain = plain();
        let mut text = plain.into_bytes();
        let j = at % text.len();
        text[j] ^= 1 << bit;
        let _ = open(&gzip(&String::from_utf8_lossy(&text)));
        let _ = open(&sample()[..cut % sample().len()]);
    }

    #[test]
    fn deep_nesting_never_panics(depth in 1usize..5000) {
        let text = format!("<PremiereData>{}{}</PremiereData>", "<a>".repeat(depth), "</a>".repeat(depth));
        let _ = open(&gzip(&text));
    }
}
