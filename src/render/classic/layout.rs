use std::iter;

use crossterm::style::Color;

use super::canvas::Canvas;
use super::letters;
use super::palette::{ACCENT, FAINT, MUTED, RAINBOW, TEXT, tone_color};
use crate::game::{BOARD_WIDTH, VISIBLE_HEIGHT};
use crate::render::news::News;
use crate::render::panel::Tone;
use crate::terminal::Frame;

const TITLE: &str = "RUSTRIS";

/// Board cells are two columns wide to look square.
pub const FIELD_WIDTH: usize = BOARD_WIDTH * 2;
/// Panels take the place of a board.
pub const PANEL_WIDTH: usize = FIELD_WIDTH;
/// Size of a piece in the queue or on hold.
pub const PIECE_WIDTH: usize = 8;
pub const PIECE_HEIGHT: usize = 2;
/// Distance between a box and what is beside it.
pub const GAP: usize = 2;
/// Width of the area left of a box with a single column. That is where the next queue is.
pub const LEFT_WIDTH: usize = GAP + PIECE_WIDTH + GAP;

/// Height of the large letters with the line below them. A window that is too low for everything does
/// without.
const HEADLINE_HEIGHT: usize = letters::HEIGHT + 1;
/// Height of the box with its borders and the line below it.
pub const PAGE_HEIGHT: usize = 1 + VISIBLE_HEIGHT + 1 + 1;
/// Width of a page that has a box with a single column, without what is right of that.
pub const PAGE_MIN_WIDTH: usize = LEFT_WIDTH + 1 + FIELD_WIDTH + 1;

/// What is written in large letters at the top.
pub struct Headline {
    /// Several ways to say the same. The first one for which there is enough room is used.
    wordings: Vec<String>,
    colors: Vec<Color>,
}

/// A part of a page, as high as the playfield.
pub struct Area<'a> {
    pub width: usize,
    pub draw: Box<dyn Fn(&mut Canvas) + 'a>,
}

/// A column of the box. The name goes into its top border.
pub struct Column<'a> {
    pub name: &'a str,
    pub area: Area<'a>,
    /// If there is something to reach, the bottom border shows how much of it is done, from 0 to 1.
    pub progress: Option<f32>,
}

/// What a page looks like: the title or something more important, below it a box as high as the
/// playfield, and at the bottom a line that tells which keys to press. The box is in the middle of the
/// window.
pub struct Page<'a> {
    pub headline: Headline,
    pub left: Area<'a>,
    /// The first one is the one that a player cannot do without.
    pub columns: Vec<Column<'a>>,
    pub right: Area<'a>,
    pub keys: &'a str,
}

impl Headline {
    pub fn title() -> Self {
        Self {
            wordings: vec![TITLE.to_string()],
            colors: RAINBOW.to_vec(),
        }
    }

    pub fn new(words: impl Into<String>, tone: Tone) -> Self {
        Self {
            wordings: vec![words.into()],
            colors: vec![tone_color(tone)],
        }
    }

    /// What a game calls out.
    pub fn news(news: &News) -> Self {
        let mut headline = Self::new(news.lines.join(" "), Tone::Highlight);
        headline
            .wordings
            .extend(news.in_short().map(str::to_string));
        headline
    }

    /// The words for which there is room around a certain column.
    pub fn words(&self, center: usize, width: usize) -> Option<&String> {
        self.wordings.iter().find(|words| {
            let half = letters::width(words).div_ceil(2);
            half <= center && center + half <= width
        })
    }

    /// Writes the words around a certain column, or the title if there is not enough room for them.
    pub fn draw(&self, canvas: &mut Canvas, center: usize) {
        if let Some(words) = self.words(center, canvas.width) {
            letters::draw(canvas, center, words, &self.colors);
        } else {
            letters::draw(canvas, center, TITLE, &RAINBOW);
        }
    }
}

impl<'a> Area<'a> {
    pub fn new(width: usize, draw: impl Fn(&mut Canvas) + 'a) -> Self {
        Self {
            width,
            draw: Box::new(draw),
        }
    }

    pub fn blank(width: usize) -> Self {
        Self::new(width, |_| {})
    }
}

