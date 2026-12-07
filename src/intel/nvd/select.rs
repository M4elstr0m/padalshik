use super::entry::Entry;
use std::collections::{BTreeMap, BTreeSet, HashSet};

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

/// CVEs whose every record for this vendor ends at a fix version
/// (`versionEndExcluding`) that `installed` has passed. A `through` bound or
/// an exact version only says what was reported, often while still unfixed,
/// so it never clears anything.
pub fn excluding<'a>(
    entries: &'a [Entry],
    vendors: &BTreeSet<&str>,
    installed: &str,
) -> BTreeMap<&'a str, Vec<&'a Entry>> {
    let mut by_cve: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for entry in entries
        .iter()
        .filter(|e| vendors.contains(e.vendor.as_str()))
    {
        by_cve.entry(entry.cve.as_str()).or_default().push(entry);
    }
    let fixed_before = |e: &Entry| e.exact.is_none() && e.to.is_some() && !e.through;
    by_cve.retain(|_, own| {
        own.iter()
            .all(|e| fixed_before(e) && !e.lacks_usable_bounds(installed) && !e.affects(installed))
    });
    by_cve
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

    #[test]
    fn excludes_only_cves_whose_every_range_misses_the_version() {
        let range = |cve: &str, to: &str| Entry {
            cve: cve.to_owned(),
            vendor: "openssl".to_owned(),
            to: Some(to.to_owned()),
            ..Entry::default()
        };
        let entries = [
            range("CVE-1", "3.0.4"),
            range("CVE-2", "9.0"),
            Entry {
                to: None,
                ..range("CVE-3", "")
            },
        ];
        let vendors = BTreeSet::from(["openssl"]);
        let excluded = excluding(&entries, &vendors, "4.1.1");
        assert_eq!(excluded.keys().copied().collect::<Vec<_>>(), ["CVE-1"]);
        assert_eq!(excluded["CVE-1"][0].describe(), "before 3.0.4");
    }
}
