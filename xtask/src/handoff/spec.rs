//! The synthetic media of the handoff base cases A/B and the `.prproj` samples 1–10
//! (docs/verification/prproj-samples.md §3), and the ffmpeg arguments that make each one.

use serde_json::{Value, json};

/// What the picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Picture {
    /// ffmpeg's `testsrc2`: moving colour pattern with the elapsed time and the frame number burned
    /// in at the top left, so an editor can read the frame position.
    Counter,
    /// SMPTE HD colour bars (`smptehdbars`).
    Bars,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Video {
    pub width: u32,
    pub height: u32,
    /// Nominal frame rate as a fraction (`30000/1001`).
    pub rate: (u32, u32),
    /// Source timecode written to the `tmcd` track (`;` = drop frame).
    pub timecode: Option<&'static str>,
    pub picture: Picture,
    /// Variable frame rate: rendered at twice `rate` and thinned irregularly, so frame durations
    /// alternate like a phone recording.
    pub variable: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Audio {
    pub sample_rate: u32,
    /// One sine per channel; the channel count is the length.
    pub tones_hz: &'static [u32],
    /// Peak level of every tone in dBFS.
    pub level_dbfs: i32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Medium {
    /// Short name used by the procedure (`M1`…).
    pub id: &'static str,
    pub file: &'static str,
    pub about: &'static str,
    pub seconds: u32,
    pub video: Option<Video>,
    pub audio: Option<Audio>,
}

/// Level of the programme tones: quiet enough not to be mistaken for the reference tone.
const PROGRAMME_DBFS: i32 = -26;
/// Line-up (reference) tone: 1 kHz at −20 dBFS.
const REFERENCE_DBFS: i32 = -20;
const STEREO: &[u32] = &[440, 660];

const HD: (u32, u32) = (1920, 1080);
const NTSC: (u32, u32) = (30000, 1001);

const fn counter(size: (u32, u32), rate: (u32, u32), timecode: Option<&'static str>) -> Video {
    Video { width: size.0, height: size.1, rate, timecode, picture: Picture::Counter, variable: false }
}

const fn stereo(sample_rate: u32) -> Audio {
    Audio { sample_rate, tones_hz: STEREO, level_dbfs: PROGRAMME_DBFS }
}

/// Every medium, in procedure order. Lengths cover the longest use in base case A (M1's fourth
/// channel runs under the whole 48 s programme) with a margin.
pub(crate) const MEDIA: &[Medium] = &[
    Medium {
        id: "M1",
        file: "m1-srctc-4ch.mov",
        about: "source timecode 10:00:00;00, 29.97 fps drop frame, 4 audio channels (one tone each)",
        seconds: 60,
        video: Some(counter(HD, NTSC, Some("10:00:00;00"))),
        audio: Some(Audio { sample_rate: 48_000, tones_hz: &[440, 550, 660, 880], level_dbfs: PROGRAMME_DBFS }),
    },
    Medium {
        id: "M2",
        file: "m2-23976.mov",
        about: "23.976 fps, non-drop source timecode 01:00:00:00",
        seconds: 15,
        video: Some(counter(HD, (24000, 1001), Some("01:00:00:00"))),
        audio: Some(stereo(48_000)),
    },
    Medium {
        id: "M3",
        file: "m3-5994.mov",
        about: "59.94 fps drop frame, source timecode 12:00:00;00",
        seconds: 10,
        video: Some(counter(HD, (60000, 1001), Some("12:00:00;00"))),
        audio: Some(stereo(48_000)),
    },
    Medium {
        id: "M4",
        file: "m4-uhd.mov",
        about: "3840x2160, 29.97 fps drop frame, source timecode 20:00:00;00",
        seconds: 6,
        video: Some(counter((3840, 2160), NTSC, Some("20:00:00;00"))),
        audio: Some(stereo(48_000)),
    },
    Medium {
        id: "M5",
        file: "m5-vfr-vertical.mp4",
        about: "1080x1920 portrait, variable frame rate (frame gaps of 1/30 s and 1/60 s, about 34 fps on average), no timecode, like a phone",
        seconds: 12,
        video: Some(Video { width: 1080, height: 1920, rate: (30, 1), timecode: None, picture: Picture::Counter, variable: true }),
        audio: None,
    },
    Medium { id: "M6", file: "m6-44k1.wav", about: "44.1 kHz stereo audio", seconds: 12, video: None, audio: Some(stereo(44_100)) },
    Medium {
        id: "M7",
        file: "m7-bars-tone.mov",
        about: "SMPTE HD colour bars with 1 kHz reference tone at -20 dBFS, source timecode 00:59:50;00",
        seconds: 12,
        video: Some(Video { width: 1920, height: 1080, rate: NTSC, timecode: Some("00:59:50;00"), picture: Picture::Bars, variable: false }),
        audio: Some(Audio { sample_rate: 48_000, tones_hz: &[1000, 1000], level_dbfs: REFERENCE_DBFS }),
    },
];

/// A copy of a medium under another name or folder, which the procedure asks for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Duplicate {
    /// Path relative to the output folder.
    pub path: &'static str,
    pub source: &'static str,
    pub about: &'static str,
}

/// Sample 9's names (NFC Japanese, NFD Japanese, emoji) and base case A's offline medium.
pub(crate) const COPIES: &[Duplicate] = &[
    Duplicate { path: "s09/素材_日本語.mov", source: "M1", about: "sample 9: Japanese name in NFC" },
    // ガイド_パン.mov with the voiced marks decomposed (NFD), as macOS HFS+ used to store names.
    Duplicate { path: "s09/\u{30AB}\u{3099}\u{30A4}\u{30C8}\u{3099}_\u{30CF}\u{309A}\u{30F3}.mov", source: "M1", about: "sample 9: Japanese name in NFD" },
    Duplicate { path: "s09/\u{1F3AC}\u{30AB}\u{30C3}\u{30C8}.mov", source: "M1", about: "sample 9: emoji name" },
    Duplicate { path: "a-offline/m2-23976.mov", source: "M2", about: "base case A: the medium to take offline" },
];

/// Empty folders the procedure moves files into.
pub(crate) const FOLDERS: &[&str] = &["s09-moved"];

/// Rounded frames per second (GOP length, thinning period).
fn whole_fps(rate: (u32, u32)) -> u32 {
    (rate.0 + rate.1 / 2) / rate.1.max(1)
}

fn video_source(v: &Video, seconds: u32) -> String {
    let src = match v.picture {
        Picture::Counter => "testsrc2",
        Picture::Bars => "smptehdbars",
    };
    let (num, den) = if v.variable { (v.rate.0 * 2, v.rate.1) } else { v.rate };
    format!("{src}=size={}x{}:rate={num}/{den}:duration={seconds}", v.width, v.height)
}

fn audio_source(a: &Audio, seconds: u32) -> String {
    let amplitude = 10f64.powf(f64::from(a.level_dbfs) / 20.0);
    let exprs: Vec<String> = a.tones_hz.iter().map(|hz| format!("{amplitude:.4}*sin(2*PI*{hz}*t)")).collect();
    format!("aevalsrc={}:s={}:d={seconds}", exprs.join("|"), a.sample_rate)
}

fn video_codec(v: &Video) -> Vec<String> {
    let gop = whole_fps(v.rate).to_string();
    let mut args: Vec<String> = ["-c:v", "libx264", "-preset", "veryfast", "-crf", "32", "-pix_fmt", "yuv420p", "-g"].map(String::from).to_vec();
    args.push(gop);
    if v.variable {
        // Keep every second frame of the double-rate render, plus one extra frame in seven: the
        // frame durations then alternate between one and two render periods.
        args.extend(["-vf", "select=not(mod(n\\,2))+eq(mod(n\\,7)\\,3)", "-fps_mode", "vfr"].map(String::from));
    }
    if let Some(tc) = v.timecode {
        args.extend(["-timecode".to_string(), tc.to_string()]);
    }
    args
}

/// ffmpeg arguments (without the program) that write `m` to `out`, `seconds` long.
pub(crate) fn ffmpeg_args(m: &Medium, seconds: u32, out: &str) -> Vec<String> {
    let mut args: Vec<String> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-y"].map(String::from).to_vec();
    let mut maps = Vec::new();
    if let Some(v) = &m.video {
        args.extend(["-f".into(), "lavfi".into(), "-i".into(), video_source(v, seconds)]);
        maps.push(format!("{}:v", maps.len()));
    }
    if let Some(a) = &m.audio {
        args.extend(["-f".into(), "lavfi".into(), "-i".into(), audio_source(a, seconds)]);
        maps.push(format!("{}:a", maps.len()));
    }
    for map in maps {
        args.extend(["-map".into(), map]);
    }
    if let Some(v) = &m.video {
        args.extend(video_codec(v));
    }
    if m.audio.is_some() {
        args.extend(["-c:a", "pcm_s16le"].map(String::from));
    }
    // No creation time, encoder string or other run-dependent metadata: the same ffmpeg makes the
    // same bytes.
    args.extend(["-fflags", "+bitexact", "-flags:v", "+bitexact", "-flags:a", "+bitexact", "-map_metadata", "-1"].map(String::from));
    args.push(out.to_string());
    args
}

/// The requested attributes of `m`, as recorded in the manifest.
pub(crate) fn attributes(m: &Medium, seconds: u32) -> Value {
    let video = m.video.map(|v| {
        json!({
            "codec": "h264",
            "width": v.width,
            "height": v.height,
            "frame_rate": format!("{}/{}", v.rate.0, v.rate.1),
            "variable_frame_rate": v.variable,
            "timecode": v.timecode,
            "drop_frame": v.timecode.map(|tc| tc.contains(';')),
            "picture": match v.picture {
                Picture::Counter => "test pattern with elapsed time and frame number burned in (top left)",
                Picture::Bars => "SMPTE HD colour bars",
            },
        })
    });
    let audio = m.audio.map(|a| {
        json!({
            "codec": "pcm_s16le",
            "sample_rate": a.sample_rate,
            "channels": a.tones_hz.len(),
            "tones_hz": a.tones_hz,
            "level_dbfs": a.level_dbfs,
        })
    });
    json!({ "seconds": seconds, "video": video, "audio": audio })
}

pub(crate) fn medium(id: &str) -> Option<&'static Medium> {
    MEDIA.iter().find(|m| m.id.eq_ignore_ascii_case(id))
}
