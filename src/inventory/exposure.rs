use super::{Host, nix};
use crate::model::{Exposed, Inventory, PackageKind};
use std::collections::{BTreeMap, BTreeSet};

const BATCH: usize = 200;

type Maps = BTreeMap<u32, BTreeSet<String>>;

pub fn collect(host: &Host, inventory: &mut Inventory) {
    let maps = parse_maps(&host.process_maps());
    if maps.is_empty() {
        let note = "running processes could not be read: exposure unknown";
        return inventory.warnings.push(note.to_owned());
    }
    let listening = match host.run("ss", &["-H", "-lntup"]) {
        Ok(text) => parse_listeners(&text),
        Err(_) => {
            let note = "`ss` is missing: network exposure unknown";
            inventory.warnings.push(note.to_owned());
            BTreeSet::new()
        }
    };
    if host.run("id", &["-u"]).is_ok_and(|uid| uid.trim() != "0") {
        let note = "not root: exposure only reflects this user's processes";
        inventory.warnings.push(note.to_owned());
    }
    let paths = |wanted: &dyn Fn(&u32) -> bool| -> Vec<String> {
        let selected = maps.iter().filter(|(pid, _)| wanted(pid));
        let unique: BTreeSet<&String> = selected.flat_map(|(_, paths)| paths).collect();
        unique.into_iter().cloned().collect()
    };
    let kind = inventory.packages.first().map(|p| p.kind);
    let running = owners(host, kind, &paths(&|_| true));
    let network = owners(host, kind, &paths(&|pid| listening.contains(pid)));
    let sources = |names: BTreeSet<String>| {
        let matching = inventory
            .packages
            .iter()
            .filter(|p| names.contains(&p.name));
        matching.map(|p| p.source_name.clone()).collect()
    };
    inventory.exposed = Some(Exposed {
        running: sources(running),
        network: sources(network),
    });
}

fn parse_maps(text: &str) -> Maps {
    let mut maps = Maps::new();
    for line in text.lines() {
        let Some((file, entry)) = line.split_once(':') else {
            continue;
        };
        let pid = file.split('/').nth(2).and_then(|pid| pid.parse().ok());
        let mut fields = entry.split_whitespace().skip(1);
        let executable = fields.next().is_some_and(|mode| mode.contains('x'));
        let path = fields.nth(3).filter(|path| path.starts_with('/'));
        if let (Some(pid), true, Some(path)) = (pid, executable, path) {
            maps.entry(pid).or_default().insert(path.to_owned());
        }
    }
    maps
}

fn parse_listeners(text: &str) -> BTreeSet<u32> {
    text.lines()
        .filter(|line| {
            let address = line.split_whitespace().nth(4).unwrap_or_default();
            !address.starts_with("127.") && !address.starts_with("[::1]")
        })
        .flat_map(|line| line.split("pid=").skip(1))
        .filter_map(|rest| rest.split([',', ')']).next()?.parse().ok())
        .collect()
}

fn owners(host: &Host, kind: Option<PackageKind>, paths: &[String]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for batch in paths.chunks(BATCH) {
        let mut arguments: Vec<&str> = batch.iter().map(String::as_str).collect();
        let (program, flags): (&str, &[&str]) = match kind {
            Some(PackageKind::Dpkg) => {
                let unmerged = batch.iter().filter_map(|p| p.strip_prefix("/usr"));
                arguments.extend(unmerged);
                ("dpkg", &["-S"])
            }
            Some(PackageKind::Pacman | PackageKind::Aur) => ("pacman", &["-Qoq"]),
            Some(PackageKind::Rpm) => ("rpm", &["-qf", "--qf", "%{NAME}\\n"]),
            Some(PackageKind::Nix) => {
                found.extend(batch.iter().filter_map(|p| nix::package_name(p)));
                continue;
            }
            _ => break,
        };
        let arguments: Vec<&str> = flags.iter().copied().chain(arguments).collect();
        let output = host.output(program, &arguments);
        let names = output.lines().filter_map(|line| line.split(':').next());
        found.extend(names.map(str::to_owned));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_executable_mappings_and_public_listeners() {
        let maps = parse_maps(
            "/proc/7/maps:7f-80 r-xp 0000 08:01 12 /usr/lib/libc.so.6\n\
             /proc/7/maps:7f-80 r--p 0000 08:01 13 /usr/share/data\n",
        );
        assert_eq!(maps[&7].len(), 1);
        let listeners = parse_listeners(
            "tcp LISTEN 0 128 0.0.0.0:22 0.0.0.0:* users:((\"sshd\",pid=7,fd=3))\n\
             tcp LISTEN 0 128 127.0.0.1:5432 0.0.0.0:* users:((\"pg\",pid=9,fd=3))\n",
        );
        assert_eq!(listeners, BTreeSet::from([7]));
    }
}
