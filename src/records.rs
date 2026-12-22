//! The leaderboards and the file they are kept in.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::game::{Game, GameMode, Settings};

pub const MAX_RECORDS: usize = 10;
/// The modes that have a leaderboard.
pub const RANKED_MODES: [GameMode; 4] = [
    GameMode::Marathon,
    GameMode::Sprint,
    GameMode::Ultra,
    GameMode::Endless,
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
}

/// How a game that made it into the leaderboard did.
#[derive(Debug, PartialEq, Eq)]
pub struct Placement {
    /// Counts from 0.
    pub rank: usize,
    pub saved: bool,
}

fn records_path() -> PathBuf {
    let dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    dir.join("rustris").join("records.json")
}

/// Where a symbolic link leads, even if nothing is there yet. Renaming would replace the link
/// itself.
fn follow(path: &Path) -> PathBuf {
    let missing_target = || {
        let target = fs::read_link(path).ok()?;
        Some(path.parent()?.join(target))
    };
    fs::canonicalize(path)
        .ok()
        .or_else(missing_target)
        .unwrap_or_else(|| path.to_path_buf())
}

/// Renames a file that cannot be read, without replacing one that was set aside earlier.
fn set_aside(path: &Path) {
    let mut backups = (1..100).map(|n| path.with_extension(format!("json.bak{n}")));
    if let Some(free) = backups.find(|backup| !backup.exists()) {
        let _ = fs::rename(path, free);
    }
}

/// Whether results can enter the leaderboard. Only games with the standard goal are comparable.
pub fn is_ranked(mode: GameMode, settings: &Settings) -> bool {
    match mode {
        GameMode::Marathon => settings.marathon_goal == 150,
        GameMode::Sprint => settings.sprint_goal == 40,
        GameMode::Ultra => settings.ultra_time == 120,
        GameMode::Endless => true,
        GameMode::Versus => false,
    }
}

/// Whether the leaderboard of `mode` is ordered by time, and not by score.
pub fn is_ranked_by_time(mode: GameMode) -> bool {
    mode == GameMode::Sprint
}

impl Records {
    pub fn load() -> Self {
        Self::load_from(&records_path())
    }

    fn load_from(path: &Path) -> Self {
        match fs::read(path).and_then(|data| Ok(serde_json::from_slice(&data)?)) {
            Ok(records) => records,
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    // Saving would destroy it.
                    set_aside(&follow(path));
                }
                Self::default()
            }
        }
    }

    /// Replaces the file in one step, so that a crash cannot leave half a leaderboard behind.
    fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let path = follow(path);
        let temporary = path.with_extension(format!("json.{}.tmp", process::id()));
        let result = File::create(&temporary)
            .and_then(|mut file| {
                file.write_all(serde_json::to_string_pretty(self)?.as_bytes())?;
                file.sync_all()
            })
            .and_then(|()| fs::rename(&temporary, path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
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

    /// The results for `mode`. Versus games are not recorded.
    pub fn list(&self, mode: GameMode) -> &[ScoreRecord] {
        match mode {
            GameMode::Marathon => &self.marathon,
            GameMode::Sprint => &self.sprint,
            GameMode::Ultra => &self.ultra,
            GameMode::Endless => &self.endless,
            GameMode::Versus => &[],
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
        self.merge(Self::load_from(path));
        let rank = self.insert(mode, record)?;
        let saved = self.save_to(path).is_ok();
        Some(Placement { rank, saved })
    }

    fn insert(&mut self, mode: GameMode, record: ScoreRecord) -> Option<usize> {
        let list = match mode {
            GameMode::Marathon => &mut self.marathon,
            GameMode::Sprint => &mut self.sprint,
            GameMode::Ultra => &mut self.ultra,
            GameMode::Endless => &mut self.endless,
            GameMode::Versus => return None,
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
    use std::time::Duration;

    use super::*;
    use crate::game::tests::clear_first_line;

    /// A directory of its own for each test, removed afterwards.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("rustris-{}-{name}", process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("records.json")
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(&self.0)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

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
    fn only_standard_games_are_ranked() {
        let standard = Settings::default();
        for mode in RANKED_MODES {
            assert!(is_ranked(mode, &standard));
        }
        assert!(!is_ranked(GameMode::Versus, &standard));
        let short = Settings {
            marathon_goal: 10,
            sprint_goal: 10,
            ultra_time: 30,
            ..standard
        };
        for mode in [GameMode::Marathon, GameMode::Sprint, GameMode::Ultra] {
            assert!(!is_ranked(mode, &short));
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
        let mut records = Records::load_from(&path);
        let placement = records.enter(GameMode::Endless, record(100, 0), &path);
        assert_eq!(
            placement,
            Some(Placement {
                rank: 0,
                saved: true
            })
        );
        assert_eq!(Records::load_from(&path), records);
        assert_eq!(dir.names(), ["records.json"]);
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
        let records = Records::load_from(&dir.file());
        assert_eq!(scores(&records, GameMode::Marathon), [7]);
    }

    #[test]
    fn damaged_files_are_set_aside() {
        let dir = TempDir::new("damaged");
        let path = dir.file();
        for damaged in ["{\"marathon\": [", ""] {
            fs::write(&path, damaged).unwrap();
            let mut records = Records::load_from(&path);
            assert_eq!(records, Records::default());
            records.enter(GameMode::Ultra, record(1, 0), &path);
            assert_eq!(Records::load_from(&path), records);
        }
        assert_eq!(
            dir.names(),
            ["records.json", "records.json.bak1", "records.json.bak2"]
        );
        let first = fs::read_to_string(dir.0.join("records.json.bak1")).unwrap();
        assert_eq!(first, "{\"marathon\": [");
    }

    #[test]
    fn two_running_games_share_the_file() {
        let dir = TempDir::new("two");
        let path = dir.file();
        let mut first = Records::load_from(&path);
        let mut second = Records::load_from(&path);
        first.enter(GameMode::Ultra, record(1, 0), &path);
        second.enter(GameMode::Ultra, record(2, 0), &path);
        first.enter(GameMode::Ultra, record(3, 0), &path);
        for records in [first, Records::load_from(&path)] {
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
        let saved = Records::load_from(&dir.file());
        assert_eq!(scores(&saved, GameMode::Ultra), [2, 1]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_stays_one() {
        let dir = TempDir::new("link");
        let target = dir.0.join("elsewhere.json");
        fs::write(&target, serde_json::to_string(&Records::default()).unwrap()).unwrap();
        std::os::unix::fs::symlink(&target, dir.file()).unwrap();
        Records::default().enter(GameMode::Ultra, record(1, 0), &dir.file());
        assert!(fs::symlink_metadata(dir.file()).unwrap().is_symlink());
        assert_eq!(Records::load_from(&target).list(GameMode::Ultra).len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_may_lead_to_a_missing_or_damaged_file() {
        for damaged in [false, true] {
            let dir = TempDir::new(&format!("dangling-{damaged}"));
            let target = dir.0.join("elsewhere.json");
            if damaged {
                fs::write(&target, "{").unwrap();
            }
            std::os::unix::fs::symlink("elsewhere.json", dir.file()).unwrap();
            let mut records = Records::load_from(&dir.file());
            records.enter(GameMode::Ultra, record(1, 0), &dir.file());
            assert!(fs::symlink_metadata(dir.file()).unwrap().is_symlink());
            assert_eq!(Records::load_from(&target), records);
        }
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
