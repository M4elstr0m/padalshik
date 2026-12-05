use super::{findings, intruder, overview, priorities, render::printable};
use crate::intel::finding::Report;
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Cell, Paragraph, Row, Table, TableState},
};

pub(super) fn draw(
    frame: &mut Frame,
    report: &Report,
    total: usize,
    rows: &[super::render::Line],
    widths: &[Constraint],
    scroll: usize,
) {
    let area = frame.area();
    let footer = Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1);
    let mut y = area.y;
    let mut take = |frame_height: u16| -> Rect {
        let height = frame_height.min(footer.y.saturating_sub(y));
        let rect = Rect::new(area.x, y, area.width, height);
        y = y.saturating_add(frame_height).min(footer.y);
        rect
    };

    let header_lines = overview::header_lines(report, total);
    let header_area = take(header_lines.len() as u16 + 2);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Cyan))
        .title(" cve-finder (live) ".cyan().bold());
    frame.render_widget(Paragraph::new(header_lines).block(block), header_area);

    if !report.findings.is_empty() {
        take(1);
        let bars: Vec<Line> = overview::bars_lines(&report.findings)
            .into_iter()
            .map(Line::from)
            .collect();
        let bars_area = take(bars.len() as u16);
        frame.render_widget(Paragraph::new(bars), bars_area);

        let priority_rows = priorities::rows(&report.findings);
        if !priority_rows.is_empty() {
            take(1);
            let title_area = take(1);
            let title = format!("\u{25b6} {}", priorities::TITLE);
            frame.render_widget(Line::from(title.cyan().bold()), title_area);
            let table_rows = priority_rows
                .iter()
                .map(|line| to_row(line, line.cells.len()));
            let table_widths = priorities::WIDTHS.map(Constraint::Length);
            let header_row = Row::new(priorities::HEADER).style(Style::new().bold().underlined());
            let table = Table::new(table_rows, table_widths).header(header_row);
            let table_area = take(priority_rows.len() as u16 + 1);
            frame.render_widget(table, table_area);
        }

        take(1);
        let title_area = take(1);
        let title = format!("\u{25b6} {}", intruder::TITLE);
        frame.render_widget(Line::from(title.cyan().bold()), title_area);
        let intruder_lines: Vec<Line> = intruder::lines(&report.findings)
            .into_iter()
            .map(Line::from)
            .collect();
        let intruder_area = take(intruder_lines.len() as u16);
        frame.render_widget(Paragraph::new(intruder_lines), intruder_area);
    }

    y = y.saturating_add(1).min(footer.y);
    let table_area = Rect::new(area.x, y, area.width, footer.y.saturating_sub(y));
    // A column set built for a wide terminal overlaps itself once resized
    // narrower than it was designed for: drop the summary column past that
    // point, the same as the static report does, recomputed every frame
    // since a live resize can cross this line either way.
    let columns = if area.width < findings::NARROWEST_WITH_SUMMARY {
        findings::HEADER.len() - 1
    } else {
        findings::HEADER.len()
    };
    let header_row = Row::new(findings::HEADER[..columns].iter().copied().map(Cell::from))
        .style(Style::new().bold().underlined());
    let table_rows = rows.iter().map(|line| to_row(line, columns));
    let table = Table::new(table_rows, &widths[..columns]).header(header_row);
    let mut state = TableState::default();
    *state.offset_mut() = scroll;
    frame.render_stateful_widget(table, table_area, &mut state);

    frame.render_widget(Line::from(super::live::FOOTER.dark_gray()), footer);
}

fn to_row(line: &super::render::Line, columns: usize) -> Row<'static> {
    let cells = line.cells[..columns.min(line.cells.len())]
        .iter()
        .map(|(text, style)| Cell::from(printable(text)).style(*style));
    Row::new(cells)
}
