//! What the player has chosen in the menus.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::game::Settings;

/// How everything looks.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Landscapes that fill the window.
    Fancy,
    /// Lines and blocks on the background of the terminal. This also stands for whatever style a later
    /// version may have saved.
    #[serde(other)]
    Terminal,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Nothing if the player has never chosen one.
    pub style: Option<Style>,
    pub bgm: bool,
    pub sfx: bool,
    #[serde(flatten)]
    pub settings: Settings,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            style: None,
            bgm: true,
            sfx: true,
            settings: Settings::default(),
        }
    }
}

impl Preferences {
    fn values(&self) -> serde_json::Result<Map<String, Value>> {
        serde_json::from_value(serde_json::to_value(self)?)
    }
}

/// The file that keeps them for the next time.
pub struct PreferencesFile {
    path: PathBuf,
    /// What this game has read from the file or written into it.
    content: Preferences,
    /// Whether everything that was to be saved is in the file.
    is_saved: bool,
}

impl PreferencesFile {
    pub fn open() -> Self {
        Self::open_at(super::path_in(dirs::config_dir(), "settings.json"))
    }

    fn open_at(path: PathBuf) -> Self {
        let preferences: Preferences = super::load(&path);
        Self {
            path,
            content: Preferences {
                // Players may have edited the file.
                settings: preferences.settings.clamped(),
                ..preferences
            },
            is_saved: true,
        }
    }

    pub fn content(&self) -> &Preferences {
        &self.content
    }

    pub fn is_saved(&self) -> bool {
        self.is_saved
    }

    /// Saves what differs from the content, if anything does. What could not be saved still differs
    /// the next time.
    pub fn update(&mut self, current: Preferences) {
        self.is_saved = current == self.content || self.write_changes(&current).is_ok();
        if self.is_saved {
            self.content = current;
        }
    }

    /// Leaves alone what this game has not changed. That may come from another running game, from a
    /// later version or from the player.
    fn write_changes(&self, current: &Preferences) -> io::Result<()> {
        let default = Preferences::default().values()?;
        let _lock = super::lock(&self.path);
        let file: Option<Map<String, Value>> = super::load(&self.path);
        let known = match file {
            Some(_) => self.content.values()?,
            // The file has been lost, so everything has to be written.
            None => default.clone(),
        };
        let mut file = file.unwrap_or_default();
        for (name, value) in current.values()? {
            if known.get(&name) == Some(&value) {
                continue;
            }
            // Default values are left out. If a later version has a better one, nobody is stuck with
            // that of today, which would keep them out of the leaderboard.
            if default.get(&name) == Some(&value) {
                file.remove(&name);
            } else {
                file.insert(name, value);
            }
        }
        super::save(&self.path, &file)
    }
}

#[cfg(test)]
pub mod tests {
    use std::fs;

    use super::super::tests::TempDir;
    use super::*;
    use crate::game::tests::with_changed;
    use crate::game::{Handling, Setting};

    /// Changes something, so that there is a file with that.
    #[cfg(unix)]
    pub fn save_one(path: &std::path::Path) {
        let changed = preferences(with_changed(Setting::Level));
        PreferencesFile::open_at(path.to_path_buf()).update(changed);
    }

    fn open(dir: &TempDir) -> PreferencesFile {
        PreferencesFile::open_at(dir.file())
    }

    /// The content of the file without any space.
    fn text(dir: &TempDir) -> String {
        let text = fs::read_to_string(dir.file()).unwrap();
        text.split_whitespace().collect()
    }

    fn preferences(settings: Settings) -> Preferences {
        Preferences {
            settings,
            ..Preferences::default()
        }
    }

    #[test]
    fn every_choice_survives_a_restart() {
        let dir = TempDir::new("preferences");
        assert_eq!(*open(&dir).content(), Preferences::default());
        let mut file = open(&dir);
        for setting in Setting::all() {
            for up in [true, false] {
                let mut preferences = Preferences {
                    style: Some(if up { Style::Fancy } else { Style::Terminal }),
                    bgm: up,
                    sfx: !up,
                    ..Preferences::default()
                };
                // As far as possible, which includes "unlimited".
                for _ in 0..100 {
                    setting.adjust(&mut preferences.settings, up);
                    if setting.is_switch() {
                        break;
                    }
                }
                file.update(preferences);
                assert!(file.is_saved());
                assert_eq!(*open(&dir).content(), preferences);
            }
        }
    }

    #[test]
    fn only_what_differs_from_the_default_is_saved() {
        let dir = TempDir::new("changes");
        let mut file = open(&dir);
        file.update(Preferences::default());
        // Nothing has been changed so far.
        assert!(!dir.file().exists());
        file.update(Preferences {
            sfx: false,
            settings: Settings {
                level: 5,
                lock_delay_ms: None,
                handling: Handling {
                    slide_step_ms: 0,
                    ..Handling::default()
                },
                ..Settings::default()
            },
            ..Preferences::default()
        });
        assert_eq!(
            text(&dir),
            r#"{"level":5,"lock_delay_ms":null,"sfx":false,"slide_step_ms":0}"#
        );
        file.update(Preferences::default());
        assert_eq!(text(&dir), "{}");
    }

