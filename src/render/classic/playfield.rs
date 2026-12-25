use crossterm::style::Color;

use super::canvas::Canvas;
use super::layout::{Area, FIELD_WIDTH, PIECE_HEIGHT, PIECE_WIDTH};
use super::palette::{MUTED, TEXT, piece_color};
use crate::game::{Queue, Settings};
use crate::render::board::{Cell, Field, blocks_of, columns_of};

const BLOCK: &str = "██";
/// How often a full line changes its look before it goes, and an old stack while it fades.
pub const FLASH_STEPS: f32 = 3.0;
pub const FADE_STEPS: f32 = 3.0;

/// The two characters of a cell and their colour. There is nothing to draw for an empty one.
fn look(cell: Cell) -> Option<(&'static str, Color)> {
    match cell {
        Cell::Empty => None,
        Cell::Block(kind) | Cell::Falling(kind) => Some((BLOCK, piece_color(kind))),
        Cell::Garbage => Some((BLOCK, MUTED)),
        Cell::Ghost(kind) => Some(("▒▒", piece_color(kind))),
        Cell::Full(progress) => match (progress * FLASH_STEPS) as u32 {
            // The colour of text is what stands out most from the background.
            0 => Some((BLOCK, TEXT)),
            1 => Some(("▓▓", MUTED)),
            _ => None,
        },
        Cell::Fading(_, progress) => match (progress * FADE_STEPS) as u32 {
            0 => Some(("▓▓", MUTED)),
            1 => Some(("▒▒", MUTED)),
            _ => Some(("░░", MUTED)),
        },
    }
}

/// The inside of a board.
pub fn field_area(field: &Field) -> Area<'_> {
    Area::new(FIELD_WIDTH, |canvas| {
        for (row, cells) in field.0.iter().enumerate() {
            for (column, &cell) in cells.iter().enumerate() {
                if let Some((symbols, color)) = look(cell) {
                    canvas.put(row, 2 * column, symbols, color);
                }
            }
        }
    })
}

/// Draws a piece in the middle of the canvas.
fn draw_piece(canvas: &mut Canvas, kind: usize, color: Color) {
    let Some(blocks) = blocks_of(kind) else {
        return;
    };
    let margin = PIECE_WIDTH.saturating_sub(2 * columns_of(&blocks)) / 2;
    for [row, column] in blocks {
        canvas.put(row, margin + 2 * column, BLOCK, color);
    }
}

/// Goes above pieces and numbers.
pub fn draw_caption(canvas: &mut Canvas, row: usize, caption: &str) {
    canvas.put_centered(row, caption, MUTED);
}

/// The next queue with space on both sides of it: three lines per piece below a caption.
pub fn next_area<'a>(queue: &'a Queue, settings: &Settings, left: usize, right: usize) -> Area<'a> {
    let is_enabled = settings.next_count > 0;
    Area::new(left + PIECE_WIDTH + right, move |canvas| {
        let mut canvas = canvas.part(0, left, canvas.height, PIECE_WIDTH);
        if is_enabled {
            draw_caption(&mut canvas, 0, "NEXT");
        }
        for (i, &kind) in queue.next.iter().enumerate() {
            let mut place = canvas.part(2 + 3 * i, 0, PIECE_HEIGHT, PIECE_WIDTH);
            draw_piece(&mut place, kind, piece_color(kind));
        }
    })
}

/// Draws the piece on hold, two lines below a caption. This takes four rows.
pub fn draw_hold(canvas: &mut Canvas, queue: &Queue) {
    draw_caption(canvas, 0, "HOLD");
    if let Some(kind) = queue.hold {
        // Grey until the next piece, because it cannot be swapped back in before.
        let color = if queue.hold_used {
            MUTED
        } else {
            piece_color(kind)
        };
        draw_piece(
            &mut canvas.part(2, 0, PIECE_HEIGHT, PIECE_WIDTH),
            kind,
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::KIND_COUNT;
    use crate::terminal::Frame;

    #[test]
    fn a_piece_keeps_its_colour_when_it_locks() {
        for kind in 0..KIND_COUNT {
            assert_eq!(look(Cell::Falling(kind)), look(Cell::Block(kind)));
            assert_ne!(look(Cell::Block(kind)), look(Cell::Garbage));
        }
    }

    #[test]
    fn a_held_piece_that_is_not_available_yet_is_grey() {
        for (hold_used, color) in [(false, piece_color(0)), (true, MUTED)] {
            let queue = Queue {
                hold: Some(0),
                hold_used,
                ..Queue::default()
            };
            let mut frame = Frame::new((PIECE_WIDTH, 4));
            draw_hold(&mut Canvas::new(&mut frame), &queue);
            let piece = frame.rows().nth(2).unwrap();
            assert!(piece.iter().all(|cell| cell.color == color));
        }
    }
}
