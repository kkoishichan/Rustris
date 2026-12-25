//! What there is to see on a board, however it is drawn.

use std::time::Duration;

use crate::game::{BOARD_WIDTH, BUFFER_HEIGHT, EMPTY, GARBAGE_CELL, PIECE_STATES, VISIBLE_HEIGHT};
use crate::game::{BoardSnapshot, DANGER_ROWS, Game, GameMode, Phase, Piece, Settings};

/// What a cell shows. An opponent may send kinds of pieces that do not exist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Empty,
    /// Part of a piece that has locked.
    Block(usize),
    Garbage,
    /// Part of the falling piece.
    Falling(usize),
    /// Where that is going to land.
    Ghost(usize),
    /// Part of a full line, and how much of the time until it goes has passed, from 0 to 1.
    Full(f32),
    /// Part of a stack that is not there any more, and how much of it has faded, from 0 to 1.
    Fading(usize, f32),
}

/// How long the last stack can be seen after the board was emptied. The game does not wait for that.
const FADE_TIME: Duration = Duration::from_millis(600);
/// How often a full line looks different by the rules of the console: it is whole for a moment, and
/// then it loses two blocks with every step.
const CLASSIC_STEPS: f32 = (BOARD_WIDTH / 2 + 1) as f32;

/// What there is to see of a board.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// The visible rows with everything in them.
    pub rows: [[Cell; BOARD_WIDTH]; VISIBLE_HEIGHT],
    /// The row above them, where nothing but the falling piece is shown on its way into the board.
    pub entry: [Cell; BOARD_WIDTH],
}

impl Field {
    pub const EMPTY: Self = Self {
        rows: [[Cell::Empty; BOARD_WIDTH]; VISIBLE_HEIGHT],
        entry: [Cell::Empty; BOARD_WIDTH],
    };

    /// A board as either player sees it. Snapshots come from the opponent, so nothing in them is
    /// taken for granted.
    pub fn new(snapshot: &BoardSnapshot) -> Self {
        let mut field = Self::EMPTY;
        for (cell, &id) in field.rows.iter_mut().flatten().zip(&snapshot.board) {
            *cell = match id {
                EMPTY => Cell::Empty,
                GARBAGE_CELL => Cell::Garbage,
                _ => Cell::Block(usize::from(id) - 1),
            };
        }
        for &position in &snapshot.current_cells {
            if let Some(cell) = field.cell_mut(position) {
                *cell = Cell::Falling(snapshot.current_kind);
            }
        }
        field
    }

    /// The board of the opponent during a match, with the ghost piece if the match has any.
    pub fn of_opponent(snapshot: &BoardSnapshot, settings: &Settings) -> Self {
        let mut field = Self::new(snapshot);
        if settings.ghost {
            field.add_ghost(snapshot.ghost_cells(), snapshot.current_kind);
        }
        let is_solid = |cell: &Cell| matches!(cell, Cell::Block(_) | Cell::Garbage);
        for row in &mut field.rows {
            if row.iter().all(is_solid) {
                // Nobody has told since when.
                *row = [Cell::Full(0.0); BOARD_WIDTH];
            }
        }
        field
    }

    /// The player's own board. It also shows the ghost piece and whatever is on its way out.
    pub fn of_player(game: &Game) -> Self {
        let mut field = Self::new(&game.snapshot());
        if game.phase == Phase::Falling && game.settings.ghost {
            field.add_ghost(game.ghost().visible_cells(), game.current.kind);
        }
        if let Some((rows, progress)) = game.clearing() {
            for row in rows.iter().filter_map(|row| row.checked_sub(BUFFER_HEIGHT)) {
                let cells = &mut field.rows[row];
                if game.mode == GameMode::Classic {
                    // It opens from the middle, and what is left of it stays as it is.
                    let (middle, step) = (BOARD_WIDTH / 2, (progress * CLASSIC_STEPS) as usize);
                    let gone = step.min(middle);
                    cells[middle - gone..middle + gone].fill(Cell::Empty);
                } else {
                    *cells = [Cell::Full(progress); BOARD_WIDTH];
                }
            }
        }
        if let Some((stack, progress)) = fading_stack(game) {
            for (cell, &id) in field.rows.iter_mut().flatten().zip(stack.iter().flatten()) {
                if *cell == Cell::Empty && id != EMPTY {
                    *cell = Cell::Fading(usize::from(id) - 1, progress);
                }
            }
        }
        field
    }

    fn add_ghost(&mut self, positions: impl IntoIterator<Item = (i32, i32)>, kind: usize) {
        for position in positions.into_iter().filter(|(row, _)| *row >= 0) {
            if let Some(cell @ Cell::Empty) = self.cell_mut(position) {
                *cell = Cell::Ghost(kind);
            }
        }
    }

