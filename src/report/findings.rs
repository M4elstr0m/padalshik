use super::{
    overview, priorities,
    reach::{Reach, exposure_label},
    render::{Line, Screen, printable, table},
    severity::{Severity, is_weak},
    unchecked,
};
use crate::intel::{
    age,
    finding::{Confidence, Finding, Patch, Report},
    poc,
};
use ratatui::{
    layout::Constraint,
    style::{Style, Stylize},
};
use std::io::{self, Write};

pub(crate) const HEADER: [&str; 18] = [
    "SEVERITY",
    "CVE",
    "CVSS",
    "EPSS",
    "KEV",
    "NEW",
    "TYPE",
    "COND",
    "POC",
    "PACKAGE",
    "AGE",
    "INSTALLED",
    "EXPOSED",
    "REACH",
    "FIX",
    "FIXED IN",
    "MATCH",
    "SUMMARY",
];
pub(crate) const WIDTHS: [u16; 17] = [10, 18, 4, 5, 3, 3, 11, 4, 6, 7, 5, 7, 8, 5, 3, 8, 8];
pub(crate) const SIZED_TO_CONTENT: [usize; 3] = [9, 11, 15];
pub(crate) const WIDEST: usize = 28;
pub(crate) const NARROWEST_WITH_SUMMARY: u16 = 190;
/// NEW, COND, AGE, MATCH: hidden unless `--verbose`. Removed highest index first
/// so earlier indices stay valid as columns are dropped.
const HIDDEN_BY_DEFAULT: [usize; 4] = [16, 10, 7, 5];

pub fn findings(
    out: &mut impl Write,
    screen: Screen,
    report: &Report,
    total: usize,
    limit: Option<usize>,
    verbose: bool,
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
        screen.line(
            out,
            vec![
                "  FIX  ".dark_gray(),
                "o".green().bold(),
                " a fixed version is listed   ".dark_gray(),
                "x".red().bold(),
                " none listed".dark_gray(),
            ],
        )?;
        let lines: Vec<Line> = rows.into_iter().map(line).collect();
        let mut widths = widths(&lines);
        let mut columns = HEADER.len();
        if screen.width < NARROWEST_WITH_SUMMARY {
            columns -= 1;
            widths.truncate(columns);
        }
        let mut lines: Vec<Line> = lines
            .into_iter()
            .map(|mut line| {
                line.cells.truncate(columns);
                line
            })
            .collect();
        let mut header: Vec<&str> = HEADER[..columns].to_vec();
        if !verbose {
            for index in HIDDEN_BY_DEFAULT.into_iter().filter(|i| *i < columns) {
                header.remove(index);
                widths.remove(index);
                for line in &mut lines {
                    line.cells.remove(index);
                }
            }
        }
        table(out, screen, &header, &widths, &lines)?;
    }
    if take < shown {
        writeln!(out, "... {} more hidden by --limit", shown - take)?;
    }
    if verbose {
        unchecked::print(out, screen, &report.unmatched)?;
        for warning in &report.warnings {
            screen.line(out, vec!["! ".yellow().bold(), printable(warning).yellow()])?;
        }
    }
    Ok(())
}

pub(crate) fn age_label(finding: &Finding) -> String {
    match finding.known_since.as_deref().and_then(age::days_since) {
        Some(days) => format!("{days}d"),
        None => "-".to_owned(),
    }
}

pub(crate) fn widths(lines: &[Line]) -> Vec<Constraint> {
    let mut widths = WIDTHS;
    for column in SIZED_TO_CONTENT {
        let longest = lines.iter().map(|l| l.cells[column].0.chars().count());
        let longest = longest.max().unwrap_or(0).min(WIDEST);
        widths[column] = widths[column].max(longest as u16);
    }
    let fixed = widths.map(Constraint::Length);
    fixed.into_iter().chain([Constraint::Fill(1)]).collect()
}

pub(crate) fn line(finding: &Finding) -> Line {
    let severity = Severity::of(finding.cvss);
    let score = |value: Option<f64>, digits: usize| {
        value.map_or("-".to_owned(), |v| format!("{v:.digits$}"))
    };
    let matched = match finding.confidence {
        _ if finding.patch == Patch::Patched => "patched",
        _ if finding.all_versions => "all-ver?",
        _ if finding.patch == Patch::Open => "distro",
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
    let fixed = finding.fixed.as_ref();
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
            (
                if finding.new { "*" } else { "" }.to_owned(),
                plain.light_red().bold(),
            ),
            (finding.kind.to_owned(), plain.cyan()),
            (
                if finding.condition.is_some() {
                    "if"
                } else {
                    ""
                }
                .to_owned(),
                plain.yellow(),
            ),
            {
                let stars = poc::label(finding);
                (
                    stars,
                    if finding.exploit.is_some() {
                        plain.light_red()
                    } else {
                        plain
                    },
                )
            },
            (finding.package.clone(), plain.bold()),
            (age_label(finding), plain.dark_gray()),
            (finding.installed.clone(), plain),
            (exposure_label(finding).to_owned(), plain),
            (
                Reach::of(finding.vector.as_deref()).label().to_owned(),
                plain,
            ),
            match fixed {
                Some(_) => (" o".to_owned(), Style::new().green().bold()),
                None => (" x".to_owned(), Style::new().red().bold()),
            },
            (finding.fixed.clone().unwrap_or_default(), plain.green()),
            (matched.to_owned(), plain.dark_gray()),
            (
                finding.ruled_out.as_ref().map_or_else(
                    || finding.summary.clone(),
                    |reason| format!("RULED OUT, {reason}"),
                ),
                plain,
            ),
        ],
    }
}
