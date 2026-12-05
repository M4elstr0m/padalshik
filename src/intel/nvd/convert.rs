use super::{
    affected, cpe,
    entry::Entry,
    feed::{Configuration, Cve},
    platform::Platform,
};
use serde_json::Value;

const METRICS: [&str; 4] = [
    "cvssMetricV31",
    "cvssMetricV40",
    "cvssMetricV30",
    "cvssMetricV2",
];

pub fn entries(cve: &Cve) -> Vec<(String, Entry)> {
    if cve.vuln_status == "Rejected" {
        return Vec::new();
    }
    if cve.configurations.is_empty() {
        return cve
            .affected
            .iter()
            .flat_map(|source| &source.affected_data)
            .flat_map(|data| affected::entries(&cve.id, data))
            .collect();
    }
    cve.configurations
        .iter()
        .flat_map(|configuration| configured(&cve.id, configuration))
        .collect()
}

fn configured(cve: &str, configuration: &Configuration) -> Vec<(String, Entry)> {
    let matches = || configuration.nodes.iter().flat_map(|node| &node.cpe_match);
    let required = matches()
        .filter(|found| !found.vulnerable && configuration.operator == "AND")
        .filter_map(|found| cpe::parse(&found.criteria))
        .filter(|cpe| cpe.part == "o")
        .map(|cpe| match cpe.product.as_str() {
            "windows" => Platform::Windows,
            product => Platform::of_target(product),
        });
    let required = Platform::common(required);
    matches()
        .filter_map(|found| cpe::entry(cve, found))
        .map(|(product, mut entry)| {
            if entry.platform == Platform::Any && required != Platform::Other {
                entry.platform = required;
            }
            (product, entry)
        })
        .collect()
}

pub fn score(metrics: &Value) -> Option<f64> {
    METRICS
        .iter()
        .find_map(|key| metrics[*key][0]["cvssData"]["baseScore"].as_f64())
}

pub fn vector(metrics: &Value) -> Option<&str> {
    METRICS
        .iter()
        .find_map(|key| metrics[*key][0]["cvssData"]["vectorString"].as_str())
}

pub fn weaknesses(cve: &Cve) -> String {
    let all = cve.weaknesses.as_array().into_iter().flatten();
    let mut found: Vec<&str> = all
        .flat_map(|w| w["description"].as_array().into_iter().flatten())
        .filter_map(|d| d["value"].as_str())
        .filter(|value| value.starts_with("CWE-"))
        .collect();
    found.sort_unstable();
    found.dedup();
    found.join(",")
}

pub fn published(cve: &Cve) -> &str {
    cve.published.get(..10).unwrap_or_default()
}

pub fn summary(cve: &Cve) -> String {
    let english = cve.descriptions.iter().find(|d| d.lang == "en");
    let words: Vec<&str> = english
        .map(|d| d.value.split_whitespace().collect())
        .unwrap_or_default();
    words.join(" ").chars().take(600).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn uses_vendor_affected_data_without_nvd_configurations() {
        let cve: Cve = serde_json::from_value(json!({
            "id": "CVE-1",
            "affected": [{"affectedData": [{"vendor": "Mozilla", "product": "Firefox",
                "versions": [{"version": "0", "lessThan": "141", "status": "affected"}]}]}]
        }))
        .unwrap();
        let entries = entries(&cve);
        assert_eq!(entries[0].0, "firefox");
        assert!(entries[0].1.affects("140.0") && !entries[0].1.affects("141.0"));
    }

    #[test]
    fn reads_nvd_cpe_ranges() {
        let cve: Cve = serde_json::from_value(json!({
            "id": "CVE-2",
            "configurations": [{"nodes": [{"cpeMatch": [{"vulnerable": true,
                "criteria": "cpe:2.3:a:7-zip:7-zip:*:*:*:*:*:*:*:*",
                "versionEndExcluding": "22.0"}]}]}]
        }))
        .unwrap();
        let (product, entry) = entries(&cve).remove(0);
        assert_eq!(
            (product.as_str(), entry.vendor.as_str()),
            ("7-zip", "7-zip")
        );
        assert!(entry.affects("19.00"));
    }
}
