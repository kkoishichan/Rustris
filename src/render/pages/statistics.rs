//! What the player has done so far. How long that has taken is the headline, and there are four charts
//! below it or beside it. If a window has no room for all of them, they are on several parts of the
//! page.

mod report;

use super::menu::Note;
use super::{Place, Sheet, first_or_last, slider, write_title};
use crate::game::GameMode;
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Menu, Overview};
use crate::storage::SUMMARIES;
pub use report::CHARTS;
use report::{Chart, LINES, Report, about_results, compared};

/// What there is to read instead of all that.
const NOTHING: &str = "No games yet";
/// From one result to the next, if there are many of them.
const LEAST_STEP: usize = 3;
/// Rather long texts for the headline. Whatever is longer than that is still in the middle.
const LONG_TIME: &str = "99h 59m";
const MANY_GAMES: &str = "in 1,234 matches";

/// Where the headline is: above the charts in one line or in two of them, or on their left, below the
/// title of the page.
#[derive(Clone, Copy, PartialEq)]
enum Head {
    Line,
    Pair,
    Side,
}

/// How all that is set.
#[derive(Clone, Copy)]
struct Way {
    font: Font,
    /// What the time is written in.
    large: Font,
    head: Head,
    /// How many charts are side by side, and how many rows of them there are.
    grid: (i32, i32),
    /// How wide a chart is, and how far it is from what is beside it.
    width: i32,
    gap: i32,
    /// From one line of a chart to the next one, and from its title to the first of them.
    pitch: i32,
    below_title: i32,
    /// Between everything else.
    distance: i32,
}

impl Way {
    /// The ways to set so many charts side by side and one below the other in letters of this kind, the
    /// most beautiful one first.
    fn all(width: i32, font: Font, grid: (i32, i32)) -> impl Iterator<Item = Self> {
        let heads: &[_] = match font {
            Font::Plain => &[
                (Head::Line, Font::Small),
                (Head::Pair, Font::Small),
                (Head::Line, Font::Plain),
                (Head::Pair, Font::Plain),
            ],
            _ => &[
                (Head::Line, Font::Large),
                (Head::Pair, Font::Large),
                (Head::Side, Font::Large),
            ],
        };
        let sizes: &[_] = match font {
            Font::Plain => &[
                [4, 4, 6],
                [4, 2, 4],
                [2, 2, 6],
                [2, 2, 4],
                [2, 2, 2],
                [2, 0, 2],
            ],
            _ => &[
                [12, 8, 16],
                [12, 6, 12],
                [10, 6, 12],
                [10, 4, 8],
                [8, 6, 10],
                [8, 4, 8],
                [8, 4, 6],
            ],
        };
        let ways = heads.iter().flat_map(move |&(head, large)| {
            sizes
                .iter()
                .map(move |&[pitch, below_title, distance]| Self {
                    font,
                    large,
                    head,
                    grid,
                    width: 0,
                    gap: 0,
                    pitch,
                    below_title,
                    distance,
                })
        });
        ways.filter_map(move |way| way.widened(width))
    }

    /// Makes the charts as wide as they can be in a window with so many columns, if that is enough.
    fn widened(self, width: i32) -> Option<Self> {
        let ([least, most], [near, far], air) = match self.font {
            Font::Plain => ([18, 30], [2, 6], 1),
            _ => ([50, 62], [9, 20], (width / 25).clamp(3, 10)),
        };
        let (columns, _) = self.grid;
        let free = width - 2 * air;
        // On the left of each chart is a gap, unless there is nothing else.
        let (free, gaps) = match self.head {
            Head::Side => (free - self.column(), columns),
            Head::Line if free < self.line_width() => return None,
            _ => (free, columns - 1),
        };
        let width = ((free - gaps * near) / columns).min(most);
        let gap = ((free - columns * width) / gaps.max(1)).min(far);
        (width >= least).then_some(Self { width, gap, ..self })
    }

    /// How many columns the headline takes in a line.
    fn line_width(&self) -> i32 {
        self.large.width(LONG_TIME) + self.beside_time() + self.font.width(MANY_GAMES)
    }

