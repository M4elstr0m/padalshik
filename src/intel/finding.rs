use serde::Serialize;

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
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub host: String,
    pub checked_packages: usize,
    pub unchecked_packages: usize,
    pub findings: Vec<Finding>,
    pub warnings: Vec<String>,
}
