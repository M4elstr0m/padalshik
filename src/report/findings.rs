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

pub(crate) const HEADER: [&str; 19] = [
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
    "LOCATIONS",
    "SUMMARY",
];
/// NEW, COND, AGE, MATCH, LOCATIONS: hidden unless `--verbose`. Removed
/// highest index first so earlier indices stay valid as columns are dropped.
const HIDDEN_BY_DEFAULT: [usize; 5] = [17, 16, 10, 7, 5];

pub const NVD_MISSING: &str =
    "NVD data is not downloaded: applications were not checked. Run `padalshik update-db` first.";

pub fn findings(
    out: &mut impl Write,
    screen: Screen,
    report: &Report,
    total: usize,
    limit: Option<usize>,
    verbose: bool,
) -> io::Result<()> {
    overview::header(out, screen, report, total)?;
    if report.nvd_missing {
        screen.line(out, vec![NVD_MISSING.yellow().bold()])?;
    }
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
        let (header, lines) = visible_rows(&rows, verbose);
        let widths = widths(&header, &lines);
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

/// One line per finding, header to match: both with the `--verbose`-gated
/// columns dropped consistently, for any caller that renders a findings
/// table (the human-readable one, the CSV one).
pub(crate) fn visible_rows(findings: &[&Finding], verbose: bool) -> (Vec<&'static str>, Vec<Line>) {
    let mut lines: Vec<Line> = findings.iter().copied().map(line).collect();
    let mut header: Vec<&str> = HEADER.to_vec();
    if !verbose {
        for index in HIDDEN_BY_DEFAULT {
            header.remove(index);
            for line in &mut lines {
                line.cells.remove(index);
            }
        }
    }
    (header, lines)
}

pub(crate) fn age_label(finding: &Finding) -> String {
    match finding.known_since.as_deref().and_then(age::days_since) {
        Some(days) => format!("{days}d"),
        None => "-".to_owned(),
    }
}

/// Every column as wide as its longest value, header included: nothing here
/// is ever truncated. The terminal's own wrapping or horizontal scroll
/// handles a table wider than the window, by design (CLAUDE.md: the report
/// prints once, it does not reflow itself to the terminal's size).
pub(crate) fn widths(header: &[&str], lines: &[Line]) -> Vec<Constraint> {
    (0..header.len())
        .map(|column| {
            let label = header[column].chars().count();
            let longest = lines
                .iter()
                .map(|l| l.cells[column].0.chars().count())
                .max()
                .unwrap_or(0);
            Constraint::Length(label.max(longest) as u16)
        })
        .collect()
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
            (finding.locations.join("; "), plain.dark_gray()),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_matches_a_trimmed_header_without_panicking() {
        let finding = Finding::default();
        let findings = [&finding];
        for verbose in [false, true] {
            let (header, lines) = visible_rows(&findings, verbose);
            let widths = widths(&header, &lines);
            assert_eq!(header.len(), widths.len());
            assert_eq!(header.len(), lines[0].cells.len());
        }
    }

    #[test]
    fn hides_four_columns_by_default() {
        let finding = Finding::default();
        let (header, _) = visible_rows(&[&finding], false);
        assert_eq!(header.len(), HEADER.len() - HIDDEN_BY_DEFAULT.len());
        assert!(!header.contains(&"LOCATIONS"));
    }
}
