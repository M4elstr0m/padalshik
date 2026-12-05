use crate::intel::finding::{Confidence, Finding};
use clap::Args;

#[derive(Debug, Default, Args)]
pub struct Filter {
    /// Keep findings with at least this CVSS base score (drops unscored ones)
    #[arg(long, value_name = "SCORE")]
    pub min_cvss: Option<f64>,
    /// Keep findings with at least this EPSS probability, from 0 to 1
    #[arg(long, value_name = "PROBABILITY")]
    pub min_epss: Option<f64>,
    /// Keep only CVEs in the CISA Known Exploited Vulnerabilities catalog
    #[arg(long)]
    pub kev: bool,
    /// Keep only findings that have a fixed version
    #[arg(long)]
    pub fixable: bool,
    /// Drop matches based on the product name alone, or on "all versions" entries
    #[arg(long)]
    pub strict: bool,
}

impl Filter {
    pub fn apply(&self, findings: &mut Vec<Finding>) {
        let at_least = |value: Option<f64>, minimum: Option<f64>| {
            minimum.is_none_or(|minimum| value.is_some_and(|value| value >= minimum))
        };
        findings.retain(|f| {
            at_least(f.cvss, self.min_cvss)
                && at_least(f.epss, self.min_epss)
                && (!self.kev || f.kev)
                && (!self.fixable || f.fixed.is_some())
                && (!self.strict || (f.confidence != Confidence::NameOnly && !f.all_versions))
        });
        findings.sort_by(|a, b| {
            let score = |value: Option<f64>| value.unwrap_or(-1.0);
            b.kev
                .cmp(&a.kev)
                .then_with(|| a.all_versions.cmp(&b.all_versions))
                .then_with(|| score(b.epss).total_cmp(&score(a.epss)))
                .then_with(|| score(b.cvss).total_cmp(&score(a.cvss)))
                .then_with(|| a.cve.cmp(&b.cve))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(cve: &str, cvss: Option<f64>, kev: bool) -> Finding {
        Finding {
            cve: cve.to_owned(),
            cvss,
            kev,
            ..Finding::default()
        }
    }

    #[test]
    fn filters_by_score_and_puts_exploited_first() {
        let mut findings = vec![
            finding("a", Some(9.8), false),
            finding("b", None, false),
            finding("c", Some(7.0), true),
        ];
        let filter = Filter {
            min_cvss: Some(7.0),
            ..Filter::default()
        };
        filter.apply(&mut findings);
        let order: Vec<&str> = findings.iter().map(|f| f.cve.as_str()).collect();
        assert_eq!(order, ["c", "a"]);
    }
}
