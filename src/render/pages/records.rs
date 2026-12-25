//! The leaderboard of a mode: the best result, and below it all the others.

use super::menu::Note;
use super::{Sheet, first_or_last, slider};
use crate::game::GameMode;
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Menu, ModeSlide, text};
use crate::storage::{MAX_RECORDS, RANKED_MODES, ScoreRecord, is_ranked_by_time};

/// What there is to read instead of them.
const NOTHING: &str = "No records yet";

/// How the results of a mode are set.
struct Honours {
    /// What the best result is written in, if it is above all others, and what everything else.
    best_font: Option<Font>,
    font: Font,
    /// How far it is from the names of the modes to the best result, from there to what else there is
    /// to say about it, from there to the others, and from one line of these to the next.
    distances: [i32; 4],
    /// The list below that: how many columns it takes, how wide these are, and how far it is from one
    /// to the next.
    columns: i32,
    width: i32,
    gap: i32,
    /// All results, the best one first.
    results: Vec<String>,
}

impl Honours {
    /// The ways to do that, the most beautiful one first.
    fn all(
        width: i32,
        font: Font,
        mode: GameMode,
        records: &[ScoreRecord],
    ) -> impl Iterator<Item = Self> {
        let gap = match font {
            Font::Plain => 6,
            // They are closer to each other where there is little room.
            _ => (width / 16).clamp(8, 16),
        };
        let results = records.iter().map(|record| text::result(record, mode));
        let results: Vec<String> = results.collect();
        // Long ones do without commas before there are fewer columns.
        let short = results.iter().map(|result| result.replace(',', ""));
        let texts = [results.clone(), short.collect()];
        // It takes the least room if the best result is only the first one of the list.
        let (best_font, distances): (_, &[[i32; 4]]) = match font {
            Font::Plain => (Font::Small, &[[6, 8, 6, 4], [6, 8, 6, 2], [4, 8, 4, 2]]),
            _ => (
                Font::Large,
                &[[20, 17, 16, 10], [13, 15, 12, 8], [10, 14, 10, 8]],
            ),
        };
        let above = distances.iter().map(move |way| (Some(best_font), *way));
        let list = [10, 8].map(|distance| (None, [distance, 0, 0, 8]));
        let list = list.into_iter().filter(|_| font != Font::Plain);
        let ways = [above.collect::<Vec<_>>(), list.collect()];
        ways.into_iter().flat_map(move |ways| {
            let texts = texts.clone();
            [3, 2, 1].into_iter().flat_map(move |columns| {
                let (ways, texts) = (ways.clone(), texts.clone().into_iter());
                texts.flat_map(move |results| {
                    let way = move |(best_font, distances)| {
                        Self::new(best_font, font, distances, [columns, gap], results.clone())
                    };
                    ways.clone().into_iter().map(way)
                })
            })
        })
    }

    fn new(
        best_font: Option<Font>,
        font: Font,
        distances: [i32; 4],
        [columns, gap]: [i32; 2],
        results: Vec<String>,
    ) -> Self {
        let listed = results.iter().skip(usize::from(best_font.is_some()));
        let widest = listed.map(|result| font.width(result)).max();
        let widest = widest.unwrap_or(0).max(font.width("000,000"));
        Self {
            best_font,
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

    /// How many results are above the list.
    fn above(&self) -> usize {
        usize::from(self.best_font.is_some())
    }

    /// How many results of the list are one below the other.
    fn lines(&self) -> usize {
        (MAX_RECORDS - self.above()).div_ceil(self.columns as usize)
    }

    fn whole_width(&self) -> i32 {
        let best = self.results.first().zip(self.best_font);
        let best = best.map_or(0, |(result, font)| font.width(result));
        let list = self.columns * (self.width + self.gap) - self.gap;
        best.max(list).max(self.font.width(NOTHING))
    }

    /// With the names of the modes. That does not depend on the mode, or they would move.
    fn height(&self) -> i32 {
        let [best, about, others, pitch] = self.distances;
        best + about + others + pitch * (self.lines() as i32 - 1) + self.font.height()
    }

    /// `y` is where the names of the modes are.
    fn draw(&self, u: &mut dyn Surface, y: i32, mode: GameMode, records: &[ScoreRecord]) {
        let (width, _) = u.size();
        let (font, [best, about, ..]) = (self.font, self.distances);
        let y = y + best;
        let (Some(record), Some(result)) = (records.first(), self.results.first()) else {
            let place = (0, y + about);
            u.write_centered(place, width, NOTHING, font, Ink::Muted);
            return;
        };
        let Some(best_font) = self.best_font else {
            self.draw_list(u, y);
            return;
        };
        u.write_centered((0, y), width, result, best_font, Ink::Accent);
        let [_, about, others, _] = self.distances;
        let y = y + about;
        // Everybody has cleared as many lines in a race for them.
        if is_ranked_by_time(mode) {
            self.draw_list(u, y + if font == Font::Plain { 2 } else { 4 });
            return;
        }
        let lines = text::count(record.lines, "line");
        let about = format!("{lines}   Level {}", record.level);
        u.write_centered((0, y), width, &about, font, Ink::Muted);
        self.draw_list(u, y + others);
    }

    /// Everything that is not above it.
    fn draw_list(&self, u: &mut dyn Surface, y: i32) {
        let ([.., pitch], font) = (self.distances, self.font);
        let listed = &self.results[self.above()..];
        let columns = listed.len().div_ceil(self.lines());
        let whole = columns as i32 * (self.width + self.gap) - self.gap;
        let mut x = (u.size().0 - whole) / 2;
        let mut place = self.above();
        let mut rest = listed;
        for columns in (1..=columns).rev() {
            // None of them is more than one line longer than another.
            let (results, others) = rest.split_at(rest.len().div_ceil(columns));
            rest = others;
            for (y, result) in (y..).step_by(pitch as usize).zip(results) {
                place += 1;
                let ink = if place == 1 { Ink::Accent } else { Ink::Normal };
                u.write_right(
                    (x + font.width("10"), y),
                    &place.to_string(),
                    font,
                    Ink::Muted,
                );
                u.write_right((x + self.width, y), result, font, ink);
            }
            x += self.width + self.gap;
        }
    }
}

pub fn draw(u: &mut dyn Surface, slide: ModeSlide, records: &[ScoreRecord], menu: Menu) {
    let (size, mode) = (u.size(), slide.mode);
    let sheets = Sheet::all(size, [&Note::default(), &Note::default()]);
    let ways = sheets.iter().flat_map(|sheet| {
        let honours = Honours::all(size.0, sheet.font, mode, records);
        honours.map(move |honours| (sheet, honours))
    });
    let fits = |(sheet, honours): &(&Sheet, Honours)| {
        // There should be more than one way to have some air around it.
        let air = if honours.best_font == Some(Font::Large) {
            12
        } else {
            4
        };
        honours.whole_width() <= size.0 - air && sheet.place.has_room_for(honours.height())
    };
    let Some((sheet, honours)) = first_or_last(ways, fits) else {
        return;
    };
    sheet.draw(u, menu);
    let y = sheet.place.middle(honours.height());
    slider::draw(
        u,
        (size.0, y),
        &RANKED_MODES,
        slide,
        sheet.font,
        Ink::Accent,
    );
    honours.draw(u, y, mode, records);
}
