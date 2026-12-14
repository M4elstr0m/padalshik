mod install;
mod release;
mod startup;

pub use startup::offer;

use crate::{
    intel::http::Http,
    report::{
        Screen, markdown,
        notice::{self, Kind},
    },
};
use ratatui::{style::Stylize, text::Line};
use release::{Release, archive_name, binary_name, is_newer};
use std::{
    env::consts::{ARCH, OS},
    io::{self, BufRead, IsTerminal, Write},
};

const URL_OVERRIDE: &str = "PADALSHIK_UPDATE_URL";
const NOTE_LINES: usize = 30;

fn releases_url() -> String {
    std::env::var(URL_OVERRIDE).unwrap_or_else(|_| {
        format!(
            "https://api.github.com/repos/{}/releases/latest",
            release::REPOSITORY
        )
    })
}

pub fn run(out: &mut impl Write, screen: Screen, check: bool, yes: bool) -> Result<bool, String> {
    let current = env!("CARGO_PKG_VERSION");
    let http = Http::new();
    let json = http
        .get(&releases_url())
        .map_err(|e| format!("cannot reach GitHub: {e}"))?;
    let latest = Release::parse(&json).ok_or("GitHub sent an unexpected release")?;
    if !is_newer(latest.version(), current) {
        say(
            out,
            screen,
            Kind::Ok,
            &format!("padalshik {current} is up to date"),
        )?;
        return Ok(false);
    }
    show_release(out, screen, current, &latest).map_err(|e| e.to_string())?;
    if check {
        say(
            out,
            screen,
            Kind::Step,
            "run `padalshik upgrade` to install it",
        )?;
        return Ok(true);
    }
    if !yes && !confirm(out, screen)? {
        say(out, screen, Kind::Warn, "not updated")?;
        return Ok(true);
    }
    let asset = archive_name(latest.version(), OS, ARCH);
    let (archive_url, sums_url) = latest
        .asset(&asset)
        .zip(latest.asset("checksums.txt"))
        .ok_or_else(|| format!("release {} has no {asset} or checksums.txt", latest.tag))?;
    say(out, screen, Kind::Step, &format!("downloading {asset}"))?;
    let archive = install::read_all(http.download(archive_url)?)?;
    let sums = install::read_all(http.download(sums_url)?)?;
    let sums = String::from_utf8_lossy(&sums);
    say(out, screen, Kind::Step, "checking the SHA-256 checksum")?;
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
    let done = format!("updated {} to {}", exe.display(), latest.version());
    say(out, screen, Kind::Ok, &done)?;
    Ok(false)
}

fn say(out: &mut impl Write, screen: Screen, kind: Kind, text: &str) -> Result<(), String> {
    notice::say(out, screen, kind, text).map_err(|e| e.to_string())
}

fn show_release(
    out: &mut impl Write,
    screen: Screen,
    current: &str,
    latest: &Release,
) -> io::Result<()> {
    let versions = Line::from(vec![
        format!("padalshik {current}").dark_gray(),
        "  →  ".cyan(),
        latest.version().to_owned().green().bold(),
    ]);
    let mut body = vec![versions, Line::default()];
    let notes = markdown::lines(&latest.notes, notice::panel_width(screen) - 4);
    let hidden = notes.len().saturating_sub(NOTE_LINES);
    body.extend(notes.into_iter().take(NOTE_LINES));
    if hidden > 0 {
        body.push(
            format!("… {hidden} more lines on the release page")
                .dark_gray()
                .into(),
        );
    }
    notice::panel(out, screen, "new release", body)
}

fn confirm(out: &mut impl Write, screen: Screen) -> Result<bool, String> {
    if !io::stdin().is_terminal() {
        return Err("not a terminal: pass --yes to update, or --check to only look".to_owned());
    }
    notice::prompt(out, screen, "Install it?").map_err(|e| e.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}
