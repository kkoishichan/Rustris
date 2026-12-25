//! Turns the state of the game into [`Frame`]s. Nothing in here does I/O.
//!
//! The user interface only says what there is to see (`screen`, `panel`). Where it is on each page is
//! the same for every style (`pages`), and so are large letters (`letters`), what a board shows
//! (`board`), what is known about the players of a match (`duel`), what is worth calling out (`news`)
//! and how things are written (`text`). A style only decides what each of these things looks like
//! (`surface`), and what is behind them.

mod board;
mod duel;
mod fancy;
mod letters;
mod news;
mod noise;
mod pages;
mod panel;
mod plain;
mod screen;
mod surface;
#[cfg(test)]
mod tests;
pub mod text;

use std::ops::Range;
use std::time::Duration;

use crate::storage::Style;
use crate::terminal::Frame;
use fancy::Fancy;
use plain::Plain;

pub use duel::Duel;
#[cfg(test)]
pub use pages::tests::{Sketch, assert_tidy};
pub use panel::{Menu, Panel, Tone, Value};
pub use screen::{
    DuelState, Ending, Lobby, MainMenu, ModeSlide, Overview, Screen, Slide, SoloState,
};

/// Whether a window with these columns and rows is large enough for the fancy style. Otherwise, the
/// other one takes its place.
pub fn has_room_for_fancy((width, height): (usize, usize)) -> bool {
    let (min_width, min_height) = fancy::MIN_SIZE;
    width >= min_width && height >= min_height
}

/// Whether the lobby has room for the way back in a window with these columns and rows, below this
/// address.
pub fn has_way_back(size: (usize, usize), ip: &str) -> bool {
    pages::lobby::has_way_back(size, ip)
}

/// How many items are side by side below the mode on the main page, in a window with these columns and
/// rows.
pub fn items_side_by_side((width, height): (usize, usize)) -> usize {
    pages::main_menu::Room::new((width as i32, 2 * height as i32)).columns()
}

/// Which charts are on each part of the page about the statistics in such a window.
pub fn parts_of_statistics(size: (usize, usize)) -> impl Iterator<Item = Range<usize>> {
    let all = 0..pages::statistics::CHARTS;
    let count = all.len() / pages::statistics::parts(size);
    all.step_by(count).map(move |first| first..first + count)
}

/// Draws every screen in the style that the player has chosen.
pub struct Painter {
    pub style: Style,
    /// Whether the player is in another window. Nobody needs a landscape that moves then.
    pub is_alone: bool,
    plain: Plain,
    fancy: Fancy,
}

impl Painter {
    pub fn new(style: Style) -> Self {
        Self {
            style,
            is_alone: false,
            plain: Plain::default(),
            fancy: Fancy::default(),
        }
    }

    /// `now` can count from any moment, as long as it is always the same.
    pub fn draw(&mut self, frame: &mut Frame, screen: &Screen, now: Duration) {
        if self.style == Style::Fancy && has_room_for_fancy(frame.size()) {
            self.fancy.is_alone = self.is_alone;
            self.fancy.draw(frame, screen, now);
        } else {
            // By the time it is back, something else may be going on. On the same page, it may only be
            // away for a moment: the window is too small, or the player tries the other style.
            if !self.fancy.was_at(screen) {
                self.fancy = Fancy::default();
            }
            self.plain.draw(frame, screen);
        }
        frame.min_size = plain::MIN_SIZE;
        // Otherwise the wheel would move the piece.
        frame.captures_mouse = screen.is_playing();
    }
}
