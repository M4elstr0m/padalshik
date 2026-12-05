//! A small animated shield, scanned top to bottom, for the busy view.
//! Pure block-drawing characters only (no emoji): monospace width is never in
//! doubt, so the frame never jitters against the text beside it.

pub const WIDTH: u16 = 7;
pub const HEIGHT: u16 = 5;

const SHIELD: [&str; 5] = [" ▄▄▄▄▄ ", "█ ░░░ █", "█ ░░░ █", " █▄▄▄█ ", "   ▀   "];

const SCAN_ROWS: [usize; 4] = [1, 2, 1, 2];

/// Frame `tick % FRAME_COUNT`: the shield with one inner row lit, cycling.
pub const FRAME_COUNT: usize = SCAN_ROWS.len();

pub fn frame(tick: usize) -> [String; 5] {
    let lit = SCAN_ROWS[tick % FRAME_COUNT];
    let mut rows = SHIELD;
    let bright: &str = match lit {
        1 => "█ ▓▓▓ █",
        _ => "█ ▒▒▒ █",
    };
    rows[lit] = bright;
    rows.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_keeps_the_shield_outline_and_width() {
        for tick in 0..FRAME_COUNT * 2 {
            let rows = frame(tick);
            assert_eq!(rows.len(), HEIGHT as usize);
            for row in &rows {
                assert_eq!(row.chars().count(), WIDTH as usize);
            }
        }
    }
}
