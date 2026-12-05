use super::{
    cpe,
    entry::Entry,
    feed::{AffectedData, Version},
};

pub fn entries(cve: &str, data: &AffectedData) -> Vec<(String, Entry)> {
    let mut targets: Vec<(String, String)> = data
        .cpes
        .iter()
        .filter_map(|text| cpe::parse(text))
        .filter(|c| cpe::tracked(&c.part, &c.vendor, &c.product))
        .map(|c| (c.vendor, c.product))
        .collect();
    if data.cpes.is_empty() {
        targets.push((key(&data.vendor), key(&data.product)));
    }
    targets.sort();
    targets.dedup();
    let ranges: Vec<Entry> = data.versions.iter().filter_map(range).collect();
    targets
        .iter()
        .filter(|(_, product)| !product.is_empty() && product != "n/a")
        .flat_map(|(vendor, product)| {
            ranges.iter().map(|range| {
                let entry = Entry {
                    cve: cve.to_owned(),
                    vendor: vendor.clone(),
                    ..range.clone()
                };
                (product.clone(), entry)
            })
        })
        .collect()
}

fn key(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    words.join("_").to_lowercase()
}

fn bound(text: &str) -> Option<String> {
    let text = text.trim();
    text.trim_start_matches('v')
        .starts_with(|c: char| c.is_ascii_digit())
        .then(|| text.to_owned())
        .filter(|t| t != "0" && !t.contains(' '))
}

fn range(version: &Version) -> Option<Entry> {
    if version.status != "affected" || version.version_type == "git" {
        return None;
    }
    let mut entry = Entry::default();
    let end = version
        .less_than
        .as_ref()
        .or(version.less_than_or_equal.as_ref());
    let text = version.version.trim();
    if let Some(end) = end {
        entry.from = bound(text);
        entry.to = bound(end);
        entry.through = version.less_than.is_none();
        (end == "*" || entry.to.is_some()).then_some(entry)
    } else if let Some(limit) = text.strip_prefix("<=") {
        entry.to = Some(bound(limit)?);
        entry.through = true;
        Some(entry)
    } else if let Some(limit) = text.strip_prefix('<') {
        entry.to = Some(bound(limit)?);
        Some(entry)
    } else {
        entry.exact = Some(bound(text)?);
        Some(entry)
    }
}
