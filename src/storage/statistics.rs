//! What the player has done since the game began to keep count of it.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use super::date::timestamp;
use super::per_mode::PerMode;
use crate::game::{Game, GameMode, Tally};

/// How many results are kept for each mode.
const MAX_RESULTS: usize = 30;
/// What there is a summary of: all modes together, and each of them.
pub const SUMMARIES: [Option<GameMode>; GameMode::ALL.len() + 1] = {
    let mut all = [None; GameMode::ALL.len() + 1];
    let mut i = 0;
    while i < GameMode::ALL.len() {
        all[i + 1] = Some(GameMode::ALL[i]);
        i += 1;
    }
    all
};

/// The sum of some games.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Summary {
    pub games: u32,
    /// Matches that the player has won, or bots that they have beaten.
    pub wins: u32,
    /// Play time in milliseconds.
    pub time: u64,
    pub lines: u32,
    pub tally: Tally,
    /// The last results that can be compared to each other, the newest one at the end. Each of them is
    /// what a leaderboard would go by, or whether a match was won.
    pub results: Vec<u32>,
}

impl Summary {
    /// Of a single game, and of the result that it has led to, if any.
    fn of(game: &Game, result: Option<u32>) -> Self {
        let wins = match game.mode {
            GameMode::Versus => result.unwrap_or(0),
            // Each of them has raised the level by one.
            GameMode::Challenge => game.level.saturating_sub(game.settings.level),
            _ => 0,
        };
        Self {
            games: 1,
            wins,
            time: game.elapsed().as_millis() as u64,
            lines: game.lines,
            tally: *game.tally(),
            results: result.into_iter().collect(),
        }
    }

    /// Takes in other games, which came later.
    fn add(&mut self, other: &Self) {
        self.games = self.games.saturating_add(other.games);
        self.wins = self.wins.saturating_add(other.wins);
        self.time = self.time.saturating_add(other.time);
        self.lines = self.lines.saturating_add(other.lines);
        self.tally.add(&other.tally);
        self.results.extend(&other.results);
        let old = self.results.len().saturating_sub(MAX_RESULTS);
        self.results.drain(..old);
    }

    /// How many pieces the player places in a second.
    pub fn speed(&self) -> f64 {
        f64::from(self.tally.total_pieces()) * 1000.0 / self.time.max(1) as f64
    }
}

/// The sum of all games in each mode.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Statistics {
    /// When the first one was counted.
    since: String,
    modes: PerMode<Summary>,
    /// What could not be saved yet.
    #[serde(skip)]
    unsaved: PerMode<Summary>,
}

fn statistics_path() -> PathBuf {
    super::path_in(dirs::data_dir(), "statistics.json")
}

impl Statistics {
    pub fn load() -> Self {
        super::load(&statistics_path())
    }

    /// Year and month in which the first game was counted, unless there has not been any.
    pub fn since(&self) -> Option<(&str, usize)> {
        let mut parts = self.since.split('-');
        Some((parts.next()?, parts.next()?.parse().ok()?))
    }

    /// The games in this mode, or in all of them together.
    pub fn of(&self, mode: Option<GameMode>) -> Summary {
        if let Some(mode) = mode {
            return self.modes[mode].clone();
        }
        let mut total = Summary::default();
        for mode in GameMode::ALL {
            total.add(&self.modes[mode]);
        }
        // They have nothing to do with each other.
        total.results.clear();
        total
    }

    /// Counts a game that is over, however it has ended. `result` is there if it can be compared to
    /// others: for a match, it is 1 if the player has won it.
    pub fn count(&mut self, game: &Game, result: Option<u32>) {
        self.count_in(&statistics_path(), game, result);
    }

    fn count_in(&mut self, path: &Path, game: &Game, result: Option<u32>) {
        // Whoever starts over before anything has happened has not played.
        if game.tally().total_pieces() == 0 {
            return;
        }
        let new = Summary::of(game, result);
        self.unsaved[game.mode].add(&new);
        // Another running game may have saved something in the meantime.
        let mut all: Self = super::load(path);
        for mode in GameMode::ALL {
            all.modes[mode].add(&self.unsaved[mode]);
        }
        all.begin();
        if super::save(path, &all).is_ok() {
            *self = all;
        } else {
            self.modes[game.mode].add(&new);
            self.begin();
        }
    }

