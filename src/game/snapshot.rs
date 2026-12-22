use serde::{Deserialize, Serialize};

use super::piece::{BOARD_HEIGHT, BOARD_WIDTH, EMPTY, VISIBLE_HEIGHT};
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

impl BoardSnapshot {
    /// Where the falling piece would land, as far as the visible rows tell. An opponent can claim
    /// anything, so neither the size of the board nor the place of the piece is taken for granted.
    pub fn ghost_cells(&self) -> impl Iterator<Item = (i32, i32)> {
        let lowered = |rows: i32| {
            let cells = self.current_cells.iter();
            cells.map(move |&(row, col)| (row.saturating_add(rows), col))
        };
        let is_free = |(row, col): (i32, i32)| {
            let Ok(col @ 0..BOARD_WIDTH) = usize::try_from(col) else {
                return false;
            };
            match usize::try_from(row) {
                Ok(row @ 0..VISIBLE_HEIGHT) => {
                    let cell = self.board.get(row * BOARD_WIDTH + col);
                    cell.is_none_or(|&cell| cell == EMPTY)
                }
                Ok(_) => false,
                // Nothing is known about what is above the visible rows.
                Err(_) => true,
            }
        };
        let fits = |rows: &i32| lowered(*rows).all(is_free);
        let fall = (1..BOARD_HEIGHT as i32).take_while(fits).last();
        lowered(fall.unwrap_or(0))
    }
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
