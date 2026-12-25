//! The style of a terminal: plain blocks and thin lines on whatever background it has.

mod canvas;
mod main_menu;
mod palette;
#[cfg(test)]
mod tests;
mod title;

use super::{Screen, pages};
use crate::terminal::Frame;
use canvas::Canvas;
use main_menu::Heap;

/// Columns and rows that are enough for every page.
pub const MIN_SIZE: (usize, usize) = (34, 23);

#[derive(Default)]
pub struct Plain {
    heap: Heap,
}

impl Plain {
    pub fn draw(&mut self, frame: &mut Frame, screen: &Screen) {
        let mut canvas = Canvas { frame };
        if matches!(screen, Screen::Main(..)) {
            main_menu::draw_behind(&mut canvas, &mut self.heap);
        }
        pages::draw(&mut canvas, screen);
    }
}
