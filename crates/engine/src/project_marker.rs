//! Open-elsewhere markers (#52, `docs/reference/filmcraft/project-marker.md`). While a project is
//! open, the app keeps a small JSON file beside it, `<name>.fcproj.lock`, that names the app, the
//! machine (its host name), the process id and when it opened the project and last refreshed the
//! marker. No user name or e-mail is written. The marker is rewritten every [`REFRESH_SECS`] and
//! removed when the project closes or the session ends.
//!
//! A marker counts as live, the project open somewhere else, unless it is this process's own, is
//! unreadable, was not refreshed for [`STALE_SECS`] (its app crashed or lost the volume), or comes
//! from this machine and a process that no longer runs. A stale marker is ignored and replaced; a
//! live one is never removed or overwritten, and never blocks opening: the frontend offers to open
//! a copy or to open anyway.
//!
//! Markers are kept only by sessions that turn them on ([`Markers::enable`]: the desktop app), so
//! the CLI and tests leave none.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::commands::{CommandSpec, NamedKeys, always, bad, bool_p, str_p};
use crate::{EngineError, Result, Session};

/// Appended to the project file's name.
pub const SUFFIX: &str = ".lock";
/// The marker format written; readers ignore fields they do not know.
pub const FORMAT: u32 = 1;
/// How often an open project's marker is rewritten, in seconds.
pub const REFRESH_SECS: i64 = 10 * 60;
/// A marker not refreshed for this long is stale, in seconds.
pub const STALE_SECS: i64 = 60 * 60;
/// Larger files are not markers.
const MAX_BYTES: u64 = 4096;
const OPEN_COPY: &str = "file.openAsCopy";
const MARKER: &str = "file.projectMarker";
/// Numbered names tried for a copy before giving up (`Cut (copy).fcproj`, `Cut (copy 2).fcproj`, …).
const MAX_COPY_NAMES: u32 = 100;

pub(crate) fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: OPEN_COPY,
            label: "Open as Copy",
            menu: &[],
            shortcut: None,
            params: r#"{"path":path,"open":bool=true}"#,
            enabled: always,
            run: open_as_copy,
            journal: true,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: MARKER,
            label: "Project Open Elsewhere",
            menu: &[],
            shortcut: None,
            params: r#"{"path":path}"#,
            enabled: always,
            run: marker,
            journal: false,
            named: NamedKeys::NONE,
        },
    ]
}

/// `Cut (copy).fcproj`, then `Cut (copy 2).fcproj`, …
fn copy_name(stem: &str, n: u32) -> String {
    if n < 2 { format!("{stem} (copy).fcproj") } else { format!("{stem} (copy {n}).fcproj") }
}

/// Open as Copy: the project file is copied beside itself under a free name (its media paths
/// stay right, as the folder is the same) and the copy is opened (unless `open` is false). The
/// original and its marker are not touched.
fn open_as_copy(s: &mut Session, p: &Value) -> Result<Value> {
    let path = str_p(p, "path").ok_or_else(|| bad(OPEN_COPY, "need `path`"))?.to_string();
    let bytes = s.services.read_file_bounded(&path, filmcraft_format::MAX_PROJECT_BYTES).map_err(|e| EngineError::Other(format!("{path}: {e}")))?;
    let original = std::path::Path::new(&path);
    let dir = original.parent().unwrap_or(std::path::Path::new("."));
    let stem = original.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut copy = None;
    for n in 1..=MAX_COPY_NAMES {
        let dest = dir.join(copy_name(&stem, n)).to_string_lossy().into_owned();
        match s.services.write_file_new(&dest, &bytes) {
            Ok(()) => {
                copy = Some(dest);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(EngineError::Other(format!("{dest}: {e}"))),
        }
    }
    let dest = copy.ok_or_else(|| bad(OPEN_COPY, format!("no free name for a copy in {}", dir.display())))?;
    if !bool_p(p, "open").unwrap_or(true) {
        return Ok(json!({"path": dest, "copyOf": path, "opened": false}));
    }
    let mut r = crate::commands::open_project(s, &dest)?;
    r["copyOf"] = json!(path);
    r["opened"] = json!(true);
    Ok(r)
}

/// Whether the project at `path` is open in another process, from its marker
/// (the module notes); a session that keeps no markers asks as this process.
fn marker(s: &mut Session, p: &Value) -> Result<Value> {
    let path = str_p(p, "path").ok_or_else(|| bad(MARKER, "need `path`"))?;
    let file = std::path::Path::new(path);
    let found = read(file);
    let host = s.markers.host().cloned().or_else(|| Host::this_process(""));
    let live = match (&host, &found) {
        (Some(host), Some(m)) => is_live(m, host, crate::autosave::unix_now(), &pid_alive),
        _ => false,
    };
    Ok(json!({
        "path": path,
        "openElsewhere": live,
        "marker": found.map(|m| json!({"app": m.app, "machine": m.machine, "pid": m.pid, "opened": m.opened, "refreshed": m.refreshed})),
        "markerFile": marker_path(file).to_string_lossy(),
    }))
}

/// What a marker file says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Marker {
    pub format: u32,
    pub app: String,
    /// The host name of the machine that has the project open.
    pub machine: String,
    pub pid: u32,
    /// When the project was opened, RFC 3339 in UTC.
    pub opened: String,
    /// When the marker was last written, RFC 3339 in UTC.
    pub refreshed: String,
}

