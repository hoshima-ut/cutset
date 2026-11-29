//! Recovery versions (#36): the auto-saves of a project, each described from its own file (saved
//! time, sequences, the sequence last worked in, clips) without replacing the open project, and
//! opened as a separately named copy that never writes to the original or to the version.

use std::path::{Path, PathBuf};

use filmcraft_format::autosave as names;
use filmcraft_project::Project;
use serde_json::{Value, json};

use crate::commands::{CommandSpec, NamedKeys, always, bad, bool_p, str_p};
use crate::{EngineError, Result, Session};

const LIST: &str = "file.recoveryVersions";
const OPEN: &str = "file.openRecoveryAs";
/// Numbered names tried for a copy before giving up (`Cut (recovered 14.32) 2.fcproj`, …).
const MAX_COPY_NAMES: u32 = 100;

pub(crate) fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: LIST,
            label: "List Recovery Versions",
            menu: &[],
            shortcut: None,
            params: r#"{"project":path?}"#,
            enabled: always,
            run: list,
            journal: false,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: OPEN,
            label: "Open Recovery Version as Copy…",
            menu: &["File"],
            shortcut: None,
            params: r#"{"version":path,"path":path?,"open":bool=true}"#,
            enabled: always,
            run: open_as,
            journal: true,
            named: NamedKeys::NONE,
        },
    ]
}

/// Where the auto-saves of `project` (the open project when None) are, and the name they carry.
fn versions_of(s: &Session, project: Option<&str>) -> (PathBuf, String) {
    match project {
        Some(p) if s.path.as_deref() != Some(p) => {
            let stem = Path::new(p).file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            (names::auto_save_dir(Path::new(p)), stem)
        }
        _ => (crate::commands::auto_save_dir(s), crate::commands::auto_save_name(s)),
    }
}

fn list(s: &mut Session, p: &Value) -> Result<Value> {
    let project = str_p(p, "project");
    let (dir, name) = versions_of(s, project);
    let now = crate::autosave::unix_now();
    let versions: Vec<Value> = names::list_auto_saves(&dir, &name).iter().rev().map(|f| describe(s, f, now)).collect();
    Ok(json!({"project": project.map(str::to_string).or_else(|| s.path.clone()), "dir": dir, "versions": versions}))
}

fn offset(s: &Session, unix: i64) -> i32 {
    s.persistence.as_ref().map_or(0, |per| (per.local_offset)(unix))
}

/// When a version was saved: the time in its name, else the file's modification time.
fn saved_unix(path: &Path) -> Option<i64> {
    let named = path.file_name().and_then(|n| n.to_str()).and_then(names::parse_auto_save_name).and_then(|(_, unix)| unix);
    named.or_else(|| {
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
        modified.duration_since(std::time::UNIX_EPOCH).ok().and_then(|d| i64::try_from(d.as_secs()).ok())
    })
}

/// `14:32` for today, `11/28 14:32` for another day this year, `2025/11/28 14:32` otherwise.
fn short_time(unix: i64, offset_secs: i32, now: i64, now_offset: i32) -> String {
    let (y, mo, d, h, mi, _) = names::civil(unix, offset_secs);
    let (ny, nmo, nd, ..) = names::civil(now, now_offset);
    if (y, mo, d) == (ny, nmo, nd) {
        format!("{h:02}:{mi:02}")
    } else if y == ny {
        format!("{mo}/{d} {h:02}:{mi:02}")
    } else {
        format!("{y}/{mo}/{d} {h:02}:{mi:02}")
    }
}

fn clip_count(p: &Project) -> usize {
    p.sequences().filter_map(|i| p.sequence(i.id)).flat_map(|q| q.all_tracks()).map(|t| t.items.len()).sum()
}

/// The facts of one version, read from its file; an unreadable one carries the reason instead.
fn describe(s: &Session, path: &Path, now: i64) -> Value {
    let unix = saved_unix(path);
    let shown = path.to_string_lossy().into_owned();
    let mut row = json!({
        "path": shown,
        "savedUnix": unix,
        "savedAt": unix.map(|u| names::display_time(u, offset(s, u))),
        "savedShort": unix.map(|u| short_time(u, offset(s, u), now, offset(s, now))),
    });
    match read_version(s, &shown) {
        Ok(loaded) => {
            let p = &loaded.project;
            let last = loaded.view.as_ref().and_then(|v| v.active_sequence).filter(|id| p.sequence(*id).is_some());
            let last = last.or_else(|| p.sequences().next().map(|i| i.id)).and_then(|id| p.item(id)).map(|i| i.name.clone());
            row["sequences"] = json!(p.sequences().count());
            row["lastSequence"] = json!(last);
            row["clips"] = json!(clip_count(p));
        }
        Err(e) => row["error"] = json!(e.to_string()),
    }
    row
}

