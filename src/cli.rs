use crate::report::{ColorChoice, filter::Filter};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "List the CVEs affecting this host")]
pub struct Cli {
    /// When to color the output
    #[arg(long, global = true, value_enum, default_value_t)]
    pub color: ColorChoice,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show system, users, services and packages (no network needed)
    Inventory {
        #[arg(long)]
        json: bool,
        /// Read a remote host: ssh (default), winrm://, or winrm+http://
        #[arg(long, value_name = "[SCHEME://]USER@HOST")]
        host: Option<String>,
        /// Accept the remote host's TLS certificate unverified (winrm only)
        #[arg(long)]
        insecure: bool,
    },
    /// Look up the CVEs affecting installed packages
    Scan(Scan),
    /// Serve a local web UI: search findings, start scans (loopback only)
    Server {
        #[arg(long, default_value_t = 8787)]
        port: u16,
        /// Directory holding the data downloaded by `update`
        #[arg(long, value_name = "DIRECTORY")]
        cache: Option<PathBuf>,
    },
    /// Update this program from the latest GitHub release (asks first)
    #[command(name = "self-update", alias = "upgrade")]
    SelfUpdate {
        /// Only say whether a newer release exists (exit 1 when there is one)
        #[arg(long)]
        check: bool,
        /// Install without asking
        #[arg(short, long)]
        yes: bool,
    },
    /// Download the NVD data used to check applications (about 255 MB)
    Update {
        #[arg(long, value_name = "DIRECTORY")]
        cache: Option<PathBuf>,
    },
}

#[derive(Args)]
pub struct Scan {
    #[command(flatten)]
    pub filter: Filter,
    /// Scan a saved `inventory --json` file instead of this host, "-" for stdin
    #[arg(long, value_name = "FILE")]
    pub inventory: Option<PathBuf>,
    /// Scan a remote host over ssh: data stays here, nothing is written there
    #[arg(
        long,
        value_name = "[SCHEME://]USER@HOST",
        conflicts_with = "inventory"
    )]
    pub host: Option<String>,
    /// Accept the remote host's TLS certificate unverified (winrm only)
    #[arg(long)]
    pub insecure: bool,
    #[arg(long)]
    pub json: bool,
    /// Print the findings table as CSV instead (RFC 4180, stdout)
    #[arg(long, conflicts_with = "json")]
    pub csv: bool,
    /// Print only the CVE ids a local attacker could use to gain privileges, best first
    #[arg(long, conflicts_with_all = ["json", "csv"])]
    pub privesc: bool,
    /// List the items for which no source has any record
    #[arg(long)]
    pub show_unrecorded: bool,
    /// Show coverage caveats, unchecked items, and extra columns (COND, NEW, AGE, MATCH)
    #[arg(long)]
    pub verbose: bool,
    /// Print only the first N findings (default: all of them)
    #[arg(long, value_name = "N")]
    pub limit: Option<usize>,
    /// Exit with code 1 when a finding matches the filters
    #[arg(long)]
    pub exit_code: bool,
    /// Directory holding the data downloaded by `update`
    #[arg(long, value_name = "DIRECTORY")]
    pub cache: Option<PathBuf>,
    /// Write a CycloneDX 1.6 SBOM, with a VEX analysis per finding, to this file
    #[arg(long, value_name = "FILE")]
    pub sbom: Option<PathBuf>,
}
