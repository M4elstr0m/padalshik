use crate::intel::finding::Report;
use crate::model::{Inventory, Package, PackageKind};
use serde_json::{Value, json};

/// A CycloneDX 1.6 BOM: every installed package as a component. `bom-ref`
/// is keyed by `source_name@version` so it lines up with
/// `Finding::package`/`installed` even where the display name
/// (`Package::name`) and the source name differ (Debian).
pub fn cyclonedx(inventory: &Inventory, _report: &Report) -> Value {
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
        "vulnerabilities": Vec::<Value>::new(),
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
