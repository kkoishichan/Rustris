//! Where everything is on each page, whatever it looks like.
//!
//! Every page knows several ways to do that and takes the first one that it has enough room for. Most
//! of them have letters that are put together from quarters of cells. The font of the terminal goes
//! with nothing else on the screen, so it is the last resort for small windows.

pub mod duel;
mod lobby;
pub mod main_menu;
mod menu;
mod records;
mod slider;
pub mod solo;
mod statistics;
#[cfg(test)]
pub mod tests;

use std::ops::Range;

use super::letters::Font;
use super::panel::Line;
use super::surface::{Ink, Surface};
use super::{DuelState, Menu, Screen, SoloState};
use crate::game::GameMode;
use menu::{Note, Row, write_row};

/// Draws everything but what is behind a page.
pub fn draw(u: &mut dyn Surface, screen: &Screen) {
    let keys = keys_of(screen);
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
        Screen::Solo(game, state) => solo::draw(u, game, state, keys),
        Screen::Duel(duel, state) => duel::draw(u, duel, state, keys),
    }
}

/// How much larger the title is in large windows, and whatever else is not on a board.
pub fn scale_for((width, height): (i32, i32)) -> i32 {
    if width >= 160 && height >= 96 { 2 } else { 1 }
}

/// What there is to read about the keys. They would only distract those who know them.
pub fn keys_of<'a>(screen: &'a Screen) -> &'a str {
    if is_known(screen) { "" } else { screen.keys() }
}

