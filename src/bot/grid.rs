//! A board made of bits. It is quick to copy, to change and to judge.

use crate::game::{BOARD_HEIGHT, BOARD_WIDTH, BUFFER_HEIGHT, Field, Piece};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Grid {
    /// The lowest bit of each column is the top row. All bits from the floor on are set, too.
    columns: [u64; BOARD_WIDTH],
    /// The first row that no piece can clear: the floor, or garbage whose gap is not known yet.
    floor: i32,
}

impl Grid {
    pub fn new(field: &impl Field) -> Self {
        let column = |col| {
            let is_solid = |row: &i32| field.is_solid(*row, col as i32);
            let blocks = (0..BOARD_HEIGHT as i32).filter(is_solid);
            blocks.fold(!0 << BOARD_HEIGHT, |column, row| column | 1 << row)
        };
        Self {
            columns: std::array::from_fn(column),
            floor: BOARD_HEIGHT as i32,
        }
    }

    pub fn columns(&self) -> &[u64; BOARD_WIDTH] {
        &self.columns
    }

    /// The same for one of them, or for a wall.
    pub fn column(&self, col: i32) -> u64 {
        let column = usize::try_from(col)
            .ok()
            .and_then(|col| self.columns.get(col));
        column.copied().unwrap_or(!0)
    }

    /// The highest row with a block in it, or the floor.
    pub fn top(&self) -> i32 {
        let blocks = self.columns.iter().fold(0, |all, column| all | column);
        blocks.trailing_zeros() as i32
    }

    pub fn is_empty(&self) -> bool {
        self.top() == BOARD_HEIGHT as i32
    }

    /// Whether anything is stacked above the visible field.
    pub fn reaches_buffer(&self) -> bool {
        self.top() < BUFFER_HEIGHT as i32
    }

    /// Fixes a piece in its place and clears the lines that it completes. Returns how many.
    pub fn lock(&mut self, piece: &Piece) -> u32 {
        for (row, col) in piece.cells() {
            // Like in the game, what sticks out above everything is lost.
            if row >= 0 {
                self.columns[col as usize] |= 1 << row;
            }
        }
        let can_be_cleared = (1 << self.floor) - 1;
        let full = |rows, column| rows & column;
        let mut rows = self.columns.iter().fold(can_be_cleared, full);
        let lines = rows.count_ones();
        while rows != 0 {
            // From top to bottom, because the others stay where they are that way.
            let above = (1 << rows.trailing_zeros()) - 1;
            for column in &mut self.columns {
                let dropped = (*column & above) << 1;
                *column = *column & !(above << 1 | 1) | dropped;
            }
            rows &= rows - 1;
        }
        lines
    }

    /// Lets garbage push the stack up. Nobody knows where its gaps are until it is there, so until
    /// then it is no better than a higher floor.
    pub fn raise(&mut self, lines: u32) {
        for column in &mut self.columns {
            // Shifting signed numbers fills up with what is there, and that is floor.
            *column = (*column as i64 >> lines) as u64;
        }
        self.floor -= lines as i32;
    }
}

impl Field for Grid {
    fn is_solid(&self, row: i32, col: i32) -> bool {
        match self.columns.get(col as usize) {
            Some(column) => row >= 0 && column >> row & 1 != 0,
            None => true,
        }
    }
}
