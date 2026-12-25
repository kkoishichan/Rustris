//! Boards are panes of frosted glass, so the landscape goes on behind them.

use std::time::Duration;

use super::brush::Brush;
use super::color::Rgb;
use super::look::{ACCENT, ALERT, BLOSSOM, GHOST_DENSITY, PAPER, STONE, piece_color};
use super::motion::{wave, wave_in_row};
use crate::game::{BOARD_WIDTH, HardDrop, VISIBLE_HEIGHT};
use crate::render::board::{Cell, Field};
use crate::render::noise::noise;
use crate::render::surface::{Board, Surface};

const ROWS: i32 = VISIBLE_HEIGHT as i32;
const COLUMNS: i32 = BOARD_WIDTH as i32;
/// How dark the glass is.
const GLASS: f32 = 0.6;
/// How much of the light of the sun there is on its edges.
const EDGE: f32 = 0.4;
/// How often a full line changes its look before it goes: it flashes twice and then opens from the
/// middle.
pub const FLASH_STEPS: f32 = 7.0;
/// How often an old stack looks different while it fades.
pub const FADE_STEPS: f32 = 15.0;
/// Lines of a board that can be seen in the water below it. The word on a board is above them.
const MIRRORED: i32 = 8;

impl Brush<'_> {
    pub fn draw_board(&mut self, place: (i32, i32), board: &Board) {
        if self.depth > 0 {
            // It is still on its way out of the water.
            let behind = self.picture.clone();
            self.stand(place, board);
            let floor = (place.1 + board.block * ROWS) / 2;
            self.picture.sink(&behind, self.depth, floor + 1);
            return;
        }
        self.stand(place, board);
        if self.has_water {
            self.mirror(place, board.block);
        }
    }

    /// The board without what is around it.
    fn stand(&mut self, (x, y): (i32, i32), board: &Board) {
        let block = board.block;
        let (width, height) = (block * COLUMNS, block * ROWS);
        let ink = self.look.ink;
        // Pieces come in above it.
        self.reserve((x, y - block), (width, block));
        // In a match, there is another board on the right.
        let glass = &mut self.glass[usize::from(2 * x > self.picture.width)];
        self.picture
            .frost(glass, (x, y), (width, height), ink, GLASS);
        self.write_word((x, y), board);
        if let Some((drop, age)) = board.drop {
            self.trail((x, y), block, board.field, drop, age);
        }
        // A stack that has reached the top turns to stone from below.
        let stone_lines = if board.is_lost {
            let step = self.clock.step(self.age, 2 * ROWS);
            step.map_or(ROWS, |step| step / 2)
        } else {
            0
        };
        self.field((x, y), block, board.field, stone_lines);

        let danger = if board.is_in_danger {
            self.clock.pulse()
        } else {
            0.0
        };
        let color = self.look.rim().mix(ALERT, danger);
        let part = EDGE + (1.0 - EDGE) * danger;
        for x in [x - 1, x + width] {
            self.picture.shade((x, y), (1, height), color, part);
        }
        let floor = y + height;
        self.picture
            .shade((x - 1, floor), (width + 2, 1), color, part);
        // It fills up on the way to the goal.
        let done = board.progress.unwrap_or(0.0) * width as f32;
        let size = (done.round() as i32, 1);
        self.picture.paint((x, floor), size, ACCENT);
    }

    /// The cells of a board. Of the blocks there, those in the lowest lines have turned to stone.
    fn field(&mut self, (x, y): (i32, i32), block: i32, field: &Field, stone_lines: i32) {
        // Light comes from above, so it does not get into holes.
        let mut is_covered = [false; BOARD_WIDTH];
        let mut cells_above = [Cell::Empty; BOARD_WIDTH];
        let rows = std::iter::once(&field.entry).chain(&field.rows);
        for (down, cells) in (-1..).zip(rows) {
            for (right, &cell) in cells.iter().enumerate() {
                let above = cells_above[right];
                let is_open = !is_covered[right];
                is_covered[right] |= matches!(cell, Cell::Block(_) | Cell::Garbage | Cell::Full(_));
                let corner = (x + block * right as i32, y + block * down);
                // A piece that is coming in belongs to the uppermost line.
                let is_stone = down.max(0) >= ROWS - stone_lines;
                match cell {
                    Cell::Empty => {}
                    Cell::Full(progress) => self.flash(corner, block, right, progress),
                    Cell::Fading(kind, progress) => self.fade(corner, block, down, kind, progress),
                    Cell::Ghost(kind) => {
                        let is_top = !matches!(above, Cell::Falling(_) | Cell::Ghost(_));
                        self.block(corner, block, piece_color(kind), is_top, GHOST_DENSITY);
                    }
                    Cell::Falling(kind) => {
                        let is_top = !matches!(above, Cell::Falling(_));
                        self.stack(corner, block, piece_color(kind), is_top, is_stone);
                    }
                    Cell::Block(kind) => {
                        self.stack(corner, block, piece_color(kind), is_open, is_stone);
                    }
                    Cell::Garbage => {
                        self.stack(corner, block, STONE, is_open, is_stone);
                        // So one can count the lines.
                        let below = (corner.0, corner.1 + block - 1);
                        self.picture.shade(below, (block, 1), self.look.ink, 0.3);
                    }
                }
            }
            cells_above = *cells;
        }
    }

    /// Light falls on its upper edge only if there is nothing above it. So the surface of the stack,
    /// the one thing that a player has to see, is the brightest line on the board. If it is not solid
    /// (`density` below 1), one can see through it.
    fn block(&mut self, (x, y): (i32, i32), size: i32, color: Rgb, is_lit: bool, density: f32) {
        // Where there is room for it, one can tell the blocks apart.
        let shade = if size > 3 { 0.13 } else { 0.0 };
        for (down, right) in (0..size).flat_map(|down| (0..size).map(move |right| (down, right))) {
            let color = if is_lit && down == 0 {
                color.mix(PAPER, 0.5)
            } else if down == size - 1 || right == size - 1 {
                color.mix(Rgb::BLACK, shade)
            } else {
                color
            };
            self.picture.blend(x + right, y + down, color, density);
        }
    }

    fn stack(&mut self, corner: (i32, i32), size: i32, color: Rgb, is_lit: bool, is_stone: bool) {
        let color = if is_stone {
            let stone = STONE.mix(self.look.land, 0.25);
            stone.mix(self.look.ink, 0.15 + 0.35 * color.light())
        } else {
            color
        };
        self.block(corner, size, color, is_lit, 1.0);
    }

    /// A cell of a full line.
    fn flash(&mut self, corner: (i32, i32), size: i32, right: usize, progress: f32) {
        let step = (progress * FLASH_STEPS) as usize;
        let from_middle = right.max(BOARD_WIDTH - 1 - right) - BOARD_WIDTH / 2;
        // From the third step on, one more cell is gone on both sides with each of them.
        if from_middle + 2 > step {
            let color = if step == 0 { Rgb::WHITE } else { self.look.sun };
            self.picture.paint(corner, (size, size), color);
        }
    }

    /// A block of an old stack. It falls apart pixel by pixel, the upper ones first.
    fn fade(&mut self, (x, y): (i32, i32), size: i32, down: i32, kind: usize, progress: f32) {
        let color = piece_color(kind).mix(BLOSSOM, 0.35 + 0.4 * progress);
        let color = color.mix(self.look.ink, 0.45);
        let start = 0.55 * down as f32 / ROWS as f32;
        for (x, y) in (y..y + size).flat_map(|y| (x..x + size).map(move |x| (x, y))) {
            let end = start + 0.45 * noise(61, (y * self.picture.width + x) as usize);
            if progress < end {
                self.picture.dot(x, y, color);
            }
        }
    }

    /// The way of a hard drop glows for a moment, brighter the closer it is to where that has ended.
    fn trail(
        &mut self,
        (x, y): (i32, i32),
        block: i32,
        field: &Field,
        drop: &HardDrop,
        age: Duration,
    ) {
        const STRENGTHS: [f32; 3] = [0.42, 0.2, 0.08];
        let Some(step) = self.clock.step(age, STRENGTHS.len() as i32) else {
            return;
        };
        let color = piece_color(drop.piece.kind);
        let blocks = drop.piece.visible_cells();
        for column in 0..COLUMNS {
            let rows = blocks.iter().filter(|(_, other)| *other == column);
            let Some(top) = rows.map(|(row, _)| *row).min() else {
                continue;
            };
            for down in (top - drop.rows).max(0)..top {
                if field.rows[down as usize][column as usize] == Cell::Empty {
                    let place = (x + block * column, y + block * down);
                    let way = 1.0 - (top - down) as f32 / (drop.rows + 1) as f32;
                    let strength = STRENGTHS[step as usize] * way;
                    self.picture.shade(place, (block, block), color, strength);
                }
            }
        }
    }

    /// The water below a board shows the lower part of it.
    fn mirror(&mut self, (x, y): (i32, i32), block: i32) {
        let drift = self.clock.drift();
        let floor = y + block * ROWS;
        let top = floor + 1;
        let (height, end) = (2 * self.picture.height, top + MIRRORED * block);
        for y in top..end.min(height) {
            let depth = (y - top) as f32;
            let angle = 1.9 * (y / 2 - top / 2) as f32 + wave(wave_in_row(drift, y));
            let shift = (0.8 * angle.sin()).round() as i32;
            let way = depth / (end - top) as f32;
            let darkness = 0.7 + 0.25 * way;
            // At its lower end, there is nothing but water.
            let part = (2.0 - 2.0 * way).min(1.0);
            for x in x - 1..=x + block * COLUMNS {
                if let Some(color) = self.picture.color_at(x, floor - 1 - (y - top)) {
                    let color = color.mix(self.look.ink, darkness);
                    self.picture.blend(x + shift, y, color, part);
                }
            }
        }
    }

    /// A light on the ground, in the colour of a piece.
    pub fn glint(&mut self, (x, y): (i32, i32), kind: usize, strength: f32) {
        let light = piece_color(kind).mix(PAPER, 0.4);
        self.picture.blend(x, y, light, strength);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::fancy::look::Look;
    use crate::render::fancy::motion::{Clock, WATER_STEPS};
    use crate::render::fancy::picture::Picture;
    use crate::render::fancy::scenery::Sun;

    /// Draws something on black, as if boards were so many rows below their places.
    fn painted((width, height): (i32, i32), depth: i32, draw: impl FnOnce(&mut Brush)) -> Picture {
        let mut picture = Picture::new(width, vec![Rgb::BLACK; (width * height) as usize]);
        draw(&mut Brush {
            picture: &mut picture,
            glass: &mut Default::default(),
            look: Look::at_level(1),
            sun: Sun::new(0, 24, 5, 0.0),
            clock: &mut Clock::new(Duration::ZERO, Duration::ZERO, false),
            age: Duration::ZERO,
            depth,
            has_water: false,
            words: Vec::new(),
            places: Vec::new(),
        });
        picture
    }

    /// The cells of a board.
    fn drawn(field: &Field, block: i32) -> Picture {
        painted((10 * block, 20 * block), 0, |brush| {
            brush.field((0, 0), block, field, 0);
        })
    }

    /// Somebody may give up while a piece is coming in.
    #[test]
    fn a_lost_board_turns_to_stone_as_a_whole() {
        let mut field = Field::EMPTY;
        (field.entry[4], field.rows[0][4]) = (Cell::Falling(1), Cell::Falling(1));
        let picture = painted((20, 42), 0, |brush| brush.field((0, 2), 2, &field, ROWS));
        assert_eq!(picture.color_at(8, 1), picture.color_at(8, 2));
    }

    #[test]
    fn full_lines_open_from_the_middle() {
        let mut field = Field::EMPTY;
        for (step, expected) in [(0, 0), (1, 0), (2, 2), (3, 4), (6, 10)] {
            field.rows[19] = [Cell::Full((step as f32 + 0.5) / FLASH_STEPS); BOARD_WIDTH];
            let picture = drawn(&field, 2);
            let is_open = |column: &i32| picture.color_at(2 * column, 39) == Some(Rgb::BLACK);
            assert_eq!((0..10).filter(is_open).count(), expected, "{step}");
            assert_eq!([4, 5].iter().all(is_open), expected > 0);
        }
    }

    #[test]
    fn a_ghost_is_the_piece_seen_through() {
        for block in [2, 4] {
            // An S in the air, and where it lands.
            let [piece, ghost] = [Cell::Falling(3), Cell::Ghost(3)].map(|cell| {
                let mut field = Field::EMPTY;
                for (row, column) in [(18, 4), (18, 5), (19, 3), (19, 4)] {
                    field.rows[row][column] = cell;
                }
                drawn(&field, block)
            });
            let pixels = (0..20 * block).flat_map(|y| (0..10 * block).map(move |x| (x, y)));
            for (x, y) in pixels {
                let solid = piece.color_at(x, y);
                let expected = solid.map(|color| Rgb::BLACK.mix(color, GHOST_DENSITY));
                assert_eq!(ghost.color_at(x, y), expected, "{x} {y} {block}");
            }
        }
    }

    /// Like all the water around it.
    #[test]
    fn a_row_of_an_image_only_moves_in_one_of_a_few_steps() {
        let image = |step: i32| {
            painted((42, 114), 0, |brush| {
                let drift = Duration::from_millis(200) * step as u32;
                *brush.clock = Clock::new(Duration::ZERO, drift, false);
                brush.picture.paint((21, 0), (1, 80), PAPER);
                brush.mirror((1, 0), 4);
            })
        };
        for step in 1..=WATER_STEPS {
            let [before, after] = [step - 1, step].map(image);
            let moves = |y: &i32| (0..42).any(|x| before.color_at(x, *y) != after.color_at(x, *y));
            let rows: Vec<_> = (0..114).filter(moves).collect();
            assert!(!rows.is_empty(), "{step}");
            assert!(
                rows.iter().all(|y| (step + y / 2) % WATER_STEPS == 0),
                "{step}: {rows:?}"
            );
        }
    }

    #[test]
    fn boards_rise_out_of_the_water() {
        let mut field = Field::EMPTY;
        field.rows[0] = [Cell::Garbage; BOARD_WIDTH];
        let board = Board {
            field: &field,
            block: 2,
            word: Some("READY"),
            progress: None,
            is_in_danger: false,
            is_lost: false,
            drop: None,
        };
        let risen = |depth| painted((22, 44), depth, |brush| brush.draw_board((1, 0), &board));
        let whole = risen(0);
        for depth in [1, 7, 20] {
            let picture = risen(depth);
            for (x, y) in (0..44).flat_map(|y| (0..22).map(move |x| (x, y))) {
                // The water reaches up to its floor.
                let is_out = (2 * depth..42).contains(&y);
                let expected = if is_out {
                    whole.color_at(x, y - 2 * depth)
                } else {
                    Some(Rgb::BLACK)
                };
                assert_eq!(picture.color_at(x, y), expected, "{x} {y} {depth}");
            }
        }
    }
}
