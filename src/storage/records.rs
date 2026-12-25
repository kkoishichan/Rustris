//! The leaderboards.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use super::date::timestamp;
use super::per_mode::PerMode;
use crate::game::{Game, GameMode, Setting, Settings};

pub const MAX_RECORDS: usize = 10;
/// The modes that have a leaderboard.
pub const RANKED_MODES: [GameMode; 6] = [
    GameMode::Marathon,
    GameMode::Sprint,
    GameMode::Ultra,
    GameMode::Endless,
    GameMode::Classic,
    GameMode::Challenge,
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScoreRecord {
    pub score: u32,
    pub lines: u32,
    pub level: u32,
    /// Play time in milliseconds.
    pub time: Option<u64>,
    pub date: String,
}

impl ScoreRecord {
    /// The result of a game that is over, if it can be compared to others.
    pub fn of(game: &Game) -> Option<Self> {
        let counts = match game.mode {
            GameMode::Sprint => game.cleared(),
            _ => game.has_points(),
        };
        let is_ranked = counts && is_ranked(game.mode, &game.settings);
        is_ranked.then(|| Self {
            score: game.score,
            lines: game.lines,
            level: game.level,
            time: Some(game.elapsed().as_millis() as u64),
            date: timestamp(SystemTime::now()),
        })
    }

    /// What it is ranked by: points, or the time in milliseconds.
    pub fn value(&self, mode: GameMode) -> u32 {
        if is_ranked_by_time(mode) {
            let time = self.time.map(|millis| u32::try_from(millis).ok());
            time.flatten().unwrap_or(u32::MAX)
        } else {
            self.score
        }
    }
}

/// Whether the first of two results is better in this mode.
fn is_better(mode: GameMode, value: u32, other: u32) -> bool {
    if is_ranked_by_time(mode) {
        value < other
    } else {
        value > other
    }
}

/// The leaderboards, best result first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Records {
    lists: PerMode<Vec<ScoreRecord>>,
    /// Whether there are results that could not be saved yet.
    #[serde(skip)]
    has_unsaved: bool,
}

/// How a game that made it into the leaderboard did.
#[derive(Debug, PartialEq, Eq)]
pub struct Placement {
    /// Counts from 0.
    pub rank: usize,
    pub saved: bool,
}

fn records_path() -> PathBuf {
    super::path_in(dirs::data_dir(), "records.json")
}

/// Whether results can enter the leaderboard. Only games by the default rules are comparable. What
/// held keys do is up to the player.
pub fn is_ranked(mode: GameMode, settings: &Settings) -> bool {
    if mode == GameMode::Classic {
        // There is nothing to change there but the level to start at. It always had a place in the list
        // of the best, whatever that was.
        return true;
    }
    let basic = Setting::for_mode(mode).into_iter().flatten();
    let mut rules = basic.chain(Setting::RULES);
    RANKED_MODES.contains(&mode) && rules.all(|rule| rule.is_default(settings))
}

/// Whether the leaderboard of `mode` is ordered by time, and not by score.
pub fn is_ranked_by_time(mode: GameMode) -> bool {
    mode == GameMode::Sprint
}

impl Records {
    pub fn load() -> Self {
        super::load(&records_path())
    }

    /// Adds the results of `other` that are missing here.
    fn merge(&mut self, other: Self) {
        for mode in RANKED_MODES {
            for record in other.list(mode) {
                if !self.list(mode).contains(record) {
                    self.insert(mode, record.clone());
                }
            }
        }
    }

    /// The results for `mode`, if they are recorded.
    pub fn list(&self, mode: GameMode) -> &[ScoreRecord] {
        &self.lists[mode]
    }

    /// Enters a result into the leaderboard, if it is good enough.
    pub fn submit(&mut self, mode: GameMode, record: ScoreRecord) -> Option<Placement> {
        self.submit_to(&records_path(), mode, record)
    }

    fn submit_to(&mut self, path: &Path, mode: GameMode, record: ScoreRecord) -> Option<Placement> {
        let _lock = super::lock(path);
        // Another running game may have saved results in the meantime.
        self.merge(super::load(path));
        let rank = self.insert(mode, record)?;
        let saved = super::save(path, self).is_ok();
        self.has_unsaved = !saved;
        Some(Placement { rank, saved })
    }

    /// Takes in what other running games have saved, and saves what this one could not save before.
    pub fn sync(&mut self) {
        self.sync_with(&records_path());
    }

    fn sync_with(&mut self, path: &Path) {
        let _lock = super::lock(path);
        self.merge(super::load(path));
        self.has_unsaved = self.has_unsaved && super::save(path, self).is_err();
    }

