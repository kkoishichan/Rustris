//! One mode at a time, and below it everything else that there is to choose. The title and what is
//! around all that is up to each style.

use super::menu::{Column, Grid, Row, gap, write_row, write_rows};
use super::{last_line, scale_for, slider};
use crate::game::GameMode;
use crate::render::MainMenu;
use crate::render::letters::Font;
use crate::render::panel::Menu;
use crate::render::surface::{Ink, Surface};

/// How many items there are below the mode.
const ITEMS: usize = 5;
/// The one that takes the most columns.
const WIDEST: &str = "Settings";
/// How high the title is if it is not enlarged.
const TITLE: i32 = 14;
/// In windows that are narrower than this, what there is to say about a mode takes two lines: in the
/// font of the terminal, and in letters of our own.
const WIDE: [i32; 2] = [60, 116];
/// The least that letters of our own need for that.
const LEAST: i32 = 70;

/// Where everything is in a window of a certain size, in rows of pixels.
pub struct Room {
    /// What the current mode is written in, and everything else.
    fonts: [Font; 2],
    /// The columns on each side of the mode that are always free.
    pub margin: i32,
    /// Where the title begins, the mode, what there is to say about it, and the items.
    pub title: i32,
    pub mode: i32,
    pub about: i32,
    pub items: i32,
    /// How many items are side by side at most, and how far it is from there to what is below them.
    columns: usize,
    pitch: i32,
    /// How wide each of them is, and how much wider the pane is on each side that shows which of them
    /// is selected.
    width: i32,
    padding: i32,
}

impl Room {
    /// For a window with these columns and rows of pixels.
    pub fn new(size: (i32, i32)) -> Self {
        // How many items are side by side, how far it is from there to what is below them, and from
        // what there is to say about the mode to the mode and to the items.
        const WAYS: [(usize, i32, [i32; 2]); 5] = [
            (1, 10, [6, 8]),
            (1, 8, [4, 6]),
            (1, 8, [4, 4]),
            (3, 8, [4, 4]),
            (2, 8, [4, 4]),
        ];
        let fonts = [Font::Large, Font::Small].into_iter();
        let mut fonts = fonts.flat_map(|font| WAYS.map(|way| (font, way)));
        let room = fonts.find_map(|(font, way)| Self::with_letters(size, font, way));
        room.unwrap_or_else(|| Self::plain(size))
    }

    /// With letters of our own, if there is enough room.
    fn with_letters(
        (width, height): (i32, i32),
        font: Font,
        (columns, pitch, gaps): (usize, i32, [i32; 2]),
    ) -> Option<Self> {
        let small = Font::Small;
        let margin = slider::margin(width, &GameMode::ALL, font);
        let title = TITLE * scale_for((width, height));
        let lines = if width < WIDE[1] { 2 } else { 1 };
        let about = lines * small.pitch() - small.margin();
        let items = (ITEMS.div_ceil(columns) as i32 - 1) * pitch + small.height();
        let needed = title + font.height() + gaps[0] + about + gaps[1] + items;
        // At least two pixels between all that and the edges of the window, and some more if possible.
        let spare = height - needed - 6;
        if spare < 0 || margin < 2 || width < LEAST {
            return None;
        }
        // Three of them side by side are closer together where there is little room.
        let padding = if columns > 2 && width < 120 { 2 } else { 4 };
        let count = columns as i32;
        let free = width - 4 - 2 * padding - (count - 1) * gap_between(padding);
        let item = (free / count).min((width - 28) / 2).min(40);
        if item + 2 * padding < small.width(WIDEST) + 2 {
            return None;
        }
        // Whole rows of cells are the only ones that can have a pane.
        let items = (height - 2 - spare / 6 - items) / 2 * 2;
        let about = items - gaps[1] - about;
        Some(Self {
            fonts: [font, small],
            margin,
            title: 2 + spare / 4,
            mode: about - gaps[0] - font.height(),
            about,
            items,
            columns,
            pitch,
            width: item,
            padding,
        })
    }

    /// How many items are side by side at most.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// The columns on each side of this mode that are free in a window with so many of them.
    pub fn margin_of(&self, mode: GameMode, width: i32) -> i32 {
        slider::margin(width, &[mode], self.fonts[0])
    }

    /// Whether there is a line for each of the two things that there are to say about a mode.
    fn has_two_lines(&self, width: i32) -> bool {
        width < WIDE[usize::from(self.fonts[1] != Font::Plain)]
    }

    /// The row of what has gone wrong. It is at the bottom if there is enough room.
    fn row_of_alert(&self, height: i32) -> Option<i32> {
        let font = self.fonts[1];
        let last = last_line(font, height);
        // Something else can be in the way there in the font of the terminal.
        let row = if font == Font::Plain { last - 4 } else { last };
        let rows = ITEMS.div_ceil(self.columns) as i32;
        (self.items + rows * self.pitch + 2 <= row).then_some(row)
    }