/// The process that keeps markers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    pub app: String,
    pub machine: String,
    pub pid: u32,
}

impl Host {
    /// This process on this machine; `None` without a file system (web).
    pub fn this_process(app: &str) -> Option<Self> {
        if cfg!(target_arch = "wasm32") {
            return None;
        }
        Some(Self { app: app.to_string(), machine: machine_name(), pid: std::process::id() })
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn machine_name() -> String {
    let name = gethostname::gethostname().to_string_lossy().trim().to_string();
    if name.is_empty() { "unknown".into() } else { name }
}

#[cfg(target_arch = "wasm32")]
fn machine_name() -> String {
    "unknown".into()
}

/// Whether process `pid` runs on this machine. Where this cannot be asked, it is taken to run,
/// and the marker goes stale by age.
pub fn pid_alive(pid: u32) -> bool {
    #[cfg(all(unix, not(target_arch = "wasm32")))]
    {
        let Some(pid) = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw) else { return false };
        // permission denied: it runs, as another user
        !matches!(rustix::process::test_kill_process(pid), Err(rustix::io::Errno::SRCH))
    }
    #[cfg(not(all(unix, not(target_arch = "wasm32"))))]
    {
        let _ = pid;
        true
    }
}

/// The marker file of `project`.
pub fn marker_path(project: &Path) -> PathBuf {
    let name = project.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    project.with_file_name(format!("{name}{SUFFIX}"))
}

/// The marker beside `project`, if there is a readable one.
pub fn read(project: &Path) -> Option<Marker> {
    read_file(&marker_path(project))
}

fn read_file(file: &Path) -> Option<Marker> {
    if std::fs::metadata(file).ok()?.len() > MAX_BYTES {
        return None;
    }
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

fn rfc3339(unix: i64) -> String {
    chrono::DateTime::from_timestamp(unix, 0).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn unix_of(text: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(text).ok().map(|t| t.timestamp())
}

/// Whether `m` says the project is open in a process other than `host` (see the module notes);
/// `alive` tells whether a process of this machine runs.
pub fn is_live(m: &Marker, host: &Host, now: i64, alive: &dyn Fn(u32) -> bool) -> bool {
    let Some(at) = unix_of(&m.refreshed) else { return false };
    if now.saturating_sub(at) > STALE_SECS {
        return false;
    }
    if m.machine == host.machine {
        return m.pid != host.pid && alive(m.pid);
    }
    true
}

/// The live marker of another process on `project`, if any.
pub fn open_elsewhere(project: &Path, host: &Host, now: i64) -> Option<Marker> {
    read(project).filter(|m| is_live(m, host, now, &pid_alive))
}

/// A marker this process wrote; dropping it removes the file, if the file is still this one.
#[derive(Debug)]
struct Held {
    file: PathBuf,
    marker: Marker,
    written: i64,
}

impl Held {
    fn write(&self) -> std::io::Result<()> {
        let json = serde_json::to_vec_pretty(&self.marker).map_err(std::io::Error::other)?;
        filmcraft_format::atomic_write(&self.file, &json)
    }

    fn ours(&self) -> bool {
        read_file(&self.file).is_some_and(|m| m.machine == self.marker.machine && m.pid == self.marker.pid)
    }

    fn refresh(&mut self, now: i64) {
        if now.saturating_sub(self.written) < REFRESH_SECS {
            return;
        }
        self.written = now;
        // a marker someone else wrote since is theirs
        if self.file.exists() && !self.ours() {
            return;
        }
        self.marker.refreshed = rfc3339(now);
        if let Err(e) = self.write() {
            log::warn!("project marker {} not refreshed: {e}", self.file.display());
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if self.ours()
            && let Err(e) = std::fs::remove_file(&self.file)
        {
            log::warn!("project marker {} not removed: {e}", self.file.display());
        }
    }
}

/// A session's marker: off until [`Markers::enable`], then kept on the project the session has
/// open ([`follow`]).
#[derive(Debug, Default)]
pub struct Markers {
    host: Option<Host>,
    /// The project the marker state is for.
    project: Option<String>,
    held: Option<Held>,
    /// When a project left without a marker (a live one of another process) was last looked at.
    checked: i64,
}

impl Markers {
    /// Keep markers as `host` from now on.
    pub fn enable(&mut self, host: Host) {
        self.host = Some(host);
    }

    pub fn host(&self) -> Option<&Host> {
        self.host.as_ref()
    }

    /// The marker file this session keeps, if it keeps one.
    pub fn held(&self) -> Option<&Path> {
        self.held.as_ref().map(|h| h.file.as_path())
    }

    /// Remove this session's marker (the session ends).
    pub fn release(&mut self) {
        self.held = None;
        self.project = None;
    }

    fn take(&mut self, project: &str, now: i64) {
        self.checked = now;
        let Some(host) = &self.host else { return };
        let path = Path::new(project);
        if !path.is_file() || open_elsewhere(path, host, now).is_some() {
            return;
        }
        let marker =
            Marker { format: FORMAT, app: host.app.clone(), machine: host.machine.clone(), pid: host.pid, opened: rfc3339(now), refreshed: rfc3339(now) };
        let held = Held { file: marker_path(path), marker, written: now };
        match held.write() {
            Ok(()) => self.held = Some(held),
            // a read-only folder opens without a marker
            Err(e) => log::warn!("project marker {} not written: {e}", held.file.display()),
        }
    }

    /// Keep the marker on `project` at `now`: write it for a newly open project, refresh it, or
    /// remove it when the project closed or changed.
    pub fn follow_at(&mut self, project: Option<&str>, now: i64) {
        if self.host.is_none() {
            return;
        }
        if self.project.as_deref() != project {
            self.held = None;
            self.project = project.map(str::to_string);
            if let Some(p) = project {
                self.take(p, now);
            }
            return;
        }
        match (&mut self.held, project) {
            (Some(h), _) => h.refresh(now),
            (None, Some(p)) if now.saturating_sub(self.checked) >= REFRESH_SECS => self.take(p, now),
            _ => {}
        }
    }
}

/// Keep `s`'s marker on its project (after each command and each poll).
pub(crate) fn follow(s: &mut Session) {
    if s.markers.host.is_none() {
        return;
    }
    let path = s.path.clone();
    s.markers.follow_at(path.as_deref(), crate::autosave::unix_now());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media_test_util::tmp_dir;

    fn host(machine: &str, pid: u32) -> Host {
        Host { app: "Cutset".into(), machine: machine.into(), pid }
    }

    fn marker(machine: &str, pid: u32, refreshed: i64) -> Marker {
        Marker { format: FORMAT, app: "Cutset".into(), machine: machine.into(), pid, opened: rfc3339(refreshed), refreshed: rfc3339(refreshed) }
    }

    fn write(project: &Path, m: &Marker) {
        std::fs::write(marker_path(project), serde_json::to_vec(m).unwrap()).unwrap();
    }

    /// A process id that has ended.
    fn dead_pid() -> u32 {
        let mut child = std::process::Command::new(if cfg!(windows) { "cmd" } else { "true" })
            .args(if cfg!(windows) { &["/C", "exit"][..] } else { &[][..] })
            .spawn()
            .unwrap();
        let pid = child.id();
        child.wait().unwrap();
        pid
    }

    /// The demo project saved in `dir` by a session that keeps no markers.
    fn saved(dir: &Path) -> String {
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let path = dir.join("cut.fcproj").to_string_lossy().into_owned();
        s.execute("file.saveAs", json!({"path": path})).unwrap();
        assert!(!marker_path(Path::new(&path)).exists(), "markers are off unless enabled");
        path
    }

    fn marking(h: Host) -> Session {
        let mut s = Session::default();
        s.markers.enable(h);
        s
    }

    #[test]
    fn a_marker_names_machine_app_and_process_and_goes_on_close() {
        let dir = tmp_dir("marker-open");
        let path = saved(&dir);
        let me = Host::this_process("Cutset").unwrap();
        let mut s = marking(me.clone());
        s.execute("file.open", json!({"path": path})).unwrap();
        let m = read(Path::new(&path)).expect("written on open");
        assert_eq!((m.app.as_str(), m.machine.as_str(), m.pid), ("Cutset", me.machine.as_str(), me.pid));
        assert!(unix_of(&m.opened).is_some() && unix_of(&m.refreshed) >= unix_of(&m.opened));
        assert_eq!(s.markers.held(), Some(marker_path(Path::new(&path)).as_path()));
        // our own marker is not someone else's
        assert!(open_elsewhere(Path::new(&path), &me, crate::autosave::unix_now()).is_none());
        s.execute("file.closeProject", json!({"force": true})).unwrap();
        assert!(!marker_path(Path::new(&path)).exists(), "removed on close");
        s.execute("file.open", json!({"path": path})).unwrap();
        assert!(marker_path(Path::new(&path)).exists());
        s.shutdown();
        assert!(!marker_path(Path::new(&path)).exists(), "removed when the session ends");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_marker_is_live_unless_ours_old_or_from_a_process_of_this_machine_that_ended() {
        let me = host("bay-1", 10);
        let now = 1_800_000_000;
        let alive = |pid: u32| pid == 11;
        assert!(is_live(&marker("bay-2", 10, now), &me, now, &alive), "another machine");
        assert!(is_live(&marker("bay-1", 11, now - 60), &me, now, &alive), "another running instance here");
        assert!(!is_live(&marker("bay-1", 10, now), &me, now, &alive), "this process");
        assert!(!is_live(&marker("bay-1", 12, now), &me, now, &alive), "a process here that ended");
        assert!(!is_live(&marker("bay-2", 10, now - STALE_SECS - 1), &me, now, &alive), "not refreshed for too long");
        let garbled = Marker { refreshed: "yesterday".into(), ..marker("bay-2", 10, now) };
        assert!(!is_live(&garbled, &me, now, &alive));
    }

    #[test]
    fn a_stale_marker_left_by_a_crash_is_replaced_on_open() {
        let dir = tmp_dir("marker-stale");
        let path = saved(&dir);
        let me = Host::this_process("Cutset").unwrap();
        let now = crate::autosave::unix_now();
        // a crash on this machine: its process is gone
        write(Path::new(&path), &marker(&me.machine, dead_pid(), now));
        assert!(!pid_alive(read(Path::new(&path)).unwrap().pid));
        let mut s = marking(me.clone());
        s.execute("file.open", json!({"path": path})).unwrap();
        assert_eq!(read(Path::new(&path)).map(|m| m.pid), Some(me.pid), "ignored and replaced");
        // a crash elsewhere, long ago
        s.execute("file.closeProject", json!({"force": true})).unwrap();
        write(Path::new(&path), &marker("edit-bay-9", 4242, now - STALE_SECS - 60));
        s.execute("file.open", json!({"path": path})).unwrap();
        assert_eq!(read(Path::new(&path)).map(|m| m.machine), Some(me.machine.clone()));
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_live_marker_of_another_machine_is_left_alone_and_reported() {
        let dir = tmp_dir("marker-live");
        let path = saved(&dir);
        let theirs = marker("edit-bay-2", 4242, crate::autosave::unix_now());
        write(Path::new(&path), &theirs);
        let mut s = marking(Host::this_process("Cutset").unwrap());
        let r = s.execute("file.projectMarker", json!({"path": path})).unwrap();
        assert_eq!(r["openElsewhere"], json!(true), "{r}");
        assert_eq!(r["marker"]["machine"], json!("edit-bay-2"));
        // Open Anyway: it opens, and their marker stays theirs
        s.execute("file.open", json!({"path": path})).unwrap();
        assert_eq!(s.path.as_deref(), Some(path.as_str()), "a marker never blocks opening");
        assert_eq!(s.markers.held(), None);
        s.execute("file.closeProject", json!({"force": true})).unwrap();
        assert_eq!(read(Path::new(&path)), Some(theirs.clone()), "not removed by a session that did not write it");
        // Open as Copy: a copy beside it, with a marker of its own; the original is untouched
        let before = std::fs::read(&path).unwrap();
        let r = s.execute("file.openAsCopy", json!({"path": path})).unwrap();
        let copy = r["path"].as_str().unwrap().to_string();
        assert!(copy != path && Path::new(&copy).parent() == Path::new(&path).parent(), "{r}");
        assert_eq!(s.path.as_deref(), Some(copy.as_str()));
        assert!(read(Path::new(&copy)).is_some());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(read(Path::new(&path)), Some(theirs));
        let again = s.execute("file.openAsCopy", json!({"path": path, "open": false})).unwrap();
        assert!(again["path"] != r["path"], "a second copy takes the next free name");
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
