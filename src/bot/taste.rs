//! What a bot likes and dislikes.

use super::grid::Grid;
use super::search::{Outcome, Situation};
use crate::game::{BOARD_HEIGHT, BOARD_WIDTH, KIND_T, Piece, Spin};

/// What is left of the worth of a slot if no T is in sight. There will be one sooner or later.
const T_LATER: f32 = 0.6;
/// A stack higher than this is in danger, because any attack may be too much for it.
const SAFE_HEIGHT: i32 = 10;

/// What things are worth, with a line of garbage for the opponent as the unit.
#[derive(Clone, Copy, Debug)]
pub struct Taste {
    /// A row of the stack, up to the highest block. Those who cannot use what they stack up want to get
    /// rid of it.
    height: f32,
    /// The same above the height that is safe.
    danger: f32,
    /// An empty cell below a block.
    hole: f32,
    /// A change between blocks and gaps along a row. Each of them needs a piece that fits.
    seam: f32,
    /// A row that lacks nothing but the well. Four of them are ready for a Tetris.
    well: f32,
    /// A slot in which a T-spin will clear so many lines.
    slot: [f32; 4],
    /// How much of a slot is seen as what it will be, from 0 to 1. Others only see the overhang.
    foresight: f32,
    /// The next Tetris or T-spin sends one line more.
    back_to_back: f32,
    /// A line of an attack.
    attack: f32,
    /// A cleared line. What goes for little cannot become part of a bigger attack.
    line: f32,
    /// A clear before this one, without a pause. The next one may be worth more.
    combo: f32,
    /// A T that clears nothing with a T-spin.
    wasted_t: f32,
}

impl Taste {
    /// Takes what is there. Neither holes nor a high stack seem to matter much.
    pub const BEGINNER: Self = Self {
        height: 0.0,
        danger: -0.8,
        hole: -1.6,
        seam: -0.1,
        well: 0.0,
        slot: [0.0; 4],
        foresight: 0.0,
        back_to_back: 0.0,
        attack: 2.0,
        line: -1.0,
        combo: 0.0,
        wasted_t: 0.0,
    };

    /// Stacks cleanly and waits for a Tetris, but does not know T-spins.
    pub const STACKER: Self = Self {
        foresight: 0.0,
        wasted_t: 0.0,
        ..Self::EXPERT
    };

    /// These numbers come from many thousands of games. Around them, nothing changes much.
    pub const EXPERT: Self = Self {
        height: 1.1,
        danger: -2.8,
        hole: -3.4,
        seam: -1.1,
        well: 0.5,
        slot: [1.2, 1.7, 4.6, 4.2],
        foresight: 1.0,
        back_to_back: 1.7,
        attack: 2.3,
        line: -1.8,
        combo: 0.9,
        wasted_t: -3.6,
    };

    /// Something in between, from 0 for this one to 1 for the other one.
    pub fn towards(&self, other: &Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share.clamp(0.0, 1.0);
        Self {
            height: mix(self.height, other.height),
            danger: mix(self.danger, other.danger),
            hole: mix(self.hole, other.hole),
            seam: mix(self.seam, other.seam),
            well: mix(self.well, other.well),
            slot: std::array::from_fn(|lines| mix(self.slot[lines], other.slot[lines])),
            foresight: mix(self.foresight, other.foresight),
            back_to_back: mix(self.back_to_back, other.back_to_back),
            attack: mix(self.attack, other.attack),
            line: mix(self.line, other.line),
            combo: mix(self.combo, other.combo),
            wasted_t: mix(self.wasted_t, other.wasted_t),
        }
    }

    /// What it is worth that a piece of this kind has locked.
    pub fn of_lock(&self, kind: usize, outcome: &Outcome) -> f32 {
        let clear = outcome.action.as_ref().filter(|action| action.lines > 0);
        let is_t_spin = clear.is_some_and(|action| action.spin == Spin::Full);
        let mut value = self.attack * outcome.attack as f32;
        if let Some(action) = clear {
            value += self.line * action.lines as f32 + self.combo * action.combo as f32;
        }
        if kind == KIND_T && !is_t_spin {
            value += self.wasted_t;
        }
        value
    }

