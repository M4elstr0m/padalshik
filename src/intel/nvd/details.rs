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
        let mut fields = line.splitn(4, '\t');
        if let (Some(cve), Some(score), Some(vector), Some(summary)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
            && wanted.contains(cve)
        {
            let vector = Some(vector.to_owned()).filter(|v| !v.is_empty());
            details.insert(
                cve.to_owned(),
                (score.parse().ok(), vector, summary.to_owned()),
            );
        }
    }
    for finding in findings {
        if let Some((score, vector, summary)) = details.get(&finding.cve) {
            finding.cvss = *score;
            finding.vector.clone_from(vector);
            finding.summary.clone_from(summary);
        }
    }
    Ok(())
}
