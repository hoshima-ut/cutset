//! The `.prproj` samples and the XML and OTIO exported with them carry no personal details
//! (AGENTS.md rule 20; clean-room standard, fixtures rule 3). Samples are made under the shared
//! path `/Users/Shared/cutset-handoff/`, so any other home directory, a `.local` host name or an
//! e-mail address in any file under `tests/fixtures/prproj/` fails. Procedure for the person who
//! makes them: `docs/verification/prproj-samples.md`.
//!
//! The scanner looks only for these generic patterns in the bytes; it knows nothing about the
//! structure of a `.prproj` beyond the gzip container the IO-57 design names.

use flate2::Compression;
use flate2::read::MultiGzDecoder;
use flate2::write::GzEncoder;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The one home directory a sample may name (`/Users/Shared/cutset-handoff/`).
const SHARED_HOME: &str = "shared";
/// Far above the 200 KB a committed sample may have; a larger stream is reported, not scanned.
const MAX_SCANNED_BYTES: u64 = 64 * 1024 * 1024;
const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
/// Home-directory prefixes, matched on the ASCII-lowercased text.
const HOME_PREFIXES: [&str; 3] = ["/users/", "/home/", "\\users\\"];
/// Percent-encoded separators (lowercase, matched after lowercasing) that file URLs may use.
const URL_ESCAPES: [(&str, &str); 4] = [("%2f", "/"), ("%5c", "\\"), ("%40", "@"), ("%20", " ")];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    HomeDirectory,
    LocalHostName,
    EmailAddress,
    /// A file that could not be read or decompressed, a symbolic link, or one above the size cap.
    Unscanned,
}

/// Where a pattern appeared. The matched text itself is not kept, so a failing run does not
/// print the personal detail it found.
struct Finding {
    file: PathBuf,
    line: usize,
    kind: Kind,
}

/// `file:line Kind; …` for a failure message.
fn listed(findings: &[Finding]) -> String {
    findings.iter().map(|f| format!("{}:{} {:?}", f.file.display(), f.line, f.kind)).collect::<Vec<_>>().join("; ")
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("prproj")
}

/// Every finding in every file under `dir`, recursively.
fn scan_dir(dir: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            findings.push(Finding { file: current, line: 0, kind: Kind::Unscanned });
            continue;
        };
        for entry in entries {
            let Ok(entry) = entry else {
                findings.push(Finding { file: current.clone(), line: 0, kind: Kind::Unscanned });
                continue;
            };
            let path = entry.path();
            match entry.file_type() {
                Ok(t) if t.is_dir() => pending.push(path),
                Ok(t) if t.is_file() => findings.extend(scan_file(&path)),
                _ => findings.push(Finding { file: path, line: 0, kind: Kind::Unscanned }),
            }
        }
    }
    findings
}

fn scan_file(path: &Path) -> Vec<Finding> {
    let unscanned = || vec![Finding { file: path.to_path_buf(), line: 0, kind: Kind::Unscanned }];
    let Some(bytes) = read_capped(path) else { return unscanned() };
    let bytes = if bytes.starts_with(&GZIP_MAGIC) {
        match gunzip_capped(&bytes) {
            Some(plain) => plain,
            None => return unscanned(),
        }
    } else {
        bytes
    };
    scan_text(&decode(&bytes)).into_iter().map(|(line, kind)| Finding { file: path.to_path_buf(), line, kind }).collect()
}

fn read_capped(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(MAX_SCANNED_BYTES + 1).read_to_end(&mut bytes).ok()?;
    within_cap(bytes)
}

fn gunzip_capped(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut plain = Vec::new();
    MultiGzDecoder::new(bytes).take(MAX_SCANNED_BYTES + 1).read_to_end(&mut plain).ok()?;
    within_cap(plain)
}

fn within_cap(bytes: Vec<u8>) -> Option<Vec<u8>> {
    (u64::try_from(bytes.len()).ok()? <= MAX_SCANNED_BYTES).then_some(bytes)
}

/// UTF-16 with a byte-order mark, otherwise UTF-8 (lossy, so stray bytes cannot hide a match).
fn decode(bytes: &[u8]) -> String {
    let units = |be: bool| -> Vec<u16> {
        let (pairs, _) = bytes[2..].as_chunks::<2>();
        pairs.iter().map(|&p| if be { u16::from_be_bytes(p) } else { u16::from_le_bytes(p) }).collect()
    };
    match bytes {
        [0xff, 0xfe, ..] => String::from_utf16_lossy(&units(false)),
        [0xfe, 0xff, ..] => String::from_utf16_lossy(&units(true)),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// `(line number, kind)` for each pattern, lines counted from 1.
fn scan_text(text: &str) -> Vec<(usize, Kind)> {
    let mut found = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = URL_ESCAPES.iter().fold(raw.to_ascii_lowercase(), |l, (from, to)| l.replace(from, to));
        let checks = [(has_foreign_home(&line), Kind::HomeDirectory), (has_local_host(&line), Kind::LocalHostName), (has_email(&line), Kind::EmailAddress)];
        found.extend(checks.into_iter().filter(|(hit, _)| *hit).map(|(_, kind)| (index + 1, kind)));
    }
    found
}

fn is_name_end(c: char) -> bool {
    matches!(c, '/' | '\\' | '"' | '\'' | '<' | '>' | '&' | ',' | ';' | ')' | ']' | '}') || c.is_whitespace()
}

/// A home directory other than `/Users/Shared`; JSON's doubled backslashes are skipped.
fn has_foreign_home(line: &str) -> bool {
    HOME_PREFIXES.iter().any(|prefix| {
        line.match_indices(prefix).any(|(at, _)| {
            let rest = line[at + prefix.len()..].trim_start_matches('\\');
            let name: String = rest.chars().take_while(|c| !is_name_end(*c)).collect();
            !name.is_empty() && !(prefix.contains("users") && name == SHARED_HOME)
        })
    })
}

fn is_host_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

/// `name.local` (a Bonjour host name), but not `/usr/local` or `.localized`.
fn has_local_host(line: &str) -> bool {
    line.match_indices(".local").any(|(at, m)| {
        let before = line[..at].chars().next_back().is_some_and(is_host_char);
        let after = line[at + m.len()..].chars().next().is_none_or(|c| !(is_host_char(c) || c == '_'));
        before && after
    })
}

/// `local@domain.tld` with a top-level label of two or more letters.
fn has_email(line: &str) -> bool {
    line.match_indices('@').any(|(at, _)| {
        let local_ok = line[..at].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c));
        let domain: String = line[at + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect();
        let tld = domain.trim_end_matches('.').rsplit_once('.').map(|(_, t)| t);
        local_ok && tld.is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_alphabetic()))
    })
}

