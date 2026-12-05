use super::Host;
use crate::model::{Package, PackageKind};
use std::collections::BTreeSet;

const ROOTS: [&str; 2] = ["/run/current-system", "/nix/var/nix/profiles/default"];
const READ_ONLY_STORE: [&str; 4] = [
    "--extra-experimental-features",
    "read-only-local-store",
    "--store",
    "local?read-only=true",
];
const OUTPUTS: [&str; 6] = ["-bin", "-dev", "-lib", "-man", "-doc", "-out"];

pub fn collect(host: &Host, packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    if !host.exists("/nix/store") {
        return;
    }
    let Some(root) = ROOTS.iter().find(|root| host.exists(root)) else {
        return warnings.push("nix store present but no system profile found".to_owned());
    };
    let arguments = [&READ_ONLY_STORE[..], &["-q", "--requisites", root]].concat();
    match host.run("nix-store", &arguments) {
        Ok(text) => {
            let found: BTreeSet<(String, String)> = text.lines().filter_map(parse).collect();
            packages.extend(
                found
                    .iter()
                    .map(|(name, version)| Package::new(PackageKind::Nix, name, version)),
            );
        }
        Err(error) => warnings.push(format!("nix packages: {error}")),
    }
}

pub fn package_name(path: &str) -> Option<String> {
    parse(path).map(|(name, _)| name)
}

fn parse(path: &str) -> Option<(String, String)> {
    let entry = path.strip_prefix("/nix/store/")?.split('/').next()?;
    let (_, mut label) = entry.split_once('-')?;
    for output in OUTPUTS {
        label = label.strip_suffix(output).unwrap_or(label);
    }
    let split = label
        .match_indices('-')
        .find(|(at, _)| label[at + 1..].starts_with(|c: char| c.is_ascii_digit()))?
        .0;
    Some((label[..split].to_owned(), label[split + 1..].to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_name_and_version_from_store_paths() {
        let parsed = parse("/nix/store/abc123-openssl-3.0.13-bin/bin/openssl");
        assert_eq!(parsed, Some(("openssl".to_owned(), "3.0.13".to_owned())));
        assert_eq!(parse("/nix/store/abc-user-environment"), None);
    }
}
