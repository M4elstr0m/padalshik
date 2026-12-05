use super::{
    render::{Line, Screen, table},
    severity::{Severity, is_weak},
};
use crate::intel::finding::Finding;
use ratatui::{
    layout::Constraint,
    style::{Style, Stylize},
};
use std::{
    collections::BTreeMap,
    io::{self, Write},
};

const SHOWN: usize = 8;

struct Package<'a> {
    name: &'a str,
    worst: Severity,
    count: usize,
    exploited: bool,
    top_score: f64,
}

pub fn print(out: &mut impl Write, screen: Screen, findings: &[Finding]) -> io::Result<()> {
    let mut packages: BTreeMap<&str, Package> = BTreeMap::new();
    for finding in findings.iter().filter(|f| !is_weak(f)) {
        let entry = packages.entry(&finding.package).or_insert(Package {
            name: &finding.package,
            worst: Severity::Unscored,
            count: 0,
            exploited: false,
            top_score: 0.0,
        });
        entry.count += 1;
        entry.worst = entry.worst.min(Severity::of(finding.cvss));
        entry.exploited |= finding.kev;
        entry.top_score = entry.top_score.max(finding.cvss.unwrap_or(0.0));
    }
    let mut ranked: Vec<Package> = packages.into_values().collect();
    ranked.sort_by(|a, b| {
        (b.exploited.cmp(&a.exploited))
            .then_with(|| b.top_score.total_cmp(&a.top_score))
            .then_with(|| b.count.cmp(&a.count))
    });
    if ranked.is_empty() {
        return Ok(());
    }
    screen.line(out, vec!["\u{25b6} Fix these first".cyan().bold()])?;
    let lines: Vec<Line> = ranked
        .iter()
        .take(SHOWN)
        .map(|p| Line {
            cells: vec![
                (format!(" {}", p.worst.label()), p.worst.badge()),
                (p.name.to_owned(), Style::new().bold()),
                (format!("{:>4}", p.count), Style::new()),
                (
                    format!("{:>4.1}", p.top_score),
                    Style::new().fg(p.worst.color()),
                ),
                (
                    if p.exploited { "KEV" } else { "" }.to_owned(),
                    Style::new().magenta(),
                ),
            ],
        })
        .collect();
    let header = ["WORST", "PACKAGE", "CVES", "MAX", ""];
    let widths = [10, 34, 4, 4, 3].map(Constraint::Length);
    table(out, screen, &header, &widths, &lines)
}
