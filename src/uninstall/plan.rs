use std::{
    fs,
    path::{Path, PathBuf},
};

const PROFILES: [&str; 2] = [".profile", ".zprofile"];
const SYSTEM_ENTRY: &str = "/usr/local/share/applications/padalshik.desktop";

pub struct Plan {
    pub binary: PathBuf,
    pub entries: Vec<PathBuf>,
    pub profiles: Vec<PathBuf>,
    pub path_line: String,
    pub cache: Option<PathBuf>,
}

pub fn build(exe: &Path, home: &Path, data_home: &Path, cache: Option<PathBuf>) -> Plan {
    let path_line = path_line(exe.parent().unwrap_or(exe));
    let entry = data_home.join("applications/padalshik.desktop");
    Plan {
        binary: exe.to_path_buf(),
        entries: [entry, PathBuf::from(SYSTEM_ENTRY)]
            .into_iter()
            .filter(|entry| entry.exists())
            .collect(),
        profiles: PROFILES
            .iter()
            .map(|name| home.join(name))
            .filter(|profile| {
                fs::read_to_string(profile).is_ok_and(|text| has_line(&text, &path_line))
            })
            .collect(),
        path_line,
        cache: cache.filter(|directory| directory.exists()),
    }
}

pub fn path_line(directory: &Path) -> String {
    format!("export PATH=\"{}:$PATH\"", directory.display())
}

pub fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|found| found.trim() == line)
}

pub fn without_line(text: &str, line: &str) -> String {
    let kept: Vec<&str> = text.lines().filter(|found| found.trim() != line).collect();
    let mut rebuilt = kept.join("\n");
    if text.ends_with('\n') && !rebuilt.is_empty() {
        rebuilt.push('\n');
    }
    rebuilt
}
