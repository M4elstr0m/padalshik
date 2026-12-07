use super::{
    dictionary, entry::Entry, identity::Dictionary, names, names::Candidate, platform::Platform,
    select::affecting, select::excluding, store, vendor, version,
};
use crate::{
    intel::finding::{Confidence, Finding, Reason, Unmatched},
    model::{Package, PackageKind},
    progress::Progress,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io,
    path::Path,
};

type Index = HashMap<String, Vec<Entry>>;

pub type Cleared = HashMap<(String, String), String>;

pub struct Outcome {
    pub findings: Vec<Finding>,
    pub unmatched: Vec<Unmatched>,
    pub cleared: Cleared,
}

pub fn scan(
    directory: &Path,
    os: &str,
    packages: &[&Package],
    progress: &Progress,
) -> io::Result<Outcome> {
    store::check_schema(directory)?;
    let windows = packages
        .iter()
        .any(|p| p.kind == PackageKind::OperatingSystem && p.name == "windows");
    let mut wanted: HashSet<String> = packages
        .iter()
        .flat_map(|p| names::candidates(p))
        .map(|candidate| candidate.product)
        .collect();
    let claimed_by_name = wanted.clone();
    let homepages = packages
        .iter()
        .filter_map(|p| p.vendor.as_deref().and_then(dictionary::homepage))
        .collect();
    let dictionary = Dictionary::load(directory, &wanted, &homepages)?;
    for package in packages {
        let found = dictionary.by_homepage(package.vendor.as_deref());
        wanted.extend(found.into_iter().map(|(_, product)| product));
    }
    let platform = Platform::of_host(os);
    let index = load(directory, platform, |product| {
        wanted.contains(product) || (windows && product.starts_with("windows_"))
    })?;
    let mut found = BTreeMap::new();
    let mut unmatched = Vec::new();
    let mut cleared = Cleared::new();
    progress.phase("checking installed software against NVD", packages.len());
    for package in packages {
        progress.step();
        let known = if windows && package.kind == PackageKind::OperatingSystem {
            super::windows_os::match_build(&index, package, &mut found)
                .then_some(())
                .ok_or(Reason::Unrecorded)
        } else {
            match_package(
                &index,
                &dictionary,
                package,
                &claimed_by_name,
                &mut found,
                &mut cleared,
            )
        };
        if let Err(reason) = known {
            unmatched.push(Unmatched {
                item: format!("{} {}", package.name, package.version),
                reason,
            });
        }
    }
    let mut findings: Vec<Finding> = found.into_values().collect();
    super::details::describe(directory, &mut findings)?;
    Ok(Outcome {
        findings,
        unmatched,
        cleared,
    })
}

fn load(directory: &Path, platform: Platform, wanted: impl Fn(&str) -> bool) -> io::Result<Index> {
    let mut index = Index::new();
    for file in [Platform::Any.file(), platform.file()] {
        for line in store::lines(&directory.join(file))? {
            let line = line?;
            let Some((product, json)) = line.split_once('\t') else {
                continue;
            };
            if wanted(product) {
                let entry = serde_json::from_str(json)?;
                index.entry(product.to_owned()).or_default().push(entry);
            }
        }
    }
    Ok(index)
}

pub type Found = BTreeMap<(String, String, String), Finding>;

