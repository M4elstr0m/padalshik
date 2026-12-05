use super::{convert, feed::Feed, platform::Platform};
use crate::intel::http::Http;
use flate2::read::GzDecoder;
use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
};

pub const CVES: &str = "cves.tsv";
pub const VERSION_FILE: &str = "schema-version";
/// Bump whenever the `cves.tsv` or `products-*.tsv` column layout changes, so a
/// cache built by an older binary is refused instead of silently enriching
/// nothing (every row then fails the fixed-arity destructuring in `details.rs`).
pub const SCHEMA_VERSION: &str = "2";
const FEEDS: &str = "https://nvd.nist.gov/feeds/json/cve/2.0/nvdcve-2.0";
const FIRST_YEAR: u16 = 2002;

pub fn default_directory() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    var("CVE_FINDER_CACHE").map(PathBuf::from).or_else(|| {
        let base = var("XDG_CACHE_HOME")
            .or_else(|| var("LOCALAPPDATA"))
            .map(PathBuf::from)
            .or_else(|| var("HOME").map(|home| Path::new(&home).join(".cache")))?;
        Some(base.join("cve-finder"))
    })
}

/// `Err` names what is missing or stale; callers fold it into the same
/// "run `cve-finder update`" message used for a missing cache directory.
pub fn check_schema(directory: &Path) -> io::Result<()> {
    let found = fs::read_to_string(directory.join(VERSION_FILE)).unwrap_or_default();
    if found.trim() == SCHEMA_VERSION {
        return Ok(());
    }
    let message = "cache format is out of date (its own data, not the host's)";
    Err(io::Error::new(io::ErrorKind::InvalidData, message))
}

pub fn update(http: &Http, directory: &Path, progress: impl Fn(u16)) -> Result<(), String> {
    let fail = |error: io::Error| format!("{}: {error}", directory.display());
    fs::create_dir_all(directory).map_err(fail)?;
    let _ = fs::remove_file(directory.join(VERSION_FILE));
    let create = |name: &str| File::create(directory.join(name).with_extension("tmp"));
    let mut products = Vec::new();
    for platform in Platform::STORED {
        products.push(BufWriter::new(create(platform.file()).map_err(fail)?));
    }
    let mut cves = BufWriter::new(create(CVES).map_err(fail)?);
    for year in FIRST_YEAR.. {
        let url = format!("{FEEDS}-{year}.json.gz");
        let body = match http.download(&url) {
            Ok(body) => body,
            Err(error) if year > FIRST_YEAR && error.ends_with("404") => break,
            Err(error) => return Err(error),
        };
        progress(year);
        let reader = BufReader::new(GzDecoder::new(body));
        let feed: Feed =
            serde_json::from_reader(reader).map_err(|error| format!("{url}: {error}"))?;
        write(&feed, &mut products, &mut cves).map_err(fail)?;
    }
    for writer in products.iter_mut().chain([&mut cves]) {
        writer.flush().map_err(fail)?;
    }
    for name in Platform::STORED
        .map(Platform::file)
        .into_iter()
        .chain([CVES])
    {
        let finished = directory.join(name);
        fs::rename(finished.with_extension("tmp"), &finished).map_err(fail)?;
    }
    fs::write(directory.join(VERSION_FILE), SCHEMA_VERSION).map_err(fail)?;
    Ok(())
}

fn write(feed: &Feed, products: &mut [impl Write], cves: &mut impl Write) -> io::Result<()> {
    for cve in feed.vulnerabilities.iter().map(|item| &item.cve) {
        let entries = convert::entries(cve);
        if entries.is_empty() {
            continue;
        }
        for (product, entry) in entries {
            let stored = Platform::STORED.iter().position(|p| *p == entry.platform);
            let Some(file) = stored else { continue };
            let json = serde_json::to_string(&entry)?;
            writeln!(
                products[file],
                "{}\t{json}",
                product.replace(['\t', '\n'], " ")
            )?;
        }
        let score = convert::score(&cve.metrics).map_or(String::new(), |s| s.to_string());
        let vector = convert::vector(&cve.metrics).unwrap_or_default();
        let summary = convert::summary(cve);
        let weaknesses = convert::weaknesses(cve);
        let published = convert::published(cve);
        writeln!(
            cves,
            "{}\t{score}\t{vector}\t{weaknesses}\t{published}\t{summary}",
            cve.id
        )?;
    }
    Ok(())
}

pub fn lines(path: &Path) -> io::Result<impl Iterator<Item = io::Result<String>>> {
    Ok(BufReader::new(File::open(path)?).lines())
}