impl<'a> Column<'a> {
    pub fn new(name: &'a str, area: Area<'a>) -> Self {
        Self {
            name,
            area,
            progress: None,
        }
    }
}

/// Where everything on a page is.
struct Places {
    /// Zero if the window is too low for it.
    headline_height: usize,
    top: usize,
    left: usize,
    width: usize,
    box_width: usize,
    /// The column of the window that is the middle of the box.
    center: usize,
}

impl Page<'_> {
    /// Finds the places in a window of this size.
    fn places(&self, (window_width, window_height): (usize, usize)) -> Places {
        // Every column has a wall on its right, and the first one also has one on its left.
        let widths = self.columns.iter().map(|column| column.area.width + 1);
        let box_width = 1 + widths.sum::<usize>();
        let width = self.left.width + box_width + self.right.width;
        let headline_height = if window_height < HEADLINE_HEIGHT + PAGE_HEIGHT {
            0
        } else {
            HEADLINE_HEIGHT
        };
        // What does not fit is cut off on the right, but not before everything else has moved left.
        let center = self.left.width + box_width / 2;
        let left = (window_width / 2).saturating_sub(center);
        let left = left.min(window_width.saturating_sub(width));
        Places {
            headline_height,
            top: window_height.saturating_sub(headline_height + PAGE_HEIGHT) / 2,
            left,
            width,
            box_width,
            center: left + center,
        }
    }

    /// Whether the headline can be read in a window of this size.
    pub fn announces(&self, size: (usize, usize)) -> bool {
        let places = self.places(size);
        places.headline_height > 0 && self.headline.words(places.center, size.0).is_some()
    }

    pub fn draw(&self, frame: &mut Frame) {
        let first = self.left.width + 1 + self.columns[0].area.width + 1;
        frame.min_size = (first, PAGE_HEIGHT);
        let Places {
            headline_height,
            top,
            left,
            width,
            box_width,
            center,
        } = self.places(frame.size());

        let mut window = Canvas::new(frame);
        if headline_height > 0 {
            let width = window.width;
            let mut place = window.part(top, 0, headline_height, width);
            self.headline.draw(&mut place, center);
        }
        let mut below = window.part(top + headline_height, left, PAGE_HEIGHT, width);
        self.draw_box(&mut below.part(0, self.left.width, PAGE_HEIGHT, box_width));
        let mut areas = below.part(1, 0, VISIBLE_HEIGHT, width);
        let mut column = 0;
        let columns = self.columns.iter().map(|column| &column.area);
        for area in iter::once(&self.left).chain(columns).chain([&self.right]) {
            (area.draw)(&mut areas.part(0, column, VISIBLE_HEIGHT, area.width));
            column += area.width + 1;
        }
        below.put_around(PAGE_HEIGHT - 1, center - left, self.keys, MUTED);
    }

    fn draw_box(&self, canvas: &mut Canvas) {
        let bottom = 1 + VISIBLE_HEIGHT;
        let draw_wall = |canvas: &mut Canvas, column, [top, bottom_end]: [&str; 2]| {
            canvas.put(0, column, top, TEXT);
            for row in 1..bottom {
                canvas.put(row, column, "║", TEXT);
            }
            canvas.put(bottom, column, bottom_end, TEXT);
        };
        draw_wall(canvas, 0, ["╔", "╚"]);
        let mut left = 1;
        for (i, column) in self.columns.iter().enumerate() {
            let width = column.area.width;
            let name = format!(" {} ", column.name);
            canvas.put(0, left, &format!("{name:═^width$}"), TEXT);
            let (done, rest) = match column.progress {
                Some(progress) => ((progress * width as f32).round() as usize, FAINT),
                None => (0, TEXT),
            };
            canvas.put(bottom, left, &"═".repeat(done), ACCENT);
            canvas.put(bottom, left + done, &"═".repeat(width - done), rest);
            left += width;
            let is_last = i + 1 == self.columns.len();
            draw_wall(
                canvas,
                left,
                if is_last {
                    ["╗", "╝"]
                } else {
                    ["╦", "╩"]
                },
            );
            left += 1;
        }
    }
}