    /// Whether the stack is so high that the game may be over soon.
    pub fn is_in_danger(&self) -> bool {
        let is_solid = |cell: &Cell| matches!(cell, Cell::Block(_) | Cell::Garbage);
        self.rows[..DANGER_ROWS].iter().flatten().any(is_solid)
    }

    /// The cell at (row, column), if it can be seen.
    pub fn cell_mut(&mut self, (row, col): (i32, i32)) -> Option<&mut Cell> {
        let row = match row {
            -1 => &mut self.entry,
            _ => self.rows.get_mut(usize::try_from(row).ok()?)?,
        };
        row.get_mut(usize::try_from(col).ok()?)
    }
}

/// The stack that is fading at the moment, and how far that has got, from 0 to 1.
fn fading_stack(game: &Game) -> Option<(&[[u8; BOARD_WIDTH]], f32)> {
    let (stack, age) = game.last_stack()?;
    (age < FADE_TIME).then(|| (stack, age.div_duration_f32(FADE_TIME)))
}

/// How long it takes until full lines look different, if they do that `steps` times before they go.
pub fn time_to_flash(game: &Game, steps: f32) -> Option<Duration> {
    let (_, progress) = game.clearing()?;
    let steps = match game.mode {
        GameMode::Classic => CLASSIC_STEPS,
        _ => steps,
    };
    let delay = Duration::from_millis(game.settings.clear_delay_ms.into());
    Some(time_to_step(progress, steps, delay))
}

/// The same for a stack that is fading.
pub fn time_to_fade(game: &Game, steps: f32) -> Option<Duration> {
    let (_, progress) = fading_stack(game)?;
    Some(time_to_step(progress, steps, FADE_TIME))
}

/// Time until the next of so many equal steps, of which all together take `whole`.
fn time_to_step(progress: f32, steps: f32, whole: Duration) -> Duration {
    let next = ((progress * steps).floor() + 1.0) / steps;
    whole.mul_f32((next - progress).max(0.0))
}

/// The blocks of a piece that is not on a board: their rows and columns, counted from its upper left
/// corner. The opponent may send kinds that do not exist.
pub fn blocks_of(piece: &Piece) -> Option<[[usize; 2]; 4]> {
    let cells = PIECE_STATES
        .get(piece.kind)?
        .get(usize::from(piece.rotation))?;
    // They are counted from the one that the piece turns around.
    let first = |axis: usize| cells.iter().map(|cell| cell[axis]).min().unwrap_or(0);
    let [top, left] = [first(0), first(1)];
    Some(cells.map(|[row, column]| [(row - top) as usize, (column - left) as usize]))
}

