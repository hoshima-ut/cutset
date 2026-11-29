//! Bake the contributor credits and manual into the binary. Nothing is read at run time.
//!
//! - contributors/contributors.json: commit stats per GitHub username, with a mark for whose
//!   people.toml entry is verified.
//! - contributors/people.toml: the names people chose for themselves. A name is used only when the
//!   JSON says the entry was verified (`people_entry`).
//!
//! A missing or malformed file gives empty tables (or no names) and a warning.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use pulldown_cmark::{Event, Options, Parser, Tag};
use serde_json::Value;

#[path = "src/manual_content/paths.rs"]
mod manual_paths;

fn main() -> io::Result<()> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contributors");
    let json = read(&dir.join("contributors.json"), "the About window shows no contributors", |t| serde_json::from_str::<Value>(t).map_err(|e| e.to_string()))
        .unwrap_or(Value::Null);
    let people =
        read(&dir.join("people.toml"), "contributors are shown by username only", |t| t.parse::<toml::Table>().map_err(|e| e.to_string())).unwrap_or_default();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("credits.rs");
    if let Err(e) = std::fs::write(&out, generate(&json, &people)) {
        println!("cargo::warning=writing {}: {e}", out.display());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    bundle_manual(&root, &out.with_file_name("manual.rs"))
}

fn bundle_manual(root: &Path, out: &Path) -> io::Result<()> {
    let manual = root.join("docs/manual");
    if manual.canonicalize()? != manual {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "docs/manual must be inside the source tree"));
    }
    println!("cargo::rerun-if-changed={}", manual.display());
    let mut pages = Vec::new();
    manual_pages(&manual, &mut pages)?;
    pages.sort();
    let mut images = BTreeSet::new();
    let mut source = String::new();
    let _ = writeln!(source, "const REPOSITORY_REV: &str = {:?};", repository_revision(root));
    source.push_str("const PAGES: &[(&str, &str)] = &[\n");
    for page in pages {
        let name = page.strip_prefix(&manual).map_err(io::Error::other)?.to_string_lossy().replace('\\', "/");
        let _ = writeln!(source, "    ({name:?}, include_str!({:?})),", page.to_string_lossy());
        let base = format!("docs/manual/{name}");
        let markdown = std::fs::read_to_string(page)?;
        for event in Parser::new_ext(&markdown, Options::ENABLE_TABLES) {
            if let Event::Start(Tag::Image { dest_url, .. }) = event
                && let Some(asset) = manual_paths::resolve(&base, &dest_url)
                && (asset.starts_with("docs/manual/") || asset.starts_with("docs/architecture/images/"))
                && asset.to_ascii_lowercase().ends_with(".png")
            {
                images.insert(asset);
            }
        }
    }
    source.push_str("];\nconst IMAGES: &[(&str, &[u8])] = &[\n");
    for asset in images {
        let path = root.join(&asset);
        // A Markdown reference may never embed a symlink pointing outside the source tree.
        if path.canonicalize().ok().as_ref() != Some(&path) || !path.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("missing or invalid manual image {asset}")));
        }
        println!("cargo::rerun-if-changed={}", path.display());
        let _ = writeln!(source, "    ({asset:?}, include_bytes!({:?})),", path.to_string_lossy());
    }
    source.push_str("];\n");
    std::fs::write(out, source)
}

fn manual_pages(dir: &Path, pages: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let path = entry.path();
        if ty.is_dir() {
            manual_pages(&path, pages)?;
        } else if ty.is_file() && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("md")) {
            pages.push(path);
        }
    }
    Ok(())
}

