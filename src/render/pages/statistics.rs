//! What the player has done so far. How long that has taken stands above a few other numbers, and
//! beside them are charts if there is enough room.

use std::cmp::Reverse;
use std::time::Duration;

use super::menu::Note;
use super::{Sheet, first_or_last, slider};
use crate::game::GameMode;
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Menu, Overview, text};
use crate::storage::{SUMMARIES, Statistics, Summary, is_ranked_by_time};

/// What there is to read instead of all that.
const NOTHING: &str = "No games yet";
/// How many numbers there are below the time, and how many bars in a chart.
const NUMBERS: usize = 4;
const BARS: usize = 5;
/// From one result to the next, if there are many of them.
const LEAST_STEP: usize = 3;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Everything that there is to say about some games.
struct Report {
    time: String,
    /// How many games there were in that time.
    games: String,
    /// Other numbers, and what they are.
    numbers: [(&'static str, String); NUMBERS],
    /// The one that matters more comes first.
    charts: [Chart; 2],
}

enum Chart {
    /// A title and what is below it: names, how long their bars are, from 0 to 1, and numbers.
    Bars(&'static str, Vec<(&'static str, f32, String)>),
    /// The results of the last games in a mode.
    Results(GameMode, Vec<u32>),
}

impl Report {
    fn of(statistics: &Statistics, mode: Option<GameMode>) -> Self {
        let summary = statistics.of(mode);
        let noun = if mode == Some(GameMode::Versus) {
            "match"
        } else {
            "game"
        };
        let results = match mode {
            Some(mode) => Chart::Results(mode, summary.results.clone()),
            None => time_per_mode(statistics),
        };
        Self {
            time: text::duration(Duration::from_millis(summary.time)),
            games: format!("in {}", text::count(summary.games, noun)),
            numbers: numbers(statistics, mode, &summary),
            charts: [results, clears(mode, &summary)],
        }
    }
}

fn percent(part: f64) -> String {
    format!("{:.0}%", 100.0 * part)
}

/// Those that tell most about a mode.
fn numbers(
    statistics: &Statistics,
    mode: Option<GameMode>,
    summary: &Summary,
) -> [(&'static str, String); NUMBERS] {
    let tally = &summary.tally;
    let lines = ("Lines", text::grouped(summary.lines));
    let wins = text::grouped(summary.wins);
    let sent = ("Lines sent", text::grouped(tally.sent));
    let [first, last] = match mode {
        None => {
            let month = |(year, month): (&str, usize)| {
                let name = MONTHS.get(month.wrapping_sub(1));
                format!("{} {year}", name.unwrap_or(&""))
            };
            let since = statistics.since().map(month);
            [lines, ("Since", since.unwrap_or_default())]
        }
        Some(GameMode::Versus) => [("Won", wins), sent],
        Some(GameMode::Challenge) => [("Bots beaten", wins), sent],
        Some(GameMode::Classic) => {
            let part = f64::from(4 * tally.clears[3]) / f64::from(summary.lines.max(1));
            [lines, ("Tetris rate", percent(part))]
        }
        Some(GameMode::Zen) => [lines, ("All clears", text::grouped(tally.all_clears))],
        Some(_) => [lines, ("Best combo", text::grouped(tally.longest_combo))],
    };
    let pieces = ("Pieces", text::grouped(tally.total_pieces()));
    let speed = ("Pieces/s", format!("{:.2}", summary.speed()));
    [first, pieces, speed, last]
}

/// Bars that are as long as their amounts, compared to the longest of them.
fn bars(
    rows: impl Iterator<Item = (&'static str, u64, String)>,
) -> Vec<(&'static str, f32, String)> {
    let rows: Vec<_> = rows.collect();
    let most = rows.iter().map(|(_, amount, _)| *amount).max();
    let most = most.unwrap_or(0).max(1) as f32;
    let rows = rows.into_iter();
    rows.map(|(name, amount, text)| (name, amount as f32 / most, text))
        .collect()
}

/// How often how many lines went at once.
fn clears(mode: Option<GameMode>, summary: &Summary) -> Chart {
    let tally = &summary.tally;
    let clears = (1..).zip(tally.clears);
    let mut rows: Vec<_> = clears.map(|(lines, n)| (text::clear(lines), n)).collect();
    // There it is a piece like any other.
    if mode != Some(GameMode::Classic) {
        rows.push(("T-spin", tally.t_spin_clears()));
    }
    let rows = rows.into_iter();
    let rows = rows.map(|(name, n)| (name, u64::from(n), text::grouped(n)));
    Chart::Bars("Clears", bars(rows))
}

/// What the player likes most. If there are too many modes for that, the last ones are taken together.
fn time_per_mode(statistics: &Statistics) -> Chart {
    let times = GameMode::ALL.map(|mode| (text::mode(mode), statistics.of(Some(mode)).time));
    let mut times: Vec<_> = times.into_iter().filter(|(_, time)| *time > 0).collect();
    times.sort_by_key(|(_, time)| Reverse(*time));
    let all: u64 = times.iter().map(|(_, time)| time).sum();
    if times.len() > BARS {
        let others = times.split_off(BARS - 1);
        times.push(("Others", others.iter().map(|(_, time)| time).sum()));
    }
    let rows = times.into_iter().map(|(name, time)| {
        let part = time as f64 / all as f64;
        (name, time, percent(part))
    });
    Chart::Bars("Time per mode", bars(rows))
}

/// How all that is set.
#[derive(Clone, Copy)]
struct Way {
    font: Font,
    /// What the time is written in.
    large: Font,
    /// How many charts there are, how wide they are, and how far they are from the numbers.
    charts: i32,
    width: i32,
    gap: i32,
    /// How far the other numbers are from the time if they are beside it, and not below it.
    beside: Option<i32>,
    /// From one of them to the next, and from one bar of a chart to the next.
    pitches: [i32; 2],
    /// From the name of the mode to what is below it.
    distance: i32,
}

impl Way {
    /// The ways to do that in letters of this kind, the most beautiful one first, for each number of
    /// charts.
    fn all(width: i32, font: Font) -> [Vec<Self>; 3] {
        let (large, sizes): (_, &[([i32; 2], i32)]) = match font {
            Font::Plain => (
                Font::Small,
                &[([4, 4], 4), ([2, 4], 4), ([2, 2], 4), ([2, 2], 2)],
            ),
            _ => (
                Font::Large,
                &[
                    ([12, 14], 16),
                    ([10, 12], 14),
                    ([10, 12], 8),
                    ([9, 12], 8),
                    ([8, 10], 6),
                    ([8, 10], 4),
                ],
            ),
        };
        let with = |charts: i32| {
            let ways = sizes.iter().map(move |&(pitches, distance)| Self {
                font,
                large,
                charts,
                width: 0,
                gap: 0,
                beside: None,
                pitches,
                distance,
            });
            ways.filter_map(move |way| way.widened(width))
        };
        // In low windows, there is only room for the numbers beside the time.
        let flat = |way: Self| {
            let free = width - 2 * way.column();
            let beside = Some((free / 3).clamp(way.near(), 4 * way.near()));
            Self { beside, ..way }
        };
        let numbers = with(0).chain(with(0).map(flat));
        [with(2).collect(), with(1).collect(), numbers.collect()]
    }

    /// Makes the charts as wide as they can be in a window with so many columns, if that is enough.
    fn widened(self, width: i32) -> Option<Self> {
        let [least, most, far] = match self.font {
            Font::Plain => [28, 40, 8],
            _ => [47, 71, 20],
        };
        if self.charts == 0 {
            return Some(self);
        }
        // With some air at the edges of the window.
        let free = width - 2 * (width / 25).min(10) - self.column();
        let width = (free / self.charts - self.near()).min(most);
        let gap = (free / self.charts - width).min(far);
        (width >= least).then_some(Self { width, gap, ..self })
    }

    /// How many columns the time and the numbers take, whatever they are.
    fn column(&self) -> i32 {
        if self.font == Font::Plain { 24 } else { 56 }
    }

    /// The least columns between two parts of the page.
    fn near(&self) -> i32 {
        if self.font == Font::Plain { 3 } else { 6 }
    }

    fn numbers_width(&self) -> i32 {
        let beside = self.beside.map_or(0, |gap| gap + self.column());
        self.column() + beside
    }

    fn whole_width(&self) -> i32 {
        self.numbers_width() + self.charts * (self.gap + self.width)
    }

    /// From the time to the number of games.
    fn below_time(&self) -> i32 {
        if self.font == Font::Plain { 2 } else { 4 }
    }

    /// Both of them.
    fn time_height(&self) -> i32 {
        self.large.height() + self.below_time() + self.font.height()
    }

    /// From there to the other numbers, which belong together.
    fn below_games(&self) -> i32 {
        let [pitch, _] = self.pitches;
        let air = pitch - self.font.height();
        (3 * air).clamp(self.font.height(), pitch)
    }

    fn numbers_height(&self) -> i32 {
        let [pitch, _] = self.pitches;
        let others = (NUMBERS as i32 - 1) * pitch + self.font.height();
        match self.beside {
            Some(_) => others.max(self.time_height()),
            None => self.time_height() + self.below_games() + others,
        }
    }

    /// From the title of a chart to what is below it.
    fn below_title(&self) -> i32 {
        if self.font == Font::Plain { 2 } else { 6 }
    }

    fn chart_height(&self) -> i32 {
        let [_, pitch] = self.pitches;
        let bars = (BARS as i32 - 1) * pitch + self.font.height();
        self.font.height() + self.below_title() + bars
    }

    fn body_height(&self) -> i32 {
        let chart = self.chart_height() * self.charts.min(1);
        self.numbers_height().max(chart)
    }

    /// With the name of the mode.
    fn height(&self) -> i32 {
        self.font.height() + self.distance + self.body_height()
    }

    /// `y` is where the name of the mode is.
    fn draw(&self, u: &mut dyn Surface, y: i32, report: &Report) {
        let y = y + self.font.height() + self.distance;
        let middle = |height: i32| y + (self.body_height() - height) / 4 * 2;
        let left = (u.size().0 - self.whole_width()) / 2;
        let [first, second] = &report.charts;
        // One chart is on the right, and another one on the other side.
        let numbers_at = left + (self.charts - 1).max(0) * (self.width + self.gap);
        self.draw_numbers(u, (numbers_at, middle(self.numbers_height())), report);
        let right = numbers_at + self.numbers_width() + self.gap;
        let charts = [(first, right), (second, left)].into_iter();
        for (chart, x) in charts.take(self.charts as usize) {
            self.draw_chart(u, (x, middle(self.chart_height())), chart);
        }
    }

    fn draw_numbers(&self, u: &mut dyn Surface, (x, y): (i32, i32), report: &Report) {
        let (font, width) = (self.font, self.column());
        let below = self.time_height() + self.below_games();
        let (time_at, (left, top)) = match self.beside {
            Some(gap) => {
                let spare = self.numbers_height() - self.time_height();
                (y + spare / 4 * 2, (x + width + gap, y))
            }
            None => (y, (x, y + below)),
        };
        u.write_centered((x, time_at), width, &report.time, self.large, Ink::Normal);
        let games_at = time_at + self.large.height() + self.below_time();
        u.write_centered((x, games_at), width, &report.games, font, Ink::Muted);
        let [pitch, _] = self.pitches;
        for (y, (name, number)) in (top..).step_by(pitch as usize).zip(&report.numbers) {
            u.write((left, y), name, font, Ink::Muted);
            u.write_right((left + width, y), number, font, Ink::Normal);
        }
    }

    fn draw_chart(&self, u: &mut dyn Surface, (x, y): (i32, i32), chart: &Chart) {
        let (font, width) = (self.font, self.width);
        let below = y + font.height() + self.below_title();
        match chart {
            Chart::Bars(title, bars) => {
                u.write_centered((x, y), width, title, font, Ink::Muted);
                let [_, pitch] = self.pitches;
                let margin = if font == Font::Plain { 1 } else { 3 };
                for (y, (name, part, number)) in (below..).step_by(pitch as usize).zip(bars) {
                    let length = (part * width as f32).ceil() as i32;
                    u.share((x, y), (length, pitch), font);
                    u.write((x + margin, y), name, font, Ink::Normal);
                    u.write_right((x + width - margin, y), number, font, Ink::Normal);
                }
            }
            Chart::Results(mode, results) => {
                // As many as there is room for.
                let shown = results.len().min((width as usize + 1) / LEAST_STEP);
                let shown = &results[results.len() - shown..];
                let (title, about) = about_results(*mode, shown);
                u.write_centered((x, y), width, &title, font, Ink::Muted);
                let end = y + self.chart_height() - font.height();
                let floor = end - self.below_title();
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

/// What to write above the last results, and below them.
fn about_results(mode: GameMode, results: &[u32]) -> (String, String) {
    let count = results.len() as u32;
    let sum: u64 = results.iter().map(|result| u64::from(*result)).sum();
    let Some(average) = sum.checked_div(count.into()) else {
        return ("Last games".to_string(), "No results yet".to_string());
    };
    let average = average as u32;
    match mode {
        GameMode::Versus => (last(count, "match"), format!("Won {sum}")),
        GameMode::Zen => (
            "Lines per game".to_string(),
            format!("Average {}", text::grouped(average)),
        ),
        _ => (
            last(count, "game"),
            format!("Average {}", text::value(average, mode)),
        ),
    }
}

fn last(count: u32, noun: &str) -> String {
    match count {
        1 => format!("Last {noun}"),
        _ => format!("Last {}", text::count(count, noun)),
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
    let columns = (left..).step_by(step as usize).zip(results);
    if mode == GameMode::Versus {
        // What has been won is above the middle, and what has been lost is below it.
        let (middle, height) = (y + height / 2, (height / 3).max(2));
        for (x, won) in columns {
            let (y, ink) = match won {
                0 => (middle, Ink::Quiet),
                _ => (middle - height, Ink::Accent),
            };
            u.bar((x, y), (step - gap, height), ink);
        }
        return;
    }
    let is_time = is_ranked_by_time(mode);
    let [least, most] = [results.iter().min(), results.iter().max()].map(|n| n.map_or(0, |n| *n));
    let best = if is_time { least } else { most };
    for (x, &result) in columns {
        // Half the time is twice as good.
        let [part, whole] = if is_time {
            [best, result]
        } else {
            [result, best]
        };
        let part = part as f32 / whole.max(1) as f32;
        let length = ((part * height as f32).round() as i32).max(1);
        // Zen is not about being good.
        let ink = if result == best && mode != GameMode::Zen {
            Ink::Accent
        } else {
            Ink::Quiet
        };
        u.bar((x, y + height - length), (step - gap, length), ink);
    }
}

pub fn draw(u: &mut dyn Surface, about: &Overview, menu: Menu) {
    let size = u.size();
    let sheets = Sheet::all(size, [&Note::default(), &Note::default()]);
    let [two, one, none] = Way::all(size.0, Font::Small);
    let plain = Way::all(size.0, Font::Plain).concat();
    // Charts need some air above and below them. Before there are smaller letters, nothing is said
    // about the keys.
    let groups = [
        (Font::Small, 4.., two),
        (Font::Small, 4.., one),
        (Font::Small, 0.., none),
        (Font::Plain, 0.., plain),
    ];
    let ways = groups.into_iter().flat_map(|(font, margins, ways)| {
        let sheets = sheets.iter();
        let sheets =
            sheets.filter(move |sheet| sheet.font == font && margins.contains(&sheet.margin));
        sheets.flat_map(move |sheet| ways.clone().into_iter().map(move |way| (sheet, way)))
    });
    let fits = |(sheet, way): &(&Sheet, Way)| {
        way.whole_width() <= size.0 - 4 && sheet.place.has_room_for(way.height())
    };
    let Some((sheet, way)) = first_or_last(ways, fits) else {
        return;
    };
    sheet.draw(u, menu);
    let y = sheet.place.middle(way.height());
    slider::draw(u, y, &SUMMARIES, about.slide, sheet.font, Ink::Accent);
    let mode = about.slide.mode;
    if about.statistics.of(mode).games == 0 {
        let y = y + (way.height() + sheet.font.height()) / 4 * 2;
        u.write_centered((0, y), size.0, NOTHING, sheet.font, Ink::Muted);
        return;
    }
    way.draw(u, y, &Report::of(about.statistics, mode));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::pages::tests::{Sketch, Thing};
    use crate::render::tests::statistics;
    use crate::render::{Panel, Screen, Slide};

    /// The page about a mode, or about all of them.
    fn page_about(statistics: &Statistics, mode: Option<GameMode>, size: (usize, usize)) -> Sketch {
        let page = Panel::new("STATS");
        let about = Overview {
            slide: Slide {
                mode,
                arrival: None,
            },
            home: GameMode::Marathon,
            statistics,
        };
        Sketch::of(&Screen::Statistics(about, page.at(())), size)
    }

    #[test]
    fn the_numbers_are_there_in_every_window() {
        let statistics = statistics();
        for size in [
            (34, 23),
            (80, 24),
            (84, 63),
            (125, 31),
            (125, 63),
            (251, 63),
        ] {
            for (mode, time, games) in [
                (None, "792h", "in 9,872 games"),
                (Some(GameMode::Marathon), "99h 0m", "in 1,234 games"),
                (Some(GameMode::Versus), "99h 0m", "in 1,234 matches"),
            ] {
                let page = page_about(&statistics, mode, size);
                assert!(
                    page.shows(time) && page.shows(games),
                    "{mode:?} in {size:?}"
                );
                let first = match mode {
                    None => ("Lines", "987,648"),
                    Some(GameMode::Versus) => ("Won", "567"),
                    Some(_) => ("Lines", "123,456"),
                };
                assert_eq!(page.value_of(first.0), Some(first.1), "in {size:?}");
                assert_eq!(page.value_of("Pieces/s"), Some("0.90"), "in {size:?}");
            }
            let page = page_about(&Statistics::default(), None, size);
            assert!(page.shows(NOTHING), "in {size:?}");
        }
    }

    /// Nothing moves when the player turns to another mode.
    #[test]
    fn everything_stays_at_its_place() {
        let statistics = statistics();
        for size in [(34, 23), (80, 24), (125, 63), (251, 63)] {
            let places = SUMMARIES.map(|mode| {
                let page = page_about(&statistics, mode, size);
                page.place_of("Pieces").clone()
            });
            assert!(
                places.iter().all(|place| *place == places[0]),
                "in {size:?}"
            );
        }
    }

    #[test]
    fn only_the_best_of_the_last_results_stands_out() {
        for (mode, best) in [(GameMode::Marathon, 251_060), (GameMode::Sprint, 98_200)] {
            let page = page_about(&statistics(), Some(mode), (251, 63));
            let columns = page.things.iter().filter_map(|(thing, area)| match thing {
                Thing::Bar(ink) => Some((*ink, area.y.end - area.y.start)),
                _ => None,
            });
            let columns: Vec<_> = columns.collect();
            let highest = columns.iter().map(|(_, height)| *height).max();
            // The same three results come again and again, and there is room for 24 of them.
            let results = [120_480, 98_200, 251_060].repeat(8);
            assert_eq!(columns.len(), results.len());
            for ((ink, height), result) in columns.into_iter().zip(results) {
                assert_eq!(ink == Ink::Accent, result == best, "{mode:?}");
                assert_eq!(Some(height) == highest, result == best, "{mode:?}");
            }
        }
    }

    #[test]
    fn modes_without_a_place_are_taken_together() {
        let page = page_about(&statistics(), None, (251, 63));
        assert!(page.shows("Others") && page.shows("Marathon"));
        // Four of eight that have taken equally long.
        assert_eq!(page.value_of("Others"), Some("50%"));
    }
}
