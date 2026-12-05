use super::{reach::Reach, render::Screen, severity::is_weak};
use crate::intel::finding::{Exposure, Finding};
use ratatui::{style::Stylize, text::Span};
use std::{
    collections::BTreeSet,
    io::{self, Write},
};

const EXAMPLES: usize = 4;

type View = (&'static str, fn(&Finding) -> bool);

pub const TITLE: &str = "How an intruder would rank this host";

pub fn print(out: &mut impl Write, screen: Screen, findings: &[Finding]) -> io::Result<()> {
    writeln!(out)?;
    screen.line(out, vec![format!("\u{25b6} {TITLE}").cyan().bold()])?;
    for line in lines(findings) {
        screen.line(out, line)?;
    }
    Ok(())
}

/// One `Vec<Span>` per row: the three intruder views, then an optional note
/// about findings whose exposure is unknown. Reused by `live.rs`.
pub fn lines(findings: &[Finding]) -> Vec<Vec<Span<'static>>> {
    let views: [View; 3] = [
        ("Known exploited (KEV)", |f| f.kev),
        ("Remote, unauthenticated", |f| {
            f.exposure == Exposure::Network && Reach::of(f.vector.as_deref()) == Reach::Remote
        }),
        ("Local, High/Critical severity, running", |f| {
            matches!(f.exposure, Exposure::Network | Exposure::Running)
                && Reach::of(f.vector.as_deref()) == Reach::Local
                && f.cvss.is_some_and(|score| score >= 7.0)
        }),
    ];
    let mut lines = Vec::new();
    for (title, wanted) in views {
        let found: Vec<&Finding> = findings
            .iter()
            .filter(|f| !is_weak(f) && wanted(f))
            .collect();
        let packages: BTreeSet<&str> = found.iter().map(|f| f.package.as_str()).collect();
        let examples: Vec<&str> = found
            .iter()
            .take(EXAMPLES)
            .map(|f| f.cve.as_str())
            .collect();
        let count = format!("{:>4}", found.len());
        lines.push(vec![
            format!("  {title:<39}").into(),
            if found.is_empty() {
                count.green()
            } else {
                count.light_red().bold()
            },
            format!("  in {} packages  ", packages.len()).dark_gray(),
            if examples.is_empty() {
                String::new().into()
            } else {
                format!("({})", examples.join(", ")).into()
            },
        ]);
    }
    let unknown = findings
        .iter()
        .filter(|f| f.exposure == Exposure::Unknown)
        .count();
    if unknown > 0 {
        let note = format!("  {unknown} findings have unknown exposure");
        lines.push(vec![note.dark_gray()]);
    }
    lines
}