fn match_package(
    index: &Index,
    dictionary: &Dictionary,
    package: &Package,
    claimed_by_name: &HashSet<String>,
    found: &mut Found,
    cleared: &mut Cleared,
) -> Result<(), Reason> {
    let released = matches!(
        package.kind,
        PackageKind::Pacman | PackageKind::Aur | PackageKind::Rpm | PackageKind::Dpkg
    );
    let installed = version::upstream(&package.version, released);
    if !installed.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(Reason::NoComparableVersion);
    }
    let hint = package.vendor.as_deref().unwrap_or_default();
    let mut candidates = names::candidates(package);
    let own: HashSet<&str> = candidates.iter().map(|c| c.product.as_str()).collect();
    // A homepage shared with a sibling package (poppler / poppler-data, same
    // upstream site) must not hand that sibling's own product name to us: it
    // already names it directly, so only an unclaimed product may cross over.
    let by_homepage: Vec<(String, String)> = dictionary
        .by_homepage(package.vendor.as_deref())
        .into_iter()
        .filter(|(_, product)| own.contains(product.as_str()) || !claimed_by_name.contains(product))
        .collect();
    let mut identified = !by_homepage.is_empty();
    candidates.extend(by_homepage.into_iter().map(|(vendor, product)| Candidate {
        product,
        vendor: Some(vendor),
    }));
    for candidate in candidates {
        identified |= dictionary.names.contains(&candidate.product);
        let Some(entries) = index.get(&candidate.product) else {
            continue;
        };
        let Some((vendors, confidence)) = vendor::choose(&candidate, hint, entries) else {
            continue;
        };
        let affecting = affecting(entries, &vendors, &installed);
        for entry in affecting {
            let key = (
                entry.cve.clone(),
                candidate.product.clone(),
                installed.clone(),
            );
            let finding = found.entry(key).or_insert_with(|| Finding {
                cve: entry.cve.clone(),
                package: package.source_name.clone(),
                installed: package.version.clone(),
                advisory: format!("NVD {}", candidate.product),
                confidence,
                all_versions: entry.lacks_usable_bounds(&installed),
                ..Finding::default()
            });
            finding.fixed = finding.fixed.take().or_else(|| entry.fixed());
        }
        if confidence == Confidence::Vendor {
            for (cve, own) in excluding(entries, &vendors, &installed) {
                let ranges: Vec<String> = own.iter().map(|entry| entry.describe()).collect();
                let reason = format!(
                    "NVD lists {} {} as affected, not {installed}",
                    candidate.product,
                    ranges.join(", ")
                );
                cleared.insert((cve.to_owned(), package.source_name.clone()), reason);
            }
        }
        return Ok(());
    }
    if identified {
        Ok(())
    } else {
        Err(Reason::Unrecorded)
    }
}

#[cfg(test)]
mod tests {
    use super::super::identity::Dictionary;
    use super::*;

    fn package(name: &str, version: &str, homepage: &str) -> Package {
        let mut package = Package::new(PackageKind::Pacman, name, version);
        package.vendor = Some(homepage.to_owned());
        package
    }

    #[test]
    fn a_shared_homepage_does_not_hand_a_sibling_its_product() {
        let mut index = Index::new();
        index.insert(
            "poppler".to_owned(),
            vec![Entry {
                cve: "CVE-2021-30860".to_owned(),
                vendor: "freedesktop".to_owned(),
                to: Some("21.01.0".to_owned()),
                ..Entry::default()
            }],
        );
        let dictionary = Dictionary::stub("poppler.freedesktop.org", "freedesktop", "poppler");
        let claimed: HashSet<String> = ["poppler".to_owned()].into_iter().collect();
        let mut found = Found::new();
        let homepage = "https://poppler.freedesktop.org/";

        let poppler = package("poppler", "20.09.0", homepage);
        assert!(
            match_package(
                &index,
                &dictionary,
                &poppler,
                &claimed,
                &mut found,
                &mut Cleared::new()
            )
            .is_ok()
        );
        assert_eq!(found.len(), 1);

        let poppler_data = package("poppler-data", "0.4.12", homepage);
        let outcome = match_package(
            &index,
            &dictionary,
            &poppler_data,
            &claimed,
            &mut found,
            &mut Cleared::new(),
        );
        assert!(matches!(outcome, Err(Reason::Unrecorded)));
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn nvd_ranges_clear_a_corroborated_package_but_not_a_name_match() {
        let mut index = Index::new();
        let entry = Entry {
            cve: "CVE-2022-2068".to_owned(),
            vendor: "openssl".to_owned(),
            from: Some("3.0.0".to_owned()),
            to: Some("3.0.4".to_owned()),
            ..Entry::default()
        };
        index.insert("openssl".to_owned(), vec![entry]);
        let dictionary = Dictionary::default();
        let claimed = HashSet::new();
        let corroborated = package("openssl", "4.1.1-1", "https://www.openssl.org");
        let mut cleared = Cleared::new();
        match_package(
            &index,
            &dictionary,
            &corroborated,
            &claimed,
            &mut Found::new(),
            &mut cleared,
        )
        .unwrap();
        let reason = &cleared[&("CVE-2022-2068".to_owned(), "openssl".to_owned())];
        assert_eq!(
            reason,
            "NVD lists openssl from 3.0.0 before 3.0.4 as affected, not 4.1.1"
        );

        let mut elsewhere = index.clone();
        elsewhere.get_mut("openssl").unwrap()[0].vendor = "acme".to_owned();
        let unrelated = package("openssl", "4.1.1-1", "https://example.org");
        let mut cleared = Cleared::new();
        match_package(
            &elsewhere,
            &dictionary,
            &unrelated,
            &claimed,
            &mut Found::new(),
            &mut cleared,
        )
        .unwrap();
        assert!(cleared.is_empty());
    }
}
