mod cli;
mod history;
mod intel;
mod inventory;
mod model;
mod progress;
mod report;
mod selfupdate;
mod server;

use anyhow::{Context, anyhow};
use clap::Parser;
use cli::{Cli, Command, Scan};
use inventory::Host;
use model::Inventory;
use progress::Progress;
use report::Screen;
use std::{fs, io, io::Write, path::Path, process::ExitCode};

const FAILED: u8 = 2;

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) if is_broken_pipe(&error) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(FAILED)
        }
    }
}

fn run(Cli { color, command }: Cli) -> anyhow::Result<ExitCode> {
    let screen = Screen::detect(color);
    let mut out = io::stdout().lock();
    match command {
        Command::Inventory {
            json,
            host,
            insecure,
        } => {
            let inventory = collect(host.as_deref(), insecure)?;
            if json {
                writeln!(out, "{}", serde_json::to_string_pretty(&inventory)?)?;
            } else {
                report::inventory::print(&mut out, screen, &inventory)?;
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Scan(options) => scan(&mut out, screen, options),
        Command::Server { port, cache } => {
            server::run(&mut out, port, cache)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::SelfUpdate { check, yes } => {
            let newer = selfupdate::run(&mut out, check, yes).map_err(|error| anyhow!(error))?;
            Ok(if check && newer {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Update { cache } => {
            let directory = cache
                .or_else(intel::default_directory)
                .context("no cache directory, pass --cache")?;
            intel::update(&directory, |year| eprintln!("downloading NVD {year}"))
                .map_err(|error| anyhow!(error))?;
            writeln!(out, "NVD data saved in {}", directory.display())?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn scan(out: &mut impl Write, screen: Screen, options: Scan) -> anyhow::Result<ExitCode> {
    let inventory = match &options.inventory {
        Some(path) => load(path)?,
        None => collect(options.host.as_deref(), options.insecure)?,
    };
    let cache = options.cache.clone().or_else(intel::default_directory);
    let scanned = report::busy::run(screen, |progress: &Progress| {
        intel::scan(&inventory, cache.as_deref(), progress)
    });
    let mut report = scanned.map_err(|error| anyhow!(error))?;
    if let Some(directory) = &cache {
        let source = options.inventory.as_ref().map(|p| p.display().to_string());
        let host = options.host.clone().or(source);
        let host = host.unwrap_or_else(|| "local".to_owned());
        if let Err(error) = history::mark_new(&mut report, directory, &host) {
            let note = format!("history not saved: {error}");
            report.warnings.push(note);
        }
    }
    let total = report.findings.len();
    report.hidden = options.filter.apply(&mut report.findings);
    if let Some(path) = &options.sbom {
        let bom = report::sbom::cyclonedx(&inventory, &report);
        fs::write(path, serde_json::to_string_pretty(&bom)?)
            .with_context(|| format!("cannot write {}", path.display()))?;
    }
    if options.json {
        writeln!(out, "{}", serde_json::to_string_pretty(&report)?)?;
    } else if options.csv {
        report::csv::print(out, &report, options.limit)?;
    } else if options.privesc {
        report::privesc::print(out, &report.findings, options.limit, options.verbose)?;
    } else {
        report::findings(out, screen, &report, total, options.limit, options.verbose)?;
        if options.show_unrecorded {
            writeln!(out, "\nNo public record: {}", report.no_record.join(", "))?;
        }
    }
    Ok(if report.checked_packages == 0 {
        ExitCode::from(FAILED)
    } else if options.exit_code && !report.findings.is_empty() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn collect(target: Option<&str>, insecure: bool) -> anyhow::Result<Inventory> {
    let host = match target {
        Some(target) => Host::remote(target, insecure).map_err(|error| anyhow!(error))?,
        None => Host::Local,
    };
    Ok(inventory::collect(&host))
}

fn load(path: &Path) -> anyhow::Result<Inventory> {
    let text = if path == Path::new("-") {
        io::read_to_string(io::stdin())
    } else {
        fs::read_to_string(path)
    }
    .with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_str(&text).context("not an inventory file")
}

fn is_broken_pipe(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
}
