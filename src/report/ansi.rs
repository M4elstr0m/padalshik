use ratatui::{
    buffer::{Buffer, Cell},
    style::{Color, Modifier},
};
use std::io::{self, Write};

const RESET: &str = "\x1b[0m";

pub fn write(out: &mut impl Write, buffer: &Buffer, color: bool) -> io::Result<()> {
    for y in 0..buffer.area.height {
        writeln!(out, "{}", row(buffer, y, color))?;
    }
    Ok(())
}

pub fn write_inline(out: &mut impl Write, buffer: &Buffer, color: bool) -> io::Result<()> {
    write!(out, "{}", row(buffer, 0, color))?;
    out.flush()
}

fn row(buffer: &Buffer, y: u16, color: bool) -> String {
    {
        let cells: Vec<&Cell> = (0..buffer.area.width).map(|x| &buffer[(x, y)]).collect();
        let used = cells
            .iter()
            .rposition(|cell| cell.symbol() != " " || (color && cell.bg != Color::Reset))
            .map_or(0, |last| last + 1);
        let mut current = String::new();
        let mut line = String::new();
        for cell in &cells[..used] {
            let wanted = if color { codes(cell) } else { String::new() };
            if wanted != current {
                if !current.is_empty() {
                    line.push_str(RESET);
                }
                if !wanted.is_empty() {
                    line.push_str(&format!("\x1b[{wanted}m"));
                }
                current = wanted;
            }
            line.push_str(cell.symbol());
        }
        let end = if current.is_empty() { "" } else { RESET };
        format!("{line}{end}")
    }
}

fn codes(cell: &Cell) -> String {
    let mut codes = Vec::new();
    for (modifier, code) in [
        (Modifier::BOLD, "1"),
        (Modifier::DIM, "2"),
        (Modifier::ITALIC, "3"),
        (Modifier::UNDERLINED, "4"),
    ] {
        if cell.modifier.contains(modifier) {
            codes.push(code.to_owned());
        }
    }
    codes.extend(number(cell.fg).map(|n| n.to_string()));
    codes.extend(number(cell.bg).map(|n| (n + 10).to_string()));
    codes.join(";")
}

fn number(color: Color) -> Option<u8> {
    Some(match color {
        Color::Black => 30,
        Color::Red => 31,
        Color::Green => 32,
        Color::Yellow => 33,
        Color::Blue => 34,
        Color::Magenta => 35,
        Color::Cyan => 36,
        Color::Gray => 37,
        Color::DarkGray => 90,
        Color::LightRed => 91,
        Color::White => 97,
        _ => return None,
    })
}
