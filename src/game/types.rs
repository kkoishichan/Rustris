use std::time::Duration;

use super::classic;
use super::garbage::GarbageAttack;
use super::piece::Piece;
use super::scoring::ClearAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Marathon,
    Sprint,
    Ultra,
    Endless,
    /// The rules of a console from 1989.
    Classic,
    Zen,
    /// One bot after the other, each better than the last one.
    Challenge,
    Versus,
}

impl GameMode {
    /// In the order of the menu.
    pub const ALL: [Self; 8] = [
        Self::Marathon,
        Self::Sprint,
        Self::Ultra,
        Self::Endless,
        Self::Classic,
        Self::Zen,
        Self::Challenge,
        Self::Versus,
    ];

    /// Whether a game is a race against the clock.
    pub fn is_race(self) -> bool {
        matches!(self, Self::Sprint | Self::Ultra)
    }

    /// Whether it gets faster with the lines that the player clears.
    pub fn gets_faster(self) -> bool {
        matches!(self, Self::Marathon | Self::Endless | Self::Classic)
    }

    /// A piece as it comes in, if there is room for it.
    pub fn new_piece(self, kind: usize) -> Piece {
        match self {
            Self::Classic => classic::entering(kind),
            _ => Piece::new(kind),
        }
    }

    /// Whether there is an opponent, who sends garbage and receives it.
    pub fn is_match(self) -> bool {
        matches!(self, Self::Challenge | Self::Versus)
    }

    /// Whether the game is over when the stack reaches the top. Otherwise, it goes on with an empty
    /// board.
    pub fn can_be_lost(self) -> bool {
        self != Self::Zen
    }
}

/// What the playfield is doing. Only in `Falling` is a piece under the player's control.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Falling,
    /// Completed rows flash before they are removed.
    Clearing {
        rows: Vec<usize>,
        since: Duration,
    },
    /// Garbage pushes in from below, one row at a time. `holes` has the gap column of every row.
    Rising {
        holes: Vec<usize>,
        risen: usize,
        since: Duration,
    },
    /// Short pause before the next piece enters.
    Entry {
        since: Duration,
    },
    Over,
}

/// Something that happened during [`Game::press`](super::Game::press) or
/// [`Game::update`](super::Game::update), for sound and for the opponent.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Moved,
    Rotated,
    Held,
    HardDropped,
    Locked(Lock),
    /// The stack has reached the top and is gone, but the game goes on.
    Emptied,
    GarbageRising,
}

impl Event {
    /// The garbage that is on its way to the opponent now, if that is what has happened.
    pub fn attack(self) -> Option<GarbageAttack> {
        match self {
            Self::Locked(lock) => lock.attack,
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lock {
    /// Set if the piece cleared lines or was a T-spin.
    pub action: Option<ClearAction>,
    pub level_up: bool,
    /// Garbage for the opponent, after cancelling what was pending here.
    pub attack: Option<GarbageAttack>,
}
