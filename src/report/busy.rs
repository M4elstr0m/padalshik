use super::{pixelart, render::Screen};
use crate::progress::Progress;
use ratatui::{
    Terminal, TerminalOptions, Viewport,
    backend::CrosstermBackend,
    crossterm::{
        event::{self, Event, KeyCode, KeyModifiers},
        terminal::{disable_raw_mode, enable_raw_mode},
    },
    layout::{Constraint, Layout},
    style::Stylize,
    text::Line,
    widgets::Paragraph,
};
use std::{io, time::Duration};

const TICK: Duration = Duration::from_millis(220);
const POLL: Duration = Duration::from_millis(60);
const HEIGHT: u16 = pixelart::HEIGHT + 2;
const BAR_WIDTH: usize = 24;

/// Runs `work` while an animated shield and the live finding count are shown
/// (a terminal only; piped or non-interactive output just runs `work`
/// directly, visibly nothing different from before this feature). `work`
/// reports its progress through the `Progress` it is given.
pub fn run<T: Send>(screen: Screen, work: impl FnOnce(&Progress) -> T + Send) -> T {
    let progress = Progress::default();
    if !screen.interactive {
        return work(&progress);
    }
    let drawn = std::thread::scope(|scope| {
        let handle = scope.spawn(|| work(&progress));
        let drawn = animate(&progress, || handle.is_finished());
        (handle.join(), drawn)
    });
    match drawn.0 {
        Ok(result) => result,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

fn animate(progress: &Progress, done: impl Fn() -> bool) -> io::Result<()> {
    let _raw = RawMode::enable()?;
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(io::stdout()),
        TerminalOptions {
            viewport: Viewport::Inline(HEIGHT),
        },
    )?;
    terminal.clear()?;
    let mut tick = 0usize;
    loop {
        let (stage, current, total, found) = progress.snapshot();
        terminal.draw(|frame| draw(frame, tick, &stage, current, total, found))?;
        if done() {
            break;
        }
        if event::poll(POLL)?
            && let Event::Key(key) = event::read()?
            && key.code == KeyCode::Char('c')
            && key.modifiers.contains(KeyModifiers::CONTROL)
        {
            drop(terminal);
            drop(_raw);
            std::process::exit(130);
        }
        std::thread::sleep(TICK.saturating_sub(POLL));
        tick += 1;
    }
    Ok(())
}

fn draw(
    frame: &mut ratatui::Frame,
    tick: usize,
    stage: &str,
    current: usize,
    total: usize,
    found: usize,
) {
    let [shield, status] =
        Layout::horizontal([Constraint::Length(pixelart::WIDTH + 2), Constraint::Fill(1)])
            .areas(frame.area());
    let rows: Vec<Line> = pixelart::frame(tick)
        .into_iter()
        .map(|row| Line::from(row.cyan()))
        .collect();
    frame.render_widget(Paragraph::new(rows), shield);
    let progress_line = if total > 0 {
        Line::from(vec![
            bar(current, total),
            format!(" {current}/{total}").dark_gray(),
        ])
    } else {
        Line::from("")
    };
    let lines = vec![
        Line::from(""),
        Line::from(vec!["Scanning for CVEs".bold()]),
        Line::from(vec![stage.to_owned().dark_gray()]),
        progress_line,
        Line::from(vec![
            format!("{found}").green().bold(),
            " CVE found so far".dark_gray(),
        ]),
    ];
    frame.render_widget(Paragraph::new(lines), status);
}

fn bar(current: usize, total: usize) -> ratatui::text::Span<'static> {
    let filled = (current * BAR_WIDTH).div_ceil(total.max(1)).min(BAR_WIDTH);
    let text = format!("[{}{}]", "#".repeat(filled), "-".repeat(BAR_WIDTH - filled));
    text.cyan()
}

pub(super) struct RawMode;

impl RawMode {
    pub(super) fn enable() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}
