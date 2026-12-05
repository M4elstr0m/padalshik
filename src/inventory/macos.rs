use super::Host;
use crate::model::{Inventory, Package, PackageKind, User};
use serde_json::Value;

pub fn collect(host: &Host, inventory: &mut Inventory) {
    inventory.os.id = "macos".to_owned();
    inventory.os.name = "macOS".to_owned();
    let warnings = &mut inventory.warnings;
    let mut read = |program: &str, args: &[&str]| {
        host.run(program, args)
            .map_err(|error| warnings.push(error))
            .unwrap_or_default()
    };
    inventory.os.version = read("sw_vers", &["-productVersion"]).trim().to_owned();
    inventory.os.kernel = read("uname", &["-r"]).trim().to_owned();
    let apps = read("system_profiler", &["-json", "SPApplicationsDataType"]);
    inventory.packages = parse_apps(&apps);
    inventory.packages.extend(
        read("brew", &["list", "--versions"])
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(name, version)| Package::new(PackageKind::Brew, name, version)),
    );
    inventory.packages.push(Package::new(
        PackageKind::OperatingSystem,
        "macos",
        &inventory.os.version,
    ));
    inventory.services = read("launchctl", &["list"])
        .lines()
        .skip(1)
        .filter(|line| !line.starts_with('-'))
        .filter_map(|line| line.split_whitespace().nth(2))
        .map(str::to_owned)
        .collect();
    inventory.users = read("dscl", &[".", "-list", "/Users", "UniqueID"])
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, uid)| User {
            name: name.to_owned(),
            uid: uid.trim().parse().ok(),
            shell: None,
            admin: uid.trim() == "0",
        })
        .collect();
}

fn parse_apps(json: &str) -> Vec<Package> {
    let root: Value = serde_json::from_str(json).unwrap_or_default();
    let apps = root["SPApplicationsDataType"].as_array();
    apps.into_iter()
        .flatten()
        .filter_map(|app| {
            let name = app["_name"].as_str()?;
            let version = app["version"].as_str()?;
            Some(Package::new(PackageKind::MacApp, name, version))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_versioned_applications() {
        let json =
            r#"{"SPApplicationsDataType":[{"_name":"Safari","version":"17.0"},{"_name":"x"}]}"#;
        let apps = parse_apps(json);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].name, "Safari");
    }
}
