//! The generated media have the attributes the procedure promises, and a second run makes the
//! same bytes. Runs ffmpeg/ffprobe on one-second versions; skips (or fails under
//! `FILMCRAFT_REQUIRE_ORACLES=1`) when they are missing.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use super::spec::{COPIES, FOLDERS, MEDIA, Medium};

const CONTEXT: &str = "xtask handoff media";
const SECONDS: u32 = 1;

fn probe(ffprobe: &Path, file: &Path, extra: &[&str]) -> Value {
    let out = Command::new(ffprobe).args(["-v", "error", "-of", "json"]).args(extra).arg(file).output().expect("run ffprobe");
    assert!(out.status.success(), "ffprobe {}: {}", file.display(), String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("ffprobe json")
}

fn streams<'a>(info: &'a Value, kind: &str) -> Vec<&'a Value> {
    info["streams"].as_array().into_iter().flatten().filter(|s| s["codec_type"] == kind).collect()
}

fn ratio(text: &str) -> f64 {
    let (n, d) = text.split_once('/').unwrap_or((text, "1"));
    n.parse::<f64>().unwrap_or(0.0) / d.parse::<f64>().unwrap_or(1.0)
}

/// Distinct gaps between consecutive video presentation times, in stream ticks.
fn frame_gaps(ffprobe: &Path, file: &Path) -> Vec<i64> {
    let info = probe(ffprobe, file, &["-select_streams", "v:0", "-show_entries", "packet=pts"]);
    let mut pts: Vec<i64> = info["packets"].as_array().into_iter().flatten().filter_map(|p| p["pts"].as_i64()).collect();
    pts.sort_unstable();
    let mut gaps: Vec<i64> = pts.windows(2).map(|w| w[1] - w[0]).collect();
    gaps.sort_unstable();
    gaps.dedup();
    gaps
}

fn check_medium(ffprobe: &Path, dir: &Path, m: &Medium) {
    let file = dir.join(m.file);
    let info = probe(ffprobe, &file, &["-show_streams", "-show_format"]);
    let duration = info["format"]["duration"].as_str().map(ratio).unwrap_or(0.0);
    assert!((duration - f64::from(SECONDS)).abs() < 0.2, "{}: lasts {duration} s, asked for {SECONDS} s", m.file);
    let timecodes: Vec<&str> = info["streams"].as_array().into_iter().flatten().filter_map(|s| s["tags"]["timecode"].as_str()).collect();
    match m.video {
        Some(v) => {
            let vs = streams(&info, "video");
            assert_eq!(vs.len(), 1, "{}: one video stream", m.file);
            assert_eq!((vs[0]["width"].as_u64(), vs[0]["height"].as_u64()), (Some(u64::from(v.width)), Some(u64::from(v.height))), "{}: frame size", m.file);
            let nominal = f64::from(v.rate.0) / f64::from(v.rate.1);
            let average = ratio(vs[0]["avg_frame_rate"].as_str().unwrap_or("0"));
            if v.variable {
                assert!(frame_gaps(ffprobe, &file).len() > 1, "{}: frame durations should vary", m.file);
                assert!(average > nominal && average < 2.0 * nominal, "{}: mean {average} fps should lie between {nominal} and twice it", m.file);
            } else {
                assert_eq!(frame_gaps(ffprobe, &file).len(), 1, "{}: constant frame rate", m.file);
                assert!((average - nominal).abs() < 1e-3, "{}: {average} fps, asked for {nominal}", m.file);
            }
            match v.timecode {
                Some(tc) => assert!(timecodes.contains(&tc), "{}: start timecode {tc} not in {timecodes:?}", m.file),
                None => assert!(timecodes.is_empty(), "{}: should carry no timecode, has {timecodes:?}", m.file),
            }
        }
        None => assert!(streams(&info, "video").is_empty(), "{}: audio only", m.file),
    }
    match m.audio {
        Some(a) => {
            let aus = streams(&info, "audio");
            assert_eq!(aus.len(), 1, "{}: one audio stream", m.file);
            assert_eq!(aus[0]["channels"].as_u64(), Some(a.tones_hz.len() as u64), "{}: channel count", m.file);
            assert_eq!(aus[0]["sample_rate"].as_str(), Some(a.sample_rate.to_string().as_str()), "{}: sample rate", m.file);
        }
        None => assert!(streams(&info, "audio").is_empty(), "{}: no audio", m.file),
    }
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-handoff-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn media_have_the_requested_attributes_and_regenerate_identically() {
    let Some(ff) = filmcraft_testkit::ffmpeg_or_skip(CONTEXT) else { return };
    let Some(ffprobe) = filmcraft_testkit::ffprobe_or_skip(CONTEXT) else { return };
    let (a, b) = (scratch("a"), scratch("b"));
    let first = super::generate(&ff, &a, Some(SECONDS)).expect("first run");
    for m in MEDIA {
        check_medium(&ffprobe, &a, m);
    }
    for d in COPIES {
        let source = super::spec::medium(d.source).expect("known source");
        assert_eq!(std::fs::read(a.join(d.path)).ok(), std::fs::read(a.join(source.file)).ok(), "{} is a copy of {}", d.path, source.file);
    }
    for f in FOLDERS {
        assert!(a.join(f).is_dir(), "folder {f}");
    }
    // The NFD name must reach the disk decomposed (U+3099 combining voiced mark), not recomposed.
    let s09: Vec<String> =
        std::fs::read_dir(a.join("s09")).expect("s09").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(s09.iter().any(|n| n.contains('\u{3099}')), "an NFD name in {s09:?}");
    assert!(s09.iter().any(|n| n.chars().any(|c| u32::from(c) > 0xFFFF)), "an emoji name in {s09:?}");

    let second = super::generate(&ff, &b, Some(SECONDS)).expect("second run");
    let listed = std::fs::read_to_string(a.join("media.sha256")).expect("media.sha256");
    assert_eq!(listed.lines().count(), first["files"].as_array().map_or(0, Vec::len), "media.sha256 lists every file");
    assert_eq!(first["files"], second["files"], "a second run makes the same bytes");
    let _ = std::fs::remove_dir_all(&a);
    let _ = std::fs::remove_dir_all(&b);
}
