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
pub const PIECES: [Color; KIND_COUNT] = [CYAN, YELLOW, PURPLE, GREEN, RED, ORANGE, BLUE];
/// The colours of the letters in the title: one for each kind of piece, as in a rainbow.
pub const TITLE: [Color; KIND_COUNT] = [RED, ORANGE, YELLOW, GREEN, CYAN, BLUE, PURPLE];

/// Where the player should look: the cursor, and good news.
pub const ACCENT: Color = Color::AnsiValue(172);
/// Errors, defeat and incoming garbage.
pub const ALERT: Color = Color::AnsiValue(196);
/// Whatever is good to know but should not stand out.
pub const MUTED: Color = Color::AnsiValue(244);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_piece_has_its_colour_in_the_title() {
        assert!(PIECES.iter().all(|color| TITLE.contains(color)));
    }
}
