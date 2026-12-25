//! One of something for each mode.

use std::ops::{Index, IndexMut};

use serde::{Deserialize, Serialize};

use crate::game::GameMode;

/// Field names are part of the files. Whatever is missing in one of them, because it comes from an
/// older version, has its default value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerMode<T> {
    marathon: T,
    sprint: T,
    ultra: T,
    endless: T,
    classic: T,
    zen: T,
    challenge: T,
    versus: T,
}

impl<T> Index<GameMode> for PerMode<T> {
    type Output = T;

    fn index(&self, mode: GameMode) -> &T {
        match mode {
            GameMode::Marathon => &self.marathon,
            GameMode::Sprint => &self.sprint,
            GameMode::Ultra => &self.ultra,
            GameMode::Endless => &self.endless,
            GameMode::Classic => &self.classic,
            GameMode::Zen => &self.zen,
            GameMode::Challenge => &self.challenge,
            GameMode::Versus => &self.versus,
        }
    }
}

impl<T> IndexMut<GameMode> for PerMode<T> {
    fn index_mut(&mut self, mode: GameMode) -> &mut T {
        match mode {
            GameMode::Marathon => &mut self.marathon,
            GameMode::Sprint => &mut self.sprint,
            GameMode::Ultra => &mut self.ultra,
            GameMode::Endless => &mut self.endless,
            GameMode::Classic => &mut self.classic,
            GameMode::Zen => &mut self.zen,
            GameMode::Challenge => &mut self.challenge,
            GameMode::Versus => &mut self.versus,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_has_one_of_its_own() {
        let mut all = PerMode::default();
        for (i, mode) in GameMode::ALL.into_iter().enumerate() {
            all[mode] = i;
        }
        assert_eq!(
            GameMode::ALL.map(|mode| all[mode]),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
        // In a file, they have the names of the modes.
        let text = serde_json::to_string(&all).unwrap().to_lowercase();
        for (i, mode) in GameMode::ALL.into_iter().enumerate() {
            let entry = format!("\"{mode:?}\":{i}").to_lowercase();
            assert!(text.contains(&entry), "{entry} in {text}");
        }
    }
}
