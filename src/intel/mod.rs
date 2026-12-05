mod arch;
mod ecosystem;
mod enrich;
pub mod finding;
mod http;
mod osv;
mod record;
mod vercmp;

use crate::model::{Inventory, Package, PackageKind};
use ecosystem::Source;
use finding::Report;
use http::Http;

pub fn scan(inventory: &Inventory) -> Result<Report, String> {
    let os = &inventory.os;
    let mut report = Report {
        host: format!("{} (kernel {}, {})", os.name, os.kernel, os.arch),
        warnings: inventory.warnings.clone(),
        ..Report::default()
    };
    let source = ecosystem::source_for(os);
    let kind = match &source {
        Some(Source::Osv { kind, .. }) => Some(*kind),
        Some(Source::ArchTracker) => Some(PackageKind::Pacman),
        None => None,
    };
    let checked: Vec<&Package> = inventory
        .packages
        .iter()
        .filter(|package| Some(package.kind) == kind)
        .collect();
    report.checked_packages = checked.len();
    report.unchecked_packages = inventory.packages.len() - checked.len();
    let http = Http::new();
    match source {
        Some(Source::Osv { ecosystem, .. }) => {
            let binaries: Vec<Package>;
            let checked = if os.id == "almalinux" {
                binaries = checked.iter().map(|p| by_binary_name(p)).collect();
                binaries.iter().collect()
            } else {
                checked
            };
            report.findings = osv::scan(&http, &ecosystem, &checked, &mut report.warnings)?;
        }
        Some(Source::ArchTracker) => {
            report.findings = arch::scan(&http, &checked)?;
            if report.findings.iter().any(|f| f.fixed.is_none()) {
                let note = "Arch tracker entries without a fixed version may be outdated";
                report.warnings.push(note.to_owned());
            }
            if os.id != "arch" {
                let note = "Arch derivative: matched against Arch versions, expect inaccuracies";
                report.warnings.push(note.to_owned());
            }
        }
        None => report.warnings.push(format!(
            "No CVE source for '{} {}' yet: NOTHING was checked",
            os.id, os.version
        )),
    }
    enrich::enrich(&http, &mut report.findings, &mut report.warnings);
    Ok(report)
}

fn by_binary_name(package: &Package) -> Package {
    Package::new(package.kind, &package.name, &package.version)
}
