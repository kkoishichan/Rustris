//! The letters of the title, which are also those of everything that is called out.

use crossterm::style::Color;

use super::canvas::Canvas;

pub const HEIGHT: usize = 6;

type Letter = [&'static str; HEIGHT];

const BLANK: Letter = ["    "; HEIGHT];

/// Those that the game has a use for.
#[rustfmt::skip]
const LETTERS: &[(char, Letter)] = &[
    ('A', [
        " ████╗ ",
        "██╔═██╗",
        "██████║",
        "██╔═██║",
        "██║ ██║",
        "╚═╝ ╚═╝",
    ]),
    ('B', [
        "█████╗ ",
        "██╔═██╗",
        "█████╔╝",
        "██╔═██╗",
        "█████╔╝",
        "╚════╝ ",
    ]),
    ('C', [
        " █████╗",
        "██╔═══╝",
        "██║    ",
        "██║    ",
        "╚█████╗",
        " ╚════╝",
    ]),
    ('D', [
        "█████╗ ",
        "██╔═██╗",
        "██║ ██║",
        "██║ ██║",
        "█████╔╝",
        "╚════╝ ",
    ]),
    ('E', [
        "██████╗",
        "██╔═══╝",
        "████╗  ",
        "██╔═╝  ",
        "██████╗",
        "╚═════╝",
    ]),
    ('G', [
        " █████╗",
        "██╔═══╝",
        "██║ ██╗",
        "██║ ██║",
        "╚████╔╝",
        " ╚═══╝ ",
    ]),
    ('I', [
        "██╗",
        "██║",
        "██║",
        "██║",
        "██║",
        "╚═╝",
    ]),
    ('L', [
        "██╗    ",
        "██║    ",
        "██║    ",
        "██║    ",
        "██████╗",
        "╚═════╝",
    ]),
    ('M', [
        "███╗ ███╗",
        "████████║",
        "██╔██╔██║",
        "██║╚═╝██║",
        "██║   ██║",
        "╚═╝   ╚═╝",
    ]),
    ('N', [
        "███╗ ██╗",
        "████╗██║",
        "██╔████║",
        "██║╚███║",
        "██║ ╚██║",
        "╚═╝  ╚═╝",
    ]),
    ('O', [
        " ████╗ ",
        "██╔═██╗",
        "██║ ██║",
        "██║ ██║",
        "╚████╔╝",
        " ╚═══╝ ",
    ]),
    ('P', [
        "█████╗ ",
        "██╔═██╗",
        "█████╔╝",
        "██╔══╝ ",
        "██║    ",
        "╚═╝    ",
    ]),
    ('R', [
        "█████╗ ",
        "██╔═██╗",
        "█████╔╝",
        "██╔═██╗",
        "██║ ██║",
        "╚═╝ ╚═╝",
    ]),
    ('S', [
        " █████╗",
        "██╔═══╝",
        "╚████╗ ",
        " ╚══██╗",
        "█████╔╝",
        "╚════╝ ",
    ]),
    ('T', [
        "██████╗",
        "╚═██╔═╝",
        "  ██║  ",
        "  ██║  ",
        "  ██║  ",
        "  ╚═╝  ",
    ]),
    ('U', [
        "██╗ ██╗",
        "██║ ██║",
        "██║ ██║",
        "██║ ██║",
        "╚████╔╝",
        " ╚═══╝ ",
    ]),
    ('V', [
        "██╗ ██╗",
        "██║ ██║",
        "██║ ██║",
        "╚████╔╝",
        " ╚██╔╝ ",
        "  ╚═╝  ",
    ]),
    ('W', [
        "██╗    ██╗",
        "██║    ██║",
        "██║ █╗ ██║",
        "██║███╗██║",
        "╚███╔███╔╝",
        " ╚══╝╚══╝ ",
    ]),
    ('Y', [
        "██╗ ██╗",
        "╚████╔╝",
        " ╚██╔╝ ",
        "  ██║  ",
        "  ██║  ",
        "  ╚═╝  ",
    ]),
    ('0', [
        " ████╗ ",
        "██╔═██╗",
        "██║ ██║",
        "██║ ██║",
        "╚████╔╝",
        " ╚═══╝ ",
    ]),
    ('1', [
        "  ██╗  ",
        " ███║  ",
        " ╚██║  ",
        "  ██║  ",
        "  ██║  ",
        "  ╚═╝  ",
    ]),
    ('2', [
        "█████╗ ",
        "╚═══██╗",
        " ████╔╝",
        "██╔══╝ ",
        "██████╗",
        "╚═════╝",
    ]),
    ('3', [
        "█████╗ ",
        "╚═══██╗",
        " ████╔╝",
        " ╚══██╗",
        "█████╔╝",
        "╚════╝ ",
    ]),
    ('4', [
        "██╗ ██╗",
        "██║ ██║",
        "██████║",
        "╚═══██║",
        "    ██║",
        "    ╚═╝",
    ]),
    ('5', [
        "██████╗",
        "██╔═══╝",
        "█████╗ ",
        "╚═══██╗",
        "█████╔╝",
        "╚════╝ ",
    ]),
    ('6', [
        " █████╗",
        "██╔═══╝",
        "█████╗ ",
        "██╔═██╗",
        "╚████╔╝",
        " ╚═══╝ ",
    ]),
    ('7', [
        "██████╗",
        "╚═══██║",
        "   ██╔╝",
        "  ██╔╝ ",
        "  ██║  ",
        "  ╚═╝  ",
    ]),
    ('8', [
        " ████╗ ",
        "██╔═██╗",
        "╚████╔╝",
        "██╔═██╗",
        "╚████╔╝",
        " ╚═══╝ ",
    ]),
    ('9', [
        " ████╗ ",
        "██╔═██╗",
        "╚█████║",
        " ╚══██║",
        " ████╔╝",
        " ╚═══╝ ",
    ]),
    ('!', [
        "██╗",
        "██║",
        "██║",
        "╚═╝",
        "██╗",
        "╚═╝",
    ]),
    ('-', [
        "      ",
        "      ",
        "█████╗",
        "╚════╝",
        "      ",
        "      ",
    ]),
    ('\'', [
        "██╗",
        "╚█║",
        " ╚╝",
        "   ",
        "   ",
        "   ",
    ]),
];

fn letter(symbol: char) -> &'static Letter {
    let mut letters = LETTERS.iter();
    let letter = letters.find(|(known, _)| *known == symbol);
    letter.map_or(&BLANK, |(_, letter)| letter)
}

