use crate::report::{
    Screen,
    notice::{self, Kind},
};
use anyhow::{Context, anyhow};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

const FILE: &str = "server.json";

#[derive(Serialize, Deserialize)]
struct Record {
    port: u16,
    token: String,
}

pub fn path(cache: Option<&Path>) -> Option<PathBuf> {
    let directory = cache
        .map(Path::to_path_buf)
        .or_else(crate::intel::default_directory)?;
    Some(directory.join(FILE))
}

pub fn record(path: &Path, port: u16, token: &str) -> anyhow::Result<()> {
    let body = serde_json::to_vec(&Record {
        port,
        token: token.to_owned(),
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(&body)?;
    Ok(())
}

pub fn clear(path: &Path) {
    let _ = fs::remove_file(path);
}

pub fn stop(out: &mut impl Write, screen: Screen, path: &Path) -> anyhow::Result<bool> {
    let Ok(raw) = fs::read(path) else {
        notice::say(
            out,
            screen,
            Kind::Warn,
            "no padalshik server is recorded as running",
        )?;
        return Ok(false);
    };
    let record: Record = serde_json::from_slice(&raw).context("unreadable server record")?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .into();
    let url = format!("http://127.0.0.1:{}/api/shutdown", record.port);
    match agent
        .post(&url)
        .header("X-Padalshik-Token", &record.token)
        .send_empty()
    {
        Ok(_) => {
            clear(path);
            let stopped = format!("stopped the server on port {}", record.port);
            notice::say(out, screen, Kind::Ok, &stopped)?;
            Ok(true)
        }
        Err(ureq::Error::StatusCode(code)) => Err(anyhow!(
            "the server on port {} refused the stop ({code})",
            record.port
        )),
        Err(_) => {
            clear(path);
            let stale = format!(
                "no server answers on port {}: the record was stale and is removed",
                record.port
            );
            notice::say(out, screen, Kind::Warn, &stale)?;
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain() -> Screen {
        Screen {
            width: 100,
            color: false,
            err_color: false,
            interactive: false,
        }
    }

    #[test]
    fn a_stale_record_is_reported_and_removed() {
        let directory = std::env::temp_dir().join(format!("padalshik-stop-{}", std::process::id()));
        let file = directory.join(FILE);
        record(&file, 1, "token").unwrap();
        let mut out = Vec::new();
        assert!(!stop(&mut out, plain(), &file).unwrap());
        assert!(String::from_utf8(out).unwrap().contains("stale"));
        assert!(!file.exists());
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn no_record_means_nothing_to_stop() {
        let mut out = Vec::new();
        assert!(!stop(&mut out, plain(), Path::new("/nonexistent/server.json")).unwrap());
    }
}
