use std::time::Duration;

use crossterm::style::Color;

use super::palette::{ACCENT, ALERT, EMBERS, FAINT, LIGHT_TEXT, MUTED, PANE, QUIET, STRIPE, TEXT};
use super::palette::{ghost_color, light_color, piece_color, stone_color};
use crate::game::{BOARD_WIDTH, Piece, VISIBLE_HEIGHT};
use crate::render::board::{Cell, blocks_of};
use crate::render::letters::{Font, quarters};
use crate::render::surface::{Board, Ink, Surface};
use crate::terminal::Frame;

/// How often a full line changes its look before it goes, and an old stack while it fades.
const FLASH_STEPS: f32 = 3.0;
const FADE_STEPS: f32 = 3.0;
/// How long a piece is brighter after a hard drop.
const GLOW_TIME: Duration = Duration::from_millis(80);

/// Draws with characters, on whatever background there is.
pub struct Canvas<'a> {
    pub frame: &'a mut Frame,
}

impl Canvas<'_> {
    pub fn put(&mut self, x: i32, row: i32, symbol: char, color: Color) {
        if let Some(cell) = self.frame.cell_at(x, row) {
            let is_on_pane = color == TEXT && cell.background == PANE;
            let color = if is_on_pane { LIGHT_TEXT } else { color };
            (cell.symbol, cell.color) = (symbol, color);
        }
    }

    /// Fills so many columns and rows of cells.
    pub fn fill(&mut self, (x, row): (i32, i32), (width, height): (i32, i32), color: Color) {
        for row in row..row + height {
            for x in x..x + width {
                self.put(x, row, '█', color);
            }
        }
    }

    /// Fills a pixel, which is half a cell. The other half has the same colour or none.
    fn dot(&mut self, x: i32, y: i32, color: Color) {
        let row = y.div_euclid(2);
        let [half, other] = if y.rem_euclid(2) == 0 {
            ['▀', '▄']
        } else {
            ['▄', '▀']
        };
        let is_filled = |symbol| symbol == other || symbol == '█';
        let cell = self.frame.cell_at(x, row);
        let is_whole = cell.is_some_and(|cell| is_filled(cell.symbol) && cell.color == color);
        self.put(x, row, if is_whole { '█' } else { half }, color);
    }

    /// Fills the upper and the lower half of a cell. Shades are only possible if both are the same.
    fn halves(&mut self, (x, row): (i32, i32), halves: [Fill; 2]) {
        if self.frame.is_monochrome && halves[0] != halves[1] {
            // A background of its own would only turn the cell upside down.
            let is_solid = |fill: Fill| fill.is_some_and(|(shade, _)| shade == '█');
            let symbol = match halves.map(is_solid) {
                [true, true] => '█',
                [true, false] => '▀',
                [false, true] => '▄',
                [false, false] => return,
            };
            return self.put(x, row, symbol, TEXT);
        }
        let (symbol, color, behind) = match halves {
            [None, None] => return,
            [Some((_, color)), None] => ('▀', color, None),
            [None, Some((_, color))] => ('▄', color, None),
            [Some(upper), Some(lower)] if upper == lower => (upper.0, upper.1, None),
            // The colour of text cannot be behind something.
            [Some((_, upper)), Some((_, TEXT))] => ('▄', TEXT, Some(upper)),
            [Some((_, upper)), Some((_, lower))] => ('▀', upper, Some(lower)),
        };
        self.put(x, row, symbol, color);
        if let (Some(cell), Some(color)) = (self.frame.cell_at(x, row), behind) {
            cell.background = color;
        }
    }
}

fn color_of(ink: Ink) -> Color {
    match ink {
        Ink::Normal => TEXT,
        Ink::Muted => MUTED,
        Ink::Quiet => QUIET,
        Ink::Accent => ACCENT,
        Ink::Alert => ALERT,
    }
}

/// What fills a cell of a board, unless it is empty: a shade and its colour.
type Fill = Option<(char, Color)>;

fn look(cell: Cell) -> Fill {
    match cell {
        Cell::Empty => None,
        Cell::Block(kind) | Cell::Falling(kind) => Some(('█', piece_color(kind))),
        Cell::Garbage => Some(('█', MUTED)),
        Cell::Ghost(kind) => Some(('▒', piece_color(kind))),
        Cell::Full(progress) => match (progress * FLASH_STEPS) as u32 {
            // The colour of text is what stands out most from the background.
            0 => Some(('█', TEXT)),
            1 => Some(('▓', MUTED)),
            _ => None,
        },
        Cell::Fading(_, progress) => match (progress * FADE_STEPS) as u32 {
            0 => Some(('▓', MUTED)),
            1 => Some(('▒', MUTED)),
            _ => Some(('░', MUTED)),
        },
    }
}

