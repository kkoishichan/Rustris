//! Turns the state of the game into [`Frame`]s. Nothing in here does I/O.
//!
//! The user interface only says what there is to see (`screen`, `panel`), and each style draws it in
//! its own way. What the styles have in common is what a board shows (`board`), what is known about the
//! players of a match (`duel`), what is worth calling out (`news`) and how things are written (`text`).

mod board;
mod classic;
mod duel;
mod fancy;
mod news;
mod noise;
mod panel;
mod progress;
mod screen;
#[cfg(test)]
mod tests;
pub mod text;

use std::time::Duration;

use crate::storage::Style;
use crate::terminal::Frame;
use fancy::Fancy;

pub use duel::Duel;
pub use panel::{Menu, Panel, Tone, Value};
pub use screen::{DuelState, Lobby, MainMenu, Screen, SoloState};

/// Draws every screen in the style that the player has chosen.
pub struct Painter {
    pub style: Style,
    fancy: Fancy,
}

impl Painter {
    pub fn new(style: Style) -> Self {
        Self {
            style,
            fancy: Fancy::default(),
        }
    }

    /// `now` can count from any moment, as long as it is always the same.
    pub fn draw(&mut self, frame: &mut Frame, screen: &Screen, now: Duration) {
        let (width, height) = frame.size();
        let (min_width, min_height) = fancy::MIN_SIZE;
        if self.style == Style::Fancy && width >= min_width && height >= min_height {
            self.fancy.draw(frame, screen, now);
            // If the window gets smaller, the other style takes over, as long as it can.
            frame.min_size = classic::MIN_SIZE;
        } else {
            classic::draw(frame, screen);
        }
        // Otherwise the wheel would move the piece.
        frame.captures_mouse = screen.is_playing();
    }
}
