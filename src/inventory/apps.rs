use super::run::command;
use crate::model::{Package, PackageKind};
use std::{collections::HashMap, path::Path};

pub fn collect(packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    if Path::new("/var/lib/pacman/local").exists() {
        match command("pacman", &["-Qmq"]) {
            Ok(text) => mark_foreign(packages, &text),
            Err(error) if error.ends_with(" 1") => {}
            Err(error) => warnings.push(format!("foreign packages: {error}")),
        }
        match command("pacman", &["-Qi"]) {
            Ok(text) => add_homepages(packages, &text),
            Err(error) => warnings.push(format!("package homepages: {error}")),
        }
    }
    if Path::new("/var/lib/flatpak").exists() {
        let args = ["list", "--app", "--columns=application,version"];
        match command("flatpak", &args) {
            Ok(text) => packages.extend(parse_columns(PackageKind::Flatpak, &text)),
            Err(error) => warnings.push(error),
        }
    }
    if Path::new("/var/lib/snapd/snaps").exists() {
        match command("snap", &["list"]) {
            Ok(text) => {
                let rows = text.lines().skip(1).collect::<Vec<_>>().join("\n");
                packages.extend(parse_columns(PackageKind::Snap, &rows));
            }
            Err(error) => warnings.push(error),
        }
    }
}

fn mark_foreign(packages: &mut [Package], names: &str) {
    for package in packages {
        if package.kind == PackageKind::Pacman && names.lines().any(|n| n == package.name) {
            package.kind = PackageKind::Aur;
        }
    }
}

fn add_homepages(packages: &mut [Package], info: &str) {
    let mut urls = HashMap::new();
    let mut name = "";
    for (key, value) in info.lines().filter_map(|line| line.split_once(':')) {
        match key.trim() {
            "Name" => name = value.trim(),
            "URL" => drop(urls.insert(name, value.trim())),
            _ => {}
        }
    }
    for package in packages {
        if let Some(url) = urls.get(package.name.as_str()) {
            package.vendor = Some((*url).to_owned());
        }
    }
}

fn parse_columns(kind: PackageKind, text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            Some(Package::new(kind, fields.next()?, fields.next()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_aur_packages_and_reads_homepages() {
        let mut packages = vec![Package::new(PackageKind::Pacman, "spotify", "1.2-1")];
        mark_foreign(&mut packages, "spotify\n");
        add_homepages(&mut packages, "Name : spotify\nURL : https://spotify.com\n");
        assert_eq!(packages[0].kind, PackageKind::Aur);
        assert_eq!(packages[0].vendor.as_deref(), Some("https://spotify.com"));
    }
}
