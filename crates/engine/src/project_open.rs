//! Opening a project in two halves (#52), so a frontend keeps drawing while a large project loads.
//! [`prepare`] reads and decodes the project file without a session, on any thread; `file.open`
//! then installs it in the session. A frontend runs `prepare` on a worker ([`OpenJob`], with
//! progress and cancel), hands the result to [`crate::Session::stage_open`] and runs `file.open`
//! as usual, so the command, its result, journal and events are those of a synchronous open. A
//! staged project whose file changed after it was read is read again. Without staging (CLI,
//! control channel, MCP) `file.open` reads the file itself and returns when the project is open.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use crate::Services;

/// Bytes read between progress reports and cancel checks.
const CHUNK: usize = 1 << 20;
/// What a project file looked like when it was read: an open uses a staged project only while the
/// file still looks the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    len: u64,
    modified: Option<std::time::SystemTime>,
}

fn stamp(services: &dyn Services, path: &str) -> Option<Stamp> {
    let len = services.file_size(path).ok()?;
    let modified = if cfg!(target_arch = "wasm32") { None } else { std::fs::metadata(path).and_then(|m| m.modified()).ok() };
    Some(Stamp { len, modified })
}

/// A project file read and decoded, ready for `file.open`.
pub struct Prepared {
    path: String,
    pub(crate) loaded: filmcraft_format::Loaded,
    stamp: Option<Stamp>,
}

impl std::fmt::Debug for Prepared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Prepared").field("path", &self.path).finish_non_exhaustive()
    }
}

impl Prepared {
    /// The project file it was read from.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Whether the file at its path still looks as it did when it was read.
    pub(crate) fn current(&self, services: &dyn Services) -> bool {
        self.stamp.is_some() && self.stamp == stamp(services, &self.path)
    }
}

/// How far an opening has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Reading = 0,
    Decoding = 1,
    Ready = 2,
}

/// An opening's progress: bytes read of the file's size, then decoding (of unknown length).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub stage: Stage,
    pub read: u64,
    pub total: u64,
}

impl Progress {
    /// The share done, when it can be told: while reading and once ready, not while decoding.
    pub fn fraction(&self) -> Option<f32> {
        match self.stage {
            Stage::Reading if self.total > 0 => Some((self.read as f64 / self.total as f64).clamp(0.0, 1.0) as f32),
            Stage::Reading => Some(0.0),
            Stage::Decoding => None,
            Stage::Ready => Some(1.0),
        }
    }
}

/// Read and decode the project at `path` through `services`, reporting progress and stopping
/// (`Ok(None)`) once `stop` turns true. Errors read `"<path>: <reason>"`, as `file.open` says them.
pub fn prepare(services: &dyn Services, path: &str, report: &dyn Fn(Progress), stop: &dyn Fn() -> bool) -> Result<Option<Prepared>, String> {
    let fail = |e: &dyn std::fmt::Display| format!("{path}: {e}");
    let max = filmcraft_format::MAX_PROJECT_BYTES;
    let before = stamp(services, path);
    let total = services.file_size(path).map_err(|e| fail(&e))?;
    if total > max {
        return Err(fail(&format!("{total} bytes is over the {max} byte limit")));
    }
    report(Progress { stage: Stage::Reading, read: 0, total });
    let Some(bytes) = read(services, path, total, report, stop).map_err(|e| fail(&e))? else { return Ok(None) };
    if stop() {
        return Ok(None);
    }
    report(Progress { stage: Stage::Decoding, read: total, total });
    let loaded = filmcraft_format::decode(&bytes).map_err(|e| fail(&e))?;
    if stop() {
        return Ok(None);
    }
    report(Progress { stage: Stage::Ready, read: total, total });
    Ok(Some(Prepared { path: path.to_string(), loaded, stamp: before }))
}

