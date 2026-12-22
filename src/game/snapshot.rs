use serde::{Deserialize, Serialize};

use super::{Game, Phase};

/// What a board looks like from the outside. This is all an opponent gets to know, so field names
/// are part of the network protocol.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BoardSnapshot {
    /// The visible rows, top to bottom.
    pub board: Vec<u8>,
    /// Cells of the falling piece as (row, column) in the visible field.
    pub current_cells: Vec<(i32, i32)>,
    pub current_kind: usize,
    pub score: u32,
    pub lines: u32,
    pub pending_garbage: u32,
    /// Releases up to 0.7.0 neither send this nor miss it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<Queue>,
}

/// The pieces that a player can count on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Queue {
    pub next: Vec<usize>,
    pub hold: Option<usize>,
    /// Whether the piece on hold cannot be swapped back in before the next one.
    pub hold_used: bool,
}

impl Game {
    pub fn snapshot(&self) -> BoardSnapshot {
        let current_cells = match self.phase {
            Phase::Falling => self.current.visible_cells().to_vec(),
            _ => Vec::new(),
        };
        BoardSnapshot {
            board: self.board.visible_rows().concat(),
            current_cells,
            current_kind: self.current.kind,
            score: self.score,
            lines: self.lines,
            pending_garbage: self.pending_garbage(),
            queue: Some(self.queue()),
        }
    }

    pub fn queue(&self) -> Queue {
        Queue {
            next: self.next_queue.iter().copied().collect(),
            hold: self.hold,
            hold_used: self.hold_used,
        }
    }
}
