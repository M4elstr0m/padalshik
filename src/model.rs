use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub os: Os,
    pub packages: Vec<Package>,
    pub services: Vec<String>,
    pub users: Vec<User>,
    pub warnings: Vec<String>,
    #[serde(default)]
    pub exposed: Option<Exposed>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Exposed {
    pub running: BTreeSet<String>,
    pub network: BTreeSet<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Os {
    pub id: String,
    pub id_like: Vec<String>,
    pub version: String,
    pub name: String,
    pub kernel: String,
    pub arch: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageKind {
    Dpkg,
    Apk,
    Rpm,
    Pacman,
    Brew,
    MacApp,
    WindowsApp,
    Aur,
    Flatpak,
    Snap,
    Pypi,
    Npm,
    Cargo,
    Go,
    OperatingSystem,
    Nix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub kind: PackageKind,
    pub name: String,
    pub version: String,
    pub source_name: String,
    pub source_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// Where this was found, for a package with no single install location
    /// of its own (a Go module embedded in one or more binaries): every
    /// binary path that embeds it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locations: Vec<String>,
}

impl Package {
    pub fn new(kind: PackageKind, name: &str, version: &str) -> Self {
        Self {
            kind,
            name: name.to_owned(),
            version: version.to_owned(),
            source_name: name.to_owned(),
            source_version: version.to_owned(),
            vendor: None,
            locations: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    pub uid: Option<u32>,
    pub shell: Option<String>,
    pub admin: bool,
}
