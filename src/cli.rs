use crate::{
    intel::finding::Finding,
    report::{ColorChoice, filter::Filter, severity::Severity},
};
use clap::{
    Args, Parser, Subcommand,
    builder::{
        Styles,
        styling::{AnsiColor, Effects},
    },
};
use std::path::PathBuf;

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Cyan.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Cyan.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .placeholder(AnsiColor::Yellow.on_default())
    .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
    .valid(AnsiColor::Green.on_default())
    .invalid(AnsiColor::Yellow.on_default());

#[derive(Parser)]
#[command(
    version,
    about = "List the CVEs affecting this host",
    styles = STYLES
)]
pub struct Cli {
    /// When to color the output
    #[arg(long, global = true, value_enum, default_value_t)]
    pub color: ColorChoice,
    /// Never color the output (same as --color never; NO_COLOR is honored too)
    #[arg(long, global = true, conflicts_with = "color")]
    pub no_color: bool,
    /// Do not offer to update before a scan or the web UI starts (PADALSHIK_NO_UPDATE_CHECK works too)
    #[arg(long, global = true)]
    pub no_update_check: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum FailOn {
    Critical,
    High,
    Medium,
    Low,
    Kev,
}

impl FailOn {
    pub fn reached_by(self, finding: &Finding) -> bool {
        let level = match self {
            Self::Kev => return finding.kev,
            Self::Critical => Severity::Critical,
            Self::High => Severity::High,
            Self::Medium => Severity::Medium,
            Self::Low => Severity::Low,
        };
        Severity::of(finding.cvss) <= level
    }
}

#[derive(Subcommand)]
pub enum ServerAction {
    /// Stop the web UI server that is running
    Stop,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show system, users, services and packages (no network needed)
    #[command(visible_alias = "i")]
    Inventory {
        #[arg(short, long)]
        json: bool,
        /// Remote host to read: ssh (default), winrm://, or winrm+http://
        #[arg(value_name = "[SCHEME://]USER@HOST", conflicts_with = "host")]
        target: Option<String>,
        /// Same as the positional target
        #[arg(long, value_name = "[SCHEME://]USER@HOST", hide = true)]
        host: Option<String>,
        /// Accept the remote host's TLS certificate unverified (winrm only)
        #[arg(long)]
        insecure: bool,
    },
    /// Look up the CVEs affecting installed packages
    #[command(visible_alias = "s", after_help = SCAN_EXAMPLES)]
    Scan(Scan),
    /// Serve a local web UI: search findings, start scans (loopback only)
    Server {
        #[arg(long, default_value_t = 8787)]
        port: u16,
        /// Open the page in the default browser (the token is briefly visible in the process list)
        #[arg(long)]
        open: bool,
        /// Directory holding the data downloaded by `update-db`
        #[arg(long, alias = "cache", value_name = "DIRECTORY", global = true)]
        cache_dir: Option<PathBuf>,
        #[command(subcommand)]
        action: Option<ServerAction>,
    },
    /// Update this program from the latest GitHub release (asks first)
    #[command(visible_alias = "u", alias = "self-update")]
    Upgrade {
        /// Only say whether a newer release exists (exit 1 when there is one)
        #[arg(long)]
        check: bool,
        /// Install without asking
        #[arg(short, long)]
        yes: bool,
    },
    /// Remove this program, its menu entry and PATH line (asks first)
    Uninstall {
        /// Also delete the downloaded NVD data and scan history
        #[arg(long)]
        purge: bool,
        /// Remove without asking
        #[arg(short, long)]
        yes: bool,
        #[arg(long, alias = "cache", value_name = "DIRECTORY")]
        cache_dir: Option<PathBuf>,
    },
    /// Download the NVD data used to check applications (about 255 MB)
    #[command(name = "update-db", alias = "update")]
    UpdateDb {
        #[arg(long, alias = "cache", value_name = "DIRECTORY")]
        cache_dir: Option<PathBuf>,
    },
}

#[derive(Args)]
pub struct Scan {
    #[command(flatten)]
    pub filter: Filter,
    /// Scan a saved `inventory --json` file instead of this host, "-" for stdin
    #[arg(long, value_name = "FILE")]
    pub inventory: Option<PathBuf>,
    /// Remote host to scan (ssh, winrm://, winrm+http://): data stays here, nothing is written there
    #[arg(
        value_name = "[SCHEME://]USER@HOST",
        conflicts_with_all = ["inventory", "host"]
    )]
    pub target: Option<String>,
    /// Same as the positional target
    #[arg(
        long,
        value_name = "[SCHEME://]USER@HOST",
        conflicts_with = "inventory",
        hide = true
    )]
    pub host: Option<String>,
    /// Accept the remote host's TLS certificate unverified (winrm only)
    #[arg(long)]
    pub insecure: bool,
    #[arg(short, long)]
    pub json: bool,
    /// Print the findings table as CSV instead (RFC 4180, stdout)
    #[arg(short, long, conflicts_with = "json")]
    pub csv: bool,
    /// Print only the CVE ids a local attacker could use to gain privileges, best first
    #[arg(short, long, conflicts_with_all = ["json", "csv"])]
    pub privesc: bool,
    /// List the items for which no source has any record
    #[arg(long)]
    pub show_unrecorded: bool,
    /// Show coverage caveats, unchecked items, and extra columns (COND, NEW, AGE, MATCH)
    #[arg(short, long)]
    pub verbose: bool,
    /// Do not animate the scan progress
    #[arg(short, long)]
    pub quiet: bool,
    /// Write the report to this file instead of stdout (no color codes)
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Print only the first N findings (default: all of them)
    #[arg(short, long, value_name = "N")]
    pub limit: Option<usize>,
    /// Exit with code 1 when a finding matches the filters
    #[arg(short = 'x', long)]
    pub exit_code: bool,
    /// Exit with code 1 when a listed finding reaches this level (kev: known exploited)
    #[arg(long, value_enum, value_name = "LEVEL")]
    pub fail_on: Option<FailOn>,
    /// Directory holding the data downloaded by `update-db`
    #[arg(long, alias = "cache", value_name = "DIRECTORY")]
    pub cache_dir: Option<PathBuf>,
    /// Write a CycloneDX 1.6 SBOM, with a VEX analysis per finding, to this file
    #[arg(long, value_name = "FILE")]
    pub sbom: Option<PathBuf>,
}

