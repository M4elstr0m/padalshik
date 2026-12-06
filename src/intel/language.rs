use super::{finding::Report, http::Http, osv};
use crate::model::{Package, PackageKind};

const KINDS: [PackageKind; 4] = [
    PackageKind::Pypi,
    PackageKind::Npm,
    PackageKind::Cargo,
    PackageKind::Go,
];

pub fn ecosystem(kind: PackageKind) -> Option<&'static str> {
    match kind {
        PackageKind::Pypi => Some("PyPI"),
        PackageKind::Npm => Some("npm"),
        PackageKind::Cargo => Some("crates.io"),
        PackageKind::Go => Some("Go"),
        _ => None,
    }
}

pub fn scan(http: &Http, packages: &[&Package], report: &mut Report) -> Result<(), String> {
    for kind in KINDS {
        let selected: Vec<&Package> = packages
            .iter()
            .copied()
            .filter(|p| p.kind == kind)
            .collect();
        let Some(name) = ecosystem(kind).filter(|_| !selected.is_empty()) else {
            continue;
        };
        let found = osv::scan(http, name, &selected, &mut report.warnings)?;
        report.findings.extend(found);
    }
    Ok(())
}
