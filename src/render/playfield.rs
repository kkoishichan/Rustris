use crossterm::style::Color;

use super::layout::{Column, DrawRow, FIELD_WIDTH, Screen};
use super::palette::{self, ACCENT, ALERT, MUTED};
use super::{Panel, text};
use crate::game::{BOARD_WIDTH, BUFFER_HEIGHT, EMPTY, GARBAGE_CELL, PIECE_STATES, VISIBLE_HEIGHT};
use crate::game::{BoardSnapshot, Game, GameMode, Phase};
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
struct Field([[Cell; BOARD_WIDTH]; VISIBLE_HEIGHT]);

impl Field {
    /// A board as either player sees it. Snapshots come from the opponent, so nothing in them is
    /// taken for granted.
    fn new(snapshot: &BoardSnapshot) -> Self {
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

    /// The player's own board. It also shows the ghost piece and lines that are being cleared.
    fn of_player(game: &Game) -> Self {
        let mut field = Self::new(&game.snapshot());
        if game.phase == Phase::Falling && game.settings.ghost {
            for position in game.ghost().visible_cells() {
                if let Some(cell @ Cell::Empty) = field.cell_mut(position) {
                    *cell = Cell::Filled("░░", piece_color(game.current.kind));
                }
            }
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

    /// The cell at (row, column), if it is in the visible field.
    fn cell_mut(&mut self, (row, col): (i32, i32)) -> Option<&mut Cell> {
        let row = self.0.get_mut(usize::try_from(row).ok()?)?;
        row.get_mut(usize::try_from(col).ok()?)
    }

    fn draw_row(&self, frame: &mut Frame, row: usize) {
        for cell in &self.0[row] {
            cell.draw(frame);
        }
    }
}

/// Draws one of the two lines of a piece preview.
fn draw_preview(frame: &mut Frame, kind: usize, color: Color, line: usize) {
    let cells = &PIECE_STATES[kind][0];
    let top = cells.iter().map(|&[row, _]| row).min().unwrap_or(0);
    frame.space(2);
    for col in -1..3 {
        if cells.contains(&[top + line as i32, col]) {
            Cell::block(color).draw(frame);
        } else {
            Cell::Empty.draw(frame);
        }
    }
}

/// The area left of the board: the next queue, three lines per piece below a caption.
fn draw_next(frame: &mut Frame, game: &Game, row: usize) {
    if row == 0 && !game.next_queue.is_empty() {
        frame.put_colored("  NEXT", MUTED);
    }
    let piece = row
        .checked_sub(2)
        .and_then(|row| Some((*game.next_queue.get(row / 3)?, row % 3)));
    if let Some((kind, line @ 0..=1)) = piece {
        draw_preview(frame, kind, piece_color(kind), line);
    }
}

/// The area right of the board. Everything in it has a fixed place, so nothing jumps around.
struct Side<'a> {
    game: &'a Game,
    stats: Vec<(&'static str, String)>,
    /// The latest line clear or T-spin.
    action: Vec<String>,
    opponent: Vec<(&'static str, String)>,
}

impl<'a> Side<'a> {
    fn new(game: &'a Game, opponent: Option<&BoardSnapshot>) -> Self {
        let time = game.time_remaining().unwrap_or(game.elapsed());
        let time = ("TIME", text::time(time));
        let score = ("SCORE", game.score.to_string());
        let lines = match game.goal() {
            Some(goal) => ("LINES", format!("{} / {goal}", game.lines)),
            None => ("LINES", game.lines.to_string()),
        };
        let level = ("LEVEL", game.level.to_string());
        Self {
            game,
            stats: match game.mode {
                GameMode::Marathon | GameMode::Endless | GameMode::Versus => {
                    vec![score, lines, level]
                }
                GameMode::Sprint => vec![time, lines, level],
                GameMode::Ultra => vec![time, score, lines, level],
            },
            action: game.recent_action().map(text::action).unwrap_or_default(),
            opponent: opponent.map_or_else(Vec::new, |opponent| {
                vec![
                    ("OPPONENT", String::new()),
                    ("SCORE", opponent.score.to_string()),
                    ("LINES", opponent.lines.to_string()),
                ]
            }),
        }
    }

    fn draw_row(&self, frame: &mut Frame, row: usize) {
        let draw_stat = |frame: &mut Frame, stat: Option<&(&str, String)>| {
            if let Some((name, value)) = stat {
                frame.put_colored(&format!("  {name:<5} "), MUTED);
                frame.put(value);
            }
        };
        match row {
            0 if self.game.settings.hold_enabled => frame.put_colored("  HOLD", MUTED),
            2 | 3 => {
                if let Some(kind) = self.game.hold {
                    // Grey until the next piece, because it cannot be swapped back in before.
                    let available = !self.game.hold_used;
                    let color = if available { piece_color(kind) } else { MUTED };
                    draw_preview(frame, kind, color, row - 2);
                }
            }
            5..=8 => draw_stat(frame, self.stats.get(row - 5)),
            10..=15 => {
                if let Some(line) = self.action.get(row - 10) {
                    frame.space(2);
                    frame.put_colored(line, ACCENT);
                }
            }
            17.. => draw_stat(frame, self.opponent.get(row - 17)),
            _ => {}
        }
    }
}

/// The screen during a game. In versus mode, the opponent's board is on the right. `keys` tells which
/// keys to press.
pub fn playfield(frame: &mut Frame, game: &Game, opponent: Option<&BoardSnapshot>, keys: &str) {
    let stats = Side::new(game, opponent);
    let side = Box::new(|frame: &mut Frame, row| stats.draw_row(frame, row));
    draw(frame, game, opponent, &Field::of_player(game), side, keys);
    frame.captures_mouse = true;
}

/// The same with a menu in place of the numbers, so that the player does not lose sight of the match.
pub fn playfield_with_menu<T: Copy + PartialEq>(
    frame: &mut Frame,
    game: &Game,
    opponent: Option<&BoardSnapshot>,
    menu: &Panel<T>,
    cursor: T,
) {
    let (own, side) = (Field::of_player(game), menu.rows(cursor));
    draw(frame, game, opponent, &own, side, menu.key_hints());
}

/// The same with the result of a game. Nothing is going to land or to be cleared any more.
pub fn playfield_with_result<T: Copy + PartialEq>(
    frame: &mut Frame,
    game: &Game,
    opponent: Option<&BoardSnapshot>,
    result: &Panel<T>,
    cursor: T,
) {
    let (own, side) = (Field::new(&game.snapshot()), result.rows(cursor));
    draw(frame, game, opponent, &own, side, result.key_hints());
}

fn draw(
    frame: &mut Frame,
    game: &Game,
    opponent: Option<&BoardSnapshot>,
    own: &Field,
    side: DrawRow,
    keys: &str,
) {
    let is_versus = game.mode == GameMode::Versus;
    let mut columns = vec![Column {
        name: if is_versus {
            "YOU"
        } else {
            text::mode(game.mode)
        },
        width: FIELD_WIDTH,
        draw_row: Box::new(|frame, row| own.draw_row(frame, row)),
    }];
    let garbage = (game.pending_garbage() as usize).min(VISIBLE_HEIGHT);
    let other = opponent.map(Field::new);
    let mut second = None;
    if is_versus {
        // A bar as high as the garbage that is on its way.
        columns.push(Column {
            name: "",
            width: 1,
            draw_row: Box::new(|frame, row| {
                if row >= VISIBLE_HEIGHT - garbage {
                    frame.put_colored("█", ALERT);
                }
            }),
        });
        second = Some(Column {
            name: "OPPONENT",
            width: FIELD_WIDTH,
            draw_row: Box::new(|frame, row| {
                if let Some(other) = &other {
                    other.draw_row(frame, row);
                }
            }),
        });
    }
    Screen {
        left: Some(Box::new(|frame, row| draw_next(frame, game, row))),
        columns,
        side: Some(side),
        second,
        keys,
    }
    .draw(frame);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::game::Settings;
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
            draw_preview(&mut expected, 0, color, 0);
            let mut frame = Frame::default();
            Side::new(&game, None).draw_row(&mut frame, 2);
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