/// The file's bytes, a chunk at a time when it is larger than one (`None` when stopped).
fn read(services: &dyn Services, path: &str, total: u64, report: &dyn Fn(Progress), stop: &dyn Fn() -> bool) -> std::io::Result<Option<Vec<u8>>> {
    let max = filmcraft_format::MAX_PROJECT_BYTES;
    if total <= CHUNK as u64 {
        return services.read_file_bounded(path, max).map(Some);
    }
    let mut bytes = Vec::with_capacity(usize::try_from(total).unwrap_or(0));
    while (bytes.len() as u64) < total {
        if stop() {
            return Ok(None);
        }
        let chunk = services.read_range(path, bytes.len() as u64, CHUNK)?;
        if chunk.is_empty() {
            break;
        }
        bytes.extend_from_slice(&chunk);
        report(Progress { stage: Stage::Reading, read: bytes.len() as u64, total });
    }
    Ok(Some(bytes))
}

struct Shared {
    stage: AtomicU8,
    read: AtomicU64,
    total: AtomicU64,
}

impl Shared {
    fn note(&self, p: Progress) {
        self.read.store(p.read, Ordering::Relaxed);
        self.total.store(p.total, Ordering::Relaxed);
        self.stage.store(p.stage as u8, Ordering::Relaxed);
    }

    fn progress(&self) -> Progress {
        let stage = match self.stage.load(Ordering::Relaxed) {
            0 => Stage::Reading,
            1 => Stage::Decoding,
            _ => Stage::Ready,
        };
        Progress { stage, read: self.read.load(Ordering::Relaxed), total: self.total.load(Ordering::Relaxed) }
    }
}

type Outcome = Result<Option<Prepared>, String>;

/// [`prepare`] on a worker thread (inline where there are no threads). Dropping the job cancels
/// it: the worker stops at its next chunk and its result is thrown away.
pub struct OpenJob {
    path: String,
    shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
    rx: Receiver<Outcome>,
}

impl OpenJob {
    pub fn start(services: Arc<dyn Services>, path: &str) -> Self {
        let shared = Arc::new(Shared { stage: AtomicU8::new(Stage::Reading as u8), read: AtomicU64::new(0), total: AtomicU64::new(0) });
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        let work = {
            let (shared, stop, path) = (shared.clone(), stop.clone(), path.to_string());
            move || {
                let outcome = prepare(&*services, &path, &|p| shared.note(p), &|| stop.load(Ordering::Relaxed));
                let _ = tx.send(outcome);
            }
        };
        if cfg!(target_arch = "wasm32") {
            work();
        } else if let Err(e) = std::thread::Builder::new().name("cutset-open-project".into()).spawn(work) {
            log::warn!("opening {path} on a worker failed to start: {e}");
            let (tx, failed) = channel();
            let _ = tx.send(Err(format!("{path}: {e}")));
            return Self { path: path.to_string(), shared, stop, rx: failed };
        }
        Self { path: path.to_string(), shared, stop, rx }
    }

    /// The project file being opened.
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn progress(&self) -> Progress {
        self.shared.progress()
    }

    /// The prepared project or why it cannot be read, once the worker is done; `None` while it
    /// works. A worker that stopped or vanished reports an error.
    pub fn poll(&mut self) -> Option<Result<Prepared, String>> {
        match self.rx.try_recv() {
            Ok(Ok(Some(p))) => Some(Ok(p)),
            Ok(Ok(None)) => Some(Err(format!("{}: opening was cancelled", self.path))),
            Ok(Err(e)) => Some(Err(e)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(format!("{}: the opening stopped", self.path))),
        }
    }
}

impl Drop for OpenJob {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media_test_util::tmp_dir;
    use serde_json::json;

    /// The demo project saved at `<dir>/<name>.fcproj`, and a session left on a new project.
    fn saved(dir: &std::path::Path, name: &str) -> (crate::Session, String) {
        let mut s = crate::Session::default();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let path = dir.join(format!("{name}.fcproj")).to_string_lossy().into_owned();
        s.execute("file.saveAs", json!({"path": path})).unwrap();
        s.execute("file.newProject", json!({"name": "Scratch"})).unwrap();
        (s, path)
    }

