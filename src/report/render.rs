use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Cell, Row, Table, Widget},
};
use std::io::{self, IsTerminal, Write};

const CHUNK: usize = 500;

pub struct Line {
    pub cells: Vec<String>,
    pub color: Option<Color>,
}

pub fn table(
    out: &mut impl Write,
    header: &[&str],
    widths: &[Constraint],
    lines: &[Line],
) -> io::Result<()> {
    let width = terminal_size::terminal_size().map_or(140, |(width, _)| width.0);
    let color =
        !cfg!(windows) && std::env::var_os("NO_COLOR").is_none() && io::stdout().is_terminal();
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let mut titles = Some(Row::new(header.iter().copied()).style(bold));
    for chunk in lines.chunks(CHUNK) {
        let rows = chunk
            .iter()
            .map(|line| Row::new(line.cells.iter().map(|cell| Cell::from(printable(cell)))));
        let mut table = Table::new(rows, widths.iter().copied());
        let top = u16::from(titles.is_some());
        if let Some(titles) = titles.take() {
            table = table.header(titles);
        }
        let area = Rect::new(0, 0, width, chunk.len() as u16 + top);
        let mut buffer = Buffer::empty(area);
        table.render(area, &mut buffer);
        for y in 0..area.height {
            let text: String = (0..area.width).map(|x| buffer[(x, y)].symbol()).collect();
            let line = y.checked_sub(top).and_then(|i| chunk.get(usize::from(i)));
            match line.and_then(|line| line.color).filter(|_| color) {
                Some(tint) => writeln!(out, "{}{}\x1b[0m", ansi(tint), text.trim_end())?,
                None => writeln!(out, "{}", text.trim_end())?,
            }
        }
    }
    Ok(())
}

pub fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

fn ansi(color: Color) -> &'static str {
    match color {
        Color::Red => "\x1b[31m",
        Color::Magenta => "\x1b[35m",
        Color::Yellow => "\x1b[33m",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_terminal_escapes_from_host_data() {
        assert_eq!(printable("a\x1b]0;x\x07b\n"), "a]0;xb");
    }
}
