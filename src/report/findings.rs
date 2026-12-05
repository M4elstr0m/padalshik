use super::render::{Line, printable, table};
use crate::intel::finding::{Confidence, Finding, Reason, Report, Unmatched};
use ratatui::{layout::Constraint, style::Color};
use std::{
    collections::BTreeMap,
    io::{self, Write},
};

const HEADER: [&str; 9] = [
    "CVE",
    "CVSS",
    "EPSS",
    "KEV",
    "PACKAGE",
    "INSTALLED",
    "FIXED",
    "MATCH",
    "SUMMARY",
];
const WIDTHS: [u16; 8] = [18, 4, 5, 3, 22, 18, 16, 8];

pub fn findings(
    out: &mut impl Write,
    report: &Report,
    total: usize,
    limit: Option<usize>,
) -> io::Result<()> {
    writeln!(out, "Host: {}", printable(&report.host))?;
    writeln!(
        out,
        "Software: {} fully checked, {} by the distribution tracker only, {} NOT checked",
        report.checked_packages,
        report.tracker_only.len(),
        report.unmatched.len()
    )?;
    let shown = report.findings.len();
    let exploited = report.findings.iter().filter(|f| f.kev).count();
    writeln!(
        out,
        "Findings: {shown} of {total} match the filters, {exploited} known exploited\n"
    )?;
    let take = limit.unwrap_or(shown);
    let lines: Vec<Line> = report.findings.iter().take(take).map(line).collect();
    if !lines.is_empty() {
        let widths = WIDTHS.map(Constraint::Length);
        let widths: Vec<Constraint> = widths.into_iter().chain([Constraint::Fill(1)]).collect();
        table(out, &HEADER, &widths, &lines)?;
    }
    if take < shown {
        writeln!(out, "... {} more hidden by --limit", shown - take)?;
    }
    unchecked(out, &report.unmatched)?;
    for warning in &report.warnings {
        writeln!(out, "warning: {}", printable(warning))?;
    }
    Ok(())
}

fn line(finding: &Finding) -> Line {
    let score = |value: Option<f64>, digits: usize| {
        value.map_or("-".to_owned(), |v| format!("{v:.digits$}"))
    };
    let matched = match finding.confidence {
        _ if finding.all_versions => "all-ver?",
        Confidence::Advisory => "advisory",
        Confidence::Vendor => "vendor",
        Confidence::NameOnly => "name?",
    };
    Line {
        cells: vec![
            finding.cve.clone(),
            score(finding.cvss, 1),
            score(finding.epss, 3),
            if finding.kev { "YES" } else { "" }.to_owned(),
            finding.package.clone(),
            finding.installed.clone(),
            finding.fixed.clone().unwrap_or_else(|| "-".to_owned()),
            matched.to_owned(),
            finding.summary.clone(),
        ],
        color: severity(finding.kev, finding.cvss),
    }
}

fn unchecked(out: &mut impl Write, missed: &[Unmatched]) -> io::Result<()> {
    let mut groups: BTreeMap<Reason, Vec<&str>> = BTreeMap::new();
    for entry in missed {
        groups.entry(entry.reason).or_default().push(&entry.item);
    }
    for (reason, items) in groups {
        let why = match reason {
            Reason::NoRecord => "NVD has no record under their name",
            Reason::AmbiguousVendor => "several vendors share their name",
            Reason::NoComparableVersion => "their version cannot be compared",
            Reason::NoDatabase => "no local NVD data",
        };
        writeln!(out, "\nNOT checked, {why} ({}):", items.len())?;
        writeln!(out, "  {}", printable(&items.join(", ")))?;
    }
    Ok(())
}

fn severity(kev: bool, cvss: Option<f64>) -> Option<Color> {
    match cvss {
        _ if kev => Some(Color::Magenta),
        Some(score) if score >= 9.0 => Some(Color::Red),
        Some(score) if score >= 7.0 => Some(Color::Yellow),
        _ => None,
    }
}
