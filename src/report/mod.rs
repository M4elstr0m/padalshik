pub mod filter;
pub mod inventory;
mod render;

use crate::intel::finding::Report;
use ratatui::{layout::Constraint, style::Color};
use render::{Line, printable, table};
use std::io::{self, Write};

pub fn findings(
    out: &mut impl Write,
    report: &Report,
    total: usize,
    limit: usize,
) -> io::Result<()> {
    writeln!(out, "Host: {}", printable(&report.host))?;
    writeln!(
        out,
        "Packages: {} checked, {} NOT checked",
        report.checked_packages, report.unchecked_packages
    )?;
    let shown = report.findings.len();
    let exploited = report.findings.iter().filter(|f| f.kev).count();
    writeln!(
        out,
        "Findings: {shown} of {total} match the filters, {exploited} known exploited\n"
    )?;
    let score = |value: Option<f64>, digits: usize| {
        value.map_or("-".to_owned(), |v| format!("{v:.digits$}"))
    };
    let take = if limit == 0 { shown } else { limit };
    let lines: Vec<Line> = report
        .findings
        .iter()
        .take(take)
        .map(|f| Line {
            cells: vec![
                f.cve.clone(),
                score(f.cvss, 1),
                score(f.epss, 3),
                if f.kev { "YES" } else { "" }.to_owned(),
                f.package.clone(),
                f.installed.clone(),
                f.fixed.clone().unwrap_or_else(|| "-".to_owned()),
                f.summary.clone(),
            ],
            color: severity(f.kev, f.cvss),
        })
        .collect();
    if !lines.is_empty() {
        let header = [
            "CVE",
            "CVSS",
            "EPSS",
            "KEV",
            "PACKAGE",
            "INSTALLED",
            "FIXED",
            "SUMMARY",
        ];
        let widths = [18, 4, 5, 3, 22, 20, 20].map(Constraint::Length);
        let widths: Vec<Constraint> = widths.into_iter().chain([Constraint::Fill(1)]).collect();
        table(out, &header, &widths, &lines)?;
    }
    if take < shown {
        writeln!(out, "... {} more, use --limit 0 to show all", shown - take)?;
    }
    for warning in &report.warnings {
        writeln!(out, "warning: {}", printable(warning))?;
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
