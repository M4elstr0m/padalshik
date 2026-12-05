use super::{distro::Rest, finding::Report, nvd};
use crate::model::{Os, PackageKind};
use std::{collections::HashSet, path::Path};

pub fn scan(os: &Os, rest: &Rest, cache: Option<&Path>, report: &mut Report) {
    let platform = match os.id.as_str() {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    };
    let covered = |kind: PackageKind| rest.tracked && kind == PackageKind::Pacman;
    let outcome = cache
        .ok_or_else(|| "no cache directory".to_owned())
        .and_then(|dir| {
            nvd::scan(dir, platform, &rest.packages).map_err(|error| error.to_string())
        });
    match outcome {
        Ok(outcome) => {
            let tracker_only: HashSet<String> = rest
                .packages
                .iter()
                .filter(|p| covered(p.kind))
                .map(|p| format!("{} {}", p.name, p.version))
                .collect();
            let (partial, unmatched): (Vec<_>, Vec<_>) = outcome
                .unmatched
                .into_iter()
                .partition(|name| tracker_only.contains(name));
            if !partial.is_empty() {
                let note = format!(
                    "{} distribution packages have no NVD match: checked by the tracker only",
                    partial.len()
                );
                report.warnings.push(note);
            }
            report.unmatched.extend(unmatched);
            report.findings.extend(outcome.findings);
        }
        Err(error) => {
            report.warnings.push(format!(
                "Applications NOT checked against NVD ({error}). Run `cve-finder update`"
            ));
            let missed = rest.packages.iter().filter(|p| !covered(p.kind));
            report
                .unmatched
                .extend(missed.map(|p| format!("{} {}", p.name, p.version)));
        }
    }
}
