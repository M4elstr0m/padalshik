//! The live, resizable report: a real terminal screen (not the alternate
//! screen, so what is on it when the user quits stays in their scrollback,
//! "just over the cursor") that redraws itself as the window is resized,
//! until `q`, `Esc` or Ctrl+C.

use super::{busy::RawMode, intruder, live_draw::draw, overview, priorities, render::Screen};
use crate::intel::finding::Report;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event::{self, Event, KeyCode, KeyModifiers},
        execute,
        terminal::{Clear, ClearType},
    },
};
use std::io;

const POLL: std::time::Duration = std::time::Duration::from_millis(150);
pub(super) const FOOTER: &str =
    " \u{2191}/\u{2193} scroll   PgUp/PgDn   Home/End   q to quit, keeping this on screen";

/// Shows `report` interactively until the user quits. Only called for a real
/// terminal (`main.rs` keeps the static report for a pipe, a redirect or
/// `--json`).
pub fn show(screen: Screen, report: &Report, total: usize, limit: Option<usize>) -> io::Result<()> {
    let _ = screen;
    let shown = report.findings.len();
    let take = limit.unwrap_or(shown);
    let visible = &report.findings[..take.min(shown)];
    let rows: Vec<super::render::Line> = visible.iter().map(super::findings::line).collect();
    let column_widths = super::findings::widths(&rows);

    let _raw = RawMode::enable()?;
    // `Terminal::clear()` below only clears the visible screen (crossterm's
    // `ClearType::All`). A fragment can still survive in scrollback history
    // just above it (the shell's own prompt, or the busy view's last
    // frame) and show through wherever our frame leaves a cell blank, since
    // Ratatui only diffs against its own previous frame, which starts out
    // empty, not the real terminal content sitting underneath it. `Purge`
    // clears scrollback too.
    execute!(io::stdout(), Clear(ClearType::Purge))?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    terminal.clear()?;
    let mut scroll: usize = 0;
    loop {
        let completed =
            terminal.draw(|frame| draw(frame, report, total, &rows, &column_widths, scroll))?;
        let above = table_top_rows(report).min(completed.area.height);
        let visible_rows = completed.area.height.saturating_sub(above + 2);
        let max_scroll = rows.len().saturating_sub(visible_rows.max(1) as usize);
        if event::poll(POLL)? {
            match event::read()? {
                Event::Key(key) if is_ctrl_c(key.code, key.modifiers) => break,
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Down | KeyCode::Char('j') => scroll = (scroll + 1).min(max_scroll),
                    KeyCode::Up | KeyCode::Char('k') => scroll = scroll.saturating_sub(1),
                    KeyCode::PageDown => scroll = (scroll + 10).min(max_scroll),
                    KeyCode::PageUp => scroll = scroll.saturating_sub(10),
                    KeyCode::Home => scroll = 0,
                    KeyCode::End => scroll = max_scroll,
                    _ => {}
                },
                // Ratatui only clears on its own for a width shrink; a
                // height-only or growing resize can leave a stale fragment
                // of the previous layout (a border corner, a half row) where
                // the new, differently-shaped frame never draws over it.
                // Clearing unconditionally on every resize is the one rule
                // that holds regardless of which way the window changed.
                Event::Resize(_, _) => terminal.clear()?,
                _ => {}
            }
        }
    }
    Ok(())
}

fn is_ctrl_c(code: KeyCode, modifiers: KeyModifiers) -> bool {
    code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL)
}

/// Rows the header, bars, priorities and intruder sections occupy above the
/// findings table: kept in sync with [`live_draw::draw`], used only to size
/// the scrollable area.
fn table_top_rows(report: &Report) -> u16 {
    let header_h = overview::header_lines(report, 0).len() as u16 + 2;
    if report.findings.is_empty() {
        return header_h + 1;
    }
    let bars_h = 1 + overview::bars_lines(&report.findings).len() as u16;
    let priority_rows = priorities::rows(&report.findings);
    let priorities_h = if priority_rows.is_empty() {
        0
    } else {
        2 + priority_rows.len() as u16
    };
    let intruder_h = 2 + intruder::lines(&report.findings).len() as u16;
    header_h + bars_h + priorities_h + intruder_h + 1
}
