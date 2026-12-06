use super::{Host, go_buildinfo, language_roots::roots};
use crate::model::{Package, PackageKind};
use serde_json::Value;
use std::collections::BTreeSet;

const BATCH: usize = 200;

type Found = BTreeSet<(u8, String, String)>;

pub fn collect(host: &Host, packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    let mut found = Found::new();
    let roots = roots(host, warnings);
    for site in &roots.python {
        match host.list(site) {
            Ok(names) => python(&names, &mut found),
            Err(error) => warnings.push(error),
        }
    }
    for modules in &roots.node {
        for (path, manifest) in host.files(modules, "package.json") {
            node(&path, &manifest, &mut found);
        }
    }
    for manifest in &roots.cargo {
        if let Ok(text) = host.read(manifest) {
            cargo(&text, &mut found);
        }
    }
    if host.run("readelf", &["--version"]).is_ok() {
        go(host, &roots.go_bin, &mut found);
    } else {
        warnings
            .push("readelf is missing: Go binaries' bundled modules are NOT checked".to_owned());
    }
    let kinds = [
        PackageKind::Pypi,
        PackageKind::Npm,
        PackageKind::Cargo,
        PackageKind::Go,
    ];
    packages.extend(
        found
            .iter()
            .map(|(kind, name, version)| Package::new(kinds[usize::from(*kind)], name, version)),
    );
}

fn go(host: &Host, directories: &[String], found: &mut Found) {
    for directory in directories {
        let Ok(names) = host.list(directory) else {
            continue;
        };
        let paths: Vec<String> = names
            .iter()
            .map(|name| format!("{directory}/{name}"))
            .collect();
        for batch in paths.chunks(BATCH) {
            // A lone path doesn't trigger readelf's multi-file "File: " headers;
            // a harmless extra argument guarantees they are always printed.
            let mut arguments = vec!["-x", ".go.buildinfo"];
            arguments.extend(batch.iter().map(String::as_str));
            arguments.push("/dev/null");
            let output = host.output("readelf", &arguments);
            for (_path, module, version) in go_buildinfo::parse(&output) {
                found.insert((3, module, version));
            }
        }
    }
}

fn python(entries: &[String], found: &mut Found) {
    for file in entries {
        let Some(stem) = file.strip_suffix(".dist-info") else {
            continue;
        };
        if let Some((name, version)) = stem.rsplit_once('-') {
            found.insert((0, name.to_lowercase(), version.to_owned()));
        }
    }
}

fn node(path: &str, manifest: &str, found: &mut Found) {
    if !is_installed_module(path) {
        return;
    }
    let manifest: Value = serde_json::from_str(manifest).unwrap_or_default();
    if let (Some(name), Some(version)) = (manifest["name"].as_str(), manifest["version"].as_str()) {
        found.insert((1, name.to_owned(), version.to_owned()));
    }
}

fn is_installed_module(path: &str) -> bool {
    let mut parents = path.rsplit('/').skip(2);
    match parents.next() {
        Some("node_modules") => true,
        Some(scope) if scope.starts_with('@') => parents.next() == Some("node_modules"),
        _ => false,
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
    fn ignores_manifests_that_are_not_installed_modules() {
        assert!(is_installed_module("/l/node_modules/a/package.json"));
        assert!(is_installed_module("/l/node_modules/@s/a/package.json"));
        assert!(!is_installed_module(
            "/l/node_modules/a/test/fixture/package.json"
        ));
    }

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
