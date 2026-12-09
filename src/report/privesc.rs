use super::{reach::Reach, severity::is_weak};
use crate::intel::finding::{Finding, Patch};
use std::{
    collections::HashSet,
    io::{self, Write},
};

pub fn rank(findings: &[Finding]) -> Vec<&Finding> {
    let mut seen = HashSet::new();
    let mut ranked: Vec<&Finding> = findings
        .iter()
        .filter(|f| escalates(f) && seen.insert(f.cve.as_str()))
        .collect();
    ranked.sort_by(|a, b| {
        let score = |f: &Finding| f.cvss.unwrap_or(0.0);
        let epss = |f: &Finding| f.epss.unwrap_or(0.0);
        (b.kev.cmp(&a.kev))
            .then_with(|| b.exploit.is_some().cmp(&a.exploit.is_some()))
            .then_with(|| b.exploit_stars.cmp(&a.exploit_stars))
            .then_with(|| epss(b).total_cmp(&epss(a)))
            .then_with(|| a.exposure.cmp(&b.exposure))
            .then_with(|| score(b).total_cmp(&score(a)))
            .then_with(|| a.cve.cmp(&b.cve))
    });
    ranked
}

/// A local attacker with no special rights gains more rights: named so by the
/// advisory, or scored local, low privileges, no user action, high impact.
fn escalates(finding: &Finding) -> bool {
    if is_weak(finding) || finding.patch == Patch::Patched || finding.ruled_out.is_some() {
        return false;
    }
    if finding.kind == "priv esc" {
        return true;
    }
    let vector = finding.vector.as_deref().unwrap_or_default();
    let has = |metric: &str| vector.split('/').any(|part| part == metric);
    Reach::of(Some(vector)) == Reach::Local
        && has("PR:L")
        && has("UI:N")
        && (has("C:H") || has("I:H"))
}

pub fn print(
    out: &mut impl Write,
    findings: &[Finding],
    limit: Option<usize>,
    verbose: bool,
) -> io::Result<()> {
    for finding in rank(findings).into_iter().take(limit.unwrap_or(usize::MAX)) {
        if verbose {
            writeln!(
                out,
                "{}\t{}\t{}",
                finding.cve,
                finding.package,
                signals(finding)
            )?;
        } else {
            writeln!(out, "{}", finding.cve)?;
        }
    }
    Ok(())
}

fn signals(finding: &Finding) -> String {
    let mut found = Vec::new();
    if finding.kev {
        found.push("kev".to_owned());
    }
    if let Some(exploit) = &finding.exploit {
        found.push(format!("exploit {exploit}"));
    }
    if let Some(epss) = finding.epss {
        found.push(format!("epss {epss:.2}"));
    }
    if let Some(cvss) = finding.cvss {
        found.push(format!("cvss {cvss:.1}"));
    }
    found.join(" ")
}

#[cfg(test)]
mod tests;
