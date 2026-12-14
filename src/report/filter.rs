use super::severity::{Severity, is_weak};
use crate::intel::finding::{Finding, Hidden, Patch};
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
    #[arg(short, long)]
    pub kev: bool,
    /// Keep only findings that have a fixed version
    #[arg(short = 'f', long, alias = "fixable")]
    pub only_fixed: bool,
    /// Also list uncertain matches (name only, or no usable version range)
    #[arg(long)]
    pub show_uncertain: bool,
    /// Also list CVEs your distribution reports as already patched
    #[arg(long)]
    pub show_patched: bool,
    /// Also list CVEs your distribution rates unimportant (Debian and Ubuntu)
    #[arg(long)]
    pub show_minor: bool,
    /// Also list CVEs whose stated conditions cannot apply to this host
    #[arg(long)]
    pub show_ruled_out: bool,
    /// Keep only findings that were not there at the previous scan of this host
    #[arg(short, long)]
    pub new: bool,
}

impl Filter {
    pub fn apply(&self, findings: &mut Vec<Finding>) -> Hidden {
        let at_least = |value: Option<f64>, minimum: Option<f64>| {
            minimum.is_none_or(|minimum| value.is_some_and(|value| value >= minimum))
        };
        findings.retain(|f| {
            at_least(f.cvss, self.min_cvss)
                && at_least(f.epss, self.min_epss)
                && (!self.kev || f.kev)
                && (!self.only_fixed || f.fixed.is_some())
                && (!self.new || f.new)
        });
        let mut hidden = Hidden::default();
        findings.retain(|f| {
            if !self.show_ruled_out && f.ruled_out.is_some() {
                hidden.ruled_out += 1;
                return false;
            }
            if !self.show_patched && f.patch == Patch::Patched {
                hidden.patched += 1;
                return false;
            }
            if !self.show_minor && f.minor && !f.kev && f.fixed.is_none() {
                hidden.minor += 1;
                return false;
            }
            let hide = !self.show_uncertain && is_weak(f);
            hidden.uncertain += usize::from(hide);
            hidden.exploited += usize::from(hide && f.kev);
            !hide
        });
        findings.sort_by(|a, b| {
            let score = |value: Option<f64>| value.unwrap_or(-1.0);
            is_weak(a)
                .cmp(&is_weak(b))
                .then_with(|| b.kev.cmp(&a.kev))
                .then_with(|| Severity::of(a.cvss).cmp(&Severity::of(b.cvss)))
                .then_with(|| a.exposure.cmp(&b.exposure))
                .then_with(|| score(b.cvss).total_cmp(&score(a.cvss)))
                .then_with(|| score(b.epss).total_cmp(&score(a.epss)))
                .then_with(|| a.cve.cmp(&b.cve))
        });
        hidden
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

    #[test]
    fn orders_by_severity_with_uncertain_matches_last() {
        let weak = Finding {
            all_versions: true,
            ..finding("weak", Some(10.0), false)
        };
        let mut findings = vec![
            weak,
            finding("none", None, false),
            finding("medium", Some(5.0), false),
            finding("critical", Some(9.1), false),
        ];
        let everything = Filter {
            show_uncertain: true,
            ..Filter::default()
        };
        everything.apply(&mut findings);
        let order: Vec<&str> = findings.iter().map(|f| f.cve.as_str()).collect();
        assert_eq!(order, ["critical", "medium", "none", "weak"]);
        let hidden = Filter::default().apply(&mut findings);
        assert_eq!((hidden.uncertain, findings.len()), (1, 3));
    }

    #[test]
    fn minor_findings_hide_unless_exploited_fixed_or_asked_for() {
        let minor = |cve: &str, kev: bool, fixed: Option<&str>| Finding {
            minor: true,
            fixed: fixed.map(str::to_owned),
            ..finding(cve, Some(5.0), kev)
        };
        let all = || {
            vec![
                minor("quiet", false, None),
                minor("exploited", true, None),
                minor("fixable", false, Some("1.2")),
                finding("normal", Some(5.0), false),
            ]
        };
        let mut findings = all();
        let hidden = Filter::default().apply(&mut findings);
        assert_eq!(hidden.minor, 1);
        assert_eq!(findings.len(), 3);
        let mut findings = all();
        let shown = Filter {
            show_minor: true,
            ..Filter::default()
        };
        assert_eq!(shown.apply(&mut findings).minor, 0);
        assert_eq!(findings.len(), 4);
    }
}
