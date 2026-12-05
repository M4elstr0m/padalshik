use super::{finding::Finding, http::Http, vercmp};
use crate::model::{Package, PackageKind};
use serde_json::Value;
use std::{cmp::Ordering, collections::HashMap};

const TRACKER: &str = "https://security.archlinux.org/issues/all.json";

pub fn scan(http: &Http, packages: &[&Package]) -> Result<Vec<Finding>, String> {
    let issues = http.get(TRACKER)?;
    let issues = issues
        .as_array()
        .ok_or("Arch tracker returned an unexpected response")?;
    Ok(match_issues(issues, packages))
}

fn match_issues(issues: &[Value], packages: &[&Package]) -> Vec<Finding> {
    let installed: HashMap<&str, &str> = packages
        .iter()
        .filter(|p| p.kind == PackageKind::Pacman)
        .map(|p| (p.name.as_str(), p.version.as_str()))
        .collect();
    let mut findings = Vec::new();
    for issue in issues
        .iter()
        .filter(|issue| issue["status"] != "Not affected")
    {
        let fixed = issue["fixed"].as_str();
        for name in strings(&issue["packages"]) {
            let Some(version) = installed.get(name) else {
                continue;
            };
            let vulnerable = match fixed {
                Some(fixed) => vercmp::compare(version, fixed) == Ordering::Less,
                None => issue["status"] == "Vulnerable" || issue["status"] == "Unknown",
            };
            if !vulnerable {
                continue;
            }
            findings.extend(strings(&issue["issues"]).map(|cve| Finding {
                cve: cve.to_owned(),
                package: name.to_owned(),
                installed: (*version).to_owned(),
                fixed: fixed.map(str::to_owned),
                advisory: issue["name"].as_str().unwrap_or_default().to_owned(),
                summary: issue["type"].as_str().unwrap_or_default().to_owned(),
                ..Finding::default()
            }));
        }
    }
    findings
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}
