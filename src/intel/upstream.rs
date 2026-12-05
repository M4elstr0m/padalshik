use super::{
    distro::Rest,
    finding::{Reason, Report, Unmatched},
    nvd,
};
use crate::model::{Os, Package, PackageKind};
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
            let tracked: HashSet<String> = rest
                .packages
                .iter()
                .filter(|p| covered(p.kind))
                .map(|p| item(p))
                .collect();
            let (partial, unmatched): (Vec<_>, Vec<_>) = outcome
                .unmatched
                .into_iter()
                .partition(|missed| tracked.contains(&missed.item));
            report
                .tracker_only
                .extend(partial.into_iter().map(|missed| missed.item));
            report.unmatched.extend(unmatched);
            report.findings.extend(outcome.findings);
        }
        Err(error) => {
            report.warnings.push(format!(
                "Applications NOT checked against NVD ({error}). Run `cve-finder update`"
            ));
            let (tracked, missed): (Vec<_>, Vec<_>) =
                rest.packages.iter().partition(|p| covered(p.kind));
            report
                .tracker_only
                .extend(tracked.into_iter().map(|p| item(p)));
            report
                .unmatched
                .extend(missed.into_iter().map(|p| Unmatched {
                    item: item(p),
                    reason: Reason::NoDatabase,
                }));
        }
    }
}

fn item(package: &Package) -> String {
    format!("{} {}", package.name, package.version)
}