const SCAN_EXAMPLES: &str = "\
Examples:
  padalshik scan                          this host, table
  padalshik s admin@10.0.0.5 -k           a server over ssh, exploited CVEs only
  padalshik s -p                          local privilege escalation CVE ids, best first
  padalshik s -j -o report.json           JSON in a file
  padalshik s -c --min-cvss 7             CSV of the serious ones
  padalshik s --fail-on high -q           for CI: exit 1 on a high or critical finding

Exit codes: 0 done, 1 findings with --exit-code or --fail-on, 2 failed or nothing could be checked";

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(cvss: Option<f64>, kev: bool) -> Finding {
        Finding {
            cvss,
            kev,
            ..Finding::default()
        }
    }

    #[test]
    fn fail_on_counts_the_level_and_everything_above_it() {
        assert!(FailOn::High.reached_by(&finding(Some(7.0), false)));
        assert!(FailOn::High.reached_by(&finding(Some(9.8), false)));
        assert!(!FailOn::High.reached_by(&finding(Some(6.9), false)));
        assert!(!FailOn::High.reached_by(&finding(None, false)));
        assert!(FailOn::Low.reached_by(&finding(Some(2.0), false)));
        assert!(FailOn::Kev.reached_by(&finding(None, true)));
        assert!(!FailOn::Kev.reached_by(&finding(Some(10.0), false)));
    }
}
