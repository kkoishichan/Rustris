//! Where a piece can go, and which keys take it there.

use super::grid::Grid;
use crate::game::{Action, BOARD_WIDTH, Field, KIND_I, KIND_S, KIND_Z, PIECE_STATES, Piece, Spin};

/// What a key does to a piece in play: where it is then, and whether that took the longest of the wall
/// kicks. Soft drop is held until the piece is on the ground. `None` if the piece stays where it is.
pub fn press(
    field: &impl Field,
    piece: Piece,
    key: Action,
    has_kicks: bool,
) -> Option<(Piece, bool)> {
    let moved = match key {
        Action::Left => piece.moved(0, -1),
        Action::Right => piece.moved(0, 1),
        Action::SoftDrop => field.landing(piece),
        Action::RotateCw => return field.turn(piece, true, has_kicks),
        Action::RotateCcw => return field.turn(piece, false, has_kicks),
        Action::HardDrop | Action::Hold => return None,
    };
    (moved != piece && field.fits(&moved)).then_some((moved, false))
}

/// What the rules and the fingers allow.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub has_kicks: bool,
    /// How many keys there is time for while a piece lies on the ground.
    pub keys_on_ground: u32,
}

/// A place where a piece can lock.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub piece: Piece,
    pub spin: Spin,
    /// The step from which a hard drop takes the piece there.
    step: usize,
    /// A turn that comes before it.
    turn: Option<Action>,
}

struct Step {
    piece: Piece,
    /// Where it would land from here.
    ground: Piece,
    /// The key that has led here from an earlier step.
    key: Action,
    from: usize,
    /// How many keys there is still time for on the ground.
    keys_left: u32,
}

/// All ways of a piece, each with few keys. Soft drop is only used where nothing else helps, because
/// it takes the longest.
pub struct Paths<'a> {
    room: Room<'a>,
    reach: Reach,
    steps: Vec<Step>,
    pub placements: Vec<Placement>,
    /// Where the piece has been in the air or on the ground, and where it has landed.
    visited: Places,
    landed: Places,
}

impl<'a> Paths<'a> {
    pub fn new(grid: &'a Grid, start: Piece, reach: Reach) -> Self {
        let mut paths = Self {
            room: Room::new(grid, start.kind),
            reach,
            steps: Vec::with_capacity(128),
            placements: Vec::with_capacity(64),
            visited: Places::default(),
            landed: Places::default(),
        };
        paths.arrive(start, Spin::None, Action::HardDrop, 0, reach.keys_on_ground);
        let mut next = 0;
        while next < paths.steps.len() {
            paths.turn_and_shift(next);
            next += 1;
        }
        if reach.keys_on_ground == 0 {
            return paths;
        }
        for step in 0..next {
            paths.drop(step);
        }
        while next < paths.steps.len() {
            paths.turn_and_shift(next);
            paths.drop(next);
            next += 1;
        }
        paths
    }

    /// The keys that lead to a place, without the hard drop at the end.
    pub fn keys(&self, placement: &Placement) -> Vec<Action> {
        let mut keys: Vec<_> = placement.turn.into_iter().collect();
        let mut step = placement.step;
        while step > 0 {
            keys.push(self.steps[step].key);
            step = self.steps[step].from;
        }
        keys.reverse();
        keys
    }

    /// Takes down where a key has led to from a step.
    fn arrive(&mut self, piece: Piece, spin: Spin, key: Action, from: usize, keys_left: u32) {
        if self.visited.insert(&piece) {
            let ground = self.room.landing(piece);
            self.steps.push(Step {
                piece,
                ground,
                key,
                from,
                keys_left,
            });
            if self.landed.insert(&upright(ground)) {
                self.placements.push(Placement {
                    piece: ground,
                    spin,
                    step: self.steps.len() - 1,
                    turn: None,
                });
                return;
            }
        }
        // The same place can be worth more if a turn leads there.
        let is_as_good = |place: &Placement| place.piece == piece && place.spin >= spin;
        if spin > Spin::None && !self.placements.iter().any(is_as_good) {
            self.placements.push(Placement {
                piece,
                spin,
                step: from,
                turn: Some(key),
            });
        }
    }

