//! Where everything is on each page, whatever it looks like.
//!
//! Every page knows several ways to do that and takes the first one that it has enough room for. Most
//! of them have letters that are put together from quarters of cells. The font of the terminal goes
//! with nothing else on the screen, so it is the last resort for small windows.

pub mod duel;
pub mod lobby;
pub mod main_menu;
mod menu;
mod records;
mod slider;
pub mod solo;
pub mod statistics;
#[cfg(test)]
pub mod tests;

use std::ops::Range;

use super::letters::Font;
use super::surface::{Ink, Surface};
use super::{Menu, Screen};
use menu::{Note, Row};

/// Draws everything but what is behind a page.
pub fn draw(u: &mut dyn Surface, screen: &Screen) {
    match screen {
        Screen::Main(about, menu) => main_menu::draw(u, about, *menu),
        Screen::Panel(menu) | Screen::Settings(_, _, menu) => menu::draw(u, *menu, [None, None]),
        Screen::Records(slide, records, menu) => records::draw(u, *slide, records, *menu),
        Screen::Statistics(about, menu) => statistics::draw(u, about, *menu),
        Screen::Controls(menu, notes) => {
            let note = Note::ending_with_a_fact(notes);
            menu::draw(u, *menu, [None, Some(note)]);
        }
        Screen::Lobby(lobby, menu) => lobby::draw(u, lobby, *menu),
        Screen::Solo(game, state) => solo::draw(u, game, state),
        Screen::Duel(duel, state) => duel::draw(u, duel, state),
    }
}

/// How much larger the title is in large windows, and whatever else is not on a board.
pub fn scale_for((width, height): (i32, i32)) -> i32 {
    if width >= 160 && height >= 96 { 2 } else { 1 }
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

/// Writes the title of a page into the middle of so many columns, in this font or in a smaller one.
fn write_title(u: &mut dyn Surface, place: (i32, i32), width: i32, font: Font, menu: Menu) {
    let (title, ink) = (&menu.content.title, Ink::from(menu.content.tone));
    let font = Font::fitting(font.and_smaller(), title, width - 4);
    u.write_centered(place, width, title, font, ink);
}

/// Where the last line of a window of this height is.
fn last_line(font: Font, height: i32) -> i32 {
    height - font.pitch()
}

/// Some columns and rows of pixels that are free for something.
#[derive(Clone)]
struct Place {
    x: Range<i32>,
    y: Range<i32>,
}

impl Place {
    /// Where something begins that is this high and in the middle of the rows. Whole rows of cells are
    /// the only ones that can have a pane.
    fn middle(&self, height: i32) -> i32 {
        let spare = self.y.end - self.y.start - height;
        (self.y.start + spare / 2 + 1) / 2 * 2
    }

    fn has_room_for(&self, height: i32) -> bool {
        self.middle(height) + height <= self.y.end
    }
}

/// What all pages have in common that are not about a game: a title at the top, and below it and at the
/// bottom there can be a note.
#[derive(Clone)]
struct Sheet {
    /// For everything but the title.
    font: Font,
    title: (i32, Font),
    /// What is free for whatever the page is about.
    place: Place,
    /// Where the notes begin, and what is in each of their lines.
    notes: [(i32, Vec<Row>); 2],
    /// How far the place is at least from what is below it.
    margin: i32,
}

impl Sheet {
    /// The ways to divide a window of this size, the most beautiful one first.
    fn all(size: (i32, i32), notes: [&Note; 2]) -> Vec<Self> {
        /// The title, everything else, and how far the place has to be away from what is below it.
        const WAYS: [([Font; 2], i32); 7] = [
            ([Font::Large, Font::Small], 8),
            ([Font::Large, Font::Small], 4),
            ([Font::Small, Font::Small], 4),
            ([Font::Small, Font::Small], 2),
            ([Font::Small, Font::Small], 0),
            ([Font::Small, Font::Plain], 0),
            ([Font::Plain, Font::Plain], 0),
        ];
        let short = notes.map(Note::shortened);
        let ways = WAYS.iter().map(|&(fonts, margin)| {
            // Only what matters most is said before there are smaller letters.
            let is_tight = fonts[1] != Font::Plain && margin == 0;
            let notes = if is_tight { short.each_ref() } else { notes };
            (fonts, margin, notes)
        });
        let ways = ways.filter(|([_, font], _, notes)| {
            *font == Font::Plain || notes.iter().all(|note| note.fits(*font, size.0))
        });
        let sheets = ways.map(|(fonts, margin, notes)| Self::new(size, fonts, margin, notes));
        sheets.collect()
    }

    fn new(
        (width, height): (i32, i32),
        [title, font]: [Font; 2],
        margin: i32,
        notes: [&Note; 2],
    ) -> Self {
        // Where the title begins, and how far it is from there to what is below it.
        let (top, above) = match title {
            Font::Plain => (0, 2),
            // Where there is little room, it is as high as possible.
            Font::Small if margin < 4 => (2, 4),
            Font::Small => (height / 28 * 2, 4),
            Font::Large => ((height / 14 * 2 - 10).max(2), 8),
        };
        let title_end = top + title.height();
        // With some air at the edges of the window, and as much of it at the bottom as at the top.
        let air = if font == Font::Plain { 1 } else { 2 };
        let bottom = height - top;
        // From a note to what it belongs to.
        let distance = if font == Font::Plain { 2 } else { 4 };
        let rows = notes.map(|note| note.rows(font, width));
        let heights = [0, 1].map(|i| match rows[i].len() as i32 {
            0 => 0,
            lines => distance + lines * font.pitch() - font.margin(),
        });
        let [about, note] = rows;
        Self {
            font,
            title: (top, title),
            place: Place {
                x: air..width - air,
                y: title_end + heights[0] + above..bottom - heights[1] - margin,
            },
            notes: [
                (title_end + distance, about),
                (bottom - heights[1] + distance, note),
            ],
            margin,
        }
    }

    fn draw(&self, u: &mut dyn Surface, menu: Menu) {
        let (y, font) = self.title;
        let (width, _) = u.size();
        write_title(u, (0, y), width, font, menu);
        for (y, rows) in &self.notes {
            menu::write_rows(u, *y, rows, self.font);
        }
    }
}
