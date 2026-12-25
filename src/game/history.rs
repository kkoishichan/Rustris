//! What has just happened and how long ago that was, for as long as it leaves traces on the screen.

use std::time::Duration;

use super::Game;
use super::piece::Piece;
use super::scoring::ClearAction;

/// The last event of its kind and its game time.
type Last<T> = Option<(T, Duration)>;

#[derive(Default)]
pub(super) struct History {
    pub action: Last<ClearAction>,
    pub drop: Last<HardDrop>,
    /// Lines of garbage that have arrived.
    pub attack: Last<u32>,
    pub level_up: Last<()>,
}

/// A piece that a hard drop has put into its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HardDrop {
    pub piece: Piece,
    /// How far it has come.
    pub rows: i32,
}

impl Game {
    fn with_age<'a, T>(&self, last: &'a Last<T>) -> Option<(&'a T, Duration)> {
        let (event, at) = last.as_ref()?;
        Some((event, self.time.saturating_sub(*at)))
    }

    /// The last line clear or T-spin.
    pub fn last_action(&self) -> Option<(&ClearAction, Duration)> {
        self.with_age(&self.history.action)
    }

    pub fn last_drop(&self) -> Option<(&HardDrop, Duration)> {
        self.with_age(&self.history.drop)
    }

    /// The last garbage from the opponent: how many lines there were.
    pub fn last_attack(&self) -> Option<(&u32, Duration)> {
        self.with_age(&self.history.attack)
    }

    /// How long ago the level went up.
    pub fn last_level_up(&self) -> Option<Duration> {
        self.with_age(&self.history.level_up).map(|(_, age)| age)
    }
}
