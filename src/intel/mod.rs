mod arch;
mod distro;
mod ecosystem;
mod enrich;
pub mod finding;
mod http;
mod language;
mod nvd;
mod osv;
mod record;
mod upstream;
mod vercmp;

use crate::model::{Inventory, Package};
use finding::Report;
use http::Http;
pub use nvd::default_directory;
use std::path::Path;

pub fn scan(inventory: &Inventory, cache: Option<&Path>) -> Result<Report, String> {
    let os = &inventory.os;
    let mut report = Report {
        host: format!("{} (kernel {}, {})", os.name, os.kernel, os.arch),
        warnings: inventory.warnings.clone(),
        ..Report::default()
    };
    let http = Http::new();
    let (language, system): (Vec<&Package>, Vec<&Package>) = inventory
        .packages
        .iter()
        .partition(|p| language::ecosystem(p.kind).is_some());
    language::scan(&http, &language, &mut report)?;
    let rest = distro::scan(&http, os, &system, &mut report)?;
    upstream::scan(os, &rest, cache, &mut report);
    dedup(&mut report.findings);
    report.checked_packages =
        inventory.packages.len() - report.unmatched.len() - report.tracker_only.len();
    enrich::enrich(&http, &mut report.findings, &mut report.warnings);
    Ok(report)
}

fn dedup(findings: &mut Vec<finding::Finding>) {
    let mut seen = std::collections::HashSet::new();
    findings.retain(|f| seen.insert((f.cve.clone(), f.package.clone(), f.installed.clone())));
}

pub fn update(directory: &Path, progress: impl Fn(u16)) -> Result<(), String> {
    nvd::update(&Http::new(), directory, progress)
}