    /// The same if it is on the left of the charts.
    fn column(&self) -> i32 {
        self.large.width(LONG_TIME).max(self.font.width(MANY_GAMES))
    }

    /// From the time to the number of games on its right.
    fn beside_time(&self) -> i32 {
        if self.font == Font::Plain { 2 } else { 6 }
    }

    /// The same if that is below the time.
    fn below_time(&self) -> i32 {
        if self.font == Font::Plain { 2 } else { 4 }
    }

    /// How many parts of the page there are.
    fn parts(&self) -> usize {
        let (columns, rows) = self.grid;
        CHARTS / (columns * rows) as usize
    }

    fn charts_width(&self) -> i32 {
        let (columns, _) = self.grid;
        columns * (self.width + self.gap) - self.gap
    }

    fn whole_width(&self) -> i32 {
        match self.head {
            Head::Side => self.column() + self.gap + self.charts_width(),
            _ => self.charts_width(),
        }
    }

    /// With the name of the mode, and with the title of the page if that is part of it.
    fn head_height(&self) -> i32 {
        let line = self.font.height() + self.distance;
        let games = self.below_time() + self.font.height();
        self.large.height()
            + match self.head {
                Head::Line => line,
                Head::Pair => line + games,
                Head::Side => 2 * line + games,
            }
    }

    fn chart_height(&self) -> i32 {
        let lines = (LINES as i32 - 1) * self.pitch + self.font.height();
        self.font.height() + self.below_title + lines
    }

    fn charts_height(&self) -> i32 {
        let (_, rows) = self.grid;
        rows * (self.chart_height() + self.distance) - self.distance
    }

    fn height(&self) -> i32 {
        let [head, charts] = [self.head_height(), self.charts_height()];
        match self.head {
            Head::Side => head.max(charts),
            _ => head + self.distance + charts,
        }
    }

    /// Where the charts begin if the page does so there.
    fn first_chart(&self, (x, y): (i32, i32)) -> (i32, i32) {
        match self.head {
            Head::Side => {
                let spare = self.height() - self.charts_height();
                (x + self.column() + self.gap, y + spare / 4 * 2)
            }
            _ => (x, y + self.head_height() + self.distance),
        }
    }

    /// From the charts to the sign that there are more of them.
    fn above_sign(&self) -> i32 {
        if self.font == Font::Plain { 0 } else { 2 }
    }

    /// Where the page begins in a window of this height, and whether there is enough room for it. It is
    /// in the middle, or if it may be, so much higher that there is room for the sign below it.
    fn top(&self, sheet: &Sheet, (_, window): (i32, i32), may_be_higher: bool) -> (i32, bool) {
        let place = match self.head {
            // The title of the page is among everything else. There is as much air at the edges of the
            // window as on other pages.
            Head::Side => Place {
                y: sheet.title.0..window - sheet.title.0,
                ..sheet.place.clone()
            },
            // Nothing is below it that would have to be far away.
            _ => Place {
                y: sheet.place.y.start..sheet.place.y.end + sheet.margin,
                ..sheet.place.clone()
            },
        };
        let y = place.middle(self.height());
        let (_, charts) = self.first_chart((0, y));
        let sign = if self.parts() > 1 {
            self.above_sign() + self.font.height()
        } else {
            0
        };
        let missing = (charts + self.charts_height() + sign - window).max(0);
        let most = if may_be_higher { y - place.y.start } else { 0 };
        let has_room = place.has_room_for(self.height()) && missing <= most;
        (y - missing, has_room)
    }

