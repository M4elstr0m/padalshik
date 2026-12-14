use super::{
    render::{Screen, printable},
    severity::{Severity, is_weak},
};
use crate::intel::{
    age,
    finding::{Finding, Patch, Report},
};
use ratatui::{
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};
use std::io::{self, Write};

const BAR: usize = 40;

pub fn header(
    out: &mut impl Write,
    screen: Screen,
    report: &Report,
    total: usize,
) -> io::Result<()> {
    let lines = header_lines(report, total);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Cyan))
        .title(" padalshik ".cyan().bold());
    let height = lines.len() as u16 + 2;
    screen.widget(out, Paragraph::new(lines).block(block), height)
}

/// The header's content, without the surrounding border: reused by the
/// static report and by the live, resizable view (`live.rs`).
pub fn header_lines(report: &Report, total: usize) -> Vec<Line<'static>> {
    let exploited = report.findings.iter().filter(|f| f.kev).count();
    let alarm = if exploited > 0 {
        Color::Magenta
    } else {
        Color::Green
    };
    let lines = vec![
        Line::from(vec![
            "Host      ".dark_gray(),
            printable(&report.host).bold(),
        ]),
        Line::from(vec![
            "Software  ".dark_gray(),
            format!("{} identified", report.checked_packages).green(),
            "  ".into(),
            format!("{} searched, no record anywhere", report.no_record.len()).yellow(),
            "  ".into(),
            format!("{} could not be checked", report.unmatched.len()).light_red(),
        ]),
        Line::from(vec![
            "Findings  ".dark_gray(),
            format!(
                "{} of {total} shown by the filters  ",
                report.findings.len()
            )
            .into(),
            Span::styled(
                format!("{exploited} known exploited (KEV)"),
                Style::new().fg(alarm).bold(),
            ),
        ]),
    ];
    let mut lines = lines;
    if report.hidden.uncertain > 0 {
        let note = format!(
            "{} uncertain matches ({} KEV) not listed, see --show-uncertain",
            report.hidden.uncertain, report.hidden.exploited
        );
        lines.push(Line::from(vec!["Hidden    ".dark_gray(), note.yellow()]));
    }
    if report.hidden.patched > 0 {
        let note = format!(
            "{} patched by the distribution, see --show-patched",
            report.hidden.patched
        );
        lines.push(Line::from(vec!["Patched   ".dark_gray(), note.green()]));
    }
    if report.hidden.minor > 0 {
        let note = format!(
            "{} rated unimportant by the distribution, see --show-minor",
            report.hidden.minor
        );
        lines.push(Line::from(vec!["Minor     ".dark_gray(), note.yellow()]));
    }
    let new = report.findings.iter().filter(|f| f.new).count();
    if new > 0 {
        let note = format!("{new} findings since the previous scan");
        lines.push(Line::from(vec![
            "New       ".dark_gray(),
            note.light_red().bold(),
        ]));
    }
    if report.hidden.ruled_out > 0 {
        let note = format!(
            "{} cannot apply here, see --show-ruled-out",
            report.hidden.ruled_out
        );
        lines.push(Line::from(vec!["Ruled out ".dark_gray(), note.green()]));
    }
    let oldest = report
        .findings
        .iter()
        .filter(|f| f.fixed.is_some() || f.patch == Patch::Open)
        .filter_map(|f| {
            f.known_since
                .as_deref()
                .and_then(age::days_since)
                .map(|d| (d, f))
        })
        .max_by_key(|(days, _)| *days);
    if let Some((days, finding)) = oldest {
        let note = format!(
            "{days} days open: {} {} (known since {})",
            finding.package,
            finding.cve,
            finding.known_since.as_deref().unwrap_or_default()
        );
        lines.push(Line::from(vec![
            "Oldest    ".dark_gray(),
            note.light_red().bold(),
        ]));
    }
    lines
}

pub fn bars(out: &mut impl Write, screen: Screen, findings: &[Finding]) -> io::Result<()> {
    writeln!(out)?;
    for line in bars_lines(findings) {
        screen.line(out, line)?;
    }
    Ok(())
}

/// One `Vec<Span>` per row: the severity bars, then an optional note about
/// how many uncertain matches are not shown. Reused by `live.rs`.
pub fn bars_lines(findings: &[Finding]) -> Vec<Vec<Span<'static>>> {
    let count = |severity| {
        let matching = findings
            .iter()
            .filter(|f| !is_weak(f) && Severity::of(f.cvss) == severity);
        matching.count()
    };
    let largest = Severity::ALL
        .map(count)
        .into_iter()
        .max()
        .unwrap_or(0)
        .max(1);
    let mut lines: Vec<Vec<Span>> = Severity::ALL
        .map(|severity| {
            let number = count(severity);
            let length = (number * BAR).div_ceil(largest);
            vec![
                Span::styled(format!(" {:<9}", severity.label()), severity.badge()),
                format!(" {number:>5} ").bold(),
                Span::styled("█".repeat(length), Style::new().fg(severity.color())),
            ]
        })
        .into();
    let weak = findings.iter().filter(|f| is_weak(f)).count();
    if weak > 0 {
        let note = format!(" {weak} more are uncertain matches, listed last");
        lines.push(vec![note.dark_gray()]);
    }
    lines
}
