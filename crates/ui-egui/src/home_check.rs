//! Home's media check. Home first shows the result saved with each project's facts
//! (`home_facts`); while Home is shown, one background thread reads the listed project files,
//! without opening them, and checks that their media files exist (`filmcraft_engine::media_check`).
//! A row changes when its result arrives, and the result is saved for the next Home. Leaving Home
//! cancels the check; the next visit checks again. A project that cannot be read is remembered as
//! broken, as is one that failed to open. The same thread reads each project's open-elsewhere
//! marker (`filmcraft_engine::project_marker`), so a row shows when the project is open on another
//! machine or in another running app.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use filmcraft_engine::project_marker::{self, Host, Marker};

/// One project's result: its missing media count, or why it cannot be read, and the live marker
/// of another process on it.
type Outcome = (String, Result<usize, String>, Option<Marker>);

struct Run {
    paths: Vec<String>,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Outcome>,
}

/// The check in flight and what it found.
#[derive(Default)]
pub struct HomeCheck {
    run: Option<Run>,
    /// The list the last finished check covered, so it is not run again in this visit.
    checked: Vec<String>,
    /// Missing media per project, from this run or an earlier one.
    missing: HashMap<String, usize>,
    /// Projects that cannot be read or opened, with the reason.
    broken: HashMap<String, String>,
    /// Projects open in another process, with what their marker says.
    elsewhere: HashMap<String, Marker>,
}

impl HomeCheck {
    /// Check `paths` in the background unless this visit already checks or checked them.
    pub fn ensure(&mut self, paths: &[String], host: Option<&Host>) {
        if cfg!(target_arch = "wasm32") || paths.is_empty() {
            return;
        }
        if self.run.as_ref().is_some_and(|r| r.paths == paths) || self.checked == paths {
            return;
        }
        self.cancel();
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        let (list, stop, host) = (paths.to_vec(), cancel.clone(), host.cloned());
        let spawned = std::thread::Builder::new().name("cutset-home-check".into()).spawn(move || {
            // a missing project file is a row of its own (File not found), not a broken one
            for path in list.into_iter().filter(|p| std::path::Path::new(p).exists()) {
                let Some(outcome) = check_one(&path, &stop) else { return };
                let marker = host.as_ref().and_then(|h| project_marker::open_elsewhere(std::path::Path::new(&path), h, filmcraft_engine::autosave::unix_now()));
                if tx.send((path, outcome, marker)).is_err() {
                    return;
                }
            }
        });
        match spawned {
            Ok(_) => self.run = Some(Run { paths: paths.to_vec(), cancel, rx }),
            Err(e) => log::warn!("home media check not started: {e}"),
        }
    }

    /// Take the results that arrived; returns the projects whose missing count changed.
    pub fn poll(&mut self) -> Vec<(String, usize)> {
        let Some(run) = &self.run else { return Vec::new() };
        let mut changed = Vec::new();
        let mut finished = false;
        loop {
            match run.rx.try_recv() {
                Ok((path, outcome, marker)) => {
                    match marker {
                        Some(m) => self.elsewhere.insert(path.clone(), m),
                        None => self.elsewhere.remove(&path),
                    };
                    match outcome {
                        Ok(n) => {
                            self.broken.remove(&path);
                            if self.missing.insert(path.clone(), n) != Some(n) {
                                changed.push((path, n));
                            }
                        }
                        Err(why) => {
                            self.broken.insert(path, why);
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    finished = true;
                    break;
                }
            }
        }
        if finished {
            self.checked = self.run.take().map(|r| r.paths).unwrap_or_default();
        }
        changed
    }

    /// Stop the check in flight (leaving Home); the next [`Self::ensure`] checks again.
    pub fn cancel(&mut self) {
        if let Some(run) = self.run.take() {
            run.cancel.store(true, Ordering::Relaxed);
        }
        self.checked.clear();
    }

    /// Whether a check is in flight.
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// The missing media count this check found for `path`.
    pub fn missing(&self, path: &str) -> Option<usize> {
        self.missing.get(path).copied()
    }

    /// Why `path` cannot be opened, when a check or an opening found it so.
    pub fn broken(&self, path: &str) -> Option<&str> {
        self.broken.get(path).map(String::as_str)
    }

    /// The marker of the process that has `path` open elsewhere, as last read.
    pub fn elsewhere(&self, path: &str) -> Option<&Marker> {
        self.elsewhere.get(path)
    }

    /// Note what `path`'s marker said when it was read again (before opening).
    pub fn note_elsewhere(&mut self, path: &str, marker: Option<Marker>) {
        match marker {
            Some(m) => self.elsewhere.insert(path.to_string(), m),
            None => self.elsewhere.remove(path),
        };
    }

    /// Note that opening `path` failed, or (`None`) that it opened.
    pub fn note_open(&mut self, path: &str, failed: Option<String>) {
        match failed {
            Some(why) => self.broken.insert(path.to_string(), why),
            None => self.broken.remove(path),
        };
    }
}

/// `path`'s missing media count, or why it cannot be read; `None` when cancelled.
fn check_one(path: &str, stop: &AtomicBool) -> Option<Result<usize, String>> {
    if stop.load(Ordering::Relaxed) {
        return None;
    }
    let file = std::path::Path::new(path);
    let size = match std::fs::metadata(file) {
        Ok(m) => m.len(),
        Err(e) => return Some(Err(e.to_string())),
    };
    if size > filmcraft_engine::media_check::MAX_PROJECT_BYTES {
        return Some(Err(format!("{path}: over {} bytes", filmcraft_engine::media_check::MAX_PROJECT_BYTES)));
    }
    let bytes = match std::fs::read(file) {
        Ok(b) => b,
        Err(e) => return Some(Err(e.to_string())),
    };
    let exists = |p: &str| std::path::Path::new(p).exists();
    match filmcraft_engine::media_check::missing_media(&bytes, file, exists, || stop.load(Ordering::Relaxed)) {
        Ok(Some(n)) => Some(Ok(n)),
        Ok(None) => None,
        Err(e) => Some(Err(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn finish(check: &mut HomeCheck) {
        for _ in 0..2000 {
            check.poll();
            if !check.running() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("the check did not finish");
    }

    #[test]
    fn the_check_counts_media_and_remembers_a_broken_project() {
        let dir = std::env::temp_dir().join(format!("cutset-home-check-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("good.fcproj").to_string_lossy().into_owned();
        let bad = dir.join("bad.fcproj").to_string_lossy().into_owned();
        let mut s = filmcraft_engine::Session::default();
        s.execute("file.openDemoProject", json!({})).unwrap();
        s.execute("file.saveAs", json!({"path": good})).unwrap();
        std::fs::write(&bad, b"{ not a project").unwrap();
        let mut check = HomeCheck::default();
        let paths = vec![good.clone(), bad.clone()];
        check.ensure(&paths, None);
        assert!(check.running());
        finish(&mut check);
        assert_eq!(check.missing(&good), Some(0), "the demo's media is generated");
        assert!(check.broken(&bad).is_some() && check.broken(&good).is_none());
        check.ensure(&paths, None);
        assert!(!check.running(), "one check per visit");
        check.cancel();
        check.ensure(&paths, None);
        assert!(check.running(), "the next visit checks again");
        check.cancel();
        assert!(!check.running(), "leaving Home stops it");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
