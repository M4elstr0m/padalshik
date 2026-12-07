use super::{
    arch, ecosystem, ecosystem::Source, finding::Finding, finding::Patch, http::Http,
    http::parallel_map, nvd::Cleared, osv, record,
};
use crate::model::{Os, Package};
use std::collections::{HashMap, HashSet};

const RECORDS: &str = "https://api.osv.dev/v1/vulns";

#[derive(Default)]
pub struct Advisories {
    pub open: Vec<Finding>,
    patched: HashSet<(String, String)>,
    ecosystem: Option<String>,
}

pub fn collect(
    http: &Http,
    os: &Os,
    packages: &[&Package],
    warnings: &mut Vec<String>,
) -> Result<Advisories, String> {
    let mut advisories = Advisories::default();
    match ecosystem::source_for(os) {
        Some(Source::Osv { ecosystem, kind }) => {
            let own: Vec<Package> = packages
                .iter()
                .filter(|p| p.kind == kind)
                .map(|p| match os.id.as_str() {
                    "almalinux" => Package::new(p.kind, &p.name, &p.version),
                    _ => (*p).clone(),
                })
                .collect();
            let own: Vec<&Package> = own.iter().collect();
            advisories.open = osv::scan(http, &ecosystem, &own, warnings)?;
            advisories.ecosystem = Some(ecosystem);
        }
        Some(Source::ArchTracker) => {
            let matched = arch::scan(http, packages)?;
            advisories.open = matched.open;
            advisories.patched = matched.patched;
        }
        None => {
            let note = "No distribution data here: fixes backported by the vendor cannot \
                        be recognised";
            warnings.push(note.to_owned());
        }
    }
    Ok(advisories)
}

pub fn merge(http: &Http, findings: &mut Vec<Finding>, advisories: Advisories, cleared: &Cleared) {
    let mut open: HashMap<(String, String), Finding> = advisories
        .open
        .into_iter()
        .map(|f| ((f.cve.clone(), f.package.clone()), f))
        .collect();
    let mut unknown = Vec::new();
    for (index, finding) in findings.iter_mut().enumerate() {
        let key = (finding.cve.clone(), finding.package.clone());
        if let Some(confirmed) = open.remove(&key) {
            finding.patch = Patch::Open;
            finding.fixed = confirmed.fixed;
            finding.cvss = finding.cvss.or(confirmed.cvss);
        } else if advisories.patched.contains(&key) {
            finding.patch = Patch::Patched;
        } else {
            unknown.push((index, key));
        }
    }
    if let Some(ecosystem) = advisories.ecosystem {
        let prefix = ecosystem.split([':', ' ']).next().unwrap_or_default();
        let prefix = prefix.to_uppercase();
        let looked_up = parallel_map(unknown, |(index, (cve, package))| {
            let record = http.find(&format!("{RECORDS}/{prefix}-{cve}"));
            let fixed = record.and_then(|r| record::fixed_version(&r, &ecosystem, &package));
            (index, fixed)
        });
        for (index, fixed) in looked_up {
            if let Some(fixed) = fixed {
                findings[index].patch = Patch::Patched;
                findings[index].fixed = Some(fixed);
            }
        }
    }
    findings.extend(open.into_values().map(|mut finding| {
        finding.patch = Patch::Open;
        // A distribution advisory with no fix for a version NVD bounds out
        // is a tracker entry nobody closed (Arch's AVG-2765, openssl 4.x).
        if finding.fixed.is_none() {
            let key = (finding.cve.clone(), finding.package.clone());
            finding.ruled_out = cleared.get(&key).cloned();
        }
        finding
    }));
}
