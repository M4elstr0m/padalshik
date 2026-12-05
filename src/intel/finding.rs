use serde::Serialize;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Confidence {
    #[default]
    Advisory,
    Vendor,
    NameOnly,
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
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub host: String,
    pub checked_packages: usize,
    pub findings: Vec<Finding>,
    pub unmatched: Vec<String>,
    pub warnings: Vec<String>,
}
