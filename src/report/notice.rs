use super::{
    ansi,
    render::{Screen, printable},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Paragraph, Widget},
};
use std::io::{self, Write};

const PANEL_MAX: u16 = 100;
const PANEL_MIN: u16 = 40;

#[derive(Clone, Copy)]
pub enum Kind {
    Ok,
    Warn,
    Error,
    Step,
}

impl Kind {
    fn mark(self) -> Span<'static> {
        match self {
            Kind::Ok => "✓".green().bold(),
            Kind::Warn => "!".yellow().bold(),
            Kind::Error => "✗".light_red().bold(),
            Kind::Step => "›".cyan().bold(),
        }
    }

    fn style(self) -> Style {
        match self {
            Kind::Warn => Style::new().fg(Color::Yellow),
            Kind::Error => Style::new().fg(Color::LightRed).bold(),
            Kind::Ok | Kind::Step => Style::new(),
        }
    }
}

pub fn say(out: &mut impl Write, screen: Screen, kind: Kind, text: &str) -> io::Result<()> {
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = printable(line);
        lines.push(if index == 0 {
            Line::from(vec![
                " ".into(),
                kind.mark(),
                " ".into(),
                Span::styled(line, kind.style()),
            ])
        } else {
            Line::from(Span::styled(
                format!("   {line}"),
                Style::new().fg(Color::DarkGray),
            ))
        });
    }
    wide(out, screen, lines)
}

pub fn link(out: &mut impl Write, screen: Screen, url: &str) -> io::Result<()> {
    let url = Span::styled(printable(url), Style::new().fg(Color::Cyan).underlined());
    wide(out, screen, vec![Line::from(vec!["   ".into(), url])])
}

pub fn item(out: &mut impl Write, screen: Screen, label: &str, value: &str) -> io::Result<()> {
    let line = Line::from(vec![
        format!("   {label:<10}").dark_gray(),
        printable(value).into(),
    ]);
    wide(out, screen, vec![line])
}

pub fn prompt(out: &mut impl Write, screen: Screen, question: &str) -> io::Result<()> {
    let line = Line::from(vec![
        " ".into(),
        "?".magenta().bold(),
        " ".into(),
        printable(question).bold(),
        " [y/N] ".dark_gray(),
    ]);
    let area = Rect::new(0, 0, (line.width() as u16).max(screen.width), 1);
    let mut buffer = Buffer::empty(area);
    Paragraph::new(line).render(area, &mut buffer);
    ansi::write_inline(out, &buffer, screen.color)
}

pub fn panel_width(screen: Screen) -> usize {
    usize::from(screen.width.clamp(PANEL_MIN, PANEL_MAX))
}

pub fn panel(
    out: &mut impl Write,
    screen: Screen,
    title: &str,
    body: Vec<Line<'static>>,
) -> io::Result<()> {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Cyan))
        .padding(Padding::horizontal(1))
        .title(format!(" {title} ").cyan().bold());
    let height = body.len() as u16 + 2;
    let sized = Screen {
        width: panel_width(screen) as u16,
        ..screen
    };
    sized.widget(out, Paragraph::new(body).block(block), height)
}

fn wide(out: &mut impl Write, screen: Screen, lines: Vec<Line<'static>>) -> io::Result<()> {
    let widest = lines.iter().map(Line::width).max().unwrap_or(0) as u16;
    let sized = Screen {
        width: widest.max(screen.width),
        ..screen
    };
    let height = lines.len() as u16;
    sized.widget(out, Paragraph::new(lines), height)
}
