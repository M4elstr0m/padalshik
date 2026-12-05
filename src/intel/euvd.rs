use super::{
    finding::{Confidence, Finding, Report},
    http::Http,
    nvd::compare_versions,
};
use crate::progress::Progress;
use serde_json::Value;
use std::{cmp::Ordering, thread, time::Duration};

const SEARCH: &str = "https://euvdservices.enisa.europa.eu/api/search?size=100&product=";
const MOST_LOOKUPS: usize = 40;
const PAUSE: Duration = Duration::from_millis(500);

pub fn second_opinion(http: &Http, report: &mut Report, progress: &Progress) {
    let items: Vec<(String, String)> = report
        .unmatched
        .iter()
        .filter_map(|missed| missed.item.split_once(' '))
        .map(|(name, version)| (name.to_owned(), version.to_owned()))
        .collect();
    let total = items.len();
    let asked_at_most = total.min(MOST_LOOKUPS);
    progress.phase("asking EUVD about unmatched items", asked_at_most);
    let mut asked = 0;
    for (name, version) in items.into_iter().take(MOST_LOOKUPS) {
        progress.step();
        let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        if !name.chars().all(plain) {
            continue;
        }
        let Some(response) = http.find(&format!("{SEARCH}{name}")) else {
            break;
        };
        report.findings.extend(matches(&response, &name, &version));
        asked += 1;
        thread::sleep(PAUSE);
    }
    if asked < total {
        let note = format!("EUVD second opinion covered {asked} of {total} unmatched items");
        report.warnings.push(note);
    }
}

fn matches(response: &Value, name: &str, installed: &str) -> Vec<Finding> {
    let upstream = installed.split(['-', '+']).next().unwrap_or(installed);
    let upstream = upstream.rsplit(':').next().unwrap_or(upstream);
    let records = response["items"].as_array().into_iter().flatten();
    records
        .filter(|record| {
            let products = record["enisaIdProduct"].as_array().into_iter().flatten();
            products.into_iter().any(|entry| {
                let product = entry["product"]["name"].as_str().unwrap_or_default();
                let range = entry["product_version"].as_str().unwrap_or_default();
                product.eq_ignore_ascii_case(name) && affects(range, upstream)
            })
        })
        .filter_map(|record| {
            let mut aliases = record["aliases"].as_str()?.split_whitespace();
            let cve = aliases.find(|alias| alias.starts_with("CVE-"))?;
            Some(Finding {
                cve: cve.to_owned(),
                package: name.to_owned(),
                installed: installed.to_owned(),
                cvss: record["baseScore"].as_f64().filter(|score| *score >= 0.0),
                vector: record["baseScoreVector"].as_str().map(str::to_owned),
                summary: record["description"]
                    .as_str()
                    .unwrap_or_default()
                    .chars()
                    .take(200)
                    .collect(),
                advisory: "EUVD".to_owned(),
                confidence: Confidence::NameOnly,
                ..Finding::default()
            })
        })
        .collect()
}

fn affects(range: &str, installed: &str) -> bool {
    let compare = |other: &str| compare_versions(installed, other.trim());
    if let Some(end) = range.strip_prefix('<') {
        let (inclusive, end) = end.strip_prefix('=').map_or((false, end), |e| (true, e));
        let order = compare(end);
        return order == Ordering::Less || (inclusive && order == Ordering::Equal);
    }
    if let Some((from, end)) = range.split_once(" <") {
        let (inclusive, end) = end.strip_prefix('=').map_or((false, end), |e| (true, e));
        let order = compare(end);
        let below = order == Ordering::Less || (inclusive && order == Ordering::Equal);
        return below && compare(from) != Ordering::Less;
    }
    range.starts_with(|c: char| c.is_ascii_digit()) && compare(range) == Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_euvd_version_ranges() {
        assert!(affects("<2.0", "1.9") && !affects("<2.0", "2.0"));
        assert!(affects("1.0 <=1.5", "1.5") && !affects("1.0 <1.5", "0.9"));
        assert!(!affects("all", "1.0"));
    }
}
