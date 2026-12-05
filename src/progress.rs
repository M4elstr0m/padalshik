use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

/// Shared, thread-safe scan progress: one side (`intel::scan`, on a worker
/// thread) calls [`Progress::stage`] and [`Progress::found`] as it goes, the
/// other (the terminal's busy view) calls [`Progress::snapshot`] to redraw.
/// Plain data, no rendering: kept dependency-free so `intel` never needs to
/// know a terminal exists.
#[derive(Default)]
pub struct Progress {
    stage: Mutex<String>,
    found: AtomicUsize,
}

impl Progress {
    pub fn stage(&self, text: &str) {
        if let Ok(mut stage) = self.stage.lock() {
            text.clone_into(&mut stage);
        }
    }

    pub fn found(&self, count: usize) {
        self.found.store(count, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> (String, usize) {
        let stage = self
            .stage
            .lock()
            .map_or_else(|_| String::new(), |s| s.clone());
        (stage, self.found.load(Ordering::Relaxed))
    }
}
