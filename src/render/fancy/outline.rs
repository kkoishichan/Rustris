//! Where words and pieces are going to be. Bright light gives way to them, so that has to be known
//! before anything is painted.

use std::time::Duration;

use super::scenery::Place;
use crate::game::Piece;
use crate::render::letters::Font;
use crate::render::surface::{Board, Ink, Surface};
use crate::render::{Screen, pages};

/// Draws nothing, but remembers the places of all texts and pieces beside the boards, and the ones of
/// the boards with their walls.
pub struct Outline {
    size: (i32, i32),
    pub places: Vec<Place>,
    pub boards: Vec<Place>,
}

impl Outline {
    /// Those on a page as soon as nothing on it moves any more.
    pub fn of(screen: &Screen, size: (i32, i32)) -> Self {
        let mut outline = Self {
            size,
            places: Vec::new(),
            boards: Vec::new(),
        };
        pages::draw(&mut outline, screen);
        outline
    }
}

impl Surface for Outline {
    fn size(&self) -> (i32, i32) {
        self.size
    }

    fn write_at(&mut self, (left, y): (i32, i32), text: &str, font: Font, _ink: Ink) {
        if !text.is_empty() {
            let (x, end) = (left.div_euclid(2), left + font.half_columns(text) + 1);
            self.places
                .push(((x, y), (end.div_euclid(2) - x, font.height())));
        }
    }

    fn reserve(&mut self, corner: (i32, i32), size: (i32, i32)) {
        self.places.push((corner, size));
    }

    fn quarters(&mut self, _x: i32, _row: i32, _parts: usize, _ink: Ink) {}

    fn print(&mut self, _x: i32, _row: i32, _text: &str, _ink: Ink) {}

    fn pane(&mut self, _corner: (i32, i32), _size: (i32, i32), _ink: Ink) {}

    fn meter(&mut self, _place: (i32, i32), _width: i32, _part: f32, _font: Font) {}

    fn bar(&mut self, corner: (i32, i32), size: (i32, i32), _ink: Ink) {
        self.places.push((corner, size));
    }

    fn board(&mut self, (x, y): (i32, i32), board: &Board) {
        self.boards.push(((x - 1, y), board.size()));
    }

    fn piece(&mut self, _place: (i32, i32), _block: i32, _piece: &Piece, _is_usable: bool) {}

    fn steps(&self) -> [f32; 2] {
        [1.0; 2]
    }

    fn refresh_after(&mut self, _time: Duration) {}
}
