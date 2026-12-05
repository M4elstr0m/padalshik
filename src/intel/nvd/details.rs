use super::store;
use crate::intel::finding::Finding;
use std::{
    collections::{HashMap, HashSet},
    io,
    path::Path,
};

pub fn describe(directory: &Path, findings: &mut [Finding]) -> io::Result<()> {
    let wanted: HashSet<&str> = findings.iter().map(|f| f.cve.as_str()).collect();
    let mut details = HashMap::new();
    for line in store::lines(&directory.join(store::CVES))? {
        let line = line?;
        let mut fields = line.splitn(3, '\t');
        if let (Some(cve), Some(score), Some(summary)) =
            (fields.next(), fields.next(), fields.next())
            && wanted.contains(cve)
        {
            details.insert(cve.to_owned(), (score.parse().ok(), summary.to_owned()));
        }
    }
    for finding in findings {
        if let Some((score, summary)) = details.get(&finding.cve) {
            finding.cvss = *score;
            finding.summary.clone_from(summary);
        }
    }
    Ok(())
}
