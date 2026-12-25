//! What there is to say about the games that somebody has played.

use std::cmp::Reverse;
use std::time::Duration;

use crate::game::GameMode;
use crate::render::text;
use crate::storage::{Statistics, is_ranked_by_time};

/// How many lines a chart has at most.
pub const LINES: usize = 5;
/// Everything apart from the headline.
pub const CHARTS: usize = 4;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub struct Report {
    pub time: String,
    /// How many games there were in that time, in more words and in fewer.
    pub games: [String; 2],
    pub charts: [Chart; CHARTS],
}

pub enum Chart {
    /// A title and what is below it.
    Lines(&'static str, Vec<Line>),
    /// The results of the last games in a mode.
    Results(GameMode, Vec<u32>),
}

/// A name and a number. Behind them can be a bar that is so long, from 0 to 1.
pub type Line = (&'static str, Option<f32>, String);

impl Report {
    /// Of the games in a mode, or in all of them.
    pub fn of(statistics: &Statistics, mode: Option<GameMode>) -> Self {
        let summary = statistics.of(mode);
        let tally = &summary.tally;
        let noun = if mode == Some(GameMode::Versus) {
            "match"
        } else {
            "game"
        };
        let games = format!("in {}", text::count(summary.games, noun));
        let since = statistics.since().filter(|_| mode.is_none());
        let more = since.map(|(year, month)| {
            let month = MONTHS.get(month.wrapping_sub(1)).unwrap_or(&"");
            format!("{games} since {month} {year}")
        });

        let sent = ("Lines sent", tally.sent);
        let mut numbers = match mode {
            Some(GameMode::Versus) => vec![("Won", summary.wins), sent],
            Some(GameMode::Challenge) => vec![("Bots beaten", summary.wins), sent],
            _ => vec![("Lines", summary.lines), ("Pieces", tally.total_pieces())],
        };
        let mut clears: Vec<_> = (1..).map(text::clear).zip(tally.clears).collect();
        let special = if mode == Some(GameMode::Classic) {
            // There is nothing else in its rules. What counts is how many lines go with a Tetris.
            let lines = (1..).zip(&clears);
            let lines = lines.map(|(lines, &(name, n))| (name, lines * u64::from(n)));
            shares("Share of lines", lines.collect())
        } else {
            numbers.push(("B2B", tally.back_to_backs));
            numbers.push(("Best B2B", tally.longest_back_to_back));
            numbers.push(("Best combo", tally.longest_combo));
            clears.push(("All clear", tally.all_clears));
            let [none, single, double, triple] = tally.t_spins;
            let t_spins = [
                ("Mini", tally.total_mini_t_spins()),
                ("No lines", none),
                ("Single", single),
                ("Double", double),
                ("Triple", triple),
            ];
            amounts("T-spins", &t_spins)
        };
        let numbers = numbers.into_iter();
        let numbers = numbers.map(|(name, number)| (name, None, text::grouped(number)));
        let last = match mode {
            Some(mode) => Chart::Results(mode, summary.results),
            None => shares("Time per mode", time_per_mode(statistics)),
        };
        Self {
            time: text::duration(Duration::from_millis(summary.time)),
            games: [more.unwrap_or_else(|| games.clone()), games],
            charts: [
                Chart::Lines("Overall", numbers.collect()),
                amounts("Clears", &clears),
                special,
                last,
            ],
        }
    }
}

/// What the player likes most. If there are too many modes for that, the last ones are taken together.
fn time_per_mode(statistics: &Statistics) -> Vec<(&'static str, u64)> {
    let times = GameMode::ALL.map(|mode| (text::mode(mode), statistics.of(Some(mode)).time));
    let mut times: Vec<_> = times.into_iter().filter(|(_, time)| *time > 0).collect();
    times.sort_by_key(|(_, time)| Reverse(*time));
    if times.len() > LINES {
        let others = times.split_off(LINES - 1);
        times.push(("Others", others.iter().map(|(_, time)| time).sum()));
    }
    times
}

fn amounts(title: &'static str, lines: &[(&'static str, u32)]) -> Chart {
    let lines = lines.iter();
    let lines = lines.map(|&(name, amount)| (name, amount.into(), text::grouped(amount)));
    bars(title, lines.collect())
}

/// How much of all of them together each amount is.
fn shares(title: &'static str, lines: Vec<(&'static str, u64)>) -> Chart {
    let all: u64 = lines.iter().map(|(_, amount)| amount).sum();
    let lines = lines.into_iter().map(|(name, amount)| {
        let share = 100.0 * amount as f64 / all.max(1) as f64;
        (name, amount, format!("{share:.0}%"))
    });
    bars(title, lines.collect())
}

/// Every bar is as long as its amount is, compared to the largest one.
fn bars(title: &'static str, lines: Vec<(&'static str, u64, String)>) -> Chart {
    let most = lines.iter().map(|(_, amount, _)| *amount).max();
    let most = most.unwrap_or(0).max(1) as f32;
    let lines = lines.into_iter();
    let lines = lines.map(|(name, amount, number)| (name, Some(amount as f32 / most), number));
    Chart::Lines(title, lines.collect())
}

/// What to write above the last results, and below them. Not every game has one that can be compared.
pub fn about_results(mode: GameMode, results: &[u32]) -> (String, String) {
    let count = results.len() as u32;
    let sum: u64 = results.iter().map(|result| u64::from(*result)).sum();
    let Some(average) = sum.checked_div(count.into()) else {
        return ("Last results".to_string(), "None yet".to_string());
    };
    let average = average as u32;
    let (noun, about) = match mode {
        GameMode::Versus => ("result", format!("Won {sum}")),
        GameMode::Zen => ("game", format!("{} each", text::count(average, "line"))),
        _ => ("result", format!("Average {}", text::value(average, mode))),
    };
    let title = match count {
        1 => format!("Last {noun}"),
        _ => format!("Last {}", text::count(count, noun)),
    };
    (title, about)
}

/// How good each result is, compared to the best one, which is 1.
pub fn compared(mode: GameMode, results: &[u32]) -> Vec<f32> {
    let is_time = is_ranked_by_time(mode);
    let best = if is_time {
        results.iter().min()
    } else {
        results.iter().max()
    };
    let best = best.map_or(0, |best| *best);
    let parts = results.iter().map(|&result| {
        // Half the time is twice as good.
        let [part, whole] = if is_time {
            [best, result]
        } else {
            [result, best]
        };
        part as f32 / whole.max(1) as f32
    });
    parts.collect()
}
