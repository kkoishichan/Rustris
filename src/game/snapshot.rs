use serde::{Deserialize, Serialize};

use super::{Game, Phase};

/// What a board looks like from the outside. This is all an opponent gets to know, so field names
/// are part of the network protocol.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardSnapshot {
    /// The visible rows, top to bottom.
    pub board: Vec<u8>,
    /// Cells of the falling piece as (row, column) in the visible field.
    pub current_cells: Vec<(i32, i32)>,
    pub current_kind: usize,
    pub score: u32,
    pub lines: u32,
    pub pending_garbage: u32,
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
        }
    }
}
