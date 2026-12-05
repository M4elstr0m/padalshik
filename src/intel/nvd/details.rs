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
        let mut fields = line.splitn(6, '\t');
        if let (
            Some(cve),
            Some(score),
            Some(vector),
            Some(weaknesses),
            Some(published),
            Some(summary),
        ) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) && wanted.contains(cve)
        {
            let vector = Some(vector.to_owned()).filter(|v| !v.is_empty());
            let published = Some(published.to_owned()).filter(|p| !p.is_empty());
            details.insert(
                cve.to_owned(),
                (
                    score.parse().ok(),
                    vector,
                    weaknesses.to_owned(),
                    published,
                    summary.to_owned(),
                ),
            );
        }
    }
    for finding in findings {
        if let Some((score, vector, weaknesses, published, summary)) = details.get(&finding.cve) {
            finding.cvss = *score;
            finding.vector.clone_from(vector);
            finding.weaknesses.clone_from(weaknesses);
            finding.known_since = finding.known_since.take().or_else(|| published.clone());
            finding.summary.clone_from(summary);
        }
    }
    Ok(())
}
