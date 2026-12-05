use super::language_roots::roots;
use crate::model::{Package, PackageKind};
use serde_json::Value;
use std::{collections::BTreeSet, fs, io, path::Path};

const MAX_DEPTH: usize = 12;

type Found = BTreeSet<(u8, String, String)>;

pub fn collect(packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    let mut found = Found::new();
    let roots = roots(warnings);
    for site in &roots.python {
        python(site, &mut found, warnings);
    }
    for modules in &roots.node {
        node(modules, &mut found, 0);
    }
    for manifest in &roots.cargo {
        if let Ok(text) = fs::read_to_string(manifest) {
            cargo(&text, &mut found);
        }
    }
    let kinds = [PackageKind::Pypi, PackageKind::Npm, PackageKind::Cargo];
    packages.extend(
        found
            .iter()
            .map(|(kind, name, version)| Package::new(kinds[usize::from(*kind)], name, version)),
    );
}

fn python(site: &Path, found: &mut Found, warnings: &mut Vec<String>) {
    let entries = match fs::read_dir(site) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(error) => return warnings.push(format!("{}: {error}", site.display())),
    };
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = file.strip_suffix(".dist-info") else {
            continue;
        };
        if let Some((name, version)) = stem.rsplit_once('-') {
            found.insert((0, name.to_lowercase(), version.to_owned()));
        }
    }
}

fn node(modules: &Path, found: &mut Found, depth: usize) {
    let Ok(entries) = fs::read_dir(modules) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) || depth > MAX_DEPTH {
            continue;
        }
        if entry.file_name().to_string_lossy().starts_with('@') {
            node(&path, found, depth + 1);
            continue;
        }
        let manifest = fs::read_to_string(path.join("package.json")).unwrap_or_default();
        let manifest: Value = serde_json::from_str(&manifest).unwrap_or_default();
        if let (Some(name), Some(version)) =
            (manifest["name"].as_str(), manifest["version"].as_str())
        {
            found.insert((1, name.to_owned(), version.to_owned()));
        }
        node(&path.join("node_modules"), found, depth + 1);
    }
}

fn cargo(manifest: &str, found: &mut Found) {
    for line in manifest.lines().filter(|line| line.starts_with('"')) {
        let mut fields = line.trim_start_matches('"').split(' ');
        if let (Some(name), Some(version)) = (fields.next(), fields.next()) {
            found.insert((2, name.to_owned(), version.to_owned()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_cargo_install_manifest() {
        let mut found = Found::new();
        cargo(
            "[v1]\n\"just 1.2.0 (registry+x)\" = [\"just\"]\n",
            &mut found,
        );
        assert!(found.contains(&(2, "just".to_owned(), "1.2.0".to_owned())));
    }
}
