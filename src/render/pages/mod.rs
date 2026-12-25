//! Where everything is on each page, whatever it looks like.
//!
//! In large windows, there are only letters that are put together from quarters of cells. In smaller
//! ones, the font of the terminal takes over for everything but titles and what is about as important.
//! That does not depend on the page, or each of them would look different.

pub mod duel;
mod lobby;
pub mod main_menu;
mod menu;
mod records;
pub mod solo;
#[cfg(test)]
pub mod tests;

use std::ops::Range;

use super::letters::Font;
use super::surface::{Ink, Surface};
use super::{DuelState, Menu, Screen, SoloState};
use menu::Note;

/// Draws everything but what is behind a page.
pub fn draw(u: &mut dyn Surface, screen: &Screen) {
    // They would only distract those who know them.
    let keys = if is_known(screen) { "" } else { screen.keys() };
    match screen {
        Screen::Main(about, menu) => main_menu::draw(u, about, *menu),
        Screen::Panel(menu) | Screen::Settings(_, _, menu) => menu::draw(u, *menu, [None, None]),
        Screen::Records(mode, records, menu) => records::draw(u, *mode, records, *menu),
        Screen::Controls(menu, version) => {
            menu::draw(u, *menu, [None, Some(Note::line(version))]);
        }
        Screen::Lobby(lobby, menu) => lobby::draw(u, lobby, *menu),
        Screen::Solo(game, state) => solo::draw(u, game, state, keys),
        Screen::Duel(duel, state) => duel::draw(u, duel, state, keys),
    }
}

/// What everything but titles is written in, in a window with these columns and rows of pixels.
pub fn font_for((width, height): (i32, i32)) -> Font {
    if width >= 160 && height >= 96 {
        Font::Small
    } else {
        Font::Plain
    }
}

/// How much larger whatever is not on a board is in windows with letters of our own.
pub fn scale_for(size: (i32, i32)) -> i32 {
    if font_for(size) == Font::Plain { 1 } else { 2 }
}

/// How many pixels a block has in every direction if there is only one board.
pub fn block_for((width, height): (i32, i32)) -> i32 {
    match (width, height) {
        (150.., 94..) => 4,
        (104.., 76..) => 3,
        _ => 2,
    }
}

/// Whether the player is in the middle of a game and has found the most important key already.
fn is_known(screen: &Screen) -> bool {
    match screen {
        Screen::Solo(game, SoloState::Playing { .. }) => game.last_drop().is_some(),
        Screen::Duel(duel, DuelState::Playing { .. }) => duel.game.last_drop().is_some(),
        _ => false,
    }
}

/// The first of several ways to do something that is good enough, or else the last one.
pub fn first_or_last<T>(
    ways: impl Iterator<Item = T>,
    is_enough: impl Fn(&T) -> bool,
) -> Option<T> {
    let mut last = None;
    for way in ways {
        let is_enough = is_enough(&way);
        last = Some(way);
        if is_enough {
            break;
        }
    }
    last
}

/// Where the line about the keys is, at the lower edge of a window of this height.
fn keys_row(font: Font, height: i32) -> i32 {
    height - font.pitch()
}

/// Tells which keys there are.
fn draw_keys(u: &mut dyn Surface, keys: &str, font: Font) {
    write_keys(u, keys, font, Ink::Quiet);
}

/// Where there is not enough room for all of it, only the last keys are left.
fn write_keys(u: &mut dyn Surface, mut keys: &str, font: Font, ink: Ink) {
    let (width, height) = u.size();
    let font = Font::fitting(&[font, Font::Plain], keys, width - 4);
    while let Some((_, others)) = keys.split_once("  ").filter(|_| font.width(keys) > width) {
        keys = others.trim_start();
    }
    let y = keys_row(font, height);
    u.write_centered((0, y), width, keys, font, ink);
}

/// What all pages have in common that are not about a game: a title at the top, at the bottom a line
/// about the keys, and beside each of them there can be a note.
#[derive(Clone)]
struct Sheet {
    /// For everything but the title.
    font: Font,
    title: (i32, Font),
    /// Rows of pixels that are free for whatever the page is about.
    area: Range<i32>,
    /// Where the notes are: one below the title, and one above the keys.
    notes: [i32; 2],
}

impl Sheet {
    /// The ways to divide a window of this size, the most beautiful one first. The notes take so many
    /// lines.
    fn all(size: (i32, i32), notes: [i32; 2]) -> impl Iterator<Item = Self> {
        /// The title, everything else, and how far the area has to be away from what is below it.
        const WAYS: [([Font; 2], i32); 5] = [
            ([Font::Large, Font::Small], 8),
            ([Font::Large, Font::Small], 4),
            ([Font::Large, Font::Plain], 2),
            ([Font::Small, Font::Plain], 2),
            ([Font::Plain, Font::Plain], 2),
        ];
        let ways = if font_for(size) == Font::Plain {
            &WAYS[3..]
        } else {
            &WAYS
        };
        let sheet = move |&(fonts, margin): &_| Self::new(size, fonts, margin, notes);
        ways.iter().map(sheet)
    }

    fn new(
        (_, height): (i32, i32),
        [title, font]: [Font; 2],
        margin: i32,
        notes: [i32; 2],
    ) -> Self {
        // Where the title begins, and how far it is from there to what is below it.
        let (top, above) = match title {
            Font::Plain => (0, 2),
            Font::Small => (height / 28 * 2, 4),
            Font::Large => (height / 14 * 2 - 10, 8),
        };
        let title_end = top + title.height();
        let keys = keys_row(font, height);
        // From a note to what it belongs to. Only the font of the terminal is for more than one line.
        let distance = if font == Font::Plain { 2 } else { 4 };
        let heights = notes.map(|lines| match lines {
            0 => 0,
            _ => distance + font.height() + 2 * (lines - 1),
        });
        let note = keys - heights[1];
        Self {
            font,
            title: (top, title),
            area: title_end + heights[0] + above..note - margin,
            notes: [title_end + distance, note],
        }
    }

    fn draw(&self, u: &mut dyn Surface, menu: Menu) {
        let (title, ink) = (&menu.content.title, Ink::from(menu.content.tone));
        let (y, font) = self.title;
        let (width, _) = u.size();
        let font = Font::fitting(&[font, Font::Plain], title, width - 4);
        u.write_centered((0, y), width, title, font, ink);
        draw_keys(u, &menu.content.keys, self.font);
    }

    /// Where something begins that is this high and in the middle of the free rows. Whole rows of cells
    /// are the only ones that can have a pane.
    fn middle(&self, height: i32) -> i32 {
        let spare = self.area.end - self.area.start - height;
        (self.area.start + spare / 2 + 1) / 2 * 2
    }

    fn has_room_for(&self, height: i32) -> bool {
        self.middle(height) + height <= self.area.end
    }
}
