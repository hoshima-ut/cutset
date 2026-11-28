//! `cargo xtask fixtures --handoff [--out DIR] [--seconds N]`: the synthetic media of the handoff
//! base cases A/B and the `.prproj` samples 1–10 (issue #6, docs/verification/prproj-samples.md §3).
//!
//! Runs ffmpeg as a separate process only (it is never linked: standards/clean-room.md) and needs
//! no other build. Every file is regenerated on each run; with the same ffmpeg the bytes are the
//! same, so `media.sha256` can be compared between runs. The output folder gets:
//! - the media (`m1-…` to `m7-…`) and the copies the procedure asks for (`s09/`, `a-offline/`),
//! - `manifest.json`: each file with its requested attributes, ffmpeg arguments, size and sha256,
//! - `media.sha256`: the same digests for `shasum -a 256 -c media.sha256`.

mod spec;
#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use spec::{COPIES, FOLDERS, MEDIA, Medium};

/// The subcommand line, for help texts.
pub(crate) const USAGE: &str = "fixtures --handoff [--out DIR] [--seconds N]";

/// Parsed `--handoff` options.
#[derive(Debug, PartialEq, Eq)]
struct Options {
    out: PathBuf,
    /// Shorten every medium to this many seconds (tests and quick looks); `None` = full length.
    seconds: Option<u32>,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut out = filmcraft_testkit::fixtures::fixtures_root().join("handoff");
    let mut seconds = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--handoff" => {}
            "--out" => out = PathBuf::from(it.next().ok_or("--out needs a folder")?),
            "--seconds" => {
                let n: u32 = it.next().ok_or("--seconds needs a number")?.parse().map_err(|e| format!("--seconds: {e}"))?;
                if n == 0 {
                    return Err("--seconds must be at least 1".into());
                }
                seconds = Some(n);
            }
            other => return Err(format!("unknown option {other:?} (usage: cargo xtask {USAGE})")),
        }
    }
    Ok(Options { out, seconds })
}

/// Entry point for `cargo xtask fixtures --handoff …`.
pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let opts = parse(args)?;
    let ff = filmcraft_testkit::ffmpeg().ok_or("ffmpeg not found: set FILMCRAFT_FFMPEG=/path/to/ffmpeg or put ffmpeg on PATH")?;
    println!("ffmpeg:  {}", ff.display());
    println!("handoff: {}", opts.out.display());
    let manifest = generate(&ff, &opts.out, opts.seconds)?;
    for entry in manifest["files"].as_array().into_iter().flatten() {
        println!("  {}  {}", entry["sha256"].as_str().unwrap_or("?"), entry["file"].as_str().unwrap_or("?"));
    }
    println!("manifest: {}", opts.out.join("manifest.json").display());
    Ok(())
}

/// Generate every medium, copy and folder into `out`, write the manifest and `media.sha256`, and
/// return the manifest.
fn generate(ff: &Path, out: &Path, seconds: Option<u32>) -> Result<Value, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let mut files = Vec::new();
    for m in MEDIA {
        files.push(make_medium(ff, out, m, seconds.unwrap_or(m.seconds))?);
    }
    for d in COPIES {
        let source = spec::medium(d.source).ok_or_else(|| format!("copy {} names unknown medium {}", d.path, d.source))?;
        let to = out.join(d.path);
        if let Some(dir) = to.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        }
        std::fs::copy(out.join(source.file), &to).map_err(|e| format!("copy to {}: {e}", to.display()))?;
        let (bytes, sha256) = digest(&to)?;
        files.push(json!({ "file": d.path, "copy_of": source.id, "about": d.about, "bytes": bytes, "sha256": sha256 }));
    }
    for f in FOLDERS {
        std::fs::create_dir_all(out.join(f)).map_err(|e| format!("create {f}: {e}"))?;
    }
    let version = filmcraft_testkit::oracle::ffmpeg_version(ff).unwrap_or_else(|| "unknown".into());
    let manifest = json!({
        "generator": "cargo xtask fixtures --handoff",
        "ffmpeg_version": version,
        "full_length": seconds.is_none(),
        "folders": FOLDERS,
        "files": files,
    });
    write_manifest(out, &manifest)?;
    Ok(manifest)
}

fn make_medium(ff: &Path, out: &Path, m: &Medium, seconds: u32) -> Result<Value, String> {
    let to = out.join(m.file);
    let tmp = filmcraft_testkit::temp_path(&to);
    let args = spec::ffmpeg_args(m, seconds, &tmp.to_string_lossy());
    let status = Command::new(ff).args(&args).status().map_err(|e| format!("run ffmpeg for {}: {e}", m.file))?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("ffmpeg failed for {} ({status})", m.file));
    }
    std::fs::rename(&tmp, &to).map_err(|e| format!("rename to {}: {e}", to.display()))?;
    let (bytes, sha256) = digest(&to)?;
    let recorded_args: Vec<String> = spec::ffmpeg_args(m, seconds, m.file);
    Ok(json!({
        "file": m.file,
        "id": m.id,
        "about": m.about,
        "attributes": spec::attributes(m, seconds),
        "ffmpeg_args": recorded_args,
        "bytes": bytes,
        "sha256": sha256,
    }))
}

fn write_manifest(out: &Path, manifest: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())? + "\n";
    std::fs::write(out.join("manifest.json"), text).map_err(|e| format!("write manifest.json: {e}"))?;
    let mut sums = String::new();
    for entry in manifest["files"].as_array().into_iter().flatten() {
        let _ = writeln!(sums, "{}  {}", entry["sha256"].as_str().unwrap_or_default(), entry["file"].as_str().unwrap_or_default());
    }
    std::fs::write(out.join("media.sha256"), sums).map_err(|e| format!("write media.sha256: {e}"))
}

/// Size and lowercase hex sha256 of a file, read in chunks.
fn digest(path: &Path) -> Result<(u64, String), String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut bytes = 0u64;
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        bytes += n as u64;
    }
    let hex = hasher.finalize().iter().fold(String::with_capacity(64), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    });
    Ok((bytes, hex))
}