    #[test]
    fn what_others_have_written_is_left_alone() {
        let dir = TempDir::new("others");
        let [mut first, mut second] = [open(&dir), open(&dir)];
        first.update(preferences(with_changed(Setting::Level)));
        second.update(preferences(with_changed(Setting::Ghost)));
        assert_eq!(text(&dir), r#"{"ghost":false,"level":2}"#);

        // This one still has what the other one has just restored.
        let mut third = open(&dir);
        let mut settings = third.content().settings;
        first.update(Preferences::default());
        second.update(Preferences::default());
        assert_eq!(text(&dir), "{}");
        settings.hold_enabled = false;
        third.update(preferences(settings));
        assert_eq!(text(&dir), r#"{"hold_enabled":false}"#);

        // A later version may know other settings and other values.
        fs::write(dir.file(), r#"{"level": 2, "next_count": 9, "theme": 3}"#).unwrap();
        let mut file = open(&dir);
        let mut settings = file.content().settings;
        settings.level = 1;
        settings.ghost = false;
        file.update(preferences(settings));
        assert_eq!(text(&dir), r#"{"ghost":false,"next_count":9,"theme":3}"#);
    }

    #[test]
    fn what_could_not_be_saved_is_saved_later() {
        let dir = TempDir::new("later");
        // As long as this is a file, there cannot be a directory of that name.
        let in_the_way = dir.0.join("rustris");
        fs::write(&in_the_way, "").unwrap();
        let path = in_the_way.join("file.json");
        let mut file = PreferencesFile::open_at(path.clone());
        let changed = preferences(with_changed(Setting::Level));
        file.update(changed);
        assert!(!file.is_saved());
        // This leaves nothing to save.
        file.update(Preferences::default());
        assert!(file.is_saved());

        file.update(changed);
        assert!(!file.is_saved());
        fs::remove_file(in_the_way).unwrap();
        file.update(changed);
        assert!(file.is_saved());
        assert_eq!(*PreferencesFile::open_at(path).content(), changed);
    }

    #[test]
    fn a_file_that_got_lost_is_written_again_as_a_whole() {
        let dir = TempDir::new("lost");
        let mut file = open(&dir);
        let mut settings = with_changed(Setting::Level);
        file.update(preferences(settings));
        fs::remove_file(dir.file()).unwrap();
        settings.ghost = false;
        file.update(preferences(settings));
        assert_eq!(text(&dir), r#"{"ghost":false,"level":2}"#);
    }

    /// Changing any of these names makes the players lose what they have chosen.
    #[test]
    fn files_of_older_versions_can_be_read() {
        let dir = TempDir::new("names");
        let file = r#"{
            "style": "fancy", "bgm": false, "sfx": false, "level": 2, "marathon_goal": 20, "sprint_goal": 20,
            "ultra_time": 30, "level_cap": null, "classic_level": 9, "ghost": false, "clear_delay_ms": 0,
            "next_count": 1, "bag_randomizer": false, "srs_enabled": false, "hold_enabled": false,
            "lock_delay_ms": 1000, "move_reset": 3, "entry_delay_ms": 0, "slide_delay_ms": 100,
            "slide_step_ms": 0, "drop_step_ms": 17, "from_a_newer_version": [1, 2]
        }"#;
        fs::write(dir.file(), file).unwrap();
        let expected = Preferences {
            style: Some(Style::Fancy),
            bgm: false,
            sfx: false,
            settings: Settings {
                level: 2,
                marathon_goal: 20,
                sprint_goal: 20,
                ultra_time: 30,
                level_cap: None,
                classic_level: 9,
                ghost: false,
                clear_delay_ms: 0,
                next_count: 1,
                bag_randomizer: false,
                srs_enabled: false,
                hold_enabled: false,
                lock_delay_ms: Some(1000),
                move_reset: Some(3),
                entry_delay_ms: 0,
                handling: Handling {
                    slide_delay_ms: 100,
                    slide_step_ms: 0,
                    drop_step_ms: 17,
                },
            },
        };
        assert_eq!(*open(&dir).content(), expected);
    }

    #[test]
    fn values_out_of_range_do_not_get_into_the_game() {
        let dir = TempDir::new("range");
        let file = r#"{"level": 0, "next_count": 4000000000, "style": "from_a_newer_version"}"#;
        fs::write(dir.file(), file).unwrap();
        let Preferences {
            settings, style, ..
        } = *open(&dir).content();
        assert_eq!((settings.level, settings.next_count), (1, 6));
        assert_eq!(style, Some(Style::Terminal));
    }

    /// Each game leaves alone what others have changed, even if they do so right now.
    #[cfg(unix)]
    #[test]
    fn changes_of_the_same_moment_are_all_there() {
        let dir = TempDir::new("changes");
        let changes = Setting::RULES.iter().map(|rule| with_changed(*rule));
        let games: Vec<_> = changes.map(|change| (open(&dir), change)).collect();
        std::thread::scope(|scope| {
            for (mut file, change) in games {
                scope.spawn(move || file.update(preferences(change)));
            }
        });
        let saved = text(&dir);
        let count = saved.matches(':').count();
        assert_eq!(count, Setting::RULES.len(), "{saved}");
    }
}