/// Whether the player is in the middle of a game and has found the most important key already.
fn is_known(screen: &Screen) -> bool {
    let game = match screen {
        Screen::Solo(game, SoloState::Playing { .. }) => game,
        Screen::Duel(duel, DuelState::Playing { .. }) => duel.game,
        _ => return false,
    };
    match game.mode {
        // There is no hard drop. Whoever clears a line knows how.
        GameMode::Classic => game.lines > 0,
        _ => game.last_drop().is_some(),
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

/// Where the last line of a window of this height is.
fn last_line(font: Font, height: i32) -> i32 {
    height - font.pitch()
}

/// Writes which keys there are into the last line of the window, or into two if there may be so many
/// `lines`. Where there is not enough room for all of them, only the last ones are left. The first ones
/// are what everybody tries anyway.
fn write_keys(u: &mut dyn Surface, keys: &str, lines: usize, font: Font, ink: Ink) {
    // Letters made of pixels do not touch the edges of the window.
    let (gap, air) = if font == Font::Plain { (3, 0) } else { (7, 4) };
    let (width, height) = u.size();
    let (width, last) = (width - air, last_line(font, height));
    let mut keys: Vec<&str> = keys.split("  ").map(str::trim).collect();
    keys.retain(|key| !key.is_empty());
    let row = |keys: &[&str]| {
        keys.iter()
            .map(|key| (key.to_string(), ink))
            .collect::<Row>()
    };
    let width_of = |keys: &[&str]| menu::width_of(&row(keys), font, gap);
    while !keys.is_empty() {
        // The longer line is as short as possible.
        let cuts = (0..keys.len()).filter(|&cut| cut == 0 || lines > 1);
        let longest = |&cut: &usize| width_of(&keys[..cut]).max(width_of(&keys[cut..]));
        let cut = match width_of(&keys) {
            short if short <= width => Some(0),
            _ => cuts.min_by_key(longest).filter(|cut| longest(cut) <= width),
        };
        if let Some(cut) = cut {
            let y = if cut > 0 { last - font.pitch() } else { last };
            let rows = [&keys[..cut], &keys[cut..]].into_iter();
            let rows = rows.filter(|row| !row.is_empty());
            for (y, keys) in (y..).step_by(font.pitch() as usize).zip(rows) {
                write_row(u, y, &row(keys), font, [gap, 0]);
            }
            return;
        }
        keys.remove(0);
    }
}

/// Tells which keys there are during a game, below a board that ends at this row of pixels. Nothing
/// else is larger than `font`.
fn write_keys_below(u: &mut dyn Surface, floor: i32, keys: &str, font: Font, ink: Ink) {
    let (_, height) = u.size();
    let has_room =
        |font: Font, lines| floor + 3 <= last_line(font, height) - (lines - 1) * font.pitch();
    let font = if has_room(font, 1) { font } else { Font::Plain };
    let lines = if font != Font::Plain && has_room(font, 2) {
        2
    } else {
        1
    };
    write_keys(u, keys, lines, font, ink);
}

/// The same for a menu beside a board. Everything important is one of its items as well, so letters
/// that do not go with the others are not worth it.
fn write_menu_keys(u: &mut dyn Surface, end: i32, keys: &str, font: Font) {
    if end + 3 <= last_line(font, u.size().1) {
        write_keys_below(u, end, keys, font, Ink::Quiet);
    }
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

/// How many columns are free beside keys at both ends of a line.
const EDGE: i32 = 4;

/// What all pages have in common that are not about a game: a title at the top, at the bottom a line
/// about the keys, and beside each of them there can be a note.
#[derive(Clone)]
struct Sheet {
    /// For everything but the title.
    font: Font,
    title: (i32, Font),
    /// What is free for whatever the page is about.
    place: Place,
    /// Where the notes begin, and what is in each of their lines: one below the title, and one above
    /// the keys.
    notes: [(i32, Vec<Row>); 2],
    /// How far the place is at least from what is below it. Without that, there is no line about the
    /// keys.
    margin: i32,
    /// What there is about them at both ends of the title instead, where nothing else leads back.
    keys: [String; 2],
}

impl Sheet {
    /// The ways to divide a window of this size, the most beautiful one first.
    fn all(size: (i32, i32), notes: [&Note; 2], menu: Menu) -> Vec<Self> {
        /// The title, everything else, and how far the place has to be away from what is below it.
        const WAYS: [([Font; 2], i32); 8] = [
            ([Font::Large, Font::Small], 8),
            ([Font::Large, Font::Small], 4),
            ([Font::Small, Font::Small], 4),
            ([Font::Small, Font::Small], 2),
            ([Font::Small, Font::Small], 1),
            // Without a line about the keys.
            ([Font::Small, Font::Small], 0),
            ([Font::Small, Font::Plain], 2),
            ([Font::Plain, Font::Plain], 2),
        ];
        let short = notes.map(Note::shortened);
        let ways = WAYS.iter().map(|&(fonts, margin)| {
            // Only what matters most is said before there are smaller letters.
            let notes = if margin < 2 { short.each_ref() } else { notes };
            (fonts, margin, notes)
        });
        let ways = ways.filter(|([_, font], _, notes)| {
            *font == Font::Plain || notes.iter().all(|note| note.fits(*font, size.0))
        });
        let sheets = ways.map(|(fonts, margin, notes)| Self::new(size, fonts, margin, notes));
        // The last item of a menu leads back as well.
        if menu.content.lines.iter().any(Line::is_selectable) {
            return sheets.collect();
        }
        let sheets = sheets.filter_map(|sheet| match sheet.margin {
            0 => sheet.with_keys_beside_the_title(size.0, menu),
            _ => Some(sheet),
        });
        sheets.collect()
    }

    /// Writes the last one of the keys to the right of the title and all others to the left, if there
    /// is enough room for that.
    fn with_keys_beside_the_title(self, width: i32, menu: Menu) -> Option<Self> {
        let (_, font) = self.title;
        let keys = &menu.content.keys;
        let (first, last) = keys.rsplit_once("   ").unwrap_or(("", keys));
        let keys = [first, last].map(str::to_string);
        let widest = keys.iter().map(|text| font.width(text)).max();
        let needed = EDGE + widest.unwrap_or(0) + menu::gap(font);
        let free = (width - font.width(&menu.content.title)) / 2;
        (needed <= free).then_some(Self { keys, ..self })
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
        let has_keys = margin > 0;
        let air = if font == Font::Plain { 1 } else { 2 };
        let keys = if has_keys {
            last_line(font, height)
        } else {
            height - 2
        };
        // From a note to what it belongs to.
        let distance = if font == Font::Plain { 2 } else { 4 };
        let rows = notes.map(|note| note.rows(font, width));
        let heights = [0, 1].map(|i| match rows[i].len() as i32 {
            0 => 0,
            lines => distance + lines * font.pitch() - font.margin(),
        });
        let [about, note] = rows;
        // Without the keys, the note is at the bottom.
        let lift = if has_keys || note.is_empty() {
            0
        } else {
            distance
        };
        Self {
            font,
            title: (top, title),
            place: Place {
                // With some air at the edges of the window.
                x: air..width - air,
                y: title_end + heights[0] + above..keys - heights[1] - margin,
            },
            notes: [
                (title_end + distance, about),
                (keys - heights[1] + lift, note),
            ],
            margin,
            keys: Default::default(),
        }
    }

    fn draw(&self, u: &mut dyn Surface, menu: Menu) {
        let (title, ink) = (&menu.content.title, Ink::from(menu.content.tone));
        let (y, font) = self.title;
        let (width, _) = u.size();
        let font = Font::fitting(font.and_smaller(), title, width - 4);
        u.write_centered((0, y), width, title, font, ink);
        let [first, last] = &self.keys;
        u.write((EDGE, y), first, font, Ink::Quiet);
        let x = width - EDGE - font.width(last);
        u.write((x, y), last, font, Ink::Quiet);
        for (y, rows) in &self.notes {
            menu::write_rows(u, *y, rows, self.font);
        }
        if self.margin > 0 {
            write_keys(u, &menu.content.keys, 1, self.font, Ink::Quiet);
        }
    }
}
