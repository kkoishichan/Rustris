//! What pieces can do on a board. It is the same for everything that knows where blocks are.

use super::piece::{
    KICK_I, KICK_JLTSZ, KIND_I, KIND_O, KIND_T, Piece, T_FRONT_CORNERS, kick_index,
};
use super::scoring::Spin;

/// Rotation tries five positions, the last one two rows and a column away.
const LAST_KICK: usize = 4;

pub trait Field {
    /// Whether no piece can be there. Walls and floor are solid, above the board is open space.
    fn is_solid(&self, row: i32, col: i32) -> bool;

    fn fits(&self, piece: &Piece) -> bool {
        let mut cells = piece.cells().into_iter();
        cells.all(|(row, col)| !self.is_solid(row, col))
    }

    fn is_on_ground(&self, piece: &Piece) -> bool {
        !self.fits(&piece.moved(1, 0))
    }

    /// Where a piece ends up if it falls all the way.
    fn landing(&self, mut piece: Piece) -> Piece {
        while !self.is_on_ground(&piece) {
            piece.row += 1;
        }
        piece
    }

    /// Where a new piece comes in, if there is any room for it.
    fn entry(&self, kind: usize) -> Option<Piece> {
        let piece = Piece::new(kind);
        // If the stack has reached the top of the visible field, there is still space above it.
        let mut places = [piece, piece.moved(-1, 0)].into_iter();
        places.find(|piece| self.fits(piece))
    }

    /// Where a turn takes a piece, and whether only the last and longest of the wall kicks made it
    /// fit there. `None` if it cannot be turned.
    fn turn(&self, piece: Piece, clockwise: bool, has_kicks: bool) -> Option<(Piece, bool)> {
        if piece.kind == KIND_O {
            return None;
        }
        let to = (piece.rotation + if clockwise { 1 } else { 3 }) % 4;
        let kicks: &[[i32; 2]] = if !has_kicks {
            &[[0, 0]]
        } else if piece.kind == KIND_I {
            &KICK_I[kick_index(piece.rotation, to)]
        } else {
            &KICK_JLTSZ[kick_index(piece.rotation, to)]
        };
        let turned = Piece {
            rotation: to,
            ..piece
        };
        let mut places = kicks.iter().map(|&[dc, dr]| turned.moved(dr, dc));
        let kick = places.position(|place| self.fits(&place))?;
        let [dc, dr] = kicks[kick];
        Some((turned.moved(dr, dc), kick == LAST_KICK))
    }

    /// Three-corner rule: a T that was turned into its place with three corners around its centre
    /// filled. It is a mini unless both corners it points at are among them, or the T has come a
    /// long way.
    fn spin(&self, piece: &Piece, far_kick: bool) -> Spin {
        if piece.kind != KIND_T {
            return Spin::None;
        }
        let filled = |corners: &[[i32; 2]; 2]| {
            corners
                .iter()
                .filter(|&&[dr, dc]| self.is_solid(piece.row + dr, piece.col + dc))
                .count()
        };
        let rotation = usize::from(piece.rotation);
        let front = filled(&T_FRONT_CORNERS[rotation]);
        let back = filled(&T_FRONT_CORNERS[(rotation + 2) % 4]);
        match (front, back) {
            (2, 1..) => Spin::Full,
            (1, 2) if far_kick => Spin::Full,
            (1, 2) => Spin::Mini,
            _ => Spin::None,
        }
    }
}
