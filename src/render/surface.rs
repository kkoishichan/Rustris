//! What pages are drawn on.
//!
//! Both styles have the same pages (`pages`), so everything is at the same place. What letters, blocks
//! and all the rest look like is up to each style.
//!
//! Places are counted in pixels from the upper left corner of the window: a pixel is as wide as a
//! column and half as high as a row. Whatever is beyond the edges is cut off.

use std::time::Duration;

use super::board::Field;
use super::letters::Font;
use super::panel::Tone;
use crate::game::{BOARD_WIDTH, HardDrop, Piece, VISIBLE_HEIGHT};

/// What a text is written with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    /// What matters.
    Normal,
    /// What only tells what something else is.
    Muted,
    /// What is there for those who look for it.
    Quiet,
    /// Where the player should look.
    Accent,
    /// What went wrong, and what is dangerous.
    Alert,
}

impl From<Tone> for Ink {
    fn from(tone: Tone) -> Self {
        match tone {
            Tone::Normal => Self::Normal,
            Tone::Highlight => Self::Accent,
            Tone::Alert => Self::Alert,
            Tone::Muted => Self::Muted,
        }
    }
}

/// Which part of something is at a certain place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    /// It begins there.
    Left,
    /// It ends there.
    Right,
    /// Its middle is there.
    Center,
}

/// The quarters of a cell in this row if each of its rows of pixels is filled or empty as a whole.
fn halves(row: i32, is_filled: impl Fn(i32) -> bool) -> usize {
    let [upper, lower] = [2 * row, 2 * row + 1].map(is_filled);
    3 * usize::from(upper) + 12 * usize::from(lower)
}

impl Align {
    /// Where something begins that is so wide.
    pub fn start(self, place: i32, width: i32) -> i32 {
        match self {
            Self::Left => place,
            Self::Right => place - width,
            Self::Center => place - width / 2,
        }
    }
}

/// A board and everything that belongs to it.
pub struct Board<'a> {
    pub field: &'a Field,
    /// How many pixels a block has in every direction.
    pub block: i32,
    /// Something to be read behind the pieces.
    pub word: Option<&'a str>,
    /// How much of the way to the goal has been covered, from 0 to 1. The floor shows it.
    pub progress: Option<f32>,
    /// Whether the stack is so high that the game may be over soon.
    pub is_in_danger: bool,
    /// Whether the game has been lost.
    pub is_lost: bool,
    /// The last hard drop, and how long ago it was.
    pub drop: Option<(&'a HardDrop, Duration)>,
}

impl Board<'_> {
    /// How many columns and rows of pixels it has, together with its walls and its floor.
    pub fn size(&self) -> (i32, i32) {
        let lengths = [BOARD_WIDTH, VISIBLE_HEIGHT].map(|cells| cells as i32 * self.block);
        (lengths[0] + 2, lengths[1] + 1)
    }
}

pub trait Surface {
    /// Columns and rows of pixels in the window.
    fn size(&self) -> (i32, i32);

    /// Fills some of the four quarters of a cell: 1 is on the upper left, 2 on the upper right, 4 and 8
    /// are below them.
    fn quarters(&mut self, x: i32, row: i32, parts: usize, ink: Ink);

    /// Writes in the font of the terminal.
    fn print(&mut self, x: i32, row: i32, text: &str, ink: Ink);

    /// Makes a rectangle stand out a little, behind something that is written with `ink`. It consists
    /// of whole rows of the window.
    fn pane(&mut self, corner: (i32, i32), size: (i32, i32), ink: Ink);

    /// Shows how much there is of something, from 0 to 1, as a line beside a text at this height.
    fn meter(&mut self, place: (i32, i32), width: i32, part: f32, font: Font);

    /// Draws a board with its upper left corner there. Its walls and its floor are around it.
    fn board(&mut self, place: (i32, i32), board: &Board);

    /// Draws a piece whose blocks begin there and have this many pixels in every direction. It is grey
    /// if it cannot be used at the moment.
    fn piece(&mut self, place: (i32, i32), block: i32, piece: &Piece, is_usable: bool);

    /// Tells where pieces come and go, whatever they look like.
    fn reserve(&mut self, _corner: (i32, i32), _size: (i32, i32)) {}

    /// Shows how many seconds are left. Around this place there is nothing else.
    fn countdown(&mut self, place: (i32, i32), count: &str) {
        self.write_count(place, count);
    }

    /// How often a full line changes its look before it goes, and an old stack while it fades.
    fn steps(&self) -> [f32; 2];

    /// Asks for the next frame after this time, or earlier if something else has.
    fn refresh_after(&mut self, time: Duration);

    /// How many letters there are to see of something that has been called out this long ago.
    fn letters(&mut self, _age: Duration) -> usize {
        usize::MAX
    }

