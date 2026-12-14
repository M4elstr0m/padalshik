use serde_json::Value;

pub fn cve_ids(record: &Value) -> Vec<String> {
    let mut ids: Vec<String> = ["upstream", "aliases", "related"]
        .iter()
        .filter_map(|key| record[*key].as_array())
        .flatten()
        .chain(std::iter::once(&record["id"]))
        .filter_map(Value::as_str)
        .filter(|id| id.starts_with("CVE-"))
        .map(str::to_owned)
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

pub fn cvss_score(record: &Value) -> Option<f64> {
    let severities = record["severity"].as_array()?;
    ["CVSS_V3", "CVSS_V4", "CVSS_V2"].iter().find_map(|kind| {
        let entry = severities.iter().find(|entry| entry["type"] == *kind)?;
        let vector: cvss::Cvss = entry["score"].as_str()?.parse().ok()?;
        Some(vector.score())
    })
}

pub fn vector(record: &Value) -> Option<String> {
    let severities = record["severity"].as_array()?;
    severities
        .iter()
        .find_map(|entry| entry["score"].as_str().filter(|text| text.contains("AV:")))
        .map(str::to_owned)
}

pub fn published(record: &Value) -> Option<String> {
    record["published"]
        .as_str()
        .map(|text| text.chars().take(10).collect())
}

pub fn weaknesses(record: &Value) -> String {
    let found = record["database_specific"]["cwe_ids"].as_array();
    let ids: Vec<&str> = found
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    ids.join(",")
}

pub fn fixed_version(record: &Value, ecosystem: &str, package: &str) -> Option<String> {
    record["affected"]
        .as_array()?
        .iter()
        .filter(|affected| {
            let target = &affected["package"];
            target["name"] == package
                && target["ecosystem"]
                    .as_str()
                    .is_some_and(|name| name.starts_with(ecosystem))
        })
        .filter_map(|affected| affected["ranges"].as_array())
        .flatten()
        .filter_map(|range| range["events"].as_array())
        .flatten()
        .find_map(|event| event["fixed"].as_str())
        .map(str::to_owned)
}

pub fn minor(record: &Value, ecosystem: &str, package: &str) -> bool {
    let urgencies: Vec<Option<&str>> = record["affected"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|affected| {
            let target = &affected["package"];
            target["name"] == package
                && target["ecosystem"]
                    .as_str()
                    .is_some_and(|name| name.starts_with(ecosystem))
        })
        .map(|affected| affected["ecosystem_specific"]["urgency"].as_str())
        .collect();
    !urgencies.is_empty()
        && urgencies
            .iter()
            .all(|urgency| *urgency == Some("unimportant"))
}

pub fn summary(record: &Value) -> String {
    let text = record["summary"]
        .as_str()
        .filter(|text| !text.is_empty())
        .or_else(|| record["details"].as_str())
        .unwrap_or_default();
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").chars().take(600).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_cves_score_and_fix() {
        let record = json!({
            "id": "DEBIAN-CVE-2023-5363",
            "upstream": ["CVE-2023-5363"],
            "severity": [{"type": "CVSS_V3", "score": "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:N/A:N"}],
            "affected": [{
                "package": {"name": "openssl", "ecosystem": "Debian:12"},
                "ranges": [{"events": [{"introduced": "0"}, {"fixed": "3.0.11-1~deb12u2"}]}]
            }]
        });
        assert_eq!(cve_ids(&record), ["CVE-2023-5363"]);
        assert_eq!(cvss_score(&record), Some(7.5));
        let fixed = fixed_version(&record, "Debian:12", "openssl");
        assert_eq!(fixed.as_deref(), Some("3.0.11-1~deb12u2"));
        assert_eq!(fixed_version(&record, "Debian:11", "openssl"), None);
    }

    #[test]
    fn only_an_unimportant_urgency_makes_a_record_minor() {
        let record = |urgency: &str| {
            json!({"affected": [{
                "package": {"name": "tar", "ecosystem": "Debian:13"},
                "ecosystem_specific": {"urgency": urgency}
            }]})
        };
        assert!(minor(&record("unimportant"), "Debian:13", "tar"));
        assert!(!minor(&record("medium"), "Debian:13", "tar"));
        assert!(!minor(&record("unimportant"), "Debian:12", "tar"));
        assert!(!minor(&json!({"affected": []}), "Debian:13", "tar"));
    }
}
