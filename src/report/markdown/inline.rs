use ratatui::{
    style::{Color, Style},
    text::Span,
};

pub fn spans(text: &str, base: Style) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut plain = String::new();
    let mut at = 0;
    while at < chars.len() {
        let rest = &chars[at..];
        let Some((styled, used)) = token(rest, base) else {
            plain.push(chars[at]);
            at += 1;
            continue;
        };
        if !plain.is_empty() {
            found.push(Span::styled(std::mem::take(&mut plain), base));
        }
        found.extend(styled);
        at += used;
    }
    if !plain.is_empty() {
        found.push(Span::styled(plain, base));
    }
    found
}

fn token(rest: &[char], base: Style) -> Option<(Vec<Span<'static>>, usize)> {
    let starts = |pattern: &str| rest.iter().take(pattern.len()).copied().eq(pattern.chars());
    if starts("**") {
        let end = find(rest, "**", 2)?;
        let inner: String = rest[2..end].iter().collect();
        return Some((spans(&inner, base.bold()), end + 2));
    }
    if starts("`") {
        let end = find(rest, "`", 1)?;
        let code: String = rest[1..end].iter().collect();
        return Some((vec![Span::styled(code, base.fg(Color::Yellow))], end + 1));
    }
    if starts("[") {
        return markdown_link(rest, base);
    }
    if starts("http://") || starts("https://") {
        let length = rest.iter().take_while(|c| !c.is_whitespace()).count();
        let url: String = rest[..length].iter().collect();
        let trimmed = url.trim_end_matches(['.', ',', ')', ';']);
        let used = trimmed.chars().count();
        return Some((
            vec![Span::styled(trimmed.to_owned(), link_style(base))],
            used,
        ));
    }
    if starts("*") && rest.get(1).is_some_and(|c| !c.is_whitespace()) {
        let end = find(rest, "*", 1)?;
        let inner: String = rest[1..end].iter().collect();
        return Some((spans(&inner, base.italic()), end + 1));
    }
    None
}

fn markdown_link(rest: &[char], base: Style) -> Option<(Vec<Span<'static>>, usize)> {
    let close = find(rest, "](", 1)?;
    let end = find(rest, ")", close + 2)?;
    let label: String = rest[1..close].iter().collect();
    let url: String = rest[close + 2..end].iter().collect();
    let mut found = vec![Span::styled(label.clone(), link_style(base))];
    if url != label {
        found.push(Span::styled(format!(" {url}"), base.fg(Color::DarkGray)));
    }
    Some((found, end + 1))
}

fn link_style(base: Style) -> Style {
    base.fg(Color::Cyan).underlined()
}

fn find(rest: &[char], pattern: &str, from: usize) -> Option<usize> {
    let wanted: Vec<char> = pattern.chars().collect();
    (from..rest.len().saturating_sub(wanted.len() - 1)).find(|&i| rest[i..].starts_with(&wanted))
}
