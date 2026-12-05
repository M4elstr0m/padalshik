use super::Host;
use crate::model::{Inventory, Package, PackageKind, User};

const UNINSTALL_KEYS: [&str; 3] = [
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
];

pub fn collect(host: &Host, inventory: &mut Inventory) {
    inventory.os.id = "windows".to_owned();
    inventory.os.name = "Windows".to_owned();
    let warnings = &mut inventory.warnings;
    let mut read = |program: &str, args: &[&str]| {
        host.run(program, args)
            .map_err(|error| warnings.push(error))
            .unwrap_or_default()
    };
    inventory.os.version = parse_ver(&read("cmd", &["/c", "ver"]));
    inventory.os.kernel = inventory.os.version.clone();
    for key in UNINSTALL_KEYS {
        let output = read("reg", &["query", key, "/s"]);
        inventory.packages.extend(parse_uninstall(&output));
    }
    inventory.packages.push(Package::new(
        PackageKind::OperatingSystem,
        "windows",
        &inventory.os.version,
    ));
    inventory.services = read("sc", &["query"])
        .lines()
        .filter_map(|line| line.strip_prefix("SERVICE_NAME:"))
        .map(|name| name.trim().to_owned())
        .collect();
    // `net user` often exits 1 ("completed with one or more errors") even when
    // it printed the full user table, so its output is read regardless of that.
    inventory.users = parse_net_user(&host.output("net", &["user"]));
}

fn parse_ver(text: &str) -> String {
    text.split(['[', ']'])
        .nth(1)
        .and_then(|inner| inner.split_whitespace().last())
        .unwrap_or_default()
        .to_owned()
}

fn parse_uninstall(text: &str) -> Vec<Package> {
    text.replace('\r', "")
        .split("\nHKEY_")
        .filter_map(|block| {
            let value = |key: &str| {
                block.lines().find_map(|line| {
                    let rest = line.trim_start().strip_prefix(key)?;
                    let (_, data) = rest.trim_start().split_once("REG_SZ")?;
                    Some(data.trim().to_owned())
                })
            };
            let name = value("DisplayName ")?;
            let version = value("DisplayVersion ")?;
            Some(Package {
                vendor: value("Publisher "),
                ..Package::new(PackageKind::WindowsApp, &name, &version)
            })
        })
        .collect()
}

fn parse_net_user(text: &str) -> Vec<User> {
    let mut table: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.starts_with("---"))
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .collect();
    table.pop();
    table
        .iter()
        .flat_map(|line| line.split("  "))
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| User {
            name: name.to_owned(),
            uid: None,
            shell: None,
            admin: false,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_localized_ver_output() {
        let text = "\r\nMicrosoft Windows [version 10.0.19045.3803]\r\n";
        assert_eq!(parse_ver(text), "10.0.19045.3803");
    }

    #[test]
    fn reads_registry_uninstall_entries() {
        let text = "\r\nHKEY_LOCAL_MACHINE\\a\r\n    DisplayName    REG_SZ    7-Zip 19.00\r\n    DisplayVersion    REG_SZ    19.00\r\n\r\nHKEY_LOCAL_MACHINE\\b\r\n    DisplayName    REG_SZ    NoVersion\r\n";
        let apps = parse_uninstall(text);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].name, "7-Zip 19.00");
    }

    #[test]
    fn reads_net_user_columns() {
        let text = "Accounts\n\n-------\nAdmin      Guest\nJohn Doe\nDone.\n";
        let names: Vec<String> = parse_net_user(text).into_iter().map(|u| u.name).collect();
        assert_eq!(names, ["Admin", "Guest", "John Doe"]);
    }
}
