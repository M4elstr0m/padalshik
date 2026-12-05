use super::run::command;
use crate::model::{Package, PackageKind};
use std::{collections::HashMap, fs, path::Path};

pub fn collect(packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    if Path::new("/var/lib/pacman/local").exists() {
        match command("pacman", &["-Qmq"]) {
            Ok(text) => mark_foreign(packages, &text),
            Err(error) if error.ends_with(" 1") => {}
            Err(error) => warnings.push(format!("foreign packages: {error}")),
        }
        add_details(packages, &pacman_descriptions(warnings));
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

fn pacman_descriptions(warnings: &mut Vec<String>) -> Vec<String> {
    match fs::read_dir("/var/lib/pacman/local") {
        Ok(entries) => entries
            .flatten()
            .filter_map(|entry| fs::read_to_string(entry.path().join("desc")).ok())
            .collect(),
        Err(error) => {
            warnings.push(format!("package details: {error}"));
            Vec::new()
        }
    }
}

fn add_details(packages: &mut [Package], descriptions: &[String]) {
    let field = |text: &'_ str, key: &str| {
        let mut lines = text.lines().skip_while(|line| *line != key).skip(1);
        lines.next().map(str::to_owned)
    };
    let details: HashMap<String, (Option<String>, Option<String>)> = descriptions
        .iter()
        .filter_map(|text| {
            let name = field(text, "%NAME%")?;
            Some((name, (field(text, "%BASE%"), field(text, "%URL%"))))
        })
        .collect();
    for package in packages {
        if let Some((base, url)) = details.get(&package.name) {
            package.source_name = base.clone().unwrap_or_else(|| package.name.clone());
            package.vendor = url.clone();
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
    fn marks_aur_packages_and_reads_details() {
        let mut packages = vec![Package::new(PackageKind::Pacman, "spotify", "1.2-1")];
        mark_foreign(&mut packages, "spotify\n");
        let desc = "%NAME%\nspotify\n\n%BASE%\nspotify-base\n\n%URL%\nhttps://spotify.com\n";
        add_details(&mut packages, &[desc.to_owned()]);
        assert_eq!(packages[0].kind, PackageKind::Aur);
        assert_eq!(packages[0].source_name, "spotify-base");
        assert_eq!(packages[0].vendor.as_deref(), Some("https://spotify.com"));
    }
}
