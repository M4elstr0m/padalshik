mod plan;
#[cfg(test)]
mod tests;

use crate::report::{
    Screen,
    notice::{self, Kind},
};
use anyhow::{Context, bail};
use plan::Plan;
use std::{
    fs,
    io::{self, BufRead, IsTerminal, Write},
    path::{Path, PathBuf},
};

const WINDOWS: &str = "powershell -ExecutionPolicy Bypass -Command \"& ([scriptblock]::Create((irm https://github.com/M4elstr0m/padalshik/releases/latest/download/install.ps1))) -Uninstall\"";

pub fn run(
    out: &mut impl Write,
    screen: Screen,
    purge: bool,
    yes: bool,
    cache: Option<PathBuf>,
) -> anyhow::Result<bool> {
    if cfg!(windows) {
        notice::say(
            out,
            screen,
            Kind::Warn,
            "uninstall is not built in on Windows yet",
        )?;
        notice::say(
            out,
            screen,
            Kind::Step,
            &format!("run this in PowerShell:\n{WINDOWS}"),
        )?;
        return Ok(false);
    }
    let exe = std::env::current_exe().context("cannot find this program")?;
    let home = PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?);
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"));
    let plan = plan::build(&exe, &home, &data, cache);
    show(out, screen, &plan, purge)?;
    if !yes {
        if !io::stdin().is_terminal() {
            bail!("not a terminal: pass --yes to uninstall");
        }
        notice::prompt(out, screen, "Remove these?")?;
        let mut answer = String::new();
        io::stdin().lock().read_line(&mut answer)?;
        if !matches!(answer.trim(), "y" | "Y" | "yes") {
            notice::say(out, screen, Kind::Warn, "nothing removed")?;
            return Ok(true);
        }
    }
    let ok = execute(out, screen, &plan, purge)?;
    if ok {
        notice::say(
            out,
            screen,
            Kind::Step,
            "open a new terminal so the command disappears",
        )?;
    }
    Ok(ok)
}

fn show(out: &mut impl Write, screen: Screen, plan: &Plan, purge: bool) -> io::Result<()> {
    notice::say(out, screen, Kind::Step, "padalshik will remove:")?;
    let shown = |path: &Path| path.display().to_string();
    notice::item(out, screen, "program", &shown(&plan.binary))?;
    for path in &plan.entries {
        notice::item(out, screen, "menu", &shown(path))?;
    }
    for path in &plan.profiles {
        notice::item(out, screen, "PATH line", &shown(path))?;
    }
    match (&plan.cache, purge) {
        (Some(cache), true) => notice::item(out, screen, "data", &shown(cache))?,
        (Some(cache), false) => {
            let kept = format!("{} (--purge removes it too)", cache.display());
            notice::item(out, screen, "kept", &kept)?;
        }
        (None, _) => {}
    }
    Ok(())
}
