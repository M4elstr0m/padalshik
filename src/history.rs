use crate::intel::finding::Report;
use std::{collections::HashSet, fs, io, path::Path};

pub fn mark_new(report: &mut Report, cache: &Path, host: &str) -> io::Result<()> {
    let directory = cache.join("history");
    fs::create_dir_all(&directory)?;
    let safe = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
    let file = directory.join(host.chars().map(safe).collect::<String>());
    let previous = match fs::read_to_string(&file) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    match &previous {
        Some(text) => {
            let known: HashSet<&str> = text.lines().collect();
            for finding in &mut report.findings {
                let key = format!("{}\t{}", finding.cve, finding.package);
                finding.new = !known.contains(key.as_str());
            }
        }
        None => {
            let note = "first scan of this host: nothing is marked new yet";
            report.warnings.push(note.to_owned());
        }
    }
    let current: String = report
        .findings
        .iter()
        .map(|f| format!("{}\t{}\n", f.cve, f.package))
        .collect();
    fs::write(file, current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intel::finding::Finding;

    #[test]
    fn marks_only_findings_absent_from_the_previous_scan() {
        let cache = std::env::temp_dir().join(format!("padalshik-history-{}", std::process::id()));
        let finding = |cve: &str| Finding {
            cve: cve.to_owned(),
            ..Finding::default()
        };
        let mut report = Report {
            findings: vec![finding("a")],
            ..Report::default()
        };
        mark_new(&mut report, &cache, "u@h").unwrap();
        assert!(!report.findings[0].new);
        report.findings = vec![finding("a"), finding("b")];
        mark_new(&mut report, &cache, "u@h").unwrap();
        assert_eq!(
            (report.findings[0].new, report.findings[1].new),
            (false, true)
        );
        fs::remove_dir_all(cache).unwrap();
    }
}
