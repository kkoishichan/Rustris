//! What is kept between two runs of the game. Each kind has a JSON file of its own.

mod date;
mod history;
mod per_mode;
mod preferences;
mod records;
mod statistics;

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

use serde::Serialize;
use serde::de::DeserializeOwned;

pub use history::History;
pub use preferences::{Preferences, PreferencesFile, Style};
pub use records::{
    MAX_RECORDS, Placement, RANKED_MODES, Records, ScoreRecord, is_ranked, is_ranked_by_time,
};
pub use statistics::{SUMMARIES, Statistics, Summary};

/// Where a file of the game belongs, given the directory that the system has for its kind.
fn path_in(dir: Option<PathBuf>, name: &str) -> PathBuf {
    let dir = dir.unwrap_or_else(|| PathBuf::from("."));
    dir.join("rustris").join(name)
}

/// Reads a file. Without one, or if it is damaged, everything has its default value.
fn load<T: Default + DeserializeOwned>(path: &Path) -> T {
    match fs::read(path).and_then(|data| Ok(serde_json::from_slice(&data)?)) {
        Ok(content) => content,
        Err(e) => {
            if e.kind() != io::ErrorKind::NotFound {
                // Saving would destroy it.
                set_aside(&follow(path));
            }
            T::default()
        }
    }
}

/// Replaces a file in one step, so that a crash cannot leave half of it behind.
fn save(path: &Path, content: &impl Serialize) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let path = follow(path);
    let temporary = path.with_extension(format!("json.{}.tmp", process::id()));
    let result = File::create(&temporary)
        .and_then(|mut file| {
            file.write_all(serde_json::to_string_pretty(content)?.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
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

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    /// A directory of its own for each test, removed afterwards.
    pub struct TempDir(pub PathBuf);

    impl TempDir {
        pub fn new(name: &str) -> Self {
            // Tests run at the same time, and nobody notices if two of them choose the same name.
            static COUNT: AtomicU32 = AtomicU32::new(0);
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!("rustris-{}-{number}-{name}", process::id());
            let dir = std::env::temp_dir().join(name);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        pub fn file(&self) -> PathBuf {
            self.0.join("file.json")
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

    fn numbers(path: &Path) -> Vec<u32> {
        load(path)
    }

    #[test]
    fn what_is_saved_can_be_loaded() {
        let dir = TempDir::new("save");
        // The directory is not there yet either.
        let path = path_in(Some(dir.0.clone()), "file.json");
        assert!(numbers(&path).is_empty());
        for content in [vec![1, 2], vec![3]] {
            save(&path, &content).unwrap();
            assert_eq!(numbers(&path), content);
        }
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn damaged_files_are_set_aside() {
        let dir = TempDir::new("damaged");
        for damaged in ["[1, 2", "", "{}"] {
            fs::write(dir.file(), damaged).unwrap();
            assert!(numbers(&dir.file()).is_empty());
            save(&dir.file(), &[7]).unwrap();
            assert_eq!(numbers(&dir.file()), [7]);
        }
        let backups = ["file.json.bak1", "file.json.bak2", "file.json.bak3"];
        assert_eq!(dir.names(), [&["file.json"], &backups[..]].concat());
        let first = fs::read_to_string(dir.0.join(backups[0])).unwrap();
        assert_eq!(first, "[1, 2");
    }

    #[test]
    fn a_file_that_cannot_be_replaced_leaves_nothing_behind() {
        let dir = TempDir::new("blocked");
        // Nothing can be renamed to that.
        fs::create_dir_all(dir.file().join("directory")).unwrap();
        assert!(save(&dir.file(), &[1]).is_err());
        assert_eq!(dir.names(), ["file.json"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_stays_one() {
        for target_content in [Some("[1]"), Some("damaged"), None] {
            let dir = TempDir::new("link");
            let target = dir.0.join("elsewhere.json");
            if let Some(content) = target_content {
                fs::write(&target, content).unwrap();
            }
            std::os::unix::fs::symlink("elsewhere.json", dir.file()).unwrap();
            let expected = if target_content == Some("[1]") {
                vec![1]
            } else {
                vec![]
            };
            assert_eq!(numbers(&dir.file()), expected);
            save(&dir.file(), &[2]).unwrap();
            assert!(fs::symlink_metadata(dir.file()).unwrap().is_symlink());
            assert_eq!(numbers(&target), [2]);
        }
    }
}
