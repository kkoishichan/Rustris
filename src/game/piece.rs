use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

use super::classic;

pub const BOARD_WIDTH: usize = 10;
pub const VISIBLE_HEIGHT: usize = 20;
pub const BOARD_HEIGHT: usize = 40;
pub const BUFFER_HEIGHT: usize = BOARD_HEIGHT - VISIBLE_HEIGHT;
pub const EMPTY: u8 = 0;
pub const GARBAGE_CELL: u8 = 8;
pub const MAX_NEXT_COUNT: u32 = 6;
pub const KIND_COUNT: usize = 7;
pub const KIND_I: usize = 0;
pub const KIND_O: usize = 1;
pub const KIND_T: usize = 2;
pub const KIND_S: usize = 3;
pub const KIND_Z: usize = 4;
pub const KIND_L: usize = 5;
pub const KIND_J: usize = 6;

/// Cells of each piece in each rotation state, as (row, column) offsets from its centre.
pub const PIECE_STATES: [[[[i32; 2]; 4]; 4]; KIND_COUNT] = [
    // I
    [
        [[0, -1], [0, 0], [0, 1], [0, 2]],
        [[-1, 1], [0, 1], [1, 1], [2, 1]],
        [[1, -1], [1, 0], [1, 1], [1, 2]],
        [[-1, 0], [0, 0], [1, 0], [2, 0]],
    ],
    // O
    [
        [[0, 0], [0, 1], [1, 0], [1, 1]],
        [[0, 0], [0, 1], [1, 0], [1, 1]],
        [[0, 0], [0, 1], [1, 0], [1, 1]],
        [[0, 0], [0, 1], [1, 0], [1, 1]],
    ],
    // T
    [
        [[-1, 0], [0, -1], [0, 0], [0, 1]],
        [[-1, 0], [0, 0], [0, 1], [1, 0]],
        [[0, -1], [0, 0], [0, 1], [1, 0]],
        [[-1, 0], [0, -1], [0, 0], [1, 0]],
    ],
    // S
    [
        [[-1, 0], [-1, 1], [0, -1], [0, 0]],
        [[-1, 0], [0, 0], [0, 1], [1, 1]],
        [[0, 0], [0, 1], [1, -1], [1, 0]],
        [[-1, -1], [0, -1], [0, 0], [1, 0]],
    ],
    // Z
    [
        [[-1, -1], [-1, 0], [0, 0], [0, 1]],
        [[-1, 1], [0, 0], [0, 1], [1, 0]],
        [[0, -1], [0, 0], [1, 0], [1, 1]],
        [[-1, 0], [0, -1], [0, 0], [1, -1]],
    ],
    // L
    [
        [[-1, 1], [0, -1], [0, 0], [0, 1]],
        [[-1, 0], [0, 0], [1, 0], [1, 1]],
        [[0, -1], [0, 0], [0, 1], [1, -1]],
        [[-1, -1], [-1, 0], [0, 0], [1, 0]],
    ],
    // J
    [
        [[-1, -1], [0, -1], [0, 0], [0, 1]],
        [[-1, 0], [-1, 1], [0, 0], [1, 0]],
        [[0, -1], [0, 0], [0, 1], [1, 1]],
        [[-1, 0], [0, 0], [1, -1], [1, 0]],
    ],
];

/// Corners on the side a T points to, per rotation state.
pub const T_FRONT_CORNERS: [[[i32; 2]; 2]; 4] = [
    [[-1, -1], [-1, 1]], // 0
    [[-1, 1], [1, 1]],   // R
    [[1, -1], [1, 1]],   // 2
    [[-1, -1], [1, -1]], // L
];

/// SRS wall kicks as (column, row) offsets, indexed by `kick_index`. Rows grow downwards.
pub const KICK_JLTSZ: [[[i32; 2]; 5]; 8] = [
    [[0, 0], [-1, 0], [-1, -1], [0, 2], [-1, 2]],
    [[0, 0], [1, 0], [1, 1], [0, -2], [1, -2]],
    [[0, 0], [1, 0], [1, 1], [0, -2], [1, -2]],
    [[0, 0], [-1, 0], [-1, -1], [0, 2], [-1, 2]],
    [[0, 0], [1, 0], [1, -1], [0, 2], [1, 2]],
    [[0, 0], [-1, 0], [-1, 1], [0, -2], [-1, -2]],
    [[0, 0], [-1, 0], [-1, 1], [0, -2], [-1, -2]],
    [[0, 0], [1, 0], [1, -1], [0, 2], [1, 2]],
];

