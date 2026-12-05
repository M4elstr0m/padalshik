use super::finding::{Reason, Report};
use crate::model::{Inventory, PackageKind};
use std::collections::HashSet;

pub fn settle(inventory: &Inventory, report: &mut Report) {
    let key = |name: &str| name.replace(['_', '.'], "-").to_lowercase();
    let pypi: HashSet<String> = inventory
        .packages
        .iter()
        .filter(|p| p.kind == PackageKind::Pypi)
        .map(|p| key(&p.name))
        .collect();
    let (silent, unchecked): (Vec<_>, Vec<_>) = std::mem::take(&mut report.unmatched)
        .into_iter()
        .partition(|missed| missed.reason == Reason::Unrecorded);
    report.unmatched = unchecked;
    report.no_record = silent
        .into_iter()
        .map(|missed| missed.item)
        .filter(|item| {
            let name = item.split(' ').next().unwrap_or_default();
            let covered = name.strip_prefix("python-").map(key);
            !covered.is_some_and(|name| pypi.contains(&name))
        })
        .collect();
    report.checked_packages = inventory
        .packages
        .len()
        .saturating_sub(report.unmatched.len() + report.no_record.len());
}
