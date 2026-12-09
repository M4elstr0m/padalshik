use serde_json::Value;

pub const REPOSITORY: &str = "M4elstr0m/padalshik";

#[derive(Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub notes: String,
    pub assets: Vec<(String, String)>,
}

impl Release {
    pub fn parse(json: &Value) -> Option<Self> {
        let assets = json["assets"].as_array()?;
        Some(Self {
            tag: json["tag_name"].as_str()?.to_owned(),
            notes: json["body"].as_str().unwrap_or_default().to_owned(),
            assets: assets
                .iter()
                .filter_map(|a| {
                    let url = a["browser_download_url"].as_str()?;
                    Some((a["name"].as_str()?.to_owned(), url.to_owned()))
                })
                .collect(),
        })
    }

    pub fn asset(&self, name: &str) -> Option<&str> {
        let found = self.assets.iter().find(|(asset, _)| asset == name);
        found.map(|(_, url)| url.as_str())
    }

    pub fn version(&self) -> &str {
        self.tag.trim_start_matches('v')
    }
}

pub fn archive_name(version: &str, os: &str, arch: &str) -> String {
    let extension = if os == "windows" { "zip" } else { "tar.gz" };
    format!("padalshik_{version}_{os}_{arch}.{extension}")
}

pub fn binary_name(os: &str) -> &'static str {
    if os == "windows" {
        "padalshik.exe"
    } else {
        "padalshik"
    }
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parts(latest) > parts(current)
}

fn parts(version: &str) -> Vec<u64> {
    let core = version.trim_start_matches('v').split(['-', '+']).next();
    let numbers = core.unwrap_or_default().split('.');
    numbers.map(|n| n.parse().unwrap_or(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("v0.10.0", "0.9.3"));
        assert!(is_newer("0.1.1", "0.1.0"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
    }

    #[test]
    fn names_match_what_the_release_script_builds() {
        assert_eq!(
            archive_name("0.1.0", "linux", "x86_64"),
            "padalshik_0.1.0_linux_x86_64.tar.gz"
        );
        assert_eq!(
            archive_name("0.1.0", "windows", "x86_64"),
            "padalshik_0.1.0_windows_x86_64.zip"
        );
    }

    #[test]
    fn reads_a_github_release() {
        let release = Release::parse(&json!({
            "tag_name": "v0.2.0",
            "body": "notes",
            "assets": [{"name": "checksums.txt", "browser_download_url": "https://x/c"}]
        }))
        .unwrap();
        assert_eq!(release.version(), "0.2.0");
        assert_eq!(release.asset("checksums.txt"), Some("https://x/c"));
        assert_eq!(release.asset("other"), None);
    }
}
