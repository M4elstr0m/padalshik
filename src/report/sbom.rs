use super::severity::Severity;
use crate::intel::finding::{Finding, Patch, Report};
use crate::model::{Inventory, Package, PackageKind};
use serde_json::{Value, json};

/// A CycloneDX 1.6 BOM: every installed package as a component, every
/// finding as a vulnerability with a VEX `analysis` block. `bom-ref` is
/// keyed by `source_name@version` so it lines up with
/// `Finding::package`/`installed` even where the display name
/// (`Package::name`) and the source name differ (Debian).
pub fn cyclonedx(inventory: &Inventory, report: &Report) -> Value {
    json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "metadata": {
            "component": {
                "type": "operating-system",
                "name": inventory.os.name,
                "version": inventory.os.version,
            },
        },
        "components": inventory.packages.iter().map(component).collect::<Vec<_>>(),
        "vulnerabilities": report.findings.iter().map(vulnerability).collect::<Vec<_>>(),
    })
}

fn bom_ref(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

fn purl_type(kind: PackageKind) -> &'static str {
    match kind {
        PackageKind::Pypi => "pypi",
        PackageKind::Npm => "npm",
        PackageKind::Cargo => "cargo",
        PackageKind::Dpkg => "deb",
        PackageKind::Rpm => "rpm",
        PackageKind::Brew | PackageKind::MacApp => "brew",
        _ => "generic",
    }
}

fn encode(text: &str) -> String {
    text.replace('%', "%25").replace(' ', "%20")
}

fn component(package: &Package) -> Value {
    json!({
        "type": "library",
        "bom-ref": bom_ref(&package.source_name, &package.version),
        "name": package.name,
        "version": package.version,
        "purl": format!(
            "pkg:{}/{}@{}",
            purl_type(package.kind),
            encode(&package.source_name),
            encode(&package.version),
        ),
    })
}

fn method(vector: Option<&str>) -> &'static str {
    match vector {
        Some(vector) if vector.starts_with("CVSS:4") => "CVSSv4",
        Some(vector) if vector.starts_with("CVSS:3.1") => "CVSSv31",
        Some(vector) if vector.starts_with("CVSS:3") => "CVSSv3",
        Some(vector) if vector.contains("Au:") => "CVSSv2",
        _ => "other",
    }
}

fn severity(cvss: Option<f64>) -> &'static str {
    match Severity::of(cvss) {
        Severity::Critical => "critical",
        Severity::High => "high",
        Severity::Medium => "medium",
        Severity::Low => "low",
        Severity::Unscored => "unknown",
    }
}

/// VEX analysis state, from this host's own point of view: a fix existing
/// upstream does not change whether this installation is still exploitable.
fn analysis(finding: &Finding) -> Value {
    let (state, detail) = match finding {
        f if f.ruled_out.is_some() => ("not_affected", f.ruled_out.clone()),
        f if f.patch == Patch::Patched => (
            "resolved",
            Some("patched by the distribution, ahead of upstream's own version".to_owned()),
        ),
        f if f.all_versions => (
            "in_triage",
            Some("record gives no usable version bounds".to_owned()),
        ),
        f if f.confidence == crate::intel::finding::Confidence::NameOnly => (
            "in_triage",
            Some("matched by product name only, may be an unrelated product".to_owned()),
        ),
        _ => ("exploitable", None),
    };
    let mut analysis = json!({ "state": state });
    if let Some(detail) = detail {
        analysis["detail"] = Value::String(detail);
    }
    analysis
}

fn vulnerability(finding: &Finding) -> Value {
    let mut rating = json!({
        "source": {"name": "NVD"},
        "severity": severity(finding.cvss),
        "method": method(finding.vector.as_deref()),
    });
    if let Some(score) = finding.cvss {
        rating["score"] = json!(score);
    }
    if let Some(vector) = &finding.vector {
        rating["vector"] = json!(vector);
    }
    json!({
        "id": finding.cve,
        "description": finding.summary,
        "ratings": [rating],
        "affects": [{"ref": bom_ref(&finding.package, &finding.installed)}],
        "analysis": analysis(finding),
    })
}
