use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub os: Os,
    pub packages: Vec<Package>,
    pub services: Vec<String>,
    pub users: Vec<User>,
    pub warnings: Vec<String>,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub kind: PackageKind,
    pub name: String,
    pub version: String,
    pub source_name: String,
    pub source_version: String,
}

impl Package {
    pub fn new(kind: PackageKind, name: &str, version: &str) -> Self {
        Self {
            kind,
            name: name.to_owned(),
            version: version.to_owned(),
            source_name: name.to_owned(),
            source_version: version.to_owned(),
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