pub const KICK_I: [[[i32; 2]; 5]; 8] = [
    [[0, 0], [-2, 0], [1, 0], [-2, 1], [1, -2]],
    [[0, 0], [2, 0], [-1, 0], [2, -1], [-1, 2]],
    [[0, 0], [-1, 0], [2, 0], [-1, -2], [2, 1]],
    [[0, 0], [1, 0], [-2, 0], [1, 2], [-2, -1]],
    [[0, 0], [2, 0], [-1, 0], [2, -1], [-1, 2]],
    [[0, 0], [-2, 0], [1, 0], [-2, 1], [1, -2]],
    [[0, 0], [1, 0], [-2, 0], [1, 2], [-2, -1]],
    [[0, 0], [-1, 0], [2, 0], [-1, -2], [2, 1]],
];

pub fn kick_index(from: u8, to: u8) -> usize {
    match (from, to) {
        (0, 1) => 0,
        (1, 0) => 1,
        (1, 2) => 2,
        (2, 1) => 3,
        (2, 3) => 4,
        (3, 2) => 5,
        (3, 0) => 6,
        (0, 3) => 7,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub kind: usize,
    pub rotation: u8,
    pub row: i32,
    pub col: i32,
}

impl Piece {
    pub fn new(kind: usize) -> Self {
        let row = if kind == KIND_O {
            BUFFER_HEIGHT as i32 - 1
        } else {
            BUFFER_HEIGHT as i32
        };
        Self {
            kind,
            rotation: 0,
            row,
            col: (BOARD_WIDTH as i32) / 2 - 1,
        }
    }

    pub fn moved(self, rows: i32, cols: i32) -> Self {
        Self {
            row: self.row + rows,
            col: self.col + cols,
            ..self
        }
    }

    /// Board coordinates (row, column) of the four cells.
    pub fn cells(&self) -> [(i32, i32); 4] {
        PIECE_STATES[self.kind][self.rotation as usize]
            .map(|[dr, dc]| (self.row + dr, self.col + dc))
    }

    /// Row of the lowest cell.
    pub fn bottom(&self) -> i32 {
        self.cells()
            .iter()
            .fold(self.row, |bottom, &(row, _)| bottom.max(row))
    }

    /// Whether all of it is above the visible field.
    pub fn is_out_of_sight(&self) -> bool {
        self.bottom() < BUFFER_HEIGHT as i32
    }

    /// Like `cells`, but with rows counted from the top of the visible field.
    pub fn visible_cells(&self) -> [(i32, i32); 4] {
        self.cells()
            .map(|(row, col)| (row - BUFFER_HEIGHT as i32, col))
    }
}

/// How it is decided which piece comes next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deal {
    /// All kinds come up once before any of them does so again.
    Bag,
    /// Each time, every kind is as likely as any other.
    Random,
    /// The way of the console, where the same piece rarely comes twice in a row.
    Classic,
}

pub struct Dealer {
    deal: Deal,
    /// What is left in the bag.
    bag: Vec<usize>,
    last: Option<usize>,
    rng: StdRng,
}

impl Dealer {
    pub fn new(deal: Deal, seed: u64) -> Self {
        Self {
            deal,
            bag: Vec::with_capacity(KIND_COUNT),
            last: None,
            rng: StdRng::seed_from_u64(seed),
        }
    }

    pub fn next(&mut self) -> usize {
        let kind = match self.deal {
            Deal::Bag => self.draw_from_bag(),
            Deal::Random => self.rng.gen_range(0..KIND_COUNT),
            Deal::Classic => classic::draw(&mut self.rng, self.last),
        };
        self.last = Some(kind);
        kind
    }

