mod inline;
#[cfg(test)]
mod tests;

use super::render::printable;
use ratatui::{
    style::{Color, Style, Stylize},
    text::{Line, Span},
};

pub fn lines(text: &str, width: usize) -> Vec<Line<'static>> {
    let mut out: Vec<Line<'static>> = Vec::new();
    let mut after_blank = true;
    for raw in text.lines() {
        let clean = printable(raw);
        let line = clean.trim();
        if line.is_empty() {
            if !after_blank {
                out.push(Line::default());
                after_blank = true;
            }
            continue;
        }
        after_blank = false;
        if let Some((level, title)) = heading(line) {
            let style = match level {
                1 => Style::new().fg(Color::Cyan).bold().underlined(),
                2 => Style::new().fg(Color::Cyan).bold(),
                _ => Style::new().bold(),
            };
            out.extend(wrap(vec![], vec![], inline::spans(title, style), width));
        } else if line.len() >= 3 && line.chars().all(|c| c == '-' || c == '*' || c == '_') {
            out.push(Line::from("─".repeat(width).dark_gray()));
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let (first, rest) = (vec!["• ".cyan()], vec!["  ".into()]);
            out.extend(wrap(first, rest, inline::spans(item, Style::new()), width));
        } else if let Some(quote) = line.strip_prefix("> ") {
            let bar = || vec!["▎ ".dark_gray()];
            let words = inline::spans(quote, Style::new().fg(Color::Gray).italic());
            out.extend(wrap(bar(), bar(), words, width));
        } else {
            out.extend(wrap(
                vec![],
                vec![],
                inline::spans(line, Style::new()),
                width,
            ));
        }
    }
    while out.last().is_some_and(|line| line.width() == 0) {
        out.pop();
    }
    out
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    let title = line[level..].strip_prefix(' ')?;
    (1..=6).contains(&level).then_some((level, title.trim()))
}

fn wrap(
    first: Vec<Span<'static>>,
    rest: Vec<Span<'static>>,
    spans: Vec<Span<'static>>,
    width: usize,
) -> Vec<Line<'static>> {
    let indent: usize = first.iter().map(Span::width).sum();
    let room = width.saturating_sub(indent).max(8);
    let mut lines: Vec<Vec<Span<'static>>> = vec![first];
    let mut used = 0;
    for span in spans {
        for word in span.content.split_inclusive(' ') {
            for piece in chunks(word, room) {
                let length = piece.trim_end().chars().count();
                if used > 0 && used + length > room {
                    lines.push(rest.clone());
                    used = 0;
                }
                used += piece.chars().count();
                lines
                    .last_mut()
                    .expect("one line is always open")
                    .push(Span::styled(piece, span.style));
            }
        }
    }
    lines.into_iter().map(Line::from).collect()
}

fn chunks(word: &str, room: usize) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    chars
        .chunks(room)
        .map(|part| part.iter().collect())
        .collect()
}