    /// Whether all of them will still be there the next time.
    pub fn is_saved(&self) -> bool {
        !self.has_unsaved
    }

    /// As they are after a result that could not be saved.
    #[cfg(test)]
    pub fn unsaved() -> Self {
        Self {
            has_unsaved: true,
            ..Self::default()
        }
    }

    fn insert(&mut self, mode: GameMode, record: ScoreRecord) -> Option<usize> {
        let list = &mut self.lists[mode];
        let value = record.value(mode);
        let beats = |other: &ScoreRecord| is_better(mode, value, other.value(mode));
        let rank = list.iter().position(beats).unwrap_or(list.len());
        if rank >= MAX_RECORDS {
            return None;
        }
        list.insert(rank, record);
        list.truncate(MAX_RECORDS);
        Some(rank)
    }
}

#[cfg(test)]
pub mod tests {
    use std::fs;
    use std::time::Duration;

    use super::super::load;
    use super::super::tests::TempDir;
    use super::*;
    use crate::game::tests::{clear_first_line, put_down, with_changed};

    fn record(score: u32, millis: u64) -> ScoreRecord {
        ScoreRecord {
            score,
            lines: 40,
            level: 1,
            time: Some(millis),
            date: String::new(),
        }
    }

    /// Puts a first result into this file.
    #[cfg(unix)]
    pub fn save_one(path: &Path, mode: GameMode) {
        Records::default().submit_to(path, mode, record(1, 0));
    }

    fn scores(records: &Records, mode: GameMode) -> Vec<u32> {
        records.list(mode).iter().map(|r| r.score).collect()
    }

    #[test]
    fn the_best_ten_are_kept_in_order() {
        let mut records = Records::default();
        for score in [5, 3, 9, 1, 7, 2, 8, 6, 4, 10] {
            assert!(records.insert(GameMode::Ultra, record(score, 0)).is_some());
        }
        assert_eq!(records.insert(GameMode::Ultra, record(1, 0)), None);
        assert_eq!(records.insert(GameMode::Ultra, record(11, 0)), Some(0));
        // The one who was there first stays ahead.
        assert_eq!(records.insert(GameMode::Ultra, record(5, 0)), Some(7));
        assert_eq!(
            scores(&records, GameMode::Ultra),
            [11, 10, 9, 8, 7, 6, 5, 5, 4, 3]
        );
        assert!(records.list(GameMode::Marathon).is_empty());
    }

    #[test]
    fn only_sprints_are_ranked_by_time() {
        for mode in RANKED_MODES {
            let mut records = Records::default();
            for (score, millis) in [(1, 60_000), (2, 45_000), (3, 90_000)] {
                records.insert(mode, record(score, millis));
            }
            let sprint = mode == GameMode::Sprint;
            let expected = if sprint { [2, 1, 3] } else { [3, 2, 1] };
            assert_eq!(scores(&records, mode), expected);
        }
    }

    #[test]
    fn only_games_by_the_default_rules_are_ranked() {
        use Setting::*;
        for mode in GameMode::ALL {
            let irrelevant: &[Setting] = match mode {
                GameMode::Marathon => &[SprintGoal, UltraTime, ClassicLevel],
                GameMode::Sprint => &[Level, LevelCap, MarathonGoal, UltraTime, ClassicLevel],
                GameMode::Ultra => &[Level, LevelCap, MarathonGoal, SprintGoal, ClassicLevel],
                GameMode::Endless => &[MarathonGoal, SprintGoal, UltraTime, ClassicLevel],
                GameMode::Challenge => {
                    &[LevelCap, MarathonGoal, SprintGoal, UltraTime, ClassicLevel]
                }
                GameMode::Classic => {
                    assert!(Setting::all().all(|setting| is_ranked(mode, &with_changed(setting))));
                    continue;
                }
                GameMode::Zen | GameMode::Versus => {
                    assert!(!is_ranked(mode, &Settings::default()));
                    continue;
                }
            };
            assert!(is_ranked(mode, &Settings::default()));
            for setting in Setting::all() {
                let counts = irrelevant.contains(&setting) || Setting::HANDLING.contains(&setting);
                let settings = with_changed(setting);
                assert_eq!(is_ranked(mode, &settings), counts, "{mode:?}, {setting:?}");
            }
        }
    }

