#[cfg(test)]
use std::ops::{Index, IndexMut};

use super::field::Field;
use super::piece::{BOARD_HEIGHT, BOARD_WIDTH, BUFFER_HEIGHT, EMPTY, GARBAGE_CELL, Piece};

type Row = [u8; BOARD_WIDTH];

/// The well. Row 0 is the top; the first `BUFFER_HEIGHT` rows are hidden above the visible field.
#[derive(Clone, Debug, PartialEq)]
pub struct Board([Row; BOARD_HEIGHT]);

impl Board {
    pub fn new() -> Self {
        Self([[EMPTY; BOARD_WIDTH]; BOARD_HEIGHT])
    }

    fn get(&self, row: i32, col: i32) -> Option<u8> {
        let row = self.0.get(usize::try_from(row).ok()?)?;
        row.get(usize::try_from(col).ok()?).copied()
    }

    pub fn place(&mut self, piece: &Piece) {
        for (row, col) in piece.cells() {
            // A piece may stick out above the well, those cells are lost.
            if let Ok(row) = usize::try_from(row) {
                self.0[row][col as usize] = piece.kind as u8 + 1;
            }
        }
    }

    /// Indices of all complete rows, top to bottom.
    pub fn full_rows(&self) -> Vec<usize> {
        (0..BOARD_HEIGHT)
            .filter(|&row| !self.0[row].contains(&EMPTY))
            .collect()
    }

    /// Removes `rows` (top to bottom) and lets everything above them drop.
    pub fn remove_rows(&mut self, rows: &[usize]) {
        for &row in rows {
            self.0.copy_within(0..row, 1);
            self.0[0] = [EMPTY; BOARD_WIDTH];
        }
    }

    /// Cuts off what sticks out above the visible field.
    pub fn clear_buffer(&mut self) {
        self.0[..BUFFER_HEIGHT].fill([EMPTY; BOARD_WIDTH]);
    }

    /// Whether nothing remains once `rows` are gone.
    pub fn is_empty_without(&self, rows: &[usize]) -> bool {
        (0..BOARD_HEIGHT).all(|row| rows.contains(&row) || self.0[row] == [EMPTY; BOARD_WIDTH])
    }

    /// Removes all garbage, whatever has fallen into its gaps.
    pub fn remove_garbage(&mut self) {
        let rows: Vec<usize> = (0..BOARD_HEIGHT)
            .filter(|&row| self.0[row].contains(&GARBAGE_CELL))
            .collect();
        self.remove_rows(&rows);
    }

    /// Pushes the stack up by one garbage row with a gap at column `hole`.
    pub fn push_garbage(&mut self, hole: usize) {
        self.0.copy_within(1.., 0);
        let bottom = &mut self.0[BOARD_HEIGHT - 1];
        *bottom = [GARBAGE_CELL; BOARD_WIDTH];
        bottom[hole] = EMPTY;
    }

    pub fn visible_rows(&self) -> &[Row] {
        &self.0[BUFFER_HEIGHT..]
    }

    /// Whether anything is stacked above the visible field.
    pub fn reaches_buffer(&self) -> bool {
        self.0[..BUFFER_HEIGHT]
            .iter()
            .flatten()
            .any(|&cell| cell != EMPTY)
    }
}

impl Field for Board {
    fn is_solid(&self, row: i32, col: i32) -> bool {
        match self.get(row, col) {
            Some(cell) => cell != EMPTY,
            None => row >= 0 || !(0..BOARD_WIDTH as i32).contains(&col),
        }
    }
}

#[cfg(test)]
impl Index<usize> for Board {
    type Output = Row;

    fn index(&self, row: usize) -> &Row {
        &self.0[row]
    }
}

#[cfg(test)]
impl IndexMut<usize> for Board {
    fn index_mut(&mut self, row: usize) -> &mut Row {
        &mut self.0[row]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::piece::{KIND_COUNT, KIND_I};

    #[test]
    fn pieces_fit_where_they_spawn() {
        for kind in 0..KIND_COUNT {
            assert!(Board::new().fits(&Piece::new(kind)));
        }
    }

    #[test]
    fn pieces_do_not_fit_on_blocks_or_outside() {
        let board = Board::new();
        let piece = Piece::new(KIND_I);
        for (row, col) in piece.cells() {
            let mut blocked = board.clone();
            blocked[row as usize][col as usize] = 1;
            assert!(!blocked.fits(&piece));
        }
        for (row, col) in [(20, -1), (20, BOARD_WIDTH as i32), (BOARD_HEIGHT as i32, 4)] {
            assert!(!board.fits(&Piece { row, col, ..piece }));
        }
        // There is no ceiling.
        assert!(board.fits(&Piece { row: -3, ..piece }));
    }

    #[test]
    fn garbage_pushes_the_stack_up() {
        let mut board = Board::new();
        board[BOARD_HEIGHT - 1][0] = 5;
        board.push_garbage(3);
        board.push_garbage(3);
        assert_eq!(board[BOARD_HEIGHT - 3][0], 5);
        let mut garbage = [GARBAGE_CELL; BOARD_WIDTH];
        garbage[3] = EMPTY;
        for row in [BOARD_HEIGHT - 2, BOARD_HEIGHT - 1] {
            assert_eq!(board[row], garbage);
        }
    }

    #[test]
    fn garbage_can_be_taken_away_again() {
        let mut board = Board::new();
        board[BOARD_HEIGHT - 1][0] = 5;
        board.push_garbage(3);
        board[BOARD_HEIGHT - 3][7] = 2;
        board.push_garbage(4);
        // Something has fallen into the gap.
        board[BOARD_HEIGHT - 1][4] = 1;
        board.remove_garbage();
        let mut expected = Board::new();
        expected[BOARD_HEIGHT - 1][0] = 5;
        expected[BOARD_HEIGHT - 2][7] = 2;
        assert_eq!(board, expected);
    }

    #[test]
    fn removing_rows_drops_what_is_above() {
        let mut board = Board::new();
        for (row, cell) in [(36, 1), (37, 2), (38, 3), (39, 4)] {
            board[row] = [cell; BOARD_WIDTH];
        }
        board[36][0] = EMPTY;
        board[38][0] = EMPTY;
        assert_eq!(board.full_rows(), [37, 39]);
        assert!(!board.is_empty_without(&[37, 39]));
        board.remove_rows(&[37, 39]);
        assert_eq!((board[38][1], board[39][1]), (1, 3));
        assert!(board.is_empty_without(&[38, 39]));
    }
}