fn letter_width(letter: &Letter) -> usize {
    letter[0].chars().count()
}

/// How many columns a word takes.
pub fn width(word: &str) -> usize {
    word.chars().map(|c| letter_width(letter(c))).sum()
}

/// Writes a word into the upper rows of the canvas, with the middle in a certain column. The letters
/// take turns with the colours.
pub fn draw(canvas: &mut Canvas, center: usize, word: &str, colors: &[Color]) {
    let mut left = center.saturating_sub(width(word) / 2);
    for (symbol, &color) in word.chars().zip(colors.iter().cycle()) {
        let letter = letter(symbol);
        for (row, line) in letter.iter().enumerate() {
            canvas.put(row, left, line, color);
        }
        left += letter_width(letter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_straight_edges() {
        for (symbol, letter) in LETTERS {
            let mut widths = letter.iter().map(|line| line.chars().count());
            assert!(
                widths.all(|width| width == letter_width(letter)),
                "{symbol}"
            );
        }
    }

    #[test]
    fn everything_that_is_called_out_can_be_written() {
        for words in [
            "RUSTRIS",
            "READY",
            "GO!",
            "TETRIS",
            "T-SPIN SINGLE",
            "T-SPIN DOUBLE",
            "T-SPIN TRIPLE",
            "ALL CLEAR",
            "LEVEL 0123456789",
            "PAUSED",
            "CLEAR!",
            "TIME'S UP!",
            "GAME ENDED",
            "GAME OVER",
            "NEW RECORD!",
            "YOU WIN!",
            "YOU LOSE",
        ] {
            for symbol in words.chars().filter(|c| *c != ' ') {
                assert!(
                    LETTERS.iter().any(|(known, _)| *known == symbol),
                    "{symbol} in {words}"
                );
            }
        }
    }
}
