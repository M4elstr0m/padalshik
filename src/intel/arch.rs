use super::{finding::Finding, http::Http, vercmp};
use crate::model::{Package, PackageKind};
use serde_json::Value;
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

const TRACKER: &str = "https://security.archlinux.org/issues/all.json";

#[derive(Default)]
pub struct Matched {
    pub open: Vec<Finding>,
    pub patched: HashSet<(String, String)>,
}

pub fn scan(http: &Http, packages: &[&Package]) -> Result<Matched, String> {
    let issues = http.get(TRACKER)?;
    let issues = issues
        .as_array()
        .ok_or("Arch tracker returned an unexpected response")?;
    Ok(match_issues(issues, packages))
}

fn match_issues(issues: &[Value], packages: &[&Package]) -> Matched {
    let installed: HashMap<&str, &Package> = packages
        .iter()
        .filter(|p| p.kind == PackageKind::Pacman)
        .map(|p| (p.name.as_str(), *p))
        .collect();
    let mut matched = Matched::default();
    for issue in issues
        .iter()
        .filter(|issue| issue["status"] != "Not affected")
    {
        let fixed = issue["fixed"].as_str();
        for name in strings(&issue["packages"]) {
            let Some(package) = installed.get(name) else {
                continue;
            };
            let vulnerable = match fixed {
                Some(fixed) => vercmp::compare(&package.version, fixed) == Ordering::Less,
                None => issue["status"] == "Vulnerable" || issue["status"] == "Unknown",
            };
            if !vulnerable {
                if fixed.is_some() {
                    let cves = strings(&issue["issues"]);
                    let source = &package.source_name;
                    matched
                        .patched
                        .extend(cves.map(|cve| (cve.to_owned(), source.clone())));
                }
                continue;
            }
            matched
                .open
                .extend(strings(&issue["issues"]).map(|cve| Finding {
                    cve: cve.to_owned(),
                    package: package.source_name.clone(),
                    installed: package.version.clone(),
                    fixed: fixed.map(str::to_owned),
                    advisory: issue["name"].as_str().unwrap_or_default().to_owned(),
                    summary: issue["type"].as_str().unwrap_or_default().to_owned(),
                    ..Finding::default()
                }));
        }
    }
    matched
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}
