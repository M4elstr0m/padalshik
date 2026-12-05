use super::render::{Screen, printable};
use crate::intel::finding::{Reason, Unmatched};
use ratatui::{
    style::Stylize,
    text::Line,
    widgets::{Paragraph, Wrap},
};
use std::{
    collections::BTreeMap,
    io::{self, Write},
};

pub fn print(out: &mut impl Write, screen: Screen, missed: &[Unmatched]) -> io::Result<()> {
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
        writeln!(out)?;
        let title = format!("\u{25b6} NOT checked, {why} ({})", items.len());
        screen.line(out, vec![title.light_red().bold()])?;
        let text = printable(&items.join(", "));
        let characters = text.chars().count();
        let height = characters / usize::from(screen.width.max(1)) * 2 + 2;
        let paragraph = Paragraph::new(Line::from(text)).wrap(Wrap { trim: true });
        let used = paragraph.line_count(screen.width).min(height.max(1));
        screen.widget(out, paragraph, u16::try_from(used).unwrap_or(u16::MAX))?;
    }
    Ok(())
}
