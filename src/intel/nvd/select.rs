use super::entry::Entry;
use std::collections::{BTreeSet, HashSet};

pub fn affecting<'a>(
    entries: &'a [Entry],
    vendors: &BTreeSet<&str>,
    installed: &str,
) -> Vec<&'a Entry> {
    let own = || {
        entries
            .iter()
            .filter(|e| vendors.contains(e.vendor.as_str()))
    };
    let versioned: HashSet<&str> = own()
        .filter(|e| !e.lacks_usable_bounds(installed))
        .map(|e| e.cve.as_str())
        .collect();
    own()
        .filter(|e| e.affects(installed))
        .filter(|e| !e.lacks_usable_bounds(installed) || !versioned.contains(e.cve.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ranges_override_rangeless_duplicates() {
        let rangeless = Entry {
            cve: "CVE-1".to_owned(),
            vendor: "v".to_owned(),
            ..Entry::default()
        };
        let ranged = Entry {
            to: Some("2.0".to_owned()),
            ..rangeless.clone()
        };
        let entries = [rangeless, ranged];
        let vendors = BTreeSet::from(["v"]);
        assert!(affecting(&entries, &vendors, "3.0").is_empty());
        assert!(!affecting(&entries, &vendors, "1.0").is_empty());
    }
}
