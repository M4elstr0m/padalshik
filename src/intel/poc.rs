use super::{
    finding::{Finding, Report},
    http::Http,
};
use crate::progress::Progress;
use std::{cmp::Reverse, thread, time::Duration};

const BASE: &str = "https://pocindex.io/";
const HEAD_BYTES: u64 = 48 * 1024;
const MOST_LOOKUPS: usize = 30;
const PAUSE: Duration = Duration::from_millis(400);

pub fn annotate(http: &Http, report: &mut Report, progress: &Progress) {
    let mut cves: Vec<&str> = report
        .findings
        .iter()
        .filter(|f| f.cve.starts_with("CVE-"))
        .map(|f| f.cve.as_str())
        .collect();
    cves.sort_unstable();
    cves.dedup();
    cves.sort_by_key(|cve| {
        let worst = report
            .findings
            .iter()
            .filter(|f| f.cve == *cve)
            .map(|f| (f.kev, f.cvss.unwrap_or(0.0)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        Reverse(worst.unwrap_or_default().1.to_bits()) as Reverse<u64>
    });
    let asked = cves.len().min(MOST_LOOKUPS);
    progress.phase("looking up public exploits", asked);
    let mut found = Vec::new();
    for cve in &cves[..asked] {
        progress.step();
        match http.head_text(&format!("{BASE}{cve}"), HEAD_BYTES) {
            Ok(Some(page)) => {
                if let Some(top) = top_repo(&page) {
                    found.push(((*cve).to_owned(), top));
                }
            }
            Ok(None) => {}
            Err(_) => break,
        }
        thread::sleep(PAUSE);
    }
    if asked < cves.len() {
        let note = format!(
            "public exploit search covered {asked} of {} CVEs",
            cves.len()
        );
        report.warnings.push(note);
    }
    for finding in &mut report.findings {
        if let Some((_, (repo, stars))) = found.iter().find(|(cve, _)| *cve == finding.cve) {
            finding.exploit = Some(format!("github.com/{repo}"));
            finding.exploit_stars = Some(*stars);
        }
    }
}

fn top_repo(page: &str) -> Option<(String, u32)> {
    let start = page.find("Proof-of-concept exploits")?;
    let anchor = "github.com/";
    let after = &page[start..];
    let repo_start = after.find(anchor)? + anchor.len();
    let after_host = &after[repo_start..];
    let repo_end = after_host.find('"')?;
    let repo = &after_host[..repo_end];
    let valid = repo.bytes().filter(|b| *b == b'/').count() == 1 && !repo.contains(['<', '>', ' ']);
    if !valid {
        return None;
    }
    let marker = "Repo stars ";
    let after_repo = &after_host[repo_end..];
    let stars_start = after_repo.find(marker)? + marker.len();
    let after_stars = &after_repo[stars_start..];
    let stars_end = after_stars.find('\u{2605}')?;
    let stars: u32 = after_stars[..stars_end].trim().parse().ok()?;
    Some((repo.to_owned(), stars))
}

pub fn label(finding: &Finding) -> String {
    match (&finding.exploit, finding.exploit_stars) {
        (Some(_), Some(stars)) => format!("{stars}\u{2605}"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_top_starred_repository() {
        let page = r#"<h2>Proof-of-concept exploits (2)</h2><ul><li>
            <a href="https://github.com/kozmer/log4j-shell-poc" rel="nofollow">x</a>
            <span>Repo stars 1842\u{2605} · pushed 2024</span></li></ul>"#
            .replace(r"1842\u{2605}", "1842\u{2605}");
        assert_eq!(
            top_repo(&page),
            Some(("kozmer/log4j-shell-poc".to_owned(), 1842))
        );
        assert_eq!(top_repo("no exploits section here"), None);
    }
}