    /// Remembers when that was, unless there are other games already.
    fn begin(&mut self) {
        if self.since.is_empty() {
            self.since = timestamp(SystemTime::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use super::super::load;
    use super::super::tests::TempDir;
    use super::*;
    use crate::game::{Action, Settings};

    /// A game in which so many pieces have been dropped, one every second.
    fn play(mode: GameMode, pieces: u64) -> Game {
        let mut game = Game::new(mode, &Settings::default());
        for second in 1..=pieces {
            let now = Duration::from_secs(second);
            game.update(now);
            game.press(Action::HardDrop, now);
        }
        game
    }

    #[test]
    fn games_add_up() {
        let dir = TempDir::new("sum");
        let mut statistics = Statistics::default();
        for (pieces, result) in [(3, Some(500)), (2, None), (4, Some(700))] {
            let mut game = play(GameMode::Marathon, pieces);
            game.lines = 5;
            statistics.count_in(&dir.file(), &game, result);
        }
        let marathon = statistics.of(Some(GameMode::Marathon));
        assert_eq!((marathon.games, marathon.lines), (3, 15));
        assert_eq!((marathon.tally.total_pieces(), marathon.time), (9, 9000));
        assert_eq!(marathon.speed(), 1.0);
        // Only what can be compared has a result.
        assert_eq!(marathon.results, [500, 700]);
        assert_eq!(statistics.of(Some(GameMode::Sprint)), Summary::default());

        statistics.count_in(&dir.file(), &play(GameMode::Zen, 1), None);
        let total = statistics.of(None);
        assert_eq!((total.games, total.tally.total_pieces()), (4, 10));
        assert!(total.results.is_empty());
        // It is all there again the next time.
        assert_eq!(load::<Statistics>(&dir.file()), statistics);
    }

    #[test]
    fn whoever_has_not_placed_a_piece_has_not_played() {
        let dir = TempDir::new("nothing");
        let mut statistics = Statistics::default();
        statistics.count_in(&dir.file(), &play(GameMode::Sprint, 0), None);
        assert_eq!(statistics, Statistics::default());
        assert!(!dir.file().exists());
    }

    #[test]
    fn victories_count() {
        let dir = TempDir::new("victories");
        let mut statistics = Statistics::default();
        for won in [1, 0, 1] {
            statistics.count_in(&dir.file(), &play(GameMode::Versus, 1), Some(won));
        }
        let versus = statistics.of(Some(GameMode::Versus));
        assert_eq!((versus.games, versus.wins), (3, 2));
        assert_eq!(versus.results, [1, 0, 1]);

        let mut game = play(GameMode::Challenge, 1);
        for _ in 0..3 {
            game.beat_opponent();
        }
        let score = game.score;
        statistics.count_in(&dir.file(), &game, Some(score));
        assert_eq!(statistics.of(Some(GameMode::Challenge)).wins, 3);
    }

    #[test]
    fn only_the_last_results_are_kept() {
        let mut all = Summary::default();
        for result in 0..100 {
            all.add(&Summary {
                results: vec![result],
                ..Summary::default()
            });
        }
        let expected: Vec<u32> = (100 - MAX_RESULTS as u32..100).collect();
        assert_eq!(all.results, expected);
    }

    #[test]
    fn two_running_games_count_together() {
        let dir = TempDir::new("together");
        let game = play(GameMode::Ultra, 1);
        let [mut first, mut second] = [Statistics::default(), Statistics::default()];
        first.count_in(&dir.file(), &game, Some(1));
        second.count_in(&dir.file(), &game, Some(2));
        first.count_in(&dir.file(), &game, Some(3));
        let [first, second] = [first, second].map(|all| all.of(Some(GameMode::Ultra)));
        assert_eq!((first.games, second.games), (3, 2));
        assert_eq!(first.results, [1, 2, 3]);
    }

    #[test]
    fn what_cannot_be_saved_is_added_the_next_time() {
        let dir = TempDir::new("later");
        let blocker = dir.0.join("blocker");
        fs::write(&blocker, "a file, not a directory").unwrap();
        let game = play(GameMode::Endless, 1);
        let games = |statistics: &Statistics| statistics.of(None).games;
        let mut statistics = Statistics::default();
        for expected in 1..=2 {
            statistics.count_in(&blocker.join("s.json"), &game, None);
            assert_eq!(games(&statistics), expected);
        }
        // Nothing is counted twice.
        for expected in 3..=4 {
            statistics.count_in(&dir.file(), &game, None);
            assert_eq!(games(&statistics), expected);
            assert_eq!(games(&load(&dir.file())), expected);
        }
    }

    #[test]
    fn it_is_known_when_the_first_game_was() {
        let dir = TempDir::new("since");
        let mut statistics = Statistics::default();
        assert_eq!(statistics.since(), None);
        statistics.count_in(&dir.file(), &play(GameMode::Zen, 1), None);
        let (year, month) = statistics.since().unwrap();
        assert!(year.parse::<u32>().unwrap() >= 2026 && (1..=12).contains(&month));
        // The file still tells after many others.
        statistics.since = "2025-03-01T12:00:00Z".to_string();
        super::super::save(&dir.file(), &statistics).unwrap();
        statistics.count_in(&dir.file(), &play(GameMode::Zen, 1), None);
        assert_eq!(statistics.since(), Some(("2025", 3)));
    }
}