    #[test]
    fn every_score_counts_except_that_of_a_sprint_that_ended_early() {
        for mode in RANKED_MODES {
            for (has_piece, score) in [(false, 1), (true, 0), (true, 1)] {
                let mut game = Game::new(mode, &Settings::default());
                if has_piece {
                    put_down(&mut game, Duration::ZERO);
                }
                game.score = score;
                let expected = mode != GameMode::Sprint && has_piece && score > 0;
                let is_there = ScoreRecord::of(&game).is_some();
                assert_eq!(is_there, expected, "{mode:?}, {has_piece}, {score}");
            }
        }
    }

    #[test]
    fn a_completed_sprint_counts_if_it_has_the_standard_length() {
        let sprint = |sprint_goal| {
            let settings = Settings {
                sprint_goal,
                ..Settings::default()
            };
            let mut game = Game::new(GameMode::Sprint, &settings);
            game.lines = 39;
            let time = clear_first_line(&mut game);
            (ScoreRecord::of(&game), game.score, time.as_millis() as u32)
        };
        assert_eq!(sprint(10).0, None);
        let (Some(result), score, time) = sprint(40) else {
            panic!("it counts")
        };
        assert_eq!((result.lines, result.level), (40, 1));
        assert_eq!(
            (result.score, result.value(GameMode::Sprint)),
            (score, time)
        );
    }

    #[test]
    fn results_survive_a_restart() {
        let dir = TempDir::new("restart");
        let path = dir.file();
        let mut records = Records::default();
        let placement = records.submit_to(&path, GameMode::Endless, record(100, 0));
        assert_eq!(
            placement,
            Some(Placement {
                rank: 0,
                saved: true
            })
        );
        assert_eq!(load::<Records>(&path), records);
    }

    #[test]
    fn files_of_older_versions_can_be_read() {
        let dir = TempDir::new("older");
        fs::write(
            dir.file(),
            r#"{"marathon": [{"score": 7, "lines": 1, "level": 1, "time": null, "date": "x"}],
                "sprint": [], "ultra": []}"#,
        )
        .unwrap();
        let records: Records = load(&dir.file());
        assert_eq!(scores(&records, GameMode::Marathon), [7]);
        for new in [GameMode::Endless, GameMode::Classic, GameMode::Challenge] {
            assert!(records.list(new).is_empty());
        }
    }

    #[test]
    fn two_running_games_share_the_file() {
        let dir = TempDir::new("two");
        let path = dir.file();
        let [mut first, mut second] = [Records::default(), Records::default()];
        first.submit_to(&path, GameMode::Ultra, record(1, 0));
        second.submit_to(&path, GameMode::Ultra, record(2, 0));
        first.submit_to(&path, GameMode::Ultra, record(3, 0));
        second.sync_with(&path);
        for records in [first, second, load(&path)] {
            assert_eq!(scores(&records, GameMode::Ultra), [3, 2, 1]);
        }
    }

    #[test]
    fn what_cannot_be_saved_is_kept_for_the_next_time() {
        let dir = TempDir::new("unsaved");
        let blocker = dir.0.join("blocker");
        fs::write(&blocker, "a file, not a directory").unwrap();
        let mut records = Records::default();
        let path = blocker.join("r.json");
        let placement = records.submit_to(&path, GameMode::Ultra, record(1, 0));
        assert_eq!(
            placement,
            Some(Placement {
                rank: 0,
                saved: false
            })
        );
        // Even if there is not another one.
        let mut last = records.clone();
        last.sync_with(&path);
        assert!(!last.is_saved());
        last.sync_with(&dir.file());
        assert!(last.is_saved());
        assert_eq!(load::<Records>(&dir.file()), last);
        records.submit_to(&dir.file(), GameMode::Ultra, record(2, 0));
        assert!(records.is_saved());
        let saved = load(&dir.file());
        assert_eq!(scores(&saved, GameMode::Ultra), [2, 1]);
    }

    #[test]
    fn nobody_gets_back_what_they_have_deleted() {
        let dir = TempDir::new("deleted");
        let mut records = Records::default();
        records.submit_to(&dir.file(), GameMode::Ultra, record(1, 0));
        fs::remove_file(dir.file()).unwrap();
        records.sync_with(&dir.file());
        assert!(!dir.file().exists());
    }

    /// Each of them adds its own to what the others have saved.
    #[cfg(unix)]
    #[test]
    fn results_of_the_same_moment_are_all_there() {
        let dir = TempDir::new("results");
        std::thread::scope(|scope| {
            for mode in RANKED_MODES {
                let path = dir.file();
                scope.spawn(move || save_one(&path, mode));
            }
        });
        let records: Records = load(&dir.file());
        for mode in RANKED_MODES {
            assert_eq!(scores(&records, mode), [1], "{mode:?}");
        }
    }
}
