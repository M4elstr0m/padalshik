use super::{
    release::{Release, is_newer},
    releases_url, run,
};
use crate::{
    intel::http::Http,
    report::{
        Screen,
        notice::{self, Kind},
    },
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, BufRead, IsTerminal},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};

const DISABLE: &str = "PADALSHIK_NO_UPDATE_CHECK";
const FILE: &str = "update-check.json";
const DAY: u64 = 86_400;

#[derive(Serialize, Deserialize)]
struct Record {
    checked: u64,
    latest: String,
}

/// Asks before a scan or the web UI starts when a newer release exists, and
/// when the user agrees installs it and reruns this same command with the new
/// binary. GitHub is asked at most once a day; offline or declined means the
/// command simply goes on. Returns the rerun's exit code when it ran.
pub fn offer(cache: Option<PathBuf>, disabled: bool, screen: Screen) -> Option<ExitCode> {
    if disabled
        || std::env::var_os(DISABLE).is_some()
        || !io::stdin().is_terminal()
        || !io::stderr().is_terminal()
    {
        return None;
    }
    let current = env!("CARGO_PKG_VERSION");
    let latest = latest(cache.as_deref().map(|directory| directory.join(FILE)))?;
    if !is_newer(&latest, current) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let mut err = io::stderr();
    let screen = screen.stderr();
    let question =
        format!("padalshik {latest} is available (you have {current}). Update before continuing?");
    let _ = notice::prompt(&mut err, screen, &question);
    let mut answer = String::new();
    io::stdin().lock().read_line(&mut answer).ok()?;
    if !matches!(answer.trim(), "y" | "Y" | "yes") {
        return None;
    }
    if let Err(error) = run(&mut err, screen, false, true) {
        let failed = format!("update failed: {error}\ncontinuing with {current}");
        let _ = notice::say(&mut err, screen, Kind::Error, &failed);
        return None;
    }
    let status = Command::new(exe)
        .args(std::env::args_os().skip(1))
        .env(DISABLE, "1")
        .status();
    match status {
        Ok(status) => Some(ExitCode::from(status.code().unwrap_or(2) as u8)),
        Err(error) => {
            let again = format!("updated, but cannot rerun: {error}\nrun the command again");
            let _ = notice::say(&mut err, screen, Kind::Warn, &again);
            Some(ExitCode::SUCCESS)
        }
    }
}

fn latest(file: Option<PathBuf>) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    if let Some(record) = file.as_deref().and_then(read)
        && now.saturating_sub(record.checked) < DAY
    {
        return Some(record.latest);
    }
    let found = Http::quick()
        .find(&releases_url())
        .and_then(|json| Release::parse(&json))
        .map(|release| release.version().to_owned());
    let latest = found.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
    if let Some(file) = &file {
        write(
            file,
            &Record {
                checked: now,
                latest: latest.clone(),
            },
        );
    }
    Some(latest)
}

fn read(file: &Path) -> Option<Record> {
    serde_json::from_slice(&fs::read(file).ok()?).ok()
}

fn write(file: &Path, record: &Record) {
    if let (Some(parent), Ok(body)) = (file.parent(), serde_json::to_vec(record)) {
        let _ = fs::create_dir_all(parent);
        let _ = fs::write(file, body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_record_is_used_without_asking_github() {
        let directory =
            std::env::temp_dir().join(format!("padalshik-check-{}", std::process::id()));
        let file = directory.join(FILE);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        write(
            &file,
            &Record {
                checked: now,
                latest: "9.9.9".to_owned(),
            },
        );
        assert_eq!(latest(Some(file)).as_deref(), Some("9.9.9"));
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn an_unreadable_record_is_ignored() {
        let directory = std::env::temp_dir().join(format!("padalshik-bad-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join(FILE);
        fs::write(&file, "not json").unwrap();
        assert!(read(&file).is_none());
        let _ = fs::remove_dir_all(directory);
    }
}
