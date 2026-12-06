use super::scan;
use crate::progress::Progress;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Phase {
    #[default]
    Idle,
    Running,
    Done,
    Failed,
}

#[derive(Default)]
struct State {
    phase: Phase,
    target: String,
    error: Option<String>,
    finished: Option<u64>,
    report: Option<Arc<String>>,
}

pub enum Refused {
    Busy,
    BadTarget(String),
}

/// One scan at a time, on a background thread, reporting through the same
/// `Progress` the terminal's busy view reads.
pub struct Jobs {
    state: Mutex<State>,
    progress: Progress,
    cache: Option<PathBuf>,
}

impl Jobs {
    pub fn new(cache: Option<PathBuf>) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::default(),
            progress: Progress::default(),
            cache,
        })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn start(self: &Arc<Self>, target: Option<String>) -> Result<(), Refused> {
        let target = target
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty());
        if let Some(target) = &target {
            scan::check_target(target).map_err(Refused::BadTarget)?;
        }
        {
            let mut state = self.lock();
            if state.phase == Phase::Running {
                return Err(Refused::Busy);
            }
            state.phase = Phase::Running;
            state.error = None;
            state.target = target.clone().unwrap_or_else(|| "this machine".to_owned());
        }
        self.progress.phase("starting", 0);
        self.progress.found(0);
        let jobs = Arc::clone(self);
        thread::spawn(move || jobs.run(target.as_deref()));
        Ok(())
    }

    fn run(&self, target: Option<&str>) {
        let scanned = panic::catch_unwind(AssertUnwindSafe(|| {
            scan::once(target, self.cache.as_deref(), &self.progress)
        }));
        let outcome = scanned.unwrap_or_else(|_| Err("the scan crashed".to_owned()));
        let mut state = self.lock();
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        state.finished = now.ok().map(|elapsed| elapsed.as_secs());
        match outcome {
            Ok(json) => {
                state.phase = Phase::Done;
                state.report = Some(Arc::new(json));
            }
            Err(error) => {
                state.phase = Phase::Failed;
                state.error = Some(error);
            }
        }
    }

    pub fn status(&self) -> Value {
        let state = self.lock();
        let (stage, current, total, found) = self.progress.snapshot();
        json!({
            "phase": state.phase,
            "target": state.target,
            "stage": stage,
            "current": current,
            "total": total,
            "found": found,
            "error": state.error,
            "finished_at": state.finished,
            "has_report": state.report.is_some(),
        })
    }

    pub fn report(&self) -> Option<Arc<String>> {
        self.lock().report.clone()
    }
}
