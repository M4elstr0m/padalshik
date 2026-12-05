use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

/// Shared, thread-safe scan progress: one side (`intel::scan`, on a worker
/// thread) calls [`Progress::phase`]/[`Progress::step`]/[`Progress::found`]
/// as it goes, the other (the terminal's busy view) calls
/// [`Progress::snapshot`] to redraw. Plain data, no rendering: kept
/// dependency-free so `intel` never needs to know a terminal exists.
#[derive(Default)]
pub struct Progress {
    stage: Mutex<String>,
    current: AtomicUsize,
    total: AtomicUsize,
    found: AtomicUsize,
}

impl Progress {
    /// Starts a named phase with a known item count (apps to match, CVEs to
    /// verify, ...): `current` resets to 0, and the busy view can now show a
    /// real "K of N" instead of just naming the phase.
    pub fn phase(&self, text: &str, total: usize) {
        self.stage(text);
        self.current.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    /// Names a phase with no known item count (a single batched network
    /// call, not a loop over a counted list): the busy view falls back to
    /// naming the phase alone, as before this counted form existed.
    pub fn stage(&self, text: &str) {
        if let Ok(mut stage) = self.stage.lock() {
            text.clone_into(&mut stage);
        }
        self.total.store(0, Ordering::Relaxed);
    }

    /// One more item done within the current [`phase`](Self::phase).
    pub fn step(&self) {
        self.current.fetch_add(1, Ordering::Relaxed);
    }

    pub fn found(&self, count: usize) {
        self.found.store(count, Ordering::Relaxed);
    }

    /// `(stage name, current, total, CVEs found so far)`. `total == 0` means
    /// the current phase has no known item count.
    pub fn snapshot(&self) -> (String, usize, usize, usize) {
        let stage = self
            .stage
            .lock()
            .map_or_else(|_| String::new(), |s| s.clone());
        (
            stage,
            self.current.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
            self.found.load(Ordering::Relaxed),
        )
    }
}