    fn draw(&self, u: &mut dyn Surface, (sheet, y): (&Sheet, i32), about: &Overview, menu: Menu) {
        let (window, _) = u.size();
        let left = (window - self.whole_width()) / 2;
        let (first, top) = self.first_chart((left, y));
        // What the headline is in the middle of.
        let (x, width) = match self.head {
            Head::Side => (left, self.column()),
            _ => (0, window),
        };
        let line = self.font.height() + self.distance;
        let y = if self.head == Head::Side {
            write_title(u, (x, y), width, self.font, menu);
            y + line
        } else {
            sheet.draw(u, menu);
            y
        };
        let mode = about.slide.mode;
        slider::draw(
            u,
            (2 * x + width, y),
            &SUMMARIES,
            about.slide,
            self.font,
            Ink::Accent,
        );
        if about.statistics.of(mode).games == 0 {
            let y = top + (self.charts_height() - self.font.height()) / 4 * 2;
            let place = (first, y);
            u.write_centered(place, self.charts_width(), NOTHING, self.font, Ink::Muted);
            return;
        }
        let report = Report::of(about.statistics, mode);
        self.draw_headline(u, (x, y + line), width, &report);
        let (columns, rows) = self.grid;
        let part = menu.cursor.unwrap_or(0) % self.parts();
        let charts = report.charts.chunks((columns * rows) as usize).nth(part);
        for (i, chart) in (0..).zip(charts.into_iter().flatten()) {
            let x = first + i % columns * (self.width + self.gap);
            let y = top + i / columns * (self.chart_height() + self.distance);
            self.draw_chart(u, (x, y), chart);
        }
        if self.parts() > 1 {
            // Down leads there.
            let sign = if self.font == Font::Plain {
                "↓"
            } else {
                "▾"
            };
            let place = (first, top + self.charts_height() + self.above_sign());
            u.write_centered(place, self.charts_width(), sign, self.font, Ink::Accent);
        }
    }

    fn draw_headline(&self, u: &mut dyn Surface, (x, y): (i32, i32), width: i32, report: &Report) {
        let (font, large) = (self.font, self.large);
        let [long, short] = &report.games;
        let games_width = |games| match self.head {
            Head::Line => large.width(&report.time) + self.beside_time() + font.width(games),
            _ => font.width(games),
        };
        let games = if games_width(long) <= width - 4 {
            long
        } else {
            short
        };
        if self.head != Head::Line {
            u.write_centered((x, y), width, &report.time, large, Ink::Normal);
            let y = y + large.height() + self.below_time();
            u.write_centered((x, y), width, games, font, Ink::Muted);
            return;
        }
        // Both of them stand on the same line.
        let x = x + (width - games_width(games)) / 2;
        u.write((x, y), &report.time, large, Ink::Normal);
        let end = x + games_width(games);
        u.write_right(
            (end, y + large.height() - font.height()),
            games,
            font,
            Ink::Muted,
        );
    }

    fn draw_chart(&self, u: &mut dyn Surface, (x, y): (i32, i32), chart: &Chart) {
        let (font, width) = (self.font, self.width);
        let below = y + font.height() + self.below_title;
        let end = y + self.chart_height() - font.height();
        match chart {
            Chart::Lines(title, lines) => {
                u.write_centered((x, y), width, title, font, Ink::Muted);
                for (y, (name, part, number)) in (below..).step_by(self.pitch as usize).zip(lines) {
                    let (margin, ink) = match part {
                        Some(part) => {
                            let length = (part * width as f32).ceil() as i32;
                            u.share((x, y), (length, self.pitch), font);
                            (if font == Font::Plain { 1 } else { 3 }, Ink::Normal)
                        }
                        None => (0, Ink::Muted),
                    };
                    let free = width - 2 * margin - font.width(number) - font.width(" ");
                    // If there is no room for more, the last word of a name has to do.
                    let last = name.rsplit(' ').next().unwrap_or_default();
                    let name = if font.width(name) <= free { name } else { last };
                    u.write((x + margin, y), name, font, ink);
                    u.write_right((x + width - margin, y), number, font, Ink::Normal);
                }
            }
            Chart::Results(mode, results) => {
                // As many as there is room for.
                let shown = results.len().min((width as usize + 1) / LEAST_STEP);
                let shown = &results[results.len() - shown..];
                let (title, about) = about_results(*mode, shown);
                u.write_centered((x, y), width, &title, font, Ink::Muted);
                let floor = end - self.below_title.max(font.margin());
                if shown.is_empty() {
                    let middle = (below + floor - font.height()) / 4 * 2;
                    u.write_centered((x, middle), width, &about, font, Ink::Muted);
                } else {
                    u.write_centered((x, end), width, &about, font, Ink::Muted);
                    draw_results(u, (x, below), (width, floor - below), *mode, shown);
                }
            }
        }
    }
}