    fn draw_from_bag(&mut self) -> usize {
        if self.bag.is_empty() {
            self.bag.extend(0..KIND_COUNT);
            self.bag.shuffle(&mut self.rng);
        }
        self.bag.pop().expect("the bag was just refilled")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tables of version 1 follow from two rules of the SRS: a state is the one before it turned
    /// clockwise within its box, and a kick is the difference of two offsets, here (right, up).
    #[test]
    fn shapes_and_kicks_follow_the_srs() {
        const JLTSZ: [[[i32; 2]; 5]; 4] = [
            [[0, 0]; 5],
            [[0, 0], [1, 0], [1, -1], [0, 2], [1, 2]],
            [[0, 0]; 5],
            [[0, 0], [-1, 0], [-1, -1], [0, 2], [-1, 2]],
        ];
        const I: [[[i32; 2]; 5]; 4] = [
            [[0, 0], [-1, 0], [2, 0], [-1, 0], [2, 0]],
            [[-1, 0], [0, 0], [0, 0], [0, 1], [0, -2]],
            [[-1, 1], [1, 1], [-2, 1], [1, 0], [-2, 0]],
            [[0, 1], [0, 1], [0, 1], [0, -1], [0, 2]],
        ];
        let sorted = |mut cells: [[i32; 2]; 4]| {
            cells.sort_unstable();
            cells
        };
        for from in 0..4 {
            for to in [(from + 1) % 4, (from + 3) % 4] {
                let kicks = kick_index(from as u8, to as u8);
                for (table, offsets) in [(&KICK_JLTSZ, JLTSZ), (&KICK_I, I)] {
                    let kick =
                        |i: usize| [0, 1].map(|axis| offsets[from][i][axis] - offsets[to][i][axis]);
                    let [right, up] = kick(0);
                    let expected = [0, 1, 2, 3, 4].map(|i| [kick(i)[0] - right, up - kick(i)[1]]);
                    assert_eq!(table[kicks], expected);
                }
            }
            for (kind, states) in PIECE_STATES.iter().enumerate() {
                let turned = states[from].map(|[row, col]| match kind {
                    KIND_O => [row, col],
                    KIND_I => [col, 1 - row],
                    _ => [col, -row],
                });
                assert_eq!(sorted(states[(from + 1) % 4]), sorted(turned));
            }
        }
        let spawn_shapes = [
            "....####", ".##..##.", ".#..###.", ".##.##..", "##...##.", "..#.###.", "#...###.",
        ];
        for (kind, shape) in spawn_shapes.into_iter().enumerate() {
            let top = if [KIND_I, KIND_O].contains(&kind) {
                -1 + (kind == KIND_O) as i32
            } else {
                -1
            };
            let cells =
                PIECE_STATES[kind][0].map(|[row, col]| ((row - top) * 4 + col + 1) as usize);
            assert!(
                (0..8).all(|i| (shape.as_bytes()[i] == b'#') == cells.contains(&i)),
                "{kind}"
            );
        }
    }

    #[test]
    fn pieces_spawn_centred_at_the_top_of_the_visible_field() {
        for kind in 0..KIND_COUNT {
            let piece = Piece::new(kind);
            assert_eq!(piece.rotation, 0);
            assert_eq!(piece.col, BOARD_WIDTH as i32 / 2 - 1);
            let lowest = piece.cells().map(|(row, _)| row).into_iter().max();
            assert_eq!(lowest, Some(BUFFER_HEIGHT as i32));
        }
    }

    #[test]
    fn a_bag_deals_every_piece_once() {
        let mut bag = Dealer::new(Deal::Bag, 1);
        for _ in 0..3 {
            let mut dealt: Vec<_> = (0..KIND_COUNT).map(|_| bag.next()).collect();
            dealt.sort_unstable();
            assert_eq!(dealt, (0..KIND_COUNT).collect::<Vec<_>>());
        }
    }

    #[test]
    fn without_the_bag_pieces_are_random() {
        let mut dealer = Dealer::new(Deal::Random, 1);
        let dealt: Vec<_> = (0..500).map(|_| dealer.next()).collect();
        assert!((0..KIND_COUNT).all(|kind| dealt.contains(&kind)));
        assert!(dealt.iter().all(|&kind| kind < KIND_COUNT));
    }

    #[test]
    fn bags_differ_from_each_other() {
        let mut bag = Dealer::new(Deal::Bag, 1);
        let mut deal = || [0; KIND_COUNT].map(|_| bag.next());
        let first = deal();
        assert!((0..10).any(|_| deal() != first));
    }
}