    fn turn_and_shift(&mut self, from: usize) {
        let Step {
            piece,
            ground,
            mut keys_left,
            ..
        } = self.steps[from];
        if piece == ground || keys_left < self.reach.keys_on_ground {
            if keys_left == 0 {
                return;
            }
            keys_left -= 1;
        }
        let has_kicks = self.reach.has_kicks;
        for key in [Action::RotateCw, Action::RotateCcw] {
            if let Some((turned, far_kick)) = press(&self.room, piece, key, has_kicks) {
                // From the air, it falls on, and that is no T-spin.
                let spin = if self.room.is_on_ground(&turned) {
                    self.room.spin(&turned, far_kick)
                } else {
                    Spin::None
                };
                self.arrive(turned, spin, key, from, keys_left);
            }
        }
        for key in [Action::Left, Action::Right] {
            if let Some((shifted, _)) = press(&self.room, piece, key, has_kicks) {
                self.arrive(shifted, Spin::None, key, from, keys_left);
            }
        }
    }

    fn drop(&mut self, from: usize) {
        let Step {
            ground, keys_left, ..
        } = self.steps[from];
        self.arrive(ground, Spin::None, Action::SoftDrop, from, keys_left);
    }
}

/// I, S and Z look the same after half a turn, only their centre is elsewhere. Of both ways to put them
/// into a place, one is enough.
fn upright(piece: Piece) -> Piece {
    let is_symmetrical = matches!(piece.kind, KIND_I | KIND_S | KIND_Z);
    let (rotation, rows, cols) = match piece.rotation {
        2 if is_symmetrical => (0, 1, 0),
        3 if is_symmetrical => (1, 0, -1),
        rotation => (rotation, 0, 0),
    };
    Piece { rotation, ..piece }.moved(rows, cols)
}

/// Where the centre of a kind of piece can be, worked out for the whole board at once.
struct Room<'a> {
    grid: &'a Grid,
    /// For every rotation and column the rows in which the piece does not fit.
    blocked: [[u64; BOARD_WIDTH + 1]; 4],
}

impl<'a> Room<'a> {
    fn new(grid: &'a Grid, kind: usize) -> Self {
        let mut blocked = [[0; BOARD_WIDTH + 1]; 4];
        for (columns, cells) in blocked.iter_mut().zip(&PIECE_STATES[kind]) {
            for &[row, col] in cells {
                for (centre, rows) in columns.iter_mut().enumerate() {
                    let column = grid.column(centre as i32 - 1 + col);
                    *rows |= if row < 0 { column << 1 } else { column >> row };
                }
            }
        }
        Self { grid, blocked }
    }

    fn rows(&self, piece: &Piece) -> u64 {
        self.blocked[piece.rotation as usize][(piece.col + 1) as usize]
    }
}

impl Field for Room<'_> {
    fn is_solid(&self, row: i32, col: i32) -> bool {
        self.grid.is_solid(row, col)
    }

    fn fits(&self, piece: &Piece) -> bool {
        (-1..BOARD_WIDTH as i32).contains(&piece.col) && self.rows(piece) >> piece.row & 1 == 0
    }

    fn landing(&self, piece: Piece) -> Piece {
        let below = self.rows(&piece) >> (piece.row + 1);
        piece.moved(below.trailing_zeros() as i32, 0)
    }
}

/// A set of places. Each has a bit for its row.
#[derive(Default)]
struct Places([[u64; BOARD_WIDTH + 1]; 4]);

impl Places {
    /// Returns whether the place is new.
    fn insert(&mut self, piece: &Piece) -> bool {
        // The centre of a piece can be one column away from its cells.
        let rows = &mut self.0[piece.rotation as usize][(piece.col + 1) as usize];
        let row = 1 << piece.row;
        let is_new = *rows & row == 0;
        *rows |= row;
        is_new
    }
}