/// Draws results side by side, the newest one on the right. The higher a column is, the better.
fn draw_results(
    u: &mut dyn Surface,
    (x, y): (i32, i32),
    (width, height): (i32, i32),
    mode: GameMode,
    results: &[u32],
) {
    let count = results.len() as i32;
    let step = ((width + 1) / count).clamp(LEAST_STEP as i32, 3 * LEAST_STEP as i32);
    let gap = (step / 3).max(1);
    let left = x + (width - step * count + gap) / 2;
    let columns = (left..).step_by(step as usize);
    if mode == GameMode::Versus {
        // What has been won is above the middle, and what has been lost is below it.
        let (middle, height) = (y + height / 2, (height / 3).max(2));
        for (x, won) in columns.zip(results) {
            let (y, ink) = match won {
                0 => (middle, Ink::Quiet),
                _ => (middle - height, Ink::Accent),
            };
            u.bar((x, y), (step - gap, height), ink);
        }
        return;
    }
    for (x, part) in columns.zip(compared(mode, results)) {
        let length = ((part * height as f32).round() as i32).max(1);
        // Zen is not about being good.
        let ink = if part == 1.0 && mode != GameMode::Zen {
            Ink::Accent
        } else {
            Ink::Quiet
        };
        u.bar((x, y + height - length), (step - gap, length), ink);
    }
}

/// How a window is divided: where the page begins, and what is there. The fewer parts it has, the
/// better, unless that takes smaller letters.
fn divide(size: (i32, i32)) -> Option<(Sheet, i32, Way)> {
    const GRIDS: [(i32, i32); 5] = [(4, 1), (2, 2), (2, 1), (1, 2), (1, 1)];
    let sheets = Sheet::all(size, [&Note::default(), &Note::default()]);
    let kinds = [Font::Small, Font::Plain].into_iter();
    // A page that is not quite in the middle is still better than another font.
    let kinds = kinds.flat_map(|font| [false, true].map(|may_be_higher| (font, may_be_higher)));
    let kinds = kinds.flat_map(|kind| GRIDS.map(|grid| (kind, grid)));
    let ways = kinds.flat_map(|((font, may_be_higher), grid)| {
        let sheets = sheets.iter().filter(move |sheet| sheet.font == font);
        sheets.flat_map(move |sheet| {
            let ways = Way::all(size.0, font, grid);
            ways.map(move |way| (sheet, way.top(sheet, size, may_be_higher), way))
        })
    });
    let (sheet, (y, _), way) = first_or_last(ways, |(_, (_, has_room), _)| *has_room)?;
    Some((sheet.clone(), y, way))
}

/// How many parts the page has in a window with these columns and rows.
pub fn parts((width, height): (usize, usize)) -> usize {
    divide((width as i32, 2 * height as i32)).map_or(1, |(_, _, way)| way.parts())
}

