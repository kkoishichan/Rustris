//! The colours and what they stand for.
//!
//! All of them are fixed. Themes redefine the sixteen basic colours as they like, and in some of
//! them pieces of different kinds look the same, or text cannot be read. What is chosen here stands
//! out from light and dark backgrounds alike.

use crossterm::style::Color;

use crate::game::KIND_COUNT;

const CYAN: Color = Color::AnsiValue(44);
const YELLOW: Color = Color::AnsiValue(220);
const PURPLE: Color = Color::AnsiValue(134);
const GREEN: Color = Color::AnsiValue(76);
const RED: Color = Color::AnsiValue(160);
const ORANGE: Color = Color::AnsiValue(208);
const BLUE: Color = Color::AnsiValue(33);

/// The colours of the pieces I, O, T, S, Z, L and J.
const PIECES: [Color; KIND_COUNT] = [CYAN, YELLOW, PURPLE, GREEN, RED, ORANGE, BLUE];
/// The colours of the letters in the title: one for each kind of piece, as in a rainbow.
pub const RAINBOW: [Color; KIND_COUNT] = [RED, ORANGE, YELLOW, GREEN, CYAN, BLUE, PURPLE];

/// The colour that the terminal uses for text.
pub const TEXT: Color = Color::Reset;
/// The same in front of a pane, where the dark text of a light theme cannot be read.
pub const LIGHT_TEXT: Color = Color::AnsiValue(253);
/// Where the player should look: the cursor, and good news.
pub const ACCENT: Color = Color::AnsiValue(214);
/// Behind the line that the cursor is on.
pub const PANE: Color = Color::AnsiValue(236);
/// The same if the player is asked something.
pub const EMBERS: Color = Color::AnsiValue(52);
/// Errors, defeat and incoming garbage.
pub const ALERT: Color = Color::AnsiValue(203);
/// Whatever is good to know but should not stand out.
pub const MUTED: Color = Color::AnsiValue(246);
/// The same for what only those need who look for it.
pub const QUIET: Color = Color::AnsiValue(243);
/// Every other line of garbage, so that one can count them.
pub const STRIPE: Color = Color::AnsiValue(244);
/// For lines that only show where something is going to be.
pub const FAINT: Color = Color::AnsiValue(240);

pub fn piece_color(kind: usize) -> Color {
    PIECES.get(kind).copied().unwrap_or(MUTED)
}

/// The same, but almost white.
pub fn light_color(kind: usize) -> Color {
    const LIGHT: [u8; KIND_COUNT] = [159, 230, 183, 157, 217, 223, 153];
    LIGHT
        .get(kind)
        .map_or(TEXT, |&color| Color::AnsiValue(color))
}

/// Halfway from that colour to a dark background.
pub fn ghost_color(kind: usize) -> Color {
    const DARK: [u8; KIND_COUNT] = [23, 94, 54, 28, 88, 94, 24];
    DARK.get(kind)
        .map_or(FAINT, |&color| Color::AnsiValue(color))
}

/// What is left of that when the game has been lost: a grey for every kind.
pub fn stone_color(kind: usize) -> Color {
    Color::AnsiValue(237 + (kind % KIND_COUNT) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_piece_has_its_colour_in_the_title() {
        assert!(PIECES.iter().all(|color| RAINBOW.contains(color)));
    }
}
