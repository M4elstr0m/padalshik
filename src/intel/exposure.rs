use super::finding::{Exposure, Finding};
use crate::model::Inventory;

pub fn annotate(inventory: &Inventory, findings: &mut [Finding]) {
    let Some(exposed) = &inventory.exposed else {
        return;
    };
    let system = |name: &str| inventory.packages.iter().find(|p| p.source_name == name);
    for finding in findings {
        let Some(package) = system(&finding.package) else {
            continue;
        };
        let name = &package.source_name;
        let release = finding.installed.rsplit(':').next().unwrap_or_default();
        finding.exposure = if name.starts_with("linux") {
            if inventory.os.kernel.starts_with(release) {
                Exposure::Running
            } else {
                Exposure::Unknown
            }
        } else if exposed.network.contains(name) {
            Exposure::Network
        } else if exposed.running.contains(name) {
            Exposure::Running
        } else {
            Exposure::Idle
        };
    }
}
