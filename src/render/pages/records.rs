//! The leaderboard of a mode: the best result, and below it all the others.

use super::main_menu::draw_modes;
use super::{Sheet, first_or_last};
use crate::game::GameMode;
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Menu, text};
use crate::storage::{MAX_RECORDS, RANKED_MODES, ScoreRecord, is_ranked_by_time};

/// How the results of a mode are set.
struct Honours {
    /// What the best result is written in, and what everything else.
    best_font: Font,
    font: Font,
    /// How far it is from the names of the modes to the best result, from there to what else there is
    /// to say about it, from there to the others, and from one line of these to the next.
    distances: [i32; 4],
    /// The other results: how many columns they take, how wide these are, and how far it is from one to
    /// the next.
    columns: i32,
    width: i32,
    gap: i32,
    /// All results, the best one first.
    results: Vec<String>,
}

impl Honours {
    /// The ways to do that, the most beautiful one first.
    fn all(font: Font, mode: GameMode, records: &[ScoreRecord]) -> impl Iterator<Item = Self> {
        let results = records.iter().map(|record| text::result(record, mode));
        let results: Vec<String> = results.collect();
        // Long ones do without commas before there are fewer columns.
        let short = results.iter().map(|result| result.replace(',', ""));
        let texts = [results.clone(), short.collect()];
        let distances: &[[i32; 4]] = match font {
            Font::Plain => &[[6, 8, 6, 4], [6, 8, 6, 2], [4, 8, 4, 2]],
            _ => &[[20, 17, 16, 10], [13, 15, 12, 8]],
        };
        let columns = [3, 2, 1].into_iter();
        columns.flat_map(move |columns| {
            let texts = texts.clone().into_iter();
            texts.flat_map(move |results| {
                let way = move |distances| Self::new(font, distances, columns, results.clone());
                distances.iter().copied().map(way)
            })
        })
    }

    fn new(font: Font, distances: [i32; 4], columns: i32, results: Vec<String>) -> Self {
        let others = results.iter().skip(1).map(|result| font.width(result));
        let widest = others.max().unwrap_or(0).max(font.width("000,000"));
        let gap = if font == Font::Plain { 6 } else { 16 };
        Self {
            best_font: if font == Font::Plain {
                Font::Small
            } else {
                Font::Large
            },
            font,
            distances,
            columns,
            width: Self::place_width(font) + widest,
            gap,
            results,
        }
    }

    /// From the left edge of a column to its results.
    fn place_width(font: Font) -> i32 {
        font.width("10") + if font == Font::Plain { 2 } else { 5 }
    }

    /// How many of the other results are one below the other.
    fn lines(&self) -> usize {
        (MAX_RECORDS - 1).div_ceil(self.columns as usize)
    }

    fn whole_width(&self) -> i32 {
        let best = self.results.first();
        let best = best.map_or(0, |result| self.best_font.width(result));
        best.max(self.columns * (self.width + self.gap) - self.gap)
    }

    /// With the names of the modes. That does not depend on the mode, or they would move.
    fn height(&self) -> i32 {
        let [best, about, others, pitch] = self.distances;
        best + about + others + pitch * (self.lines() as i32 - 1) + self.font.height()
    }

    /// `y` is where the names of the modes are.
    fn draw(&self, u: &mut dyn Surface, y: i32, mode: GameMode, records: &[ScoreRecord]) {
        let (width, _) = u.size();
        let (font, [best, about, others, pitch]) = (self.font, self.distances);
        let y = y + best;
        let (Some(record), Some((result, results))) = (records.first(), self.results.split_first())
        else {
            let place = (0, y + about);
            u.write_centered(place, width, "No records yet", font, Ink::Muted);
            return;
        };
        u.write_centered((0, y), width, result, self.best_font, Ink::Accent);
        let y = y + about;
        // Everybody has cleared as many lines in a race for them.
        let top = if is_ranked_by_time(mode) {
            y + if font == Font::Plain { 2 } else { 4 }
        } else {
            let lines = text::count(record.lines, "line");
            let about = format!("{lines}   Level {}", record.level);
            u.write_centered((0, y), width, &about, font, Ink::Muted);
            y + others
        };
        let columns = results.len().div_ceil(self.lines()) as i32;
        let whole = columns * (self.width + self.gap) - self.gap;
        let mut x = (width - whole) / 2;
        for (part, results) in results.chunks(self.lines()).enumerate() {
            for (line, result) in results.iter().enumerate() {
                let y = top + pitch * line as i32;
                // The first one is above them.
                let place = (part * self.lines() + line + 2).to_string();
                u.write_right((x + font.width("10"), y), &place, font, Ink::Muted);
                u.write_right((x + self.width, y), result, font, Ink::Normal);
            }
            x += self.width + self.gap;
        }
    }
}

pub fn draw(u: &mut dyn Surface, mode: GameMode, records: &[ScoreRecord], menu: Menu) {
    let size = u.size();
    let ways = Sheet::all(size, [0, 0]).flat_map(|sheet| {
        let honours = Honours::all(sheet.font, mode, records);
        honours.map(move |honours| (sheet.clone(), honours))
    });
    let fits = |(sheet, honours): &(Sheet, Honours)| {
        honours.whole_width() <= size.0 - 4 && sheet.has_room_for(honours.height())
    };
    let Some((sheet, honours)) = first_or_last(ways, fits) else {
        return;
    };
    sheet.draw(u, menu);
    let y = sheet.middle(honours.height());
    draw_modes(u, y, &RANKED_MODES, mode, true, sheet.font, Ink::Muted);
    honours.draw(u, y, mode, records);
}