    fn prepared(s: &crate::Session, path: &str) -> Prepared {
        prepare(&*s.services, path, &|_| {}, &|| false).unwrap().unwrap()
    }

    #[test]
    fn a_staged_project_is_what_file_open_installs_until_its_file_changes() {
        let dir = tmp_dir("open-staged");
        let (mut s, path) = saved(&dir, "cut");
        let mut p = prepared(&s, &path);
        // what the worker read stands in for the file: renamed here, it opens renamed
        p.loaded.project.name = "Read on the worker".into();
        s.stage_open(p);
        s.execute("file.open", json!({"path": path})).unwrap();
        assert_eq!(s.project.name, "Read on the worker");
        assert_eq!(s.path.as_deref(), Some(path.as_str()));
        // a staged project of a file that changed since is not used: the file is read again
        s.execute("file.newProject", json!({"name": "Scratch"})).unwrap();
        let mut p = prepared(&s, &path);
        p.loaded.project.name = "Stale".into();
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice(b"\n");
        std::fs::write(&path, bytes).unwrap();
        s.stage_open(p);
        s.execute("file.open", json!({"path": path})).unwrap();
        assert_ne!(s.project.name, "Stale");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preparing_reports_reading_then_decoding_and_a_stop_prepares_nothing() {
        let dir = tmp_dir("open-progress");
        let (s, path) = saved(&dir, "cut");
        let seen = std::sync::Mutex::new(Vec::new());
        prepare(&*s.services, &path, &|p| seen.lock().unwrap().push(p.stage), &|| false).unwrap().unwrap();
        let seen = seen.into_inner().unwrap();
        let at = |stage| seen.iter().position(|s| *s == stage).unwrap();
        assert!(at(Stage::Reading) < at(Stage::Decoding) && at(Stage::Decoding) < at(Stage::Ready), "{seen:?}");
        assert!(prepare(&*s.services, &path, &|_| {}, &|| true).unwrap().is_none());
        assert!(prepare(&*s.services, &dir.join("gone.fcproj").to_string_lossy(), &|_| {}, &|| false).unwrap_err().contains("gone.fcproj"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_large_file_is_read_in_chunks_with_its_share_read_rising() {
        let dir = tmp_dir("open-chunks");
        let path = dir.join("big.fcproj");
        // larger than a chunk; not a project, so it is read in full and then refused
        std::fs::write(&path, vec![b' '; CHUNK * 3 + 17]).unwrap();
        let shares = std::sync::Mutex::new(Vec::new());
        let s = crate::Session::default();
        let note = |p: Progress| shares.lock().unwrap().extend(p.fraction().filter(|_| p.stage == Stage::Reading));
        assert!(prepare(&*s.services, &path.to_string_lossy(), &note, &|| false).is_err());
        let shares = shares.into_inner().unwrap();
        assert!(shares.len() > 2 && shares.windows(2).all(|w| w[0] < w[1]) && shares.last() == Some(&1.0), "{shares:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_job_reads_on_a_worker_and_a_dropped_one_opens_nothing() {
        let dir = tmp_dir("open-job");
        let (mut s, path) = saved(&dir, "cut");
        let mut job = OpenJob::start(s.services.clone(), &path);
        let p = loop {
            if let Some(r) = job.poll() {
                break r.unwrap();
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        };
        assert_eq!(job.progress().stage, Stage::Ready);
        assert_eq!(p.path(), path);
        // called off: the job is dropped and the session keeps what it had
        drop(OpenJob::start(s.services.clone(), &path));
        assert_eq!(s.path, None);
        s.stage_open(p);
        s.execute("file.open", json!({"path": path})).unwrap();
        assert_eq!(s.path.as_deref(), Some(path.as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