fn read_version(s: &Session, path: &str) -> Result<filmcraft_format::Loaded> {
    let bytes = s.services.read_file_bounded(path, filmcraft_format::MAX_PROJECT_BYTES).map_err(|e| EngineError::Other(format!("{path}: {e}")))?;
    filmcraft_format::decode(&bytes).map_err(|e| EngineError::Other(format!("{path}: {e}")))
}

/// The same file, whether or not either path exists yet.
fn same_file(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| std::fs::canonicalize(p).or_else(|_| std::path::absolute(p)).unwrap_or_else(|_| p.to_path_buf());
    norm(a) == norm(b)
}

/// The folder a copy goes in by default (beside the project when the version sits in the
/// project's `Auto-Save` folder, else beside the version) and the project's name.
fn copy_home(version: &Path) -> (PathBuf, String) {
    let folder = version.parent().unwrap_or(Path::new("."));
    let home = if folder.file_name().is_some_and(|n| n == names::AUTO_SAVE_DIR) { folder.parent().unwrap_or(folder) } else { folder };
    let file = version.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let stem = names::parse_auto_save_name(file).map(|(stem, _)| stem.to_string());
    let stem = stem.unwrap_or_else(|| version.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    (home.to_path_buf(), names::file_stem(&stem))
}

/// `Cut (recovered 14.32).fcproj`, then `Cut (recovered 14.32) 2.fcproj`, … (`:` is not safe in
/// file names on every system).
fn copy_name(stem: &str, when: &str, n: u32) -> String {
    let when = when.replace([':', '/'], ".");
    if n < 2 { format!("{stem} (recovered {when}).fcproj") } else { format!("{stem} (recovered {when}) {n}.fcproj") }
}

/// The version's project, ready to be stored in a file at `dest`: media paths that were relative
/// to the version's folder are rebased, and the project is named after its new file.
fn copy_bytes(loaded: &filmcraft_format::Loaded, version: &str, dest: &str) -> Vec<u8> {
    let mut project = loaded.project.clone();
    crate::doc_path::absolutize(&mut project, Some(version));
    if let Some(name) = crate::commands::project_name_for(dest) {
        crate::commands::name_project(&mut project, name);
    }
    let stored = crate::doc_path::project_for_document(&project, Some(dest), |p| Ok(p.to_string()));
    filmcraft_format::encode_with_view(&stored, loaded.view.as_ref(), false)
}

/// Publish the copy at `dest` without replacing anything there; Err(None) when `dest` is taken.
fn publish(s: &Session, dest: &str, bytes: &[u8]) -> std::result::Result<(), Option<EngineError>> {
    match s.services.write_file_new(dest, bytes) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(None),
        Err(e) => Err(Some(EngineError::Other(format!("{dest}: {e}")))),
    }
}

fn open_as(s: &mut Session, p: &Value) -> Result<Value> {
    let version = str_p(p, "version").ok_or_else(|| bad(OPEN, "need `version`"))?.to_string();
    let loaded = read_version(s, &version)?;
    let protected: Vec<&str> = [Some(version.as_str()), s.path.as_deref()].into_iter().flatten().collect();
    let refuses = |dest: &str| protected.iter().any(|keep| same_file(Path::new(keep), Path::new(dest)));
    let bytes_for = |dest: &str| copy_bytes(&loaded, &version, dest);
    let dest = match str_p(p, "path") {
        Some(dest) => {
            let original = copy_home(Path::new(&version)).0.join(format!("{}.fcproj", copy_home(Path::new(&version)).1));
            if refuses(dest) || same_file(&original, Path::new(dest)) {
                return Err(bad(OPEN, "a recovered copy is never written over the original project or the version"));
            }
            publish(s, dest, &bytes_for(dest)).map_err(|e| e.unwrap_or_else(|| bad(OPEN, format!("{dest} already exists"))))?;
            dest.to_string()
        }
        None => {
            let (home, stem) = copy_home(Path::new(&version));
            let unix = saved_unix(Path::new(&version)).unwrap_or_else(crate::autosave::unix_now);
            let now = crate::autosave::unix_now();
            let when = short_time(unix, offset(s, unix), now, offset(s, now));
            let mut published = None;
            for n in 1..=MAX_COPY_NAMES {
                let dest = home.join(copy_name(&stem, &when, n)).to_string_lossy().into_owned();
                if refuses(&dest) {
                    continue;
                }
                match publish(s, &dest, &bytes_for(&dest)) {
                    Ok(()) => {
                        published = Some(dest);
                        break;
                    }
                    Err(None) => continue,
                    Err(Some(e)) => return Err(e),
                }
            }
            published.ok_or_else(|| bad(OPEN, format!("no free name for a recovered copy in {}", home.display())))?
        }
    };
    if !bool_p(p, "open").unwrap_or(true) {
        return Ok(json!({"path": dest, "version": version, "opened": false}));
    }
    let mut r = crate::commands::open_project(s, &dest)?;
    r["version"] = json!(version);
    r["opened"] = json!(true);
    Ok(r)
}
