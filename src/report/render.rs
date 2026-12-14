use super::ansi;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Style,
    text::Span,
    widgets::{Cell, Row, Table, Widget},
};
use std::io::{self, IsTerminal, Write};

const CHUNK: usize = 500;
const DEFAULT_WIDTH: u16 = 140;

#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum ColorChoice {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy)]
pub struct Screen {
    pub width: u16,
    pub color: bool,
    pub err_color: bool,
    /// Stdout is a terminal: safe to animate, redraw in place and read keys.
    /// False for a pipe, a redirect, or `--json`: that path never changes
    /// what it prints once started, matching every other CLI tool.
    pub interactive: bool,
}

impl Screen {
    pub fn detect(choice: ColorChoice) -> Self {
        let columns = || std::env::var("COLUMNS").ok()?.parse().ok();
        let width = terminal_size::terminal_size()
            .map(|(width, _)| width.0)
            .or_else(columns)
            .unwrap_or(DEFAULT_WIDTH);
        let interactive = io::stdout().is_terminal();
        let wanted = |terminal: bool| match choice {
            ColorChoice::Always => true,
            ColorChoice::Never => false,
            ColorChoice::Auto => {
                !cfg!(windows) && std::env::var_os("NO_COLOR").is_none() && terminal
            }
        };
        Self {
            width,
            color: wanted(interactive),
            err_color: wanted(io::stderr().is_terminal()),
            interactive,
        }
    }

    pub fn stderr(self) -> Self {
        Self {
            color: self.err_color,
            interactive: io::stderr().is_terminal(),
            ..self
        }
    }

    pub fn widget(self, out: &mut impl Write, widget: impl Widget, height: u16) -> io::Result<()> {
        let area = Rect::new(0, 0, self.width, height);
        let mut buffer = Buffer::empty(area);
        widget.render(area, &mut buffer);
        ansi::write(out, &buffer, self.color)
    }

    pub fn line(self, out: &mut impl Write, spans: Vec<Span>) -> io::Result<()> {
        self.widget(out, ratatui::text::Line::from(spans), 1)
    }
}

pub struct Line {
    pub cells: Vec<(String, Style)>,
}

/// Renders at the table's own natural width (every column's `Constraint`
/// summed, plus the default one-space gap between columns), never at
/// `screen.width`: a table wider than the terminal is the terminal's own
/// wrapping or horizontal scroll to handle, not ours to truncate.
pub fn table(
    out: &mut impl Write,
    screen: Screen,
    header: &[&str],
    widths: &[Constraint],
    lines: &[Line],
) -> io::Result<()> {
    let bold = Style::new().bold().underlined();
    let width = natural_width(widths, header.len());
    let mut titles = Some(Row::new(header.iter().copied()).style(bold));
    for chunk in lines.chunks(CHUNK) {
        let rows = chunk.iter().map(|line| {
            let cells = line.cells.iter();
            Row::new(cells.map(|(text, style)| Cell::from(printable(text)).style(*style)))
        });
        let mut table = Table::new(rows, widths.iter().copied());
        let top = u16::from(titles.is_some());
        if let Some(titles) = titles.take() {
            table = table.header(titles);
        }
        let area = Rect::new(0, 0, width, chunk.len() as u16 + top);
        let mut buffer = Buffer::empty(area);
        table.render(area, &mut buffer);
        ansi::write(out, &buffer, screen.color)?;
    }
    Ok(())
}

fn natural_width(widths: &[Constraint], columns: usize) -> u16 {
    let lengths: u16 = widths
        .iter()
        .map(|constraint| match constraint {
            Constraint::Length(n) => *n,
            _ => 0,
        })
        .sum();
    lengths + columns.saturating_sub(1) as u16
}

pub fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_terminal_escapes_from_host_data() {
        assert_eq!(printable("a\x1b]0;x\x07b\n"), "a]0;xb");
    }
}