#[test]
fn no_personal_paths() {
    let dir = fixtures_dir();
    assert!(dir.is_dir(), "missing {}", dir.display());
    let findings = scan_dir(&dir);
    assert!(findings.is_empty(), "personal details in .prproj samples (docs/verification/prproj-samples.md): {}", listed(&findings));
}

/// A fresh directory under Cargo's per-target scratch space, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("prproj-fixtures-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.0.join(name), bytes).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn gzip(text: &str) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap()
}

fn utf16le(text: &str) -> Vec<u8> {
    [0xff, 0xfe].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect()
}

/// Synthetic files that name only the shared path, plus look-alikes that are not personal.
fn write_clean(dir: &Scratch) {
    dir.write("s01.prproj", &gzip("<sample>\n<media path=\"/Users/Shared/cutset-handoff/media/bars.mov\"/>\n</sample>\n"));
    dir.write("s01.xml", b"<pathurl>file:///Users/Shared/cutset-handoff/media/bars.mov</pathurl>\n");
    dir.write("s01.otio", br#"{"target_url": "file:///Users/Shared/cutset-handoff/media/bars.mov", "note": "/usr/local/bin x.localized @2x"}"#);
    dir.write("s01.sheet.md", "| skeleton.start_tc | 見本1 | 01:00:00;00 |\n".as_bytes());
    std::fs::create_dir_all(dir.0.join("nested")).unwrap();
    dir.write("nested/s02.xml", b"file:%2F%2F%2FUsers%2FShared%2Fcutset-handoff%2Fmedia%2Fa.mov\n");
}

#[test]
fn shared_path_only_passes() {
    let dir = Scratch::new("clean");
    write_clean(&dir);
    let findings = scan_dir(&dir.0);
    assert!(findings.is_empty(), "clean synthetic samples were flagged: {}", listed(&findings));
}

#[test]
fn personal_details_fail_in_the_file_that_holds_them() {
    let cases: [(&str, Vec<u8>, Kind); 8] = [
        ("home.prproj", gzip("<sample>\n<media path=\"/Users/alice/Movies/a.mov\"/>\n</sample>\n"), Kind::HomeDirectory),
        ("home.xml", b"<pathurl>file:///Users/alice/a.mov</pathurl>".to_vec(), Kind::HomeDirectory),
        ("encoded.xml", b"<pathurl>file:%2F%2F%2FUsers%2Falice%2Fa.mov</pathurl>".to_vec(), Kind::HomeDirectory),
        ("windows.otio", br#"{"target_url": "C:\\Users\\alice\\a.mov"}"#.to_vec(), Kind::HomeDirectory),
        ("linux.xml", b"/home/alice/a.mov".to_vec(), Kind::HomeDirectory),
        ("utf16.xml", utf16le("<pathurl>file:///Users/alice/a.mov</pathurl>"), Kind::HomeDirectory),
        ("host.xml", b"<host>alices-mac.local</host>".to_vec(), Kind::LocalHostName),
        ("mail.otio", br#"{"author": "alice@example.com"}"#.to_vec(), Kind::EmailAddress),
    ];
    for (name, bytes, kind) in cases {
        let dir = Scratch::new(name);
        write_clean(&dir);
        dir.write(name, &bytes);
        let findings = scan_dir(&dir.0);
        assert!(findings.iter().any(|f| f.kind == kind && f.file.ends_with(name)), "{name}: expected {kind:?}, got {}", listed(&findings));
        assert!(findings.iter().all(|f| f.file.ends_with(name)), "{name}: a clean file was flagged: {}", listed(&findings));
    }
}

#[test]
fn unreadable_samples_fail() {
    let dir = Scratch::new("truncated");
    let mut truncated = gzip("<media path=\"/Users/alice/a.mov\"/>");
    truncated.truncate(truncated.len() / 2);
    dir.write("cut.prproj", &truncated);
    let findings = scan_dir(&dir.0);
    assert!(findings.iter().any(|f| f.kind == Kind::Unscanned), "a truncated gzip was taken as clean: {}", listed(&findings));
}
