//! Everything that is kept about the games of the player.

use super::{Placement, Records, ScoreRecord, Statistics};
use crate::game::{Game, GameMode};

#[derive(Default)]
pub struct History {
    pub records: Records,
    pub statistics: Statistics,
}

impl History {
    pub fn load() -> Self {
        Self {
            records: Records::load(),
            statistics: Statistics::load(),
        }
    }

    /// Takes in what other running games have saved, and saves what this one could not save before.
    pub fn sync(&mut self) {
        self.records.sync();
        self.statistics.sync();
    }

    /// Whether everything will still be there the next time.
    pub fn is_saved(&self) -> bool {
        self.records.is_saved() && self.statistics.is_saved()
    }

    /// Keeps a game that is over. Unless it `counts`, it has led to no result. Returns where that is
    /// among the best ones, if it is one of them.
    pub fn keep(&mut self, game: &Game, counts: bool) -> Option<Placement> {
        let mode = game.mode;
        let record = ScoreRecord::of(game).filter(|_| counts);
        let result = match mode {
            // Nobody competes there, but it is good to know how long one has been away.
            GameMode::Zen => Some(game.lines),
            _ => record.as_ref().map(|record| record.value(mode)),
        };
        self.statistics.count(game, result);
        self.records.submit(mode, record?)
    }

    /// Keeps a match that is over. If the connection was lost or somebody has left, nobody has won it.
    pub fn keep_match(&mut self, game: &Game, won: Option<bool>) {
        self.statistics.count(game, won.map(u32::from));
    }
}
