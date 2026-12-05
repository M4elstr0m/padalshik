use super::render::{Line, printable, table};
use crate::intel::finding::{Confidence, Finding, Report};
use ratatui::{layout::Constraint, style::Color};
use std::io::{self, Write};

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
const UNCHECKED_PREVIEW: usize = 10;

pub fn findings(
    out: &mut impl Write,
    report: &Report,
    total: usize,
    limit: usize,
) -> io::Result<()> {
    writeln!(out, "Host: {}", printable(&report.host))?;
    writeln!(
        out,
        "Software: {} checked, {} NOT checked",
        report.checked_packages,
        report.unmatched.len()
    )?;
    let shown = report.findings.len();
    let exploited = report.findings.iter().filter(|f| f.kev).count();
    writeln!(
        out,
        "Findings: {shown} of {total} match the filters, {exploited} known exploited\n"
    )?;
    let take = if limit == 0 { shown } else { limit };
    let lines: Vec<Line> = report.findings.iter().take(take).map(line).collect();
    if !lines.is_empty() {
        let widths = WIDTHS.map(Constraint::Length);
        let widths: Vec<Constraint> = widths.into_iter().chain([Constraint::Fill(1)]).collect();
        table(out, &HEADER, &widths, &lines)?;
    }
    if take < shown {
        writeln!(out, "... {} more, use --limit 0 to show all", shown - take)?;
    }
    unchecked(out, &report.unmatched, limit == 0)?;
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

fn unchecked(out: &mut impl Write, names: &[String], all: bool) -> io::Result<()> {
    if names.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "{} items had no CVE data under their name and are NOT checked:",
        names.len()
    )?;
    let shown = if all { names.len() } else { UNCHECKED_PREVIEW };
    let list: Vec<&str> = names.iter().take(shown).map(String::as_str).collect();
    let more = if shown < names.len() {
        ", ... (--limit 0 for all)"
    } else {
        ""
    };
    writeln!(out, "  {}{more}", printable(&list.join(", ")))
}

fn severity(kev: bool, cvss: Option<f64>) -> Option<Color> {
    match cvss {
        _ if kev => Some(Color::Magenta),
        Some(score) if score >= 9.0 => Some(Color::Red),
        Some(score) if score >= 7.0 => Some(Color::Yellow),
        _ => None,
    }
}
