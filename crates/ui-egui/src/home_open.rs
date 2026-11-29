//! Home's opening in flight (#52): the project file is read and decoded on a worker
//! (`filmcraft_engine::project_open::OpenJob`) while Home keeps drawing its row with the progress;
//! once it is ready, Home stages it and runs `file.open`, which installs it in this pass. Escape or
//! Cancel drops the job, and the project that was open (if any) stays open.

use filmcraft_engine::project_open::{OpenJob, Prepared, Progress};

/// Why Home opens a project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    /// Open, then show the editor.
    Edit,
    /// Open, then Link Media for its missing files (Locate… under the missing media).
    LinkMedia,
}

struct Opening {
    job: OpenJob,
    then: Then,
}

/// The opening Home waits for, if any.
#[derive(Default)]
pub struct HomeOpen {
    opening: Option<Opening>,
}

/// A finished read: the project to open, or why it cannot be read.
pub struct Done {
    pub path: String,
    pub then: Then,
    pub result: Result<Prepared, String>,
}

impl HomeOpen {
    /// Start reading `path`; an opening already in flight is called off.
    pub fn start(&mut self, services: std::sync::Arc<dyn filmcraft_engine::Services>, path: &str, then: Then) {
        self.opening = Some(Opening { job: OpenJob::start(services, path), then });
    }

    /// Call off the opening in flight; true when there was one.
    pub fn cancel(&mut self) -> bool {
        self.opening.take().is_some()
    }

    /// The project being opened.
    pub fn path(&self) -> Option<&str> {
        self.opening.as_ref().map(|o| o.job.path())
    }

    pub fn progress(&self) -> Option<Progress> {
        self.opening.as_ref().map(|o| o.job.progress())
    }

    /// The opening's result once its file is read.
    pub fn poll(&mut self) -> Option<Done> {
        let result = self.opening.as_mut()?.job.poll()?;
        let o = self.opening.take()?;
        Some(Done { path: o.job.path().to_string(), then: o.then, result })
    }
}
