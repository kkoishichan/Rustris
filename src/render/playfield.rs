use crossterm::style::Color;

use super::layout::{Area, FIELD_WIDTH, PIECE_WIDTH};
use super::palette::{self, MUTED};
use super::text;
use crate::game::{BOARD_WIDTH, BUFFER_HEIGHT, EMPTY, GARBAGE_CELL, PIECE_STATES, VISIBLE_HEIGHT};
use crate::game::{BoardSnapshot, Game, Phase, Queue, Settings};
use crate::terminal::Frame;

fn piece_color(kind: usize) -> Color {
    palette::PIECES.get(kind).copied().unwrap_or(MUTED)
}

/// One cell of a board: two characters in one colour.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Filled(&'static str, Color),
}

impl Cell {
    fn block(color: Color) -> Self {
        Self::Filled("██", color)
    }

    fn from_board(id: u8) -> Self {
        match id {
            EMPTY => Self::Empty,
            GARBAGE_CELL => Self::block(MUTED),
            _ => Self::block(piece_color(usize::from(id) - 1)),
        }
    }

    fn draw(self, frame: &mut Frame) {
        match self {
            Self::Empty => frame.space(2),
            Self::Filled(glyph, color) => frame.put_colored(glyph, color),
        }
    }
}

/// A board with everything that is drawn onto it.
pub struct Field([[Cell; BOARD_WIDTH]; VISIBLE_HEIGHT]);

impl Field {
    /// A board as either player sees it. Snapshots come from the opponent, so nothing in them is
    /// taken for granted.
    pub fn new(snapshot: &BoardSnapshot) -> Self {
        let mut field = Self([[Cell::Empty; BOARD_WIDTH]; VISIBLE_HEIGHT]);
        for (cell, &id) in field.0.iter_mut().flatten().zip(&snapshot.board) {
            *cell = Cell::from_board(id);
        }
        for &position in &snapshot.current_cells {
            if let Some(cell) = field.cell_mut(position) {
                *cell = Cell::block(piece_color(snapshot.current_kind));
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
        field
    }

    /// The player's own board. It also shows the ghost piece and lines that are being cleared.
    pub fn of_player(game: &Game) -> Self {
        let mut field = Self::new(&game.snapshot());
        if game.phase == Phase::Falling && game.settings.ghost {
            field.add_ghost(game.ghost().visible_cells(), game.current.kind);
        }
        if let Some((rows, step)) = game.flashing_rows() {
            let flash = match step {
                // The colour of text is what stands out most from the background.
                0 => Cell::block(Color::Reset),
                1 => Cell::Filled("▓▓", MUTED),
                _ => Cell::Empty,
            };
            for row in rows.iter().filter_map(|row| row.checked_sub(BUFFER_HEIGHT)) {
                field.0[row] = [flash; BOARD_WIDTH];
            }
        }
        field
    }

    fn add_ghost(&mut self, positions: impl IntoIterator<Item = (i32, i32)>, kind: usize) {
        for position in positions {
            if let Some(cell @ Cell::Empty) = self.cell_mut(position) {
                *cell = Cell::Filled("░░", piece_color(kind));
            }
        }
    }

    /// The cell at (row, column), if it is in the visible field.
    fn cell_mut(&mut self, (row, col): (i32, i32)) -> Option<&mut Cell> {
        let row = self.0.get_mut(usize::try_from(row).ok()?)?;
        row.get_mut(usize::try_from(col).ok()?)
    }

    pub fn area(&self) -> Area<'_> {
        Area::new(FIELD_WIDTH, |frame, row| {
            for cell in &self.0[row] {
                cell.draw(frame);
            }
        })
    }
}

/// Draws one of the two lines of a piece, in the middle of `PIECE_WIDTH` columns.
fn draw_piece(frame: &mut Frame, kind: usize, color: Color, line: usize) {
    // The opponent may send anything, or nothing at all.
    let Some([cells, ..]) = PIECE_STATES.get(kind) else {
        if line == 0 {
            frame.put_colored(&format!("{:^PIECE_WIDTH$}", '?'), MUTED);
        }
        return;
    };
    let cols = cells.iter().map(|&[_, col]| col);
    let (left, right) = (cols.clone().min().unwrap_or(0), cols.max().unwrap_or(0));
    let top = cells.iter().map(|&[row, _]| row).min().unwrap_or(0);
    frame.space((PIECE_WIDTH - 2 * (left..=right).count()) / 2);
    for col in left..=right {
        if cells.contains(&[top + line as i32, col]) {
            Cell::block(color).draw(frame);
        } else {
            Cell::Empty.draw(frame);
        }
    }
}

/// Goes above pieces and numbers, in the middle of `width` columns.
pub fn draw_caption(frame: &mut Frame, caption: &str, width: usize) {
    frame.put_colored(&format!("{caption:^width$}"), MUTED);
}

/// The next queue with space on both sides of it: three lines per piece below a caption.
pub fn next_area<'a>(queue: &'a Queue, settings: &Settings, left: usize, right: usize) -> Area<'a> {
    let is_enabled = settings.next_count > 0;
    Area::new(left + PIECE_WIDTH + right, move |frame, row| {
        frame.space(left);
        if row == 0 && is_enabled {
            draw_caption(frame, "NEXT", PIECE_WIDTH);
        }
        let piece = row
            .checked_sub(2)
            .and_then(|row| Some((*queue.next.get(row / 3)?, row % 3)));
        if let Some((kind, line)) = piece {
            draw_piece(frame, kind, piece_color(kind), line);
        }
    })
}

