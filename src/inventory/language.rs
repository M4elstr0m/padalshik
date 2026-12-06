use super::{Host, go_buildinfo, language_roots::roots};
use crate::model::{Package, PackageKind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const BATCH: usize = 200;
const GO_KIND: u8 = 3;

type Found = BTreeSet<(u8, String, String)>;
/// `(module, version) -> every binary path that embeds it`, for the one
/// column that needs to say more than "this is installed": with no
/// `node_modules`-style directory of its own, a vulnerable Go module's
/// install location IS the question ("is my own tool the gateway, or an
/// app I built with it?").
type GoLocations = BTreeMap<(String, String), BTreeSet<String>>;

pub fn collect(host: &Host, packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    let mut found = Found::new();
    let mut go_locations = GoLocations::new();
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
    if host.family() == "linux" {
        if host.run("readelf", &["--version"]).is_ok() {
            go_elf(host, &roots.go_bin, &mut found, &mut go_locations);
        } else {
            let note = "readelf is missing: Go binaries' bundled modules are NOT checked";
            warnings.push(note.to_owned());
        }
    } else if matches!(host, Host::Local) {
        go_local(host, &roots.go_bin, &mut found, &mut go_locations);
    } else {
        let note = format!(
            "Go binaries' bundled modules are NOT checked on a remote {} host",
            host.family()
        );
        warnings.push(note);
    }
    let kinds = [
        PackageKind::Pypi,
        PackageKind::Npm,
        PackageKind::Cargo,
        PackageKind::Go,
    ];
    packages.extend(found.iter().map(|(kind, name, version)| {
        let mut package = Package::new(kinds[usize::from(*kind)], name, version);
        if *kind == GO_KIND {
            let key = (name.clone(), version.clone());
            if let Some(paths) = go_locations.get(&key) {
                package.locations = paths.iter().cloned().collect();
            }
        }
        package
    }));
}

fn go_elf(host: &Host, directories: &[String], found: &mut Found, locations: &mut GoLocations) {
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
            for (path, module, version) in go_buildinfo::parse(&output) {
                let key = (module.clone(), version.clone());
                locations.entry(key).or_default().insert(path);
                found.insert((GO_KIND, module, version));
            }
        }
    }
}

/// Windows (PE) and macOS (Mach-O) local scans only: Go's buildinfo blob is
/// embedded the same way in every container format, so a whole-file magic
/// scan works on either, but there is no remote-safe way to read raw bytes
/// over `run`/`output`'s text channel (see `Host::read_file`), and no
/// `readelf`-equivalent native tool to read just the section's bytes either.
fn go_local(host: &Host, directories: &[String], found: &mut Found, locations: &mut GoLocations) {
    for directory in directories {
        let Ok(names) = host.list(directory) else {
            continue;
        };
        for name in names {
            let path = format!("{directory}/{name}");
            let Some(data) = host.read_file(&path) else {
                continue;
            };
            for (module, version) in go_buildinfo::from_bytes(&data) {
                let key = (module.clone(), version.clone());
                locations.entry(key).or_default().insert(path.clone());
                found.insert((GO_KIND, module, version));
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
