use super::{entry::Entry, matching::Found};
use crate::{intel::finding::Confidence, intel::finding::Finding, model::Package};
use std::collections::HashMap;

pub fn match_build(
    index: &HashMap<String, Vec<Entry>>,
    system: &Package,
    found: &mut Found,
) -> bool {
    let Some(branch) = branch(&system.version) else {
        return false;
    };
    let mut known = false;
    let windows = index
        .iter()
        .filter(|(product, _)| product.starts_with("windows_"));
    for (product, entries) in windows {
        let same_branch = entries.iter().filter(|entry| {
            let end = entry.to.as_deref().and_then(self::branch);
            entry.vendor == "microsoft" && end == Some(branch)
        });
        for entry in same_branch {
            known = true;
            if !entry.affects(&system.version) {
                continue;
            }
            let key = (
                entry.cve.clone(),
                "windows".to_owned(),
                system.version.clone(),
            );
            found.entry(key).or_insert_with(|| Finding {
                cve: entry.cve.clone(),
                package: "windows".to_owned(),
                installed: system.version.clone(),
                fixed: entry.fixed(),
                advisory: format!("NVD {product}"),
                confidence: Confidence::Vendor,
                ..Finding::default()
            });
        }
    }
    known
}

fn branch(version: &str) -> Option<&str> {
    let (end, _) = version.match_indices('.').nth(2)?;
    Some(&version[..end])
}