pub fn draw(u: &mut dyn Surface, about: &Overview, menu: Menu) {
    if let Some((sheet, y, way)) = divide(u.size()) {
        way.draw(u, (&sheet, y), about, menu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pages::tests::{Area, Sketch, Thing};
    use crate::render::tests::{statistics, statistics_page};
    use crate::render::{Screen, Slide};
    use crate::storage::Statistics;

    const SIZES: [(usize, usize); 8] = [
        (34, 23),
        (80, 24),
        (84, 63),
        (120, 30),
        (125, 31),
        (125, 63),
        (200, 56),
        (251, 63),
    ];

    /// All parts of the page about a mode, or about all of them.
    fn parts_about(
        statistics: &Statistics,
        mode: Option<GameMode>,
        size: (usize, usize),
    ) -> Vec<Sketch> {
        let page = statistics_page();
        let sketch = |part| {
            let about = Overview {
                slide: Slide {
                    mode,
                    arrival: None,
                },
                home: GameMode::Marathon,
                statistics,
            };
            Sketch::of(&Screen::Statistics(about, page.at(part)), size)
        };
        (0..parts(size)).map(sketch).collect()
    }

    /// Whether this name is on one of them, with this number on its right.
    fn tells(pages: &[Sketch], name: &str, number: &str) -> bool {
        pages.iter().any(|page| {
            let texts = page.texts();
            let mut places = texts.iter().filter(|(text, _)| *text == name);
            places.any(|(_, place)| {
                let is_beside = |other: &Area| other.y == place.y && other.x.start >= place.x.end;
                let mut others = texts.iter().filter(|(_, other)| is_beside(other));
                others.next().is_some_and(|(text, _)| *text == number)
            })
        })
    }

    #[test]
    fn everything_can_be_read_in_every_window() {
        let statistics = statistics();
        let chains = [("B2B", "4,567"), ("Best B2B", "23"), ("Best combo", "18")];
        let clears = [
            ("Single", "34,567"),
            ("Double", "12,345"),
            ("Triple", "2,345"),
            ("Tetris", "9,876"),
        ];
        let special = [
            ("All clear", "123"),
            ("Mini", "363"),
            ("No lines", "56"),
            ("Single", "1,234"),
            ("Double", "789"),
            ("Triple", "124"),
        ];
        for size in SIZES {
            for mode in GameMode::ALL {
                let pages = parts_about(&statistics, Some(mode), size);
                let games = if mode == GameMode::Versus {
                    "in 1,234 matches"
                } else {
                    "in 1,234 games"
                };
                for page in &pages {
                    let is_there = page.shows("99h 0m") && page.shows(games);
                    assert!(is_there, "{mode:?} in {size:?}");
                }
                let first: &[_] = match mode {
                    GameMode::Versus => &[("Won", "567"), ("Lines sent", "98,765")],
                    GameMode::Challenge => &[("Bots beaten", "567"), ("Lines sent", "98,765")],
                    _ => &[("Lines", "123,456"), ("Pieces", "319,746")],
                };
                let mut lines = [first, &clears].concat();
                if mode == GameMode::Classic {
                    // How many of 105,796 lines have gone with it.
                    lines.push(("Tetris", "37%"));
                } else {
                    lines.extend(chains.iter().chain(&special));
                }
                for (name, number) in lines {
                    assert!(
                        tells(&pages, name, number),
                        "{name} {number}: {mode:?} in {size:?}"
                    );
                }
            }
            // Whoever has only played Zen has not played any other mode.
            let zen = serde_json::from_str(r#"{"modes": {"zen": {"games": 1}}}"#).unwrap();
            for (statistics, mode) in [(Statistics::default(), None), (zen, Some(GameMode::Ultra))]
            {
                let pages = parts_about(&statistics, mode, size);
                assert!(pages.iter().all(|page| page.shows(NOTHING)), "in {size:?}");
            }
        }
    }

    #[test]
    fn long_names_make_room_for_their_numbers() {
        let pages = parts_about(&statistics(), Some(GameMode::Versus), (116, 31));
        assert!(tells(&pages, "sent", "98,765"));
    }

    #[test]
    fn what_a_window_has_no_room_for_is_on_other_parts() {
        let statistics = statistics();
        for (size, count) in SIZES.into_iter().zip([2, 1, 4, 4, 4, 2, 1, 1]) {
            let pages = parts_about(&statistics, Some(GameMode::Marathon), size);
            assert_eq!(pages.len(), count, "in {size:?}");
            for page in &pages {
                // There is a sign for that.
                let has_sign = page.shows("▾") || page.shows("↓");
                assert_eq!(has_sign, count > 1, "in {size:?}");
            }
        }
    }

    /// Nothing moves when the player turns to another mode.
    #[test]
    fn everything_stays_at_its_place() {
        let statistics = statistics();
        for size in SIZES {
            let places = SUMMARIES.map(|mode| {
                let pages = parts_about(&statistics, mode, size);
                let place = |name: &str| {
                    let mut pages = pages.iter().filter(|page| page.shows(name));
                    pages.next().map(|page| page.place_of(name).clone())
                };
                // There is no such thing in Classic.
                let combo = place("Best combo");
                assert_eq!(combo.is_none(), mode == Some(GameMode::Classic));
                (place("Overall"), place("Clears"), combo)
            });
            for (overall, clears, combo) in &places {
                assert_eq!((overall, clears), (&places[0].0, &places[0].1));
                assert!(combo.is_none() || *combo == places[0].2, "in {size:?}");
            }
        }
    }

    /// Even if there are two rows of charts beside everything else.
    #[test]
    fn there_is_air_at_the_edges_of_a_large_window() {
        for size in [(200, 60), (240, 67)] {
            let pages = parts_about(&statistics(), None, size);
            let areas = pages[0].things.iter().map(|(_, area)| &area.y);
            let window = 2 * size.1 as i32;
            let air = areas.map(|y| y.start.min(window - y.end)).min();
            assert!(air >= Some(8), "{air:?} in {size:?}");
        }
    }

    #[test]
    fn only_the_best_of_the_last_results_stands_out() {
        for (mode, best) in [(GameMode::Marathon, 251_060), (GameMode::Sprint, 98_200)] {
            let pages = parts_about(&statistics(), Some(mode), (251, 63));
            let columns = pages[0]
                .things
                .iter()
                .filter_map(|(thing, area)| match thing {
                    Thing::Bar(ink) => Some((*ink, area.y.end - area.y.start)),
                    _ => None,
                });
            let columns: Vec<_> = columns.collect();
            let highest = columns.iter().map(|(_, height)| *height).max();
            // The same three results come again and again, and there is room for some of the last ones.
            let results = [120_480, 98_200, 251_060].repeat(10);
            assert!((10..20).contains(&columns.len()));
            let results = &results[results.len() - columns.len()..];
            for ((ink, height), result) in columns.into_iter().zip(results) {
                assert_eq!(ink == Ink::Accent, *result == best, "{mode:?}");
                assert_eq!(Some(height) == highest, *result == best, "{mode:?}");
            }
        }
    }

    #[test]
    fn the_modes_that_have_taken_the_most_time_come_first() {
        let played = r#"{"modes": {"marathon": {"games": 1, "time": 1}, "sprint": {"time": 4},
            "ultra": {"time": 2}, "endless": {"time": 3}, "zen": {"time": 10}}}"#;
        let pages = parts_about(&serde_json::from_str(played).unwrap(), None, (251, 63));
        // There is room for five of them.
        let names = ["Zen", "Sprint", "Endless", "Ultra", "Marathon"];
        let rows = names.map(|name| pages[0].place_of(name).y.start);
        assert!(rows.is_sorted(), "{rows:?}");
        // The bars behind them are as long as those times. The first one ends behind the number.
        let bars = pages[0].things.iter();
        let bars = bars.filter(|(thing, _)| *thing == Thing::Share);
        let bars: Vec<_> = bars.map(|(_, area)| &area.x).collect();
        let bars = &bars[bars.len() - names.len()..];
        let parts = bars.iter().map(|bar| 10 * bar.len() / bars[0].len());
        assert_eq!(parts.collect::<Vec<_>>(), [10, 4, 3, 2, 1]);
        assert!(bars[0].end > pages[0].place_of("50%").x.end);
    }

    #[test]
    fn modes_without_a_place_are_taken_together() {
        let pages = parts_about(&statistics(), None, (251, 63));
        assert!(pages[0].shows("Marathon"));
        // Four of eight that have taken equally long.
        assert!(tells(&pages, "Others", "50%"));
        assert!(pages[0].shows("in 9,872 games since Dec 2026"));
    }
}
