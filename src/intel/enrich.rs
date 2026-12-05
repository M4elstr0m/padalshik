use super::{finding::Finding, http::Http, http::parallel_map, record};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

const KEV: &str =
    "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json";
const EPSS: &str = "https://api.first.org/data/v1/epss";
const OSV_RECORD: &str = "https://api.osv.dev/v1/vulns";
const EPSS_BATCH: usize = 100;

pub fn enrich(http: &Http, findings: &mut [Finding], warnings: &mut Vec<String>) {
    if findings.is_empty() {
        return;
    }
    match http.get(KEV) {
        Ok(catalog) => mark_exploited(findings, &catalog),
        Err(error) => warnings.push(format!("KEV flags are missing: {error}")),
    }
    add_epss(http, findings, warnings);
    add_missing_scores(http, findings);
}

fn mark_exploited(findings: &mut [Finding], catalog: &Value) {
    let known: HashSet<&str> = catalog["vulnerabilities"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["cveID"].as_str())
        .collect();
    for finding in findings {
        finding.kev = known.contains(finding.cve.as_str());
    }
}

fn cves<'a>(findings: impl Iterator<Item = &'a Finding>) -> Vec<String> {
    let unique: BTreeSet<&str> = findings
        .map(|f| f.cve.as_str())
        .filter(|cve| cve.starts_with("CVE-"))
        .collect();
    unique.into_iter().map(str::to_owned).collect()
}

fn add_epss(http: &Http, findings: &mut [Finding], warnings: &mut Vec<String>) {
    let mut scores: HashMap<String, f64> = HashMap::new();
    for batch in cves(findings.iter()).chunks(EPSS_BATCH) {
        match http.get(&format!("{EPSS}?cve={}", batch.join(","))) {
            Ok(response) => {
                let rows = response["data"].as_array().into_iter().flatten();
                scores.extend(rows.filter_map(|row| {
                    let score = row["epss"].as_str()?.parse().ok()?;
                    Some((row["cve"].as_str()?.to_owned(), score))
                }));
            }
            Err(error) => return warnings.push(format!("EPSS scores are incomplete: {error}")),
        }
    }
    for finding in findings {
        finding.epss = scores.get(&finding.cve).copied();
    }
}

fn add_missing_scores(http: &Http, findings: &mut [Finding]) {
    let unscored = cves(findings.iter().filter(|f| f.cvss.is_none()));
    let scores: HashMap<String, f64> = parallel_map(unscored, |cve| {
        let found = http.get(&format!("{OSV_RECORD}/{cve}")).ok();
        found.and_then(|r| Some((cve, record::cvss_score(&r)?)))
    })
    .into_iter()
    .flatten()
    .collect();
    for finding in findings {
        finding.cvss = finding.cvss.or_else(|| scores.get(&finding.cve).copied());
    }
}
