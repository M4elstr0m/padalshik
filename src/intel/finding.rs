use serde::Serialize;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confidence {
    #[default]
    Advisory,
    Vendor,
    NameOnly,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Patch {
    #[default]
    Unknown,
    Open,
    Patched,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Exposure {
    Network,
    Running,
    Idle,
    #[default]
    Unknown,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Finding {
    pub cve: String,
    pub package: String,
    pub installed: String,
    pub fixed: Option<String>,
    pub cvss: Option<f64>,
    pub epss: Option<f64>,
    pub kev: bool,
    pub summary: String,
    pub advisory: String,
    pub confidence: Confidence,
    pub all_versions: bool,
    pub patch: Patch,
    pub exposure: Exposure,
    pub vector: Option<String>,
    pub new: bool,
    pub weaknesses: String,
    pub kind: &'static str,
    pub ruled_out: Option<String>,
    pub condition: Option<String>,
    pub exploit: Option<String>,
    pub exploit_stars: Option<u32>,
    pub known_since: Option<String>,
    pub minor: bool,
    /// Where this was found, for a package with no single install location
    /// of its own (a Go module embedded in one or more binaries).
    pub locations: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    Unrecorded,
    NoComparableVersion,
    NoDatabase,
}

#[derive(Debug, Serialize)]
pub struct Unmatched {
    pub item: String,
    pub reason: Reason,
}

#[derive(Debug, Default, Serialize)]
pub struct Hidden {
    pub uncertain: usize,
    pub exploited: usize,
    pub patched: usize,
    pub ruled_out: usize,
    pub minor: usize,
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub host: String,
    pub checked_packages: usize,
    pub findings: Vec<Finding>,
    pub hidden: Hidden,
    pub tracker_only: Vec<String>,
    pub unmatched: Vec<Unmatched>,
    pub no_record: Vec<String>,
    pub warnings: Vec<String>,
    pub nvd_missing: bool,
}
