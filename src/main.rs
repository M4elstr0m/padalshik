mod cli;
mod history;
mod intel;
mod inventory;
mod model;
mod progress;
mod report;
mod selfupdate;
mod server;
mod uninstall;

use anyhow::{Context, anyhow};
use clap::Parser;
use cli::{Cli, Command, Scan};
use inventory::Host;
use model::Inventory;
use progress::Progress;
use report::{
    ColorChoice, Screen,
    notice::{self, Kind},
};
use std::{fs, io, io::Write, path::Path, process::ExitCode};

const FAILED: u8 = 2;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let screen = Screen::detect(if cli.no_color {
        ColorChoice::Never
    } else {
        cli.color
    });
    match run(cli, screen) {
        Ok(code) => code,
        Err(error) if is_broken_pipe(&error) => ExitCode::SUCCESS,
        Err(error) => {
            let shown = notice::say(
                &mut io::stderr(),
                screen.stderr(),
                Kind::Error,
                &format!("{error:#}"),
            );
            if shown.is_err() {
                eprintln!("error: {error:#}");
            }
            ExitCode::from(FAILED)
        }
    }
}

fn run(
    Cli {
        no_update_check,
        command,
        ..
    }: Cli,
    screen: Screen,
) -> anyhow::Result<ExitCode> {
    let starts_work = match &command {
        Command::Scan(options) => Some(options.cache_dir.clone()),
        Command::Server {
            cache_dir,
            action: None,
            ..
        } => Some(cache_dir.clone()),
        _ => None,
    };
    if let Some(cache) = starts_work
        && let Some(code) = selfupdate::offer(
            cache.or_else(intel::default_directory),
            no_update_check,
            screen,
        )
    {
        return Ok(code);
    }
    let mut out = io::stdout().lock();
    match command {
        Command::Inventory {
            json,
            target,
            host,
            insecure,
        } => {
            let inventory = collect(target.or(host).as_deref(), insecure)?;
            if json {
                writeln!(out, "{}", serde_json::to_string_pretty(&inventory)?)?;
            } else {
                report::inventory::print(&mut out, screen, &inventory)?;
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Scan(options) => match options.output.clone() {
            Some(path) => {
                let file = fs::File::create(&path)
                    .with_context(|| format!("cannot write {}", path.display()))?;
                let mut file = io::BufWriter::new(file);
                let plain = Screen {
                    color: false,
                    ..screen
                };
                let code = scan(&mut file, plain, screen, options)?;
                file.flush()?;
                let saved = format!("report saved in {}", path.display());
                notice::say(&mut io::stderr(), screen.stderr(), Kind::Ok, &saved)?;
                Ok(code)
            }
            None => scan(&mut out, screen, screen, options),
        },
        Command::Server {
            port,
            open,
            cache_dir,
            action,
        } => match action {
            Some(cli::ServerAction::Stop) => {
                let stopped = server::stop(&mut out, screen, cache_dir)?;
                Ok(if stopped {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                })
            }
            None => {
                server::run(&mut out, screen, port, cache_dir, open)?;
                Ok(ExitCode::SUCCESS)
            }
        },
        Command::Upgrade { check, yes } => {
            let newer =
                selfupdate::run(&mut out, screen, check, yes).map_err(|error| anyhow!(error))?;
            Ok(if check && newer {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Uninstall {
            purge,
            yes,
            cache_dir,
        } => {
            let cache = cache_dir.or_else(intel::default_directory);
            let done = uninstall::run(&mut out, screen, purge, yes, cache)?;
            Ok(if done {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Command::UpdateDb { cache_dir } => {
            let directory = cache_dir
                .or_else(intel::default_directory)
                .context("no cache directory, pass --cache-dir")?;
            let log = screen.stderr();
            intel::update(&directory, |year| {
                let step = format!("downloading NVD {year}");
                let _ = notice::say(&mut io::stderr(), log, Kind::Step, &step);
            })
            .map_err(|error| anyhow!(error))?;
            let saved = format!("NVD data saved in {}", directory.display());
            notice::say(&mut out, screen, Kind::Ok, &saved)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn scan(
    out: &mut impl Write,
    screen: Screen,
    terminal: Screen,
    mut options: Scan,
) -> anyhow::Result<ExitCode> {
    options.host = options.target.take().or(options.host.take());
    let inventory = match &options.inventory {
        Some(path) => load(path)?,
        None => collect(options.host.as_deref(), options.insecure)?,
    };
    let terminal = Screen {
        interactive: terminal.interactive && !options.quiet,
        ..terminal
    };
    let cache = options.cache_dir.clone().or_else(intel::default_directory);
    let scanned = report::busy::run(terminal, |progress: &Progress| {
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
    if report.nvd_missing && (options.csv || options.privesc) {
        notice::say(
            &mut io::stderr(),
            terminal.stderr(),
            Kind::Warn,
            report::NVD_MISSING,
        )?;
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
    let reaching = options.fail_on.map_or(0, |level| {
        report
            .findings
            .iter()
            .filter(|f| level.reached_by(f))
            .count()
    });
    if reaching > 0 && report.checked_packages > 0 {
        let note = format!("{reaching} listed findings reach the --fail-on level");
        notice::say(&mut io::stderr(), terminal.stderr(), Kind::Error, &note)?;
    }
    Ok(if report.checked_packages == 0 {
        ExitCode::from(FAILED)
    } else if reaching > 0 || (options.exit_code && !report.findings.is_empty()) {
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
