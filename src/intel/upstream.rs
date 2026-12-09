use super::{
    finding::{Finding, Reason, Report, Unmatched},
    nvd,
};
use crate::{
    model::{Os, Package},
    progress::Progress,
};
use std::{collections::HashSet, path::Path};

pub fn scan(
    os: &Os,
    packages: &[&Package],
    cache: Option<&Path>,
    advisories: &[Finding],
    report: &mut Report,
    progress: &Progress,
) -> nvd::Cleared {
    let platform = match os.id.as_str() {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    };
    progress.stage("matching against the local NVD database");
    let outcome = cache
        .ok_or_else(|| "no cache directory".to_owned())
        .and_then(|dir| {
            nvd::scan(dir, platform, packages, progress).map_err(|error| error.to_string())
        });
    let mut cleared = nvd::Cleared::new();
    let missed = match outcome {
        Ok(outcome) => {
            report.findings.extend(outcome.findings);
            cleared = outcome.cleared;
            outcome.unmatched
        }
        Err(error) => {
            report.nvd_missing = true;
            report.warnings.push(format!(
                "NOTHING was checked against NVD ({error}). Run `padalshik update-db`"
            ));
            packages
                .iter()
                .map(|p| Unmatched {
                    item: format!("{} {}", p.name, p.version),
                    reason: Reason::NoDatabase,
                })
                .collect()
        }
    };
    let known: HashSet<&str> = advisories.iter().map(|f| f.package.as_str()).collect();
    let by_advisory: HashSet<String> = packages
        .iter()
        .filter(|p| known.contains(p.source_name.as_str()) || known.contains(p.name.as_str()))
        .map(|p| format!("{} {}", p.name, p.version))
        .collect();
    for entry in missed {
        if by_advisory.contains(&entry.item) {
            report.tracker_only.push(entry.item);
        } else {
            report.unmatched.push(entry);
        }
    }
    cleared
}
