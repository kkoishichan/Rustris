//! The leaderboards.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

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

/// The leaderboards, best result first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Records {
    marathon: Vec<ScoreRecord>,
    sprint: Vec<ScoreRecord>,
    ultra: Vec<ScoreRecord>,
    #[serde(default)]
    endless: Vec<ScoreRecord>,
    #[serde(default)]
    classic: Vec<ScoreRecord>,
    #[serde(default)]
    challenge: Vec<ScoreRecord>,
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
        match mode {
            GameMode::Marathon => &self.marathon,
            GameMode::Sprint => &self.sprint,
            GameMode::Ultra => &self.ultra,
            GameMode::Endless => &self.endless,
            GameMode::Classic => &self.classic,
            GameMode::Challenge => &self.challenge,
            GameMode::Zen | GameMode::Versus => &[],
        }
    }

    /// Enters a finished game into the leaderboard, if it is good enough.
    pub fn submit(&mut self, game: &Game) -> Option<Placement> {
        self.submit_to(&records_path(), game)
    }

    fn submit_to(&mut self, path: &Path, game: &Game) -> Option<Placement> {
        let counts = match game.mode {
            GameMode::Sprint => game.cleared(),
            _ => game.score > 0,
        };
        if !counts || !is_ranked(game.mode, &game.settings) {
            return None;
        }
        let record = ScoreRecord {
            score: game.score,
            lines: game.lines,
            level: game.level,
            time: Some(game.elapsed().as_millis() as u64),
            date: timestamp(SystemTime::now()),
        };
        self.enter(game.mode, record, path)
    }

    fn enter(&mut self, mode: GameMode, record: ScoreRecord, path: &Path) -> Option<Placement> {
        // Another running game may have saved results in the meantime.
        self.merge(super::load(path));
        let rank = self.insert(mode, record)?;
        let saved = super::save(path, self).is_ok();
        Some(Placement { rank, saved })
    }

    fn insert(&mut self, mode: GameMode, record: ScoreRecord) -> Option<usize> {
        let list = match mode {
            GameMode::Marathon => &mut self.marathon,
            GameMode::Sprint => &mut self.sprint,
            GameMode::Ultra => &mut self.ultra,
            GameMode::Endless => &mut self.endless,
            GameMode::Classic => &mut self.classic,
            GameMode::Challenge => &mut self.challenge,
            GameMode::Zen | GameMode::Versus => return None,
        };
        let beats = |other: &ScoreRecord| {
            if is_ranked_by_time(mode) {
                record.time.unwrap_or(u64::MAX) < other.time.unwrap_or(u64::MAX)
            } else {
                record.score > other.score
            }
        };
        let rank = list.iter().position(beats).unwrap_or(list.len());
        if rank >= MAX_RECORDS {
            return None;
        }
        list.insert(rank, record);
        list.truncate(MAX_RECORDS);
        Some(rank)
    }
}

/// ISO 8601 in UTC.
fn timestamp(at: SystemTime) -> String {
    let secs = at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let (year, month, day) = civil_from_days(secs / 86_400);
    let (hour, minute, second) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Gregorian date of a number of days since 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let days = days + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use super::super::load;
    use super::super::tests::TempDir;
    use super::*;
    use crate::game::tests::{clear_first_line, with_changed};

    fn record(score: u32, millis: u64) -> ScoreRecord {
        ScoreRecord {
            score,
            lines: 40,
            level: 1,
            time: Some(millis),
            date: String::new(),
        }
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
        let dir = TempDir::new("submit");
        for mode in RANKED_MODES {
            for score in [0, 1] {
                let mut game = Game::new(mode, &Settings::default());
                game.score = score;
                let placement = Records::default().submit_to(&dir.file(), &game);
                let expected = mode != GameMode::Sprint && score > 0;
                assert_eq!(placement.is_some(), expected, "{mode:?}, score {score}");
            }
        }
    }

    #[test]
    fn a_completed_sprint_counts_if_it_has_the_standard_length() {
        let dir = TempDir::new("sprint");
        let mut records = Records::default();
        let mut sprint = |sprint_goal| {
            let settings = Settings {
                sprint_goal,
                ..Settings::default()
            };
            let mut game = Game::new(GameMode::Sprint, &settings);
            game.lines = 39;
            let time = clear_first_line(&mut game);
            let placement = records.submit_to(&dir.file(), &game);
            (placement.is_some(), game.score, time.as_millis() as u64)
        };
        assert!(!sprint(10).0);
        let (counts, score, time) = sprint(40);
        assert!(counts);
        let [entry] = records.list(GameMode::Sprint) else {
            panic!("one result was submitted: {records:?}")
        };
        assert_eq!((entry.lines, entry.level), (40, 1));
        assert_eq!((entry.score, entry.time), (score, Some(time)));
    }

    #[test]
    fn results_survive_a_restart() {
        let dir = TempDir::new("restart");
        let path = dir.file();
        let mut records = Records::default();
        let placement = records.enter(GameMode::Endless, record(100, 0), &path);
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
        first.enter(GameMode::Ultra, record(1, 0), &path);
        second.enter(GameMode::Ultra, record(2, 0), &path);
        first.enter(GameMode::Ultra, record(3, 0), &path);
        for records in [first, load(&path)] {
            assert_eq!(scores(&records, GameMode::Ultra), [3, 2, 1]);
        }
    }

    #[test]
    fn what_cannot_be_saved_is_kept_for_the_next_time() {
        let dir = TempDir::new("unsaved");
        let blocker = dir.0.join("blocker");
        fs::write(&blocker, "a file, not a directory").unwrap();
        let mut records = Records::default();
        let placement = records.enter(GameMode::Ultra, record(1, 0), &blocker.join("r.json"));
        assert_eq!(
            placement,
            Some(Placement {
                rank: 0,
                saved: false
            })
        );
        records.enter(GameMode::Ultra, record(2, 0), &dir.file());
        let saved = load(&dir.file());
        assert_eq!(scores(&saved, GameMode::Ultra), [2, 1]);
    }

    #[test]
    fn dates_are_right() {
        for (secs, expected) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_399, "2000-02-28T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_709_251_199, "2024-02-29T23:59:59Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            assert_eq!(timestamp(UNIX_EPOCH + Duration::from_secs(secs)), expected);
        }
    }
}
