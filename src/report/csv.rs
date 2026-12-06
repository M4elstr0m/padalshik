use super::{findings::visible_rows, render::printable, severity::is_weak};
use crate::intel::finding::{Finding, Report};
use std::io::{self, Write};

const SEPARATOR: char = ',';

/// The same findings the human-readable table would show (same `--limit`),
/// but every column regardless of `--verbose`: a machine-readable export
/// has no "too cluttered to read" to protect against, so there is no
/// reason to withhold anything from it by default.
pub fn print(out: &mut impl Write, report: &Report, limit: Option<usize>) -> io::Result<()> {
    let shown = report.findings.len();
    let take = limit.unwrap_or(shown);
    let visible = &report.findings[..take.min(shown)];
    let (weak, solid): (Vec<&Finding>, Vec<&Finding>) = visible.iter().partition(|f| is_weak(f));
    let ordered: Vec<&Finding> = solid.into_iter().chain(weak).collect();
    let (header, lines) = visible_rows(&ordered, true);
    writeln!(out, "{}", row(header.iter().copied()))?;
    for line in lines {
        let fields = line.cells.into_iter().map(|(text, _)| text);
        writeln!(out, "{}", row(fields))?;
    }
    Ok(())
}

fn row(fields: impl Iterator<Item = impl AsRef<str>>) -> String {
    fields
        .map(|field| escape(field.as_ref()))
        .collect::<Vec<_>>()
        .join(&SEPARATOR.to_string())
}

fn escape(field: &str) -> String {
    let field = printable(field);
    if field.contains([SEPARATOR, '"', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_fields_with_the_separator_or_quotes() {
        assert_eq!(escape("plain"), "plain");
        assert_eq!(escape("a,b"), "\"a,b\"");
        assert_eq!(escape("say \"hi\""), "\"say \"\"hi\"\"\"");
    }
}
