use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Feed {
    pub vulnerabilities: Vec<Item>,
}

#[derive(Deserialize)]
pub struct Item {
    pub cve: Cve,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cve {
    pub id: String,
    #[serde(default)]
    pub published: String,
    #[serde(default)]
    pub vuln_status: String,
    #[serde(default)]
    pub descriptions: Vec<Description>,
    #[serde(default)]
    pub metrics: Value,
    #[serde(default)]
    pub weaknesses: Value,
    #[serde(default)]
    pub configurations: Vec<Configuration>,
    #[serde(default)]
    pub affected: Vec<Affected>,
}

#[derive(Deserialize)]
pub struct Description {
    pub lang: String,
    pub value: String,
}

#[derive(Deserialize)]
pub struct Configuration {
    #[serde(default)]
    pub operator: String,
    #[serde(default)]
    pub nodes: Vec<Node>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    #[serde(default)]
    pub cpe_match: Vec<CpeMatch>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpeMatch {
    pub vulnerable: bool,
    pub criteria: String,
    pub version_start_including: Option<String>,
    pub version_start_excluding: Option<String>,
    pub version_end_including: Option<String>,
    pub version_end_excluding: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Affected {
    #[serde(default)]
    pub affected_data: Vec<AffectedData>,
}

#[derive(Deserialize)]
pub struct AffectedData {
    #[serde(default)]
    pub vendor: String,
    #[serde(default)]
    pub product: String,
    #[serde(default)]
    pub cpes: Vec<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub versions: Vec<Version>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub version_type: String,
    pub less_than: Option<String>,
    pub less_than_or_equal: Option<String>,
}
