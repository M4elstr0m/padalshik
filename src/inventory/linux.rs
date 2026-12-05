use super::{Host, apps, linux_packages};
use crate::model::{Inventory, Os, User};

pub fn collect(host: &Host, inventory: &mut Inventory) {
    match host
        .read("/etc/os-release")
        .or_else(|_| host.read("/usr/lib/os-release"))
    {
        Ok(text) => inventory.os = parse_os_release(&text),
        Err(_) if host.exists("/nix/store") => {
            inventory.os.id = "nix".to_owned();
            inventory.os.name = "Nix system without os-release".to_owned();
        }
        Err(error) => inventory.warnings.push(format!("os-release: {error}")),
    }
    inventory.os.kernel = host
        .read("/proc/sys/kernel/osrelease")
        .map(|text| text.trim().to_owned())
        .unwrap_or_default();
    linux_packages::collect(host, &mut inventory.packages, &mut inventory.warnings);
    apps::collect(host, &mut inventory.packages, &mut inventory.warnings);
    match host.read("/etc/passwd") {
        Ok(passwd) => {
            let groups = host.read("/etc/group").unwrap_or_default();
            inventory.users = parse_users(&passwd, &groups);
        }
        Err(error) => inventory.warnings.push(format!("users: {error}")),
    }
    match services(host) {
        Ok(services) => inventory.services = services,
        Err(_) => {
            let note = "services not listed: neither systemd nor OpenRC answered";
            inventory.warnings.push(note.to_owned());
        }
    }
}

fn parse_os_release(text: &str) -> Os {
    let field = |key: &str| {
        text.lines()
            .filter_map(|line| line.split_once('='))
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.trim_matches(['"', '\'']).to_owned())
            .unwrap_or_default()
    };
    Os {
        id: field("ID"),
        id_like: field("ID_LIKE")
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
        version: field("VERSION_ID"),
        name: field("PRETTY_NAME"),
        ..Os::default()
    }
}

fn parse_users(passwd: &str, groups: &str) -> Vec<User> {
    let admins: Vec<&str> = groups
        .lines()
        .filter(|line| {
            ["sudo:", "wheel:", "admin:"]
                .iter()
                .any(|g| line.starts_with(g))
        })
        .filter_map(|line| line.rsplit(':').next())
        .flat_map(|members| members.split(','))
        .collect();
    passwd
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(':').collect();
            let [name, _, uid, _, _, _, shell] = fields[..] else {
                return None;
            };
            let uid = uid.parse().ok();
            Some(User {
                name: name.to_owned(),
                uid,
                shell: Some(shell.to_owned()),
                admin: uid == Some(0) || admins.contains(&name),
            })
        })
        .collect()
}

fn services(host: &Host) -> Result<Vec<String>, String> {
    let args = [
        "list-units",
        "--type=service",
        "--state=running",
        "--no-legend",
        "--plain",
    ];
    host.run("systemctl", &args)
        .or_else(|_| host.run("rc-status", &["--servicelist"]))
        .map(|text| {
            text.lines()
                .filter_map(|line| line.split_whitespace().next())
                .map(str::to_owned)
                .collect()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_os_release_fields() {
        let os = parse_os_release("ID=raspbian\nID_LIKE=debian\nVERSION_ID=\"12\"\n");
        assert_eq!((os.id.as_str(), os.version.as_str()), ("raspbian", "12"));
        assert_eq!(os.id_like, ["debian"]);
    }

    #[test]
    fn marks_root_and_sudo_members_as_admin() {
        let passwd = "root:x:0:0::/root:/bin/sh\nbob:x:1000:1000::/home/bob:/bin/sh\neve:x:1001:1001::/:/x\n";
        let users = parse_users(passwd, "sudo:x:27:bob\n");
        let admins: Vec<bool> = users.iter().map(|user| user.admin).collect();
        assert_eq!(admins, [true, true, false]);
    }
}