    /// What there is to say about the mode. What has gone wrong is more important than the best result
    /// if there is no other place for it.
    fn texts<'a>(&self, about: &MainMenu<'a>, height: i32) -> [(&'a str, Ink); 2] {
        let best = if about.alert.is_empty() || self.row_of_alert(height).is_some() {
            (about.best, Ink::Muted)
        } else {
            (about.alert, Ink::Alert)
        };
        [(about.objective, Ink::Muted), best]
    }

    /// The first column of what there is in a row of pixels, below the title.
    pub fn left_edge(&self, about: &MainMenu, (width, height): (i32, i32), y: i32) -> Option<i32> {
        let [large, small] = self.fonts;
        if (self.mode..self.mode + large.height()).contains(&y) {
            return Some(self.margin_of(about.mode.mode, width));
        }
        let rows = ITEMS.div_ceil(self.columns) as i32;
        if (self.items..self.items + rows * self.pitch).contains(&y) {
            return Some((width - self.width_of_items()) / 2);
        }
        let line = (y - self.about).div_euclid(small.pitch());
        let texts = self.texts(about, height).map(|(text, _)| small.width(text));
        let texts = if self.has_two_lines(width) {
            *texts.get(usize::try_from(line).ok()?)?
        } else if line == 0 {
            texts[0] + gap(small) + texts[1]
        } else {
            return None;
        };
        Some((width - texts) / 2)
    }

    /// How many columns so many items take side by side.
    fn width_of(&self, count: usize) -> i32 {
        let gap = gap_between(self.padding);
        count as i32 * (self.width + gap) - gap
    }

    /// The same for all items, with the pane that can be around them.
    pub fn width_of_items(&self) -> i32 {
        self.width_of(self.columns) + 2 * self.padding
    }

    /// In the font of the terminal.
    fn plain((width, height): (i32, i32)) -> Self {
        let is_high = height >= 72;
        let pitch = if is_high { 4 } else { 2 };
        let items = height - 10 - (ITEMS as i32 - 1) * pitch;
        // Narrow windows have no room for a mode in large letters.
        let (font, about) = if width < WIDE[0] {
            (Font::Plain, items - 6)
        } else {
            (Font::Small, items - 2 - pitch)
        };
        Self {
            fonts: [font, Font::Plain],
            margin: slider::margin(width, &GameMode::ALL, font),
            title: if is_high { 6 } else { 2 },
            mode: about - 2 - font.height(),
            about,
            items,
            columns: 1,
            pitch,
            width: 12,
            padding: 1,
        }
    }
}

/// How far two items are from each other. There is some room between their panes.
fn gap_between(padding: i32) -> i32 {
    3 * padding
}

pub fn draw(u: &mut dyn Surface, about: &MainMenu, menu: Menu) {
    let size = u.size();
    let (width, height) = size;
    let room = Room::new(size);
    let [large, font] = room.fonts;
    let ink = if menu.cursor == Some(0) {
        Ink::Accent
    } else {
        Ink::Normal
    };
    slider::draw(
        u,
        (width, room.mode),
        &GameMode::ALL,
        about.mode,
        large,
        ink,
    );

    if let Some(y) = room.row_of_alert(height) {
        u.write_centered((0, y), width, about.alert, font, Ink::Alert);
    }
    let row = room.texts(about, height).into_iter();
    let row = row.filter(|(text, _)| !text.is_empty());
    let row: Row = row.map(|(text, ink)| (text.to_string(), ink)).collect();
    if room.has_two_lines(width) {
        let rows: Vec<Row> = row.into_iter().map(|text| vec![text]).collect();
        write_rows(u, room.about, &rows, font);
    } else if row.last().is_some_and(|(_, ink)| *ink == Ink::Alert) {
        // Red is hard to read in front of anything bright, and in most places, the middle is dark. The
        // landscape still leaves room for both, so it stays where it is.
        write_row(u, room.about, &row[row.len() - 1..], font, [0, 0]);
    } else {
        // A long result comes closer.
        let mut gaps = [gap(font), gap(font) * 2 / 3].into_iter();
        let is_there = gaps.any(|gap| write_row(u, room.about, &row, font, [gap, 2]));
        if !is_there {
            write_row(u, room.about, &row[1..], font, [0, 0]);
        }
    }

    let mut grid = Grid::new(font, room.pitch);
    grid.padding = room.padding;
    let end = menu.content.lines.len();
    let rows = (room.items..).step_by(room.pitch as usize);
    for (y, start) in rows.zip((1..end).step_by(room.columns)) {
        let items = start..(start + room.columns).min(end);
        let mut x = (width - room.width_of(items.len())) / 2;
        for item in items {
            Column::new(menu, item..item + 1, grid, room.width).draw(u, (x, y));
            x += room.width_of(2) - room.width;
        }
    }
}
