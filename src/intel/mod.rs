pub mod age;
mod applicability;
mod arch;
mod classify;
mod classify_tables;
mod complement;
mod coverage;
mod ecosystem;
mod enrich;
mod euvd;
mod exposure;
pub mod finding;
mod http;
mod language;
mod nvd;
mod osv;
pub mod poc;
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
    let advisories = complement::collect(&http, os, &system, &mut report.warnings)?;
    let from_language = std::mem::take(&mut report.findings);
    upstream::scan(os, &system, cache, &advisories.open, &mut report);
    complement::merge(&http, &mut report.findings, advisories);
    report.findings.extend(from_language);
    euvd::second_opinion(&http, &mut report);
    dedup(&mut report.findings);
    coverage::settle(inventory, &mut report);
    enrich::enrich(&http, &mut report.findings, &mut report.warnings);
    exposure::annotate(inventory, &mut report.findings);
    classify::annotate(&mut report.findings);
    applicability::annotate(inventory, &mut report.findings);
    poc::annotate(&http, &mut report);
    Ok(report)
}

fn dedup(findings: &mut Vec<finding::Finding>) {
    let mut seen = std::collections::HashSet::new();
    findings.retain(|f| seen.insert((f.cve.clone(), f.package.clone(), f.installed.clone())));
}

pub fn update(directory: &Path, progress: impl Fn(u16)) -> Result<(), String> {
    let http = Http::new();
    nvd::update(&http, directory, progress)?;
    nvd::update_dictionary(&http, directory)
}