/// How many columns and rows of blocks such a piece takes.
pub fn lengths_of(piece: &Piece) -> [i32; 2] {
    let blocks = blocks_of(piece);
    let blocks = blocks.iter().flatten();
    blocks.fold([0; 2], |[columns, rows], [down, right]| {
        [columns.max(*right as i32 + 1), rows.max(*down as i32 + 1)]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::GameMode;
    use crate::game::tests::{clear_first_line, fill_to_the_top};

    #[test]
    fn boards_show_what_snapshots_say() {
        let mut snapshot = Game::new(GameMode::Versus, &Settings::default()).snapshot();
        snapshot.board[..4].copy_from_slice(&[EMPTY, 1, 7, GARBAGE_CELL]);
        (snapshot.current_kind, snapshot.current_cells) = (2, vec![(3, 4)]);
        let cells = Field::new(&snapshot).rows;
        let expected = [Cell::Empty, Cell::Block(0), Cell::Block(6), Cell::Garbage];
        assert_eq!(cells[0][..4], expected);
        assert_eq!(cells[3][4], Cell::Falling(2));
    }

    #[test]
    fn the_ghost_piece_is_behind_the_falling_one() {
        let mut game = Game::new(GameMode::Versus, &Settings::default());
        // An upright I, one row above the floor.
        (game.current.kind, game.current.rotation) = (0, 1);
        game.current.row = BUFFER_HEIGHT as i32 + 16;
        let mut expected = [Cell::Falling(0); 5];
        expected[4] = Cell::Ghost(0);
        for field in [
            Field::of_player(&game),
            Field::of_opponent(&game.snapshot(), &game.settings),
        ] {
            assert_eq!(field.rows.map(|row| row[5])[15..], expected);
        }
    }

    #[test]
    fn the_ghost_piece_can_be_switched_off() {
        let settings = Settings {
            ghost: false,
            ..Settings::default()
        };
        let game = Game::new(GameMode::Versus, &settings);
        for field in [
            Field::of_player(&game),
            Field::of_opponent(&game.snapshot(), &settings),
        ] {
            let mut cells = field.rows.iter().flatten();
            assert!(!cells.any(|cell| matches!(cell, Cell::Ghost(_))));
        }
    }

    /// A game is over when a piece has no room. Nobody should have to guess where it is.
    #[test]
    fn pieces_can_be_seen_above_the_open_top() {
        let mut game = Game::new(GameMode::Versus, &Settings::default());
        // An O of which one half is in the board, on a stack that ends right below it.
        (game.current.kind, game.current.rotation) = (1, 0);
        game.current.row += -1 - game.current.visible_cells().map(|(row, _)| row)[0];
        let snapshot = game.snapshot();
        assert!(snapshot.current_cells.iter().any(|(row, _)| *row == -1));
        for field in [
            Field::of_player(&game),
            Field::of_opponent(&snapshot, &game.settings),
        ] {
            for row in [field.entry, field.rows[0]] {
                let blocks = row.iter().filter(|cell| **cell == Cell::Falling(1));
                assert_eq!(blocks.count(), 2);
            }
            // Its ghost is not there, even if it has nowhere to go.
            assert!(!field.entry.contains(&Cell::Ghost(1)));
        }
    }

    #[test]
    fn full_lines_stand_out_before_they_go() {
        let mut game = Game::new(GameMode::Marathon, &Settings::default());
        let mut now = clear_first_line(&mut game);
        let bottom = |game: &Game| Field::of_player(game).rows[VISIBLE_HEIGHT - 1];
        let as_opponent = Field::of_opponent(&game.snapshot(), &game.settings);
        assert_eq!(as_opponent, Field::of_player(&game));
        for progress in [0.0, 0.5] {
            assert_eq!(bottom(&game), [Cell::Full(progress); BOARD_WIDTH]);
            assert!(time_to_flash(&game, 3.0).is_some_and(|time| !time.is_zero()));
            now += Duration::from_millis(150);
            game.update(now);
        }
        assert_eq!(time_to_flash(&game, 3.0), None);
        // What was above it has come down.
        assert_eq!(
            bottom(&game)[7..],
            [Cell::Empty, Cell::Block(1), Cell::Block(1)]
        );
    }

    /// By the rules of the console, two blocks go at a time.
    #[test]
    fn classic_lines_open_from_the_middle() {
        let mut game = Game::new(GameMode::Classic, &Settings::default());
        let mut now = clear_first_line(&mut game);
        let mut gone = Vec::new();
        while let Some(time) = time_to_flash(&game, 3.0) {
            let row = Field::of_player(&game).rows[VISIBLE_HEIGHT - 1];
            let is_gone = |cell: &Cell| *cell == Cell::Empty;
            let count = row.iter().filter(|cell| is_gone(cell)).count();
            assert!(row[5 - count / 2..5 + count / 2].iter().all(is_gone));
            assert!(
                row.iter()
                    .all(|cell| matches!(cell, Cell::Empty | Cell::Block(_)))
            );
            gone.push(count);
            now += time + Duration::from_millis(1);
            game.update(now);
        }
        assert_eq!(gone, [0, 2, 4, 6, 8, 10]);
    }

    #[test]
    fn an_old_stack_fades_behind_the_next_piece() {
        let mut game = Game::new(GameMode::Zen, &Settings::default());
        // The next piece can already be seen.
        let mut now = fill_to_the_top(&mut game) + Duration::from_millis(150);
        game.update(now);
        let count = |game: &Game, is_wanted: fn(&Cell) -> bool| {
            let field = Field::of_player(game);
            let cells = field.rows.iter().flatten();
            cells.filter(|cell| is_wanted(cell)).count()
        };
        let is_fading = |cell: &Cell| matches!(cell, Cell::Fading(..));
        let is_ghost = |cell: &Cell| matches!(cell, Cell::Ghost(_));
        let is_block = |cell: &Cell| matches!(cell, Cell::Block(_));
        // The piece and its ghost are what matters.
        assert_eq!(count(&game, is_ghost), 4);
        assert!(count(&game, is_block) <= 4);
        assert!(count(&game, is_fading) > VISIBLE_HEIGHT);
        assert!(time_to_fade(&game, 3.0).is_some_and(|time| time < FADE_TIME / 3));
        now += FADE_TIME;
        game.update(now);
        assert_eq!(count(&game, is_fading), 0);
        assert_eq!(time_to_fade(&game, 3.0), None);
    }
}