    /// What a situation is worth, if there is a T in sight or not.
    pub fn of_situation(&self, situation: &Situation, has_t: bool) -> f32 {
        let grid = &situation.grid;
        let height = BOARD_HEIGHT as i32 - grid.top() + situation.pending as i32;
        let mut value = self.height * height as f32;
        value += self.danger * (height - SAFE_HEIGHT).max(0) as f32;
        if situation.chain.back_to_back {
            value += self.back_to_back;
        }
        let surface = self.of_surface(grid);
        value += surface;
        if self.foresight > 0.0 {
            let chance = if has_t { 1.0 } else { T_LATER };
            // What covers the slot is no hole any more once the T-spin has cleared it.
            let gain = |(lines, after): (usize, Grid)| {
                self.slot[lines] * chance + self.of_surface(&after) - surface
            };
            value += self.foresight * slots(grid).map(gain).fold(0.0, f32::max);
        }
        value
    }

    fn of_surface(&self, grid: &Grid) -> f32 {
        let columns = grid.columns();
        self.hole * holes(columns) as f32
            + self.seam * seams(columns) as f32
            + self.well * depth_of_well(columns) as f32
    }
}

type Columns = [u64; BOARD_WIDTH];

/// How many empty cells have a block above them.
fn holes(columns: &Columns) -> u32 {
    let below_top = |column: &u64| !column >> column.trailing_zeros();
    columns
        .iter()
        .map(|column| below_top(column).count_ones())
        .sum()
}

/// How often blocks and gaps change along the rows of the stack.
fn seams(columns: &Columns) -> u32 {
    let blocks = columns.iter().fold(0, |all, column| all | column);
    let stack = !0 << blocks.trailing_zeros();
    let mut left = !0;
    let mut seams = 0;
    for &column in columns {
        seams += ((column ^ left) & stack).count_ones();
        left = column;
    }
    seams + (!left & stack).count_ones()
}

/// How many rows only lack the lowest column, from its bottom upwards.
fn depth_of_well(columns: &Columns) -> u32 {
    let well = columns.iter().max_by_key(|column| column.trailing_zeros());
    let bottom = well.map_or(0, |well| well.trailing_zeros());
    // Where one column has a gap, but no second one.
    let (mut gaps, mut others) = (0, 0);
    for column in columns {
        others |= gaps & !column;
        gaps |= !column;
    }
    ((gaps & !others) << (u64::BITS - bottom)).leading_ones()
}

/// The places for T-spins that point down and are open from above: how many lines they clear, and what
/// is left of the board then.
fn slots(grid: &Grid) -> impl Iterator<Item = (usize, Grid)> {
    let columns = 1..BOARD_WIDTH as i32 - 1;
    let both_ways = columns.flat_map(|centre| [(centre, -1), (centre, 1)]);
    both_ways.filter_map(|(centre, side)| {
        // One arm lies on top of its column. The other one goes below an overhang.
        let row = grid.column(centre - side).trailing_zeros() as i32 - 1;
        let has_room = grid.column(centre).trailing_zeros() as i32 >= row + 2;
        let covered = grid.column(centre + side);
        if row < 1 || !has_room || covered >> (row - 1) & 0b111 != 0b101 {
            return None;
        }
        let mut after = *grid;
        let lines = after.lock(&Piece {
            kind: KIND_T,
            rotation: 2,
            row,
            col: centre,
        });
        Some((lines as usize, after))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::on_board;
    use crate::game::{KIND_I, Settings};

    #[test]
    fn boards_are_seen_as_what_they_are() {
        let ready_for_a_tetris = [*b"#########."; 4];
        let slot = [*b"###.......", *b"##...#####", *b"###.######"];
        let other_way_round = [*b"......####", *b"####...###", *b"#####.####"];
        let covered = [*b".#........", *b"##..######", *b"#..#######"];
        for (rows, expected) in [
            (&[][..], (0, 0, 0, vec![])),
            (&ready_for_a_tetris, (0, 8, 4, vec![])),
            (&slot, (1, 6, 1, vec![2])),
            (&other_way_round, (1, 6, 1, vec![2])),
            (&covered, (1, 8, 0, vec![])),
        ] {
            let grid = Grid::new(on_board(&Settings::default(), rows, KIND_I).field());
            let columns = grid.columns();
            let lines = slots(&grid).map(|(lines, _)| lines).collect::<Vec<_>>();
            let seen = (
                holes(columns),
                seams(columns),
                depth_of_well(columns),
                lines,
            );
            assert_eq!(seen, expected);
        }
    }
}