/// Draws the first four rows of the piece on hold: it is two lines below a caption.
pub fn draw_hold(frame: &mut Frame, queue: &Queue, row: usize) {
    match (row, queue.hold) {
        (0, _) => draw_caption(frame, "HOLD", PIECE_WIDTH),
        (2 | 3, Some(kind)) => {
            // Grey until the next piece, because it cannot be swapped back in before.
            let color = if queue.hold_used {
                MUTED
            } else {
                piece_color(kind)
            };
            draw_piece(frame, kind, color, row - 2);
        }
        _ => {}
    }
}

/// What the latest line clear or T-spin was.
pub fn action(game: &Game) -> Vec<String> {
    game.recent_action().map(text::action).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::game::GameMode;
    use crate::game::tests::clear_first_line;

    #[test]
    fn a_piece_keeps_its_colour_when_it_locks() {
        let mut snapshot = Game::new(GameMode::Versus, &Settings::default()).snapshot();
        snapshot.current_cells = vec![(3, 4)];
        for (kind, &color) in palette::PIECES.iter().enumerate() {
            snapshot.current_kind = kind;
            snapshot.board[0] = kind as u8 + 1;
            let Field(cells) = Field::new(&snapshot);
            assert_eq!([cells[3][4], cells[0][0]], [Cell::block(color); 2]);
        }
        snapshot.board[0] = GARBAGE_CELL;
        assert_eq!(Field::new(&snapshot).0[0][0], Cell::block(MUTED));
    }

    #[test]
    fn a_held_piece_that_is_not_available_yet_is_grey() {
        let mut game = Game::new(GameMode::Marathon, &Settings::default());
        game.hold = Some(0);
        for (hold_used, color) in [(false, piece_color(0)), (true, MUTED)] {
            game.hold_used = hold_used;
            let mut expected = Frame::default();
            draw_piece(&mut expected, 0, color, 0);
            let mut frame = Frame::default();
            draw_hold(&mut frame, &game.queue(), 2);
            for frame in [&mut frame, &mut expected] {
                frame.end_line();
            }
            assert!(frame.lines().eq(expected.lines()));
        }
    }

    #[test]
    fn full_lines_flash_before_they_go() {
        let mut game = Game::new(GameMode::Marathon, &Settings::default());
        let mut now = clear_first_line(&mut game);
        for flash in [
            Cell::block(Color::Reset),
            Cell::Filled("▓▓", MUTED),
            Cell::Empty,
        ] {
            let Field(cells) = Field::of_player(&game);
            assert_eq!(cells[VISIBLE_HEIGHT - 1], [flash; BOARD_WIDTH]);
            now += Duration::from_millis(100);
            game.update(now);
        }
    }
}
