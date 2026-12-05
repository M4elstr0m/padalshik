use super::{
    overview, priorities,
    render::{Line, Screen, printable, table},
    severity::{Severity, is_weak},
    unchecked,
};
use crate::intel::finding::{Confidence, Finding, Report};
use ratatui::{
    layout::Constraint,
    style::{Style, Stylize},
};
use std::io::{self, Write};

const HEADER: [&str; 10] = [
    "SEVERITY",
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
const WIDTHS: [u16; 9] = [10, 18, 4, 5, 3, 7, 9, 5, 8];
const SIZED_TO_CONTENT: [usize; 3] = [5, 6, 7];
const WIDEST: usize = 28;
const NARROWEST_WITH_SUMMARY: u16 = 140;

pub fn findings(
    out: &mut impl Write,
    screen: Screen,
    report: &Report,
    total: usize,
    limit: Option<usize>,
) -> io::Result<()> {
    overview::header(out, screen, report, total)?;
    if !report.findings.is_empty() {
        overview::bars(out, screen, &report.findings)?;
        writeln!(out)?;
        priorities::print(out, screen, &report.findings)?;
    }
    let shown = report.findings.len();
    let take = limit.unwrap_or(shown);
    let visible = &report.findings[..take.min(shown)];
    let (weak, solid): (Vec<&Finding>, Vec<&Finding>) = visible.iter().partition(|f| is_weak(f));
    let sections = [
        ("All findings, most critical first", solid),
        ("Uncertain matches, verify before acting", weak),
    ];
    for (title, rows) in sections {
        if rows.is_empty() {
            continue;
        }
        writeln!(out)?;
        screen.line(out, vec![format!("\u{25b6} {title}").cyan().bold()])?;
        let lines: Vec<Line> = rows.into_iter().map(line).collect();
        let mut widths = widths(&lines);
        let mut columns = HEADER.len();
        if screen.width < NARROWEST_WITH_SUMMARY {
            columns -= 1;
            widths.truncate(columns);
        }
        let lines: Vec<Line> = lines
            .into_iter()
            .map(|mut line| {
                line.cells.truncate(columns);
                line
            })
            .collect();
        table(out, screen, &HEADER[..columns], &widths, &lines)?;
    }
    if take < shown {
        writeln!(out, "... {} more hidden by --limit", shown - take)?;
    }
    unchecked::print(out, screen, &report.unmatched)?;
    for warning in &report.warnings {
        screen.line(out, vec!["! ".yellow().bold(), printable(warning).yellow()])?;
    }
    Ok(())
}

fn widths(lines: &[Line]) -> Vec<Constraint> {
    let mut widths = WIDTHS;
    for column in SIZED_TO_CONTENT {
        let longest = lines.iter().map(|l| l.cells[column].0.chars().count());
        let longest = longest.max().unwrap_or(0).min(WIDEST);
        widths[column] = widths[column].max(longest as u16);
    }
    let fixed = widths.map(Constraint::Length);
    fixed.into_iter().chain([Constraint::Fill(1)]).collect()
}

fn line(finding: &Finding) -> Line {
    let severity = Severity::of(finding.cvss);
    let score = |value: Option<f64>, digits: usize| {
        value.map_or("-".to_owned(), |v| format!("{v:.digits$}"))
    };
    let matched = match finding.confidence {
        _ if finding.all_versions => "all-ver?",
        Confidence::Advisory => "advisory",
        Confidence::Vendor => "vendor",
        Confidence::NameOnly => "name?",
    };
    let weak = is_weak(finding);
    let plain = if weak {
        Style::new().dim()
    } else {
        Style::new()
    };
    let badge = if weak { plain } else { severity.badge() };
    let colored = plain.fg(severity.color());
    let kev = Style::new().white().on_magenta().bold();
    let fixed = finding.fixed.clone();
    Line {
        cells: vec![
            (format!(" {}", severity.label()), badge),
            (finding.cve.clone(), colored.bold()),
            (score(finding.cvss, 1), colored),
            (score(finding.epss, 3), plain),
            if finding.kev {
                ("KEV".to_owned(), kev)
            } else {
                (String::new(), plain)
            },
            (finding.package.clone(), plain.bold()),
            (finding.installed.clone(), plain),
            (
                fixed.clone().unwrap_or_else(|| "-".to_owned()),
                if fixed.is_some() {
                    plain.green()
                } else {
                    plain
                },
            ),
            (matched.to_owned(), plain.dark_gray()),
            (finding.summary.clone(), plain),
        ],
    }
}
