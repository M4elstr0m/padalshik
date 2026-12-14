mod install;
mod release;
mod startup;

pub use startup::offer;

use crate::intel::http::Http;
use release::{Release, archive_name, binary_name, is_newer};
use std::{
    env::consts::{ARCH, OS},
    io::{self, BufRead, IsTerminal, Write},
};

const URL_OVERRIDE: &str = "PADALSHIK_UPDATE_URL";
const NOTE_LINES: usize = 15;

fn releases_url() -> String {
    std::env::var(URL_OVERRIDE).unwrap_or_else(|_| {
        format!(
            "https://api.github.com/repos/{}/releases/latest",
            release::REPOSITORY
        )
    })
}

pub fn run(out: &mut impl Write, check: bool, yes: bool) -> Result<bool, String> {
    let current = env!("CARGO_PKG_VERSION");
    let http = Http::new();
    let json = http
        .get(&releases_url())
        .map_err(|e| format!("cannot reach GitHub: {e}"))?;
    let latest = Release::parse(&json).ok_or("GitHub sent an unexpected release")?;
    if !is_newer(latest.version(), current) {
        writeln!(out, "padalshik {current} is up to date").map_err(|e| e.to_string())?;
        return Ok(false);
    }
    writeln!(out, "padalshik {current} -> {}\n", latest.version()).map_err(|e| e.to_string())?;
    for line in latest.notes.lines().take(NOTE_LINES) {
        writeln!(out, "  {line}").map_err(|e| e.to_string())?;
    }
    if check {
        return Ok(true);
    }
    if !yes && !confirm(out)? {
        writeln!(out, "not updated").map_err(|e| e.to_string())?;
        return Ok(true);
    }
    let asset = archive_name(latest.version(), OS, ARCH);
    let (archive_url, sums_url) = latest
        .asset(&asset)
        .zip(latest.asset("checksums.txt"))
        .ok_or_else(|| format!("release {} has no {asset} or checksums.txt", latest.tag))?;
    let archive = install::read_all(http.download(archive_url)?)?;
    let sums = install::read_all(http.download(sums_url)?)?;
    let sums = String::from_utf8_lossy(&sums);
    let wanted = install::expected_checksum(&sums, &asset).ok_or("no checksum for this archive")?;
    if install::sha256(&archive) != wanted {
        return Err(format!(
            "checksum mismatch for {asset}, nothing was installed"
        ));
    }
    let binary = install::extract(&archive, &asset, binary_name(OS))?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    install::replace(&exe, &binary).map_err(|error| {
        format!("cannot replace {} ({error}); rerun with the needed rights, or use your package manager", exe.display())
    })?;
    writeln!(out, "updated {} to {}", exe.display(), latest.version())
        .map_err(|e| e.to_string())?;
    Ok(false)
}

fn confirm(out: &mut impl Write) -> Result<bool, String> {
    if !io::stdin().is_terminal() {
        return Err("not a terminal: pass --yes to update, or --check to only look".to_owned());
    }
    write!(out, "\nInstall it? [y/N] ").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}
