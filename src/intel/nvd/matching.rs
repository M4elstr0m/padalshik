use super::{
    dictionary, entry::Entry, identity::Dictionary, names, names::Candidate, platform::Platform,
    select::affecting, store, vendor, version,
};
use crate::{
    intel::finding::{Finding, Reason, Unmatched},
    model::{Package, PackageKind},
    progress::Progress,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io,
    path::Path,
};

type Index = HashMap<String, Vec<Entry>>;

pub struct Outcome {
    pub findings: Vec<Finding>,
    pub unmatched: Vec<Unmatched>,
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
    progress.phase("checking installed software against NVD", packages.len());
    for package in packages {
        progress.step();
        let known = if windows && package.kind == PackageKind::OperatingSystem {
            super::windows_os::match_build(&index, package, &mut found)
                .then_some(())
                .ok_or(Reason::Unrecorded)
        } else {
            match_package(&index, &dictionary, package, &mut found)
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
    found: &mut Found,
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
    let by_homepage = dictionary.by_homepage(package.vendor.as_deref());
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
        return Ok(());
    }
    if identified {
        Ok(())
    } else {
        Err(Reason::Unrecorded)
    }
}
