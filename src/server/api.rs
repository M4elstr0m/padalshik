use crate::{
    intel::finding::{Finding, Report},
    report::{
        reach::Reach,
        severity::{Severity, is_weak},
    },
};
use serde_json::{Value, json};

/// Every finding, with the three derived fields the terminal report computes
/// per row (`reach`, `severity`, `weak`) added so the page never re-derives
/// them differently.
pub fn report_json(report: &Report) -> serde_json::Result<String> {
    let findings = report
        .findings
        .iter()
        .map(finding)
        .collect::<Result<Vec<_>, _>>()?;
    serde_json::to_string(&json!({
        "host": report.host,
        "checked_packages": report.checked_packages,
        "findings": findings,
        "unmatched": report.unmatched,
        "tracker_only": report.tracker_only,
        "no_record": report.no_record,
        "warnings": report.warnings,
    }))
}

fn finding(finding: &Finding) -> serde_json::Result<Value> {
    let mut value = serde_json::to_value(finding)?;
    value["reach"] = json!(Reach::of(finding.vector.as_deref()).label());
    value["severity"] = json!(Severity::of(finding.cvss).label().to_lowercase());
    value["weak"] = json!(is_weak(finding));
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_derived_fields() {
        let row = Finding {
            cve: "CVE-2021-44228".to_owned(),
            cvss: Some(10.0),
            vector: Some("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:C/C:H/I:H/A:H".to_owned()),
            ..Finding::default()
        };
        let value = finding(&row).unwrap();
        assert_eq!(value["reach"], "remote");
        assert_eq!(value["severity"], "critical");
        assert_eq!(value["weak"], false);
        assert_eq!(value["cve"], "CVE-2021-44228");
    }
}
