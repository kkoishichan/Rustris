use super::layout::{Area, Column, GAP, PANEL_WIDTH, Screen};
use super::palette::{ACCENT, MUTED};
use super::playfield::{Field, action, draw_hold, next_area};
use super::{Panel, text};
use crate::game::{Game, GameMode, VISIBLE_HEIGHT};
use crate::terminal::Frame;

/// The area right of the board. Everything in it has a fixed place, so nothing jumps around.
struct Side<'a> {
    game: &'a Game,
    stats: Vec<(&'static str, String)>,
    action: Vec<String>,
}

impl<'a> Side<'a> {
    fn new(game: &'a Game) -> Self {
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
            action: action(game),
        }
    }

    fn draw_row(&self, frame: &mut Frame, row: usize) {
        frame.space(GAP);
        match row {
            0..=3 if self.game.settings.hold_enabled => draw_hold(frame, &self.game.queue(), row),
            5..=8 => {
                if let Some((name, value)) = self.stats.get(row - 5) {
                    frame.put_colored(&format!("{name:<5} "), MUTED);
                    frame.put(value);
                }
            }
            10.. => {
                if let Some(line) = self.action.get(row - 10) {
                    frame.put_colored(line, ACCENT);
                }
            }
            _ => {}
        }
    }
}

/// The screen during a solo game. `keys` tells which keys to press.
pub fn playfield(frame: &mut Frame, game: &Game, keys: &str) {
    let side = Side::new(game);
    let side = Area::new(PANEL_WIDTH, |frame, row| side.draw_row(frame, row));
    draw(frame, game, &Field::of_player(game), side, keys);
    frame.captures_mouse = true;
}

/// The same with the result in place of the numbers. Nothing is going to land or to be cleared any
/// more.
pub fn playfield_with_result<T: Copy + PartialEq>(
    frame: &mut Frame,
    game: &Game,
    result: &Panel<T>,
    cursor: T,
) {
    let side = result.area(cursor, PANEL_WIDTH, VISIBLE_HEIGHT);
    let field = Field::new(&game.snapshot());
    draw(frame, game, &field, side, result.key_hints());
}

fn draw(frame: &mut Frame, game: &Game, field: &Field, side: Area, keys: &str) {
    Screen {
        left: next_area(&game.queue(), &game.settings, GAP, GAP),
        columns: vec![Column {
            name: text::mode(game.mode),
            area: field.area(),
        }],
        right: side,
        keys,
    }
    .draw(frame);
}