fn repository_revision(root: &Path) -> String {
    let valid_revision = |rev: &String| rev.len() == 40 && rev.bytes().all(|byte| byte.is_ascii_hexdigit());
    println!("cargo::rerun-if-env-changed=FILMCRAFT_BUILD_SHA");
    if let Some(revision) = std::env::var("FILMCRAFT_BUILD_SHA").ok().filter(valid_revision) {
        return revision;
    }
    let git = |args: &[&str]| {
        let output = Command::new("git").args(args).current_dir(root).output().ok()?;
        output.status.success().then_some(())?;
        String::from_utf8(output.stdout).ok().map(|text| text.trim().to_owned())
    };
    if git(&["rev-parse", "--show-toplevel"]).and_then(|path| Path::new(&path).canonicalize().ok()).as_deref() != Some(root) {
        return "main".into();
    }
    if let Some(head) = git(&["rev-parse", "--path-format=absolute", "--git-path", "HEAD"]) {
        println!("cargo::rerun-if-changed={head}");
    }
    if let Some(branch) = git(&["symbolic-ref", "--quiet", "HEAD"])
        && let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", &branch])
        && Path::new(&path).exists()
    {
        println!("cargo::rerun-if-changed={path}");
    }
    git(&["rev-parse", "HEAD"]).filter(valid_revision).unwrap_or_else(|| "main".into())
}

fn read<T>(path: &std::path::Path, fallback: &str, parse: impl Fn(&str) -> Result<T, String>) -> Option<T> {
    println!("cargo::rerun-if-changed={}", path.display());
    let r = std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| parse(&t));
    if let Err(e) = &r {
        println!("cargo::warning={}: {e}; {fallback}", path.display());
    }
    r.ok()
}

/// A non-empty string field of someone's people.toml entry, as a Rust `Option<&str>` literal.
fn name(v: Option<&str>) -> String {
    match v.map(str::trim).filter(|s| !s.is_empty()) {
        Some(x) => format!("Some({x:?})"),
        None => "None".into(),
    }
}

fn s(v: &Value, k: &str) -> String {
    format!("{:?}", v.get(k).and_then(Value::as_str).unwrap_or(""))
}

fn n(v: &Value, k: &str) -> u64 {
    v.get(k).and_then(Value::as_u64).unwrap_or(0)
}

fn rows(json: &Value, k: &str) -> Vec<Value> {
    json.get(k).and_then(Value::as_array).cloned().unwrap_or_default()
}

fn generate(json: &Value, people: &toml::Table) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "pub static TOTAL_COMMITS: u64 = {};", n(json, "commits"));
    let _ = writeln!(o, "pub static CONTRIBUTORS: &[Contributor] = &[");
    for c in rows(json, "contributors") {
        let login = c.get("login").and_then(Value::as_str).unwrap_or("");
        if login.is_empty() {
            continue;
        }
        // Names only from a verified, self-chosen people.toml entry.
        let entry = people.get("people").and_then(|p| p.get(login)).filter(|_| c.get("people_entry").and_then(Value::as_bool) == Some(true));
        let field = |k: &str| entry.and_then(|e| e.get(k)).and_then(toml::Value::as_str);
        let synced = entry.and_then(|e| e.get("sync_github_name")).and_then(toml::Value::as_bool) == Some(true);
        let display =
            field("display_name").filter(|s| !s.trim().is_empty()).or_else(|| if synced { c.get("github_name").and_then(Value::as_str) } else { None });
        let _ = writeln!(
            o,
            "    Contributor {{ login: {login:?}, display_name: {}, real_name: {}, prs: {}, commits: {}, lines_added: {}, lines_deleted: {}, binary_added: {}, binary_deleted: {}, first_commit: {}, last_commit: {} }},",
            name(display),
            name(field("real_name")),
            n(&c, "prs"),
            n(&c, "commits"),
            n(&c, "lines_added"),
            n(&c, "lines_deleted"),
            n(&c, "binary_added"),
            n(&c, "binary_deleted"),
            s(&c, "first_commit"),
            s(&c, "last_commit"),
        );
    }
    let _ = writeln!(o, "];");
    let _ = writeln!(o, "pub static MODELS: &[Model] = &[");
    for m in rows(json, "models") {
        let _ = writeln!(
            o,
            "    Model {{ company: {}, model: {}, version: {}, commits: {}, lines_added: {}, lines_deleted: {} }},",
            s(&m, "company"),
            s(&m, "model"),
            s(&m, "version"),
            n(&m, "commits"),
            n(&m, "lines_added"),
            n(&m, "lines_deleted"),
        );
    }
    let _ = writeln!(o, "];");
    o
}