/// The same for blocks that can begin in the middle of a row. There are no shades for half a character,
/// so these are colours that look like them in front of something dark.
fn flat_look(cell: Cell) -> Fill {
    let (shade, color) = look(cell)?;
    let color = match (cell, shade) {
        (Cell::Ghost(kind), _) => ghost_color(kind),
        (_, '▒') => FAINT,
        (_, '░') => PANE,
        _ => color,
    };
    Some(('█', color))
}

impl Surface for Canvas<'_> {
    fn size(&self) -> (i32, i32) {
        let (width, rows) = self.frame.size();
        (width as i32, 2 * rows as i32)
    }

    fn quarters(&mut self, x: i32, row: i32, parts: usize, ink: Ink) {
        self.put(x, row, quarters(parts), color_of(ink));
    }

    fn print(&mut self, x: i32, row: i32, text: &str, ink: Ink) {
        for (x, symbol) in (x..).zip(text.chars()) {
            self.put(x, row, symbol, color_of(ink));
        }
    }

    fn pane(&mut self, (x, y): (i32, i32), (width, height): (i32, i32), ink: Ink) {
        let color = if ink == Ink::Alert { EMBERS } else { PANE };
        for row in y.div_euclid(2)..(y + height).div_euclid(2) {
            for x in x..x + width {
                if let Some(cell) = self.frame.cell_at(x, row) {
                    cell.background = color;
                }
            }
        }
    }

    fn meter(&mut self, (x, y): (i32, i32), width: i32, part: f32, font: Font) {
        let row = (y + (font.height() - 1) / 2).div_euclid(2);
        let done = (part * width as f32).round() as i32;
        let is_large = font != Font::Plain;
        for i in 0..width {
            let (symbol, color) = if i < done {
                ('━', ACCENT)
            } else {
                ('─', FAINT)
            };
            self.put(x + i, row, if is_large { '▀' } else { symbol }, color);
        }
        if is_large {
            // Something to take hold of.
            let left = x + done.clamp(1, width - 1) - 1;
            for y in 2 * row - 1..2 * row + 2 {
                self.dot(left, y, ACCENT);
                self.dot(left + 1, y, ACCENT);
            }
        }
    }

    fn board(&mut self, (x, y): (i32, i32), board: &Board) {
        self.write_word((x, y), board);
        let (top, block) = (y.div_euclid(2), board.block);
        let end = x + block * BOARD_WIDTH as i32;
        let floor = top + block * VISIBLE_HEIGHT as i32 / 2;
        let dropped = board.drop.filter(|(_, age)| *age < GLOW_TIME);
        if let Some((_, age)) = dropped {
            self.refresh_after(GLOW_TIME - age);
        }
        let dropped = dropped.map(|(drop, _)| drop.piece.visible_cells());
        let has_shades = block % 2 == 0 || self.frame.is_monochrome;
        let fill = |x: i32, y: i32| {
            let place = (y.div_euclid(block), x / block);
            let cells = match place.0 {
                0.. => board.field.rows.get(place.0 as usize)?,
                -1 => &board.field.entry,
                _ => return None,
            };
            match cells[place.1 as usize] {
                Cell::Block(kind) | Cell::Falling(kind) if board.is_lost => {
                    Some(('█', stone_color(kind)))
                }
                Cell::Block(kind) if dropped.is_some_and(|cells| cells.contains(&place)) => {
                    Some(('█', light_color(kind)))
                }
                Cell::Garbage if place.0 % 2 == 0 => Some(('█', STRIPE)),
                cell if has_shades => look(cell),
                cell => flat_look(cell),
            }
        };
        for row in top - (block + 1) / 2..floor {
            let down = 2 * row - y;
            for right in 0..end - x {
                let halves = [fill(right, down), fill(right, down + 1)];
                self.halves((x + right, row), halves);
            }
        }

        // These lines touch the blocks: they are at the edges of their characters.
        let (walls, color) = if board.is_in_danger {
            (['▐', '▌'], ALERT)
        } else {
            (['▕', '▏'], MUTED)
        };
        for row in top..floor {
            self.put(x - 1, row, walls[0], color);
            self.put(end, row, walls[1], color);
        }
        // It fills up on the way to the goal.
        let done = board.progress.unwrap_or(0.0) * (end - x) as f32;
        let done = x + done.round() as i32;
        for x in x..end {
            self.put(x, floor, if x < done { '▀' } else { '▔' }, color);
        }
    }

    fn piece(&mut self, (x, y): (i32, i32), block: i32, piece: &Piece, is_usable: bool) {
        let color = if is_usable {
            piece_color(piece.kind)
        } else {
            MUTED
        };
        for [down, right] in blocks_of(piece).into_iter().flatten() {
            let (x, y) = (x + block * right as i32, y + block * down as i32);
            for (x, y) in (y..y + block).flat_map(|y| (x..x + block).map(move |x| (x, y))) {
                self.dot(x, y, color);
            }
        }
    }

    fn steps(&self) -> [f32; 2] {
        [FLASH_STEPS, FADE_STEPS]
    }

    fn refresh_after(&mut self, time: Duration) {
        self.frame.refresh_after(time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::KIND_COUNT;
    use crate::render::board::Field;

    #[test]
    fn a_piece_keeps_its_colour_when_it_locks() {
        for kind in 0..KIND_COUNT {
            assert_eq!(look(Cell::Falling(kind)), look(Cell::Block(kind)));
            assert_ne!(look(Cell::Block(kind)), look(Cell::Garbage));
        }
    }

    #[test]
    fn pieces_can_begin_in_the_middle_of_a_row() {
        // An O whose blocks have three pixels in every direction.
        for (y, expected) in [(0, ["██████"; 3]), (1, ["▄▄▄▄▄▄", "██████", "██████"])]
        {
            let mut frame = Frame::new((6, 4));
            Canvas { frame: &mut frame }.piece((0, y), 3, &Piece::new(1), true);
            assert_eq!(frame.text()[..3], expected, "{y}");
            let mut cells = frame.rows().flatten().filter(|cell| cell.symbol != ' ');
            assert!(
                cells.all(|cell| cell.color == piece_color(1) && cell.background == Color::Reset)
            );
        }
    }

    #[test]
    fn lines_of_garbage_can_be_counted() {
        for (block, expected) in [(2, ["", "▇", "▇"]), (3, ["▄", "▀", "█"])] {
            let mut frame = Frame::new((1, 3));
            Canvas { frame: &mut frame }.garbage((0, 6), (1, block), 2);
            assert_eq!(frame.text(), expected, "{block}");
        }
    }

    #[test]
    fn meters_show_how_much_there_is() {
        for font in [Font::Plain, Font::Small] {
            let filled = [0.0, 0.5, 1.0].map(|part| {
                let mut frame = Frame::new((12, 4));
                Canvas { frame: &mut frame }.meter((0, 0), 12, part, font);
                let colors = frame.rows().flatten().map(|cell| cell.color);
                colors.filter(|color| *color == ACCENT).count()
            });
            assert!(filled.is_sorted_by(|a, b| a < b), "{filled:?} {font:?}");
        }
    }

    /// A board beside the left edge of a window.
    fn drawn(field: &Field, block: i32, is_monochrome: bool) -> Frame {
        let mut frame = Frame::new((42, 41));
        frame.is_monochrome = is_monochrome;
        let board = Board {
            field,
            block,
            word: None,
            progress: None,
            is_in_danger: false,
            is_lost: false,
            drop: None,
        };
        Canvas { frame: &mut frame }.board((1, 0), &board);
        frame
    }

    /// If they have three pixels in every direction, every other one ends in the middle of a row.
    #[test]
    fn boards_can_have_blocks_of_every_size() {
        // A block on the floor, and one above it where a piece could land.
        let mut field = Field::EMPTY;
        (field.rows[18][0], field.rows[19][0]) = (Cell::Ghost(0), Cell::Block(0));
        for (block, ghost) in [
            (2, piece_color(0)),
            (3, ghost_color(0)),
            (4, piece_color(0)),
        ] {
            let mut frame = drawn(&field, block, false);
            let height = block * VISIBLE_HEIGHT as i32;
            let colors = (height - 3 * block..height).map(|y| {
                let cell = frame.cell_at(1, y / 2).unwrap();
                match (cell.symbol, y % 2) {
                    (' ', _) | ('▀', 1) | ('▄', 0) => cell.background,
                    _ => cell.color,
                }
            });
            let expected = [Color::Reset, ghost, piece_color(0)];
            let expected = expected.map(|color| vec![color; block as usize]);
            assert_eq!(colors.collect::<Vec<_>>(), expected.concat(), "{block}");
        }
    }

    #[test]
    fn a_ghost_does_not_need_colours() {
        let mut field = Field::EMPTY;
        field.rows[18] = [Cell::Ghost(0); BOARD_WIDTH];
        field.rows[19] = [Cell::Block(0); BOARD_WIDTH];
        for (block, expected) in [(2, "▒█"), (3, "▒▄█"), (4, "▒▒██")] {
            let mut frame = drawn(&field, block, true);
            let floor = block * VISIBLE_HEIGHT as i32 / 2;
            let column = (floor - block..floor).map(|row| *frame.cell_at(1, row).unwrap());
            let column: Vec<_> = column.collect();
            let symbols: String = column.iter().map(|cell| cell.symbol).collect();
            assert_eq!(symbols, expected, "{block}");
            assert!(column.iter().all(|cell| cell.background == Color::Reset));
        }
    }
}
