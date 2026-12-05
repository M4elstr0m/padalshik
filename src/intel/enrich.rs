use super::{finding::Finding, http::Http, http::parallel_map, record};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

const KEV: &str =
    "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json";
const EUVD_KEV: &str = "https://euvdservices.enisa.europa.eu/api/kev/dump";
const EPSS: &str = "https://api.first.org/data/v1/epss";
const OSV_RECORD: &str = "https://api.osv.dev/v1/vulns";
const EPSS_BATCH: usize = 100;

pub fn enrich(http: &Http, findings: &mut [Finding], warnings: &mut Vec<String>) {
    if findings.is_empty() {
        return;
    }
    let mut exploited = HashSet::new();
    for (url, list, key) in [(KEV, "/vulnerabilities", "cveID"), (EUVD_KEV, "", "cveId")] {
        match http.get(url) {
            Ok(catalog) => {
                let entries = catalog.pointer(list).and_then(Value::as_array);
                let ids = entries.into_iter().flatten();
                exploited.extend(ids.filter_map(|entry| entry[key].as_str().map(str::to_owned)));
            }
            Err(error) => warnings.push(format!("exploited flags are incomplete: {error}")),
        }
    }
    for finding in findings.iter_mut() {
        finding.kev = exploited.contains(&finding.cve);
    }
    add_epss(http, findings, warnings);
    add_missing_scores(http, findings);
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
    let unscored = cves(findings.iter().filter(|f| f.vector.is_none()));
    let found: HashMap<String, (Option<f64>, Option<String>)> = parallel_map(unscored, |cve| {
        let record = http.find(&format!("{OSV_RECORD}/{cve}"))?;
        Some((cve, (record::cvss_score(&record), record::vector(&record))))
    })
    .into_iter()
    .flatten()
    .collect();
    for finding in findings {
        if let Some((score, vector)) = found.get(&finding.cve) {
            finding.cvss = finding.cvss.or(*score);
            finding.vector = finding.vector.take().or_else(|| vector.clone());
        }
    }
}