    /// How much of a change can be seen, from 0 to 1, that has happened this long ago.
    fn progress(&mut self, _age: Duration) -> f32 {
        1.0
    }

    /// Fills a rectangle.
    fn bar(&mut self, (x, y): (i32, i32), (width, height): (i32, i32), ink: Ink) {
        let is_filled = |line: i32| (y..y + height).contains(&line);
        for row in y.div_euclid(2)..(y + height + 1).div_euclid(2) {
            let parts = halves(row, is_filled);
            for x in x..x + width {
                self.quarters(x, row, parts, ink);
            }
        }
    }

    /// Shows garbage that is on its way as a bar whose lower left corner is there, with a block for
    /// each line. Between them are gaps, so one can count them.
    fn garbage(&mut self, (x, floor): (i32, i32), (width, block): (i32, i32), lines: u32) {
        let height = block * lines.min(VISIBLE_HEIGHT as u32) as i32;
        // Whole pixels are only small enough for a gap if the blocks do not consist of whole rows.
        let is_filled =
            |y: i32| y >= floor - height && (block % 2 == 0 || (floor - y) % block != 0);
        for row in (floor - height).div_euclid(2)..floor / 2 {
            let is_top = (floor - 2 * row) % block == 0;
            for x in x..x + width {
                if block % 2 == 0 && is_top {
                    self.print(x, row, "▇", Ink::Alert);
                } else {
                    self.quarters(x, row, halves(row, is_filled), Ink::Alert);
                }
            }
        }
    }

    /// Writes how many seconds are left, around this place.
    fn write_count(&mut self, (x, y): (i32, i32), count: &str) {
        let y = y - Font::Large.height() / 2;
        self.write_centered((x, y), 0, count, Font::Large, Ink::Accent);
    }

    /// Writes a text that begins this many halves of a column and pixels away from the upper left
    /// corner.
    fn write_at(&mut self, (left, y): (i32, i32), text: &str, font: Font, ink: Ink) {
        if font == Font::Plain {
            self.print(left.div_euclid(2), y.div_euclid(2), text, ink);
        }
        for (x, row, parts) in font.strokes((left, y), text) {
            self.quarters(x, row, parts, ink);
        }
    }

    fn write(&mut self, (x, y): (i32, i32), text: &str, font: Font, ink: Ink) {
        self.write_at((2 * x, y), text, font, ink);
    }

    /// Writes a text that ends before a column.
    fn write_right(&mut self, (end, y): (i32, i32), text: &str, font: Font, ink: Ink) {
        self.write_at((2 * end - font.half_columns(text), y), text, font, ink);
    }

    /// Writes a text into the middle of so many columns.
    fn write_centered(&mut self, (x, y): (i32, i32), width: i32, text: &str, font: Font, ink: Ink) {
        let left = 2 * x + (2 * width - font.half_columns(text)).div_euclid(2);
        self.write_at((left, y), text, font, ink);
    }

    /// Writes a text a certain part of which is this many halves of a column and pixels away from the
    /// upper left corner.
    fn write_beside(
        &mut self,
        (place, y): (i32, i32),
        align: Align,
        text: &str,
        font: Font,
        ink: Ink,
    ) {
        let left = align.start(place, font.half_columns(text));
        self.write_at((left, y), text, font, ink);
    }

    /// Marks a line of text that begins there as the one that the cursor is on. It is so wide, and so
    /// many rows of pixels above the next line.
    fn mark(&mut self, (x, y): (i32, i32), (width, _pitch): (i32, i32), font: Font, ink: Ink) {
        let margin = font.margin();
        self.pane((x, y - margin), (width, font.height() + 2 * margin), ink);
    }

    /// Shows how much there is of something as a pane behind its name and its number. The longer it is,
    /// the more there is. Where there are rows between the lines, at least one of them stays free.
    fn share(&mut self, (x, y): (i32, i32), (width, pitch): (i32, i32), font: Font) {
        let margin = ((pitch - font.height() - 2) / 4 * 2).clamp(0, font.margin());
        self.pane(
            (x, y - margin),
            (width, font.height() + 2 * margin),
            Ink::Normal,
        );
    }

    /// Writes the word that is to be read on a board.
    fn write_word(&mut self, (x, y): (i32, i32), board: &Board) {
        let Some(word) = board.word else {
            return;
        };
        let block = board.block;
        let (width, height) = (block * BOARD_WIDTH as i32, block * VISIBLE_HEIGHT as i32);
        // Half a column on each side is enough to keep it apart from the walls.
        let font = Font::fitting(&Font::ALL, word, width - 1);
        let y = y + (height - font.height()) / 4 * 2;
        self.write_centered((x, y), width, word, font, Ink::Accent);
    }
}
