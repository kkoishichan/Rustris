//! The colours and what they stand for.
//!
//! All of them are fixed. Themes redefine the sixteen basic colours as they like, and in some of
//! them pieces of different kinds look the same, or text cannot be read. What is chosen here stands
//! out from light and dark backgrounds alike.

use crossterm::style::Color;

use crate::game::KIND_COUNT;
use crate::render::panel::Tone;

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
/// Where the player should look: the cursor, and good news.
pub const ACCENT: Color = Color::AnsiValue(172);
/// For text in front of that.
pub const ON_ACCENT: Color = Color::AnsiValue(16);
/// Errors, defeat and incoming garbage.
pub const ALERT: Color = Color::AnsiValue(196);
/// Whatever is good to know but should not stand out.
pub const MUTED: Color = Color::AnsiValue(244);
/// For lines that only show where something is going to be.
pub const FAINT: Color = Color::AnsiValue(240);

pub fn piece_color(kind: usize) -> Color {
    PIECES.get(kind).copied().unwrap_or(MUTED)
}

pub fn tone_color(tone: Tone) -> Color {
    match tone {
        Tone::Normal => TEXT,
        Tone::Highlight => ACCENT,
        Tone::Alert => ALERT,
        Tone::Muted => MUTED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_piece_has_its_colour_in_the_title() {
        assert!(PIECES.iter().all(|color| RAINBOW.contains(color)));
    }
}
