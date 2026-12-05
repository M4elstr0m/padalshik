use crate::intel::http::Http;
use flate2::read::GzDecoder;
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs, io,
    io::{BufReader, Write},
    path::Path,
};

pub const FILE: &str = "dictionary.tsv";
const FEED: &str = "https://nvd.nist.gov/feeds/json/cpe/2.0/nvdcpe-2.0.tar.gz";
const HOSTING: [&str; 5] = [
    "github.com",
    "gitlab.com",
    "gitlab.gnome.org",
    "invent.kde.org",
    "codeberg.org",
];

#[derive(Deserialize)]
struct Chunk {
    products: Vec<Product>,
}

#[derive(Deserialize)]
struct Product {
    cpe: Cpe,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cpe {
    cpe_name: String,
    #[serde(default)]
    refs: Vec<Reference>,
}

#[derive(Deserialize)]
struct Reference {
    r#ref: String,
}

pub fn homepage(url: &str) -> Option<String> {
    let lower = url.trim().to_lowercase();
    let (_, rest) = lower.split_once("://")?;
    let rest = rest.trim_start_matches("www.").trim_end_matches('/');
    let parts: Vec<&str> = rest.split(['?', '#']).next()?.split('/').collect();
    if HOSTING.contains(&parts[0]) {
        return (parts.len() >= 3).then(|| parts[..3].join("/").replace(".git", ""));
    }
    (parts.len() <= 2).then(|| parts.join("/"))
}

pub fn update(http: &Http, directory: &Path) -> Result<(), String> {
    let fail = |error: io::Error| format!("product list: {error}");
    let mut lines = BTreeSet::new();
    let mut archive = tar::Archive::new(GzDecoder::new(http.download(FEED)?));
    for entry in archive.entries().map_err(fail)? {
        let entry = entry.map_err(fail)?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let chunk: Chunk = serde_json::from_reader(BufReader::new(entry))
            .map_err(|error| format!("product list: {error}"))?;
        for product in chunk.products {
            let fields: Vec<&str> = product.cpe.cpe_name.split(':').collect();
            let (Some(&"a"), Some(vendor), Some(name)) =
                (fields.get(2), fields.get(3), fields.get(4))
            else {
                continue;
            };
            lines.insert(format!("n\t{name}\t{vendor}\t{name}"));
            let homes = product.cpe.refs.iter().filter_map(|r| homepage(&r.r#ref));
            lines.extend(homes.map(|home| format!("h\t{home}\t{vendor}\t{name}")));
        }
    }
    let temporary = directory.join(FILE).with_extension("tmp");
    let mut file = fs::File::create(&temporary).map_err(fail)?;
    for line in lines {
        writeln!(file, "{line}").map_err(fail)?;
    }
    fs::rename(temporary, directory.join(FILE)).map_err(fail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_project_homepages() {
        let github = homepage("https://github.com/Grafana/grafana/releases");
        assert_eq!(github.as_deref(), Some("github.com/grafana/grafana"));
        assert_eq!(
            homepage("http://www.zlib.net/").as_deref(),
            Some("zlib.net")
        );
        assert_eq!(homepage("https://github.com/only-owner"), None);
    }
}
