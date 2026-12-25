//! Everything that stands in front of a landscape: words, pieces and menus.
//!
//! What matters less lets more of the landscape through.

use std::time::Duration;

use super::board::{FADE_STEPS, FLASH_STEPS};
use super::color::Rgb;
use super::look::{ACCENT, ALERT, EMBERS, Look, PAPER, STONE, piece_color};
use super::motion::Clock;
use super::picture::{Glass, Picture};
use super::scenery::{Place, Sun, horizon};
use crate::game::Piece;
use crate::render::board::blocks_of;
use crate::render::letters::{Font, quarters};
use crate::render::surface::{Board, Ink, Surface};

/// How much light a pane reflects behind the line that the cursor is on, and how much it takes away if
/// that is a question.
const PANE: f32 = 0.17;
const DARK_PANE: f32 = 0.75;
/// Behind a pane, most of the light above this is taken away. In front of a mountain by day, words
/// would get lost.
const BRIGHT: f32 = 0.45;
/// In how many steps new points are being counted.
const COUNT_STEPS: i32 = 10;

/// Paints with the colours of a place.
pub struct Brush<'a> {
    pub picture: &'a mut Picture,
    /// Of the board on the left and the one on the right.
    pub glass: &'a mut [Glass; 2],
    pub look: Look,
    /// Where the sun is right now.
    pub sun: Sun,
    pub clock: &'a mut Clock,
    /// How long the current act has been going on.
    pub age: Duration,
    /// How many rows boards are below their places.
    pub depth: i32,
    /// Whether there is water in front of them.
    pub has_water: bool,
    /// The columns and rows of all letters.
    pub words: Vec<(i32, i32)>,
    /// Where pieces come and go.
    pub places: Vec<Place>,
}

impl Brush<'_> {
    /// Puts water in front of the boards, unless their floor is above the shore. A few pixels do not
    /// matter.
    pub fn add_water(&mut self, floor: i32) {
        self.has_water = floor + 4 >= horizon(self.size().1);
    }

    /// A colour, and how much of what is behind it that covers.
    fn paint_for(&self, ink: Ink) -> (Rgb, f32) {
        match ink {
            Ink::Normal => (PAPER, 1.0),
            Ink::Muted => (PAPER, 0.8),
            Ink::Quiet => (PAPER, 0.55),
            Ink::Accent => (ACCENT, 1.0),
            Ink::Alert => (ALERT, 1.0),
        }
    }
}

impl Surface for Brush<'_> {
    fn size(&self) -> (i32, i32) {
        (self.picture.width, 2 * self.picture.height)
    }

    fn quarters(&mut self, x: i32, row: i32, parts: usize, ink: Ink) {
        self.words.push((x, row));
        let (color, part) = self.paint_for(ink);
        let halves = [parts & 3, parts >> 2];
        if halves.iter().all(|half| matches!(half, 0 | 3)) {
            // Whole pixels, so everything around them stays as it is.
            for (y, _) in (2 * row..).zip(halves).filter(|(_, half)| *half == 3) {
                self.picture.blend(x, y, color, part);
            }
        } else {
            let symbol = quarters(parts).to_string();
            self.picture.write(x, row, &symbol, color, part);
        }
    }

    fn print(&mut self, x: i32, row: i32, text: &str, ink: Ink) {
        let letters = (x..).zip(text.chars()).filter(|(_, letter)| *letter != ' ');
        self.words.extend(letters.map(|(x, _)| (x, row)));
        let (color, part) = self.paint_for(ink);
        self.picture.write(x, row, text, color, part);
    }

    fn pane(&mut self, corner: (i32, i32), size: (i32, i32), ink: Ink) {
        let (color, part) = if ink == Ink::Alert {
            (EMBERS, DARK_PANE)
        } else {
            (PAPER, PANE)
        };
        self.picture.shade(corner, size, color, part);
        let ((left, top), (width, height)) = (corner, size);
        for y in top..top + height {
            for x in left..left + width {
                let light = self.picture.color_at(x, y).map_or(0.0, Rgb::light);
                // Whatever is darker stays as it is.
                let part = 0.75 * (1.0 - BRIGHT / light);
                self.picture.blend(x, y, Rgb::BLACK, part);
            }
        }
    }

    /// Pixels are half as high as a row, so it does not have to touch the lines above and below it.
    fn mark(&mut self, (x, y): (i32, i32), (width, pitch): (i32, i32), font: Font, ink: Ink) {
        let margin = ((pitch - font.height()) / 2).min(font.margin());
        self.pane((x, y - margin), (width, font.height() + 2 * margin), ink);
    }

    /// Pixels are half as high as a row, so its edges can also be in the middle of one.
    fn share(&mut self, (x, y): (i32, i32), (width, pitch): (i32, i32), font: Font) {
        let margin = ((pitch - font.height() - 1) / 2).clamp(0, font.margin());
        self.pane(
            (x, y - margin),
            (width, font.height() + 2 * margin),
            Ink::Normal,
        );
    }

    fn meter(&mut self, (x, y): (i32, i32), width: i32, part: f32, font: Font) {
        let done = (part * width as f32).round() as i32;
        if font == Font::Plain {
            let line = |length: i32| "─".repeat(length as usize);
            self.print(x, y / 2, &line(done), Ink::Accent);
            self.print(x + done, y / 2, &line(width - done), Ink::Quiet);
        } else {
            let (y, color) = (y + font.height() / 2 - 1, ACCENT);
            self.picture.paint((x, y), (done, 1), color);
            let rest = (width - done, 1);
            self.picture.shade((x + done, y), rest, PAPER, 0.3);
            // Something to take hold of.
            let handle = x + done.clamp(1, width - 1) - 1;
            self.picture.paint((handle, y - 1), (2, 3), color);
        }
    }

    fn board(&mut self, place: (i32, i32), board: &Board) {
        self.draw_board(place, board);
    }

    fn piece(&mut self, (x, y): (i32, i32), block: i32, piece: &Piece, is_usable: bool) {
        let Some(blocks) = blocks_of(piece) else {
            return;
        };
        let color = if is_usable {
            piece_color(piece.kind)
        } else {
            STONE
        };
        for [down, right] in blocks {
            let corner = (x + block * right as i32, y + block * down as i32);
            self.picture.paint(corner, (block, block), color);
            if down == 0 || !blocks.contains(&[down - 1, right]) {
                let light = color.mix(PAPER, 0.45);
                self.picture.paint(corner, (block, 1), light);
            }
        }
    }

    fn reserve(&mut self, corner: (i32, i32), size: (i32, i32)) {
        self.places.push((corner, size));
    }

    /// The sun counts down.
    fn countdown(&mut self, _place: (i32, i32), count: &str) {
        let (Sun { x, y, .. }, font) = (self.sun, Font::Large);
        let left = 2 * (x - font.width(count) / 2);
        for (x, row, parts) in font.strokes((left, y - font.height() / 2), count) {
            // The dots of large letters are pixels.
            for (y, half) in (2 * row..).zip([parts & 3, parts >> 2]) {
                if half != 0 {
                    self.picture.dot(x, y, self.look.ink);
                }
            }
        }
    }

    fn steps(&self) -> [f32; 2] {
        [FLASH_STEPS, FADE_STEPS]
    }

    fn refresh_after(&mut self, time: Duration) {
        self.clock.refresh_after(time);
    }

    fn letters(&mut self, age: Duration) -> usize {
        self.clock.letters(age)
    }

    fn progress(&mut self, age: Duration) -> f32 {
        self.clock.progress(age, COUNT_STEPS)
    }
}
