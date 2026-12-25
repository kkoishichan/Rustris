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

    /// Year and month, from 1 to 12, in which the first game was counted, unless there has not been any.
    /// A file that somebody has changed could have anything there, even commands for the terminal.
    pub fn since(&self) -> Option<(u16, usize)> {
        let mut parts = self.since.split('-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        (1..=12).contains(&month).then_some((year, month))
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
        for modes in [&mut self.modes, &mut self.unsaved] {
            modes[game.mode].add(&new);
        }
        if self.since.is_empty() {
            self.since = timestamp(SystemTime::now());
        }
        self.sync_with(path);
    }

    /// Takes in what other running games have saved, and saves what this one could not save before.
    pub fn sync(&mut self) {
        self.sync_with(&statistics_path());
    }

    fn sync_with(&mut self, path: &Path) {
        let _lock = super::lock(path);
        let all = match super::load::<Option<Self>>(path) {
            Some(file) => file.with(self),
            // The file has been lost, so everything has to be written.
            None => self.clone(),
        };
        if self.is_saved() || super::save(path, &all).is_ok() {
            *self = Self {
                unsaved: PerMode::default(),
                ..all
            };
        }
    }

    /// Takes in the games that another one could not save yet.
    fn with(mut self, other: &Self) -> Self {
        for mode in GameMode::ALL {
            self.modes[mode].add(&other.unsaved[mode]);
        }
        if self.since.is_empty() {
            self.since.clone_from(&other.since);
        }
        self
    }

    /// Whether all of them will still be there the next time.
    pub fn is_saved(&self) -> bool {
        self.unsaved == PerMode::default()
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
    fn files_of_older_versions_can_be_read() {
        let dir = TempDir::new("older");
        let file =
            r#"{"modes": {"zen": {"games": 3, "tally": {"pieces": [1, 2, 3, 4, 5, 6, 7]}}}}"#;
        fs::write(dir.file(), file).unwrap();
        let zen = load::<Statistics>(&dir.file()).of(Some(GameMode::Zen));
        assert_eq!((zen.games, zen.tally.total_pieces()), (3, 28));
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
        // The opponent has left in the middle of another one.
        statistics.count_in(&dir.file(), &play(GameMode::Versus, 1), None);
        let versus = statistics.of(Some(GameMode::Versus));
        assert_eq!((versus.games, versus.wins), (4, 2));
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
        let ultra = |statistics: &Statistics| statistics.of(Some(GameMode::Ultra));
        assert_eq!((ultra(&first).games, ultra(&second).games), (3, 2));
        assert_eq!(ultra(&first).results, [1, 2, 3]);
        second.sync_with(&dir.file());
        assert_eq!(second, first);
    }

    #[cfg(unix)]
    #[test]
    fn games_that_end_at_the_same_moment_all_count() {
        let dir = TempDir::new("moment");
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let game = play(GameMode::Ultra, 1);
                    let mut statistics = Statistics::default();
                    // Where saving takes long, others might not wait for more of them.
                    for _ in 0..5 {
                        statistics.count_in(&dir.file(), &game, None);
                    }
                });
            }
        });
        assert_eq!(load::<Statistics>(&dir.file()).of(None).games, 20);
    }

    #[test]
    fn a_file_that_got_lost_is_written_again_as_a_whole() {
        let dir = TempDir::new("lost");
        let game = play(GameMode::Zen, 1);
        let mut statistics = Statistics::default();
        statistics.count_in(&dir.file(), &game, None);
        let since = statistics.since.clone();
        for (damaged, expected) in [(None, 2), (Some("{"), 3), (Some(""), 4)] {
            match damaged {
                Some(content) => fs::write(dir.file(), content).unwrap(),
                None => {
                    fs::remove_file(dir.file()).unwrap();
                    // Without another game, whoever has deleted it does not get it back.
                    statistics.sync_with(&dir.file());
                    assert!(!dir.file().exists());
                }
            }
            statistics.count_in(&dir.file(), &game, None);
            assert_eq!(statistics.of(None).games, expected);
            assert_eq!(statistics.since, since);
            assert_eq!(load::<Statistics>(&dir.file()), statistics);
        }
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
        // They do not need another one for that.
        let mut last = statistics.clone();
        let path = dir.0.join("last.json");
        last.sync_with(&path);
        assert_eq!(games(&last), 2);
        assert_eq!(load::<Statistics>(&path), last);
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
        assert!(statistics.since().unwrap().0 >= 2026);
        // The file still tells after many others.
        statistics.since = "2025-03-01T12:00:00Z".to_string();
        super::super::save(&dir.file(), &statistics).unwrap();
        statistics.count_in(&dir.file(), &play(GameMode::Zen, 1), None);
        assert_eq!(statistics.since(), Some((2025, 3)));
        for changed in ["2025", "2025-13-01", "\x1b[2J-03-01"] {
            statistics.since = changed.to_string();
            assert_eq!(statistics.since(), None, "{changed:?}");
        }
    }
}
