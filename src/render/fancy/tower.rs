//! Boards stand in the landscape like towers.

use std::time::Duration;

use super::color::Rgb;
use super::look::{ALERT, BLOSSOM, Look, PAPER, STONE, piece_color};
use super::motion::{Clock, Phase};
use super::picture::Picture;
use crate::game::{BOARD_WIDTH, DANGER_ROWS, HardDrop, Queue, VISIBLE_HEIGHT};
use crate::render::board::{Cell, Field, blocks_of, columns_of};
use crate::render::noise::noise;

/// Columns of a piece in the queue or on hold, at scale 1.
pub const PIECE_WIDTH: i32 = 8;
/// Columns and rows of a board, at scale 1.
pub const FIELD_WIDTH: i32 = 2 * BOARD_WIDTH as i32;
pub const FIELD_HEIGHT: i32 = VISIBLE_HEIGHT as i32;
/// How often a full line changes its look before it goes: it flashes twice and then opens from the
/// middle.
pub const FLASH_STEPS: f32 = 7.0;

/// How often an old stack looks different while it fades.
pub const FADE_STEPS: f32 = 15.0;

/// Whether the stack is so high that the game may be over soon.
pub fn is_in_danger(field: &Field) -> bool {
    let is_solid = |cell: &Cell| matches!(cell, Cell::Block(_) | Cell::Garbage);
    field.0[..DANGER_ROWS].iter().flatten().any(is_solid)
}

impl Clock {
    /// How many rows of a board have turned to stone since the end of the game. That comes from below.
    pub fn stone_rows<T>(&mut self, act: &Phase<T>) -> i32 {
        let step = self.step(act.age(self.now), 2 * FIELD_HEIGHT);
        step.map_or(FIELD_HEIGHT, |step| step / 2)
    }
}

/// Paints with the colours of a place. A block is `2 * scale` columns wide and `scale` rows high.
pub struct Brush<'a> {
    pub picture: &'a mut Picture,
    pub look: Look,
    pub scale: i32,
}

impl Brush<'_> {
    /// Light falls on its upper edge only if there is nothing above it. So the surface of the stack,
    /// the one thing that a player has to see, is the brightest line on the board.
    fn block(&mut self, (x, row): (i32, i32), color: Rgb, is_lit: bool) {
        let (size, y) = (2 * self.scale, 2 * row);
        self.picture.paint((x, y), (size, size), color);
        if self.scale > 1 {
            // There is room to tell the blocks apart.
            let shade = color.mix(Rgb::BLACK, 0.13);
            self.picture.paint((x + size - 1, y), (1, size), shade);
            self.picture.paint((x, y + size - 1), (size, 1), shade);
        }
        if is_lit {
            self.picture.paint((x, y), (size, 1), color.mix(PAPER, 0.5));
        }
    }

    /// Puts a piece into the middle of its place.
    fn piece(&mut self, (x, row): (i32, i32), kind: usize, color: Rgb) {
        let width = PIECE_WIDTH * self.scale;
        let Some(blocks) = blocks_of(kind) else {
            return;
        };
        let left = x + (width - 2 * self.scale * columns_of(&blocks) as i32) / 2;
        for [down, right] in blocks {
            let place = [2 * right, down].map(|cells| cells as i32 * self.scale);
            let is_lit = down == 0 || !blocks.contains(&[down - 1, right]);
            self.block((left + place[0], row + place[1]), color, is_lit);
        }
    }

    /// The columns of the background take turns, so that one can aim.
    fn well(&self, column: usize) -> Rgb {
        self.look.wells()[column % 2]
    }

    /// Fills a cell of a board.
    fn cell(&mut self, (x, row): (i32, i32), [down, right]: [usize; 2], color: Rgb) {
        let place = (
            x + 2 * self.scale * right as i32,
            row + self.scale * down as i32,
        );
        self.picture
            .fill(place, (2 * self.scale, self.scale), color);
    }

    /// The inside of a board. Of the blocks there, those in the lowest `stone_rows` have turned to
    /// stone.
    pub fn field(&mut self, place: (i32, i32), field: &Field, stone_rows: i32) {
        // Light comes from above, so it does not get into holes.
        let mut is_covered = [false; BOARD_WIDTH];
        for (down, cells) in field.0.iter().enumerate() {
            for (right, &cell) in cells.iter().enumerate() {
                let above = down.checked_sub(1).map(|above| field.0[above][right]);
                let well = self.well(right);
                self.cell(place, [down, right], well);
                let is_open = !is_covered[right];
                is_covered[right] |= matches!(cell, Cell::Block(_) | Cell::Garbage | Cell::Full(_));
                let left = place.0 + 2 * self.scale * right as i32;
                let corner = (left, place.1 + self.scale * down as i32);
                let is_stone = down as i32 >= FIELD_HEIGHT - stone_rows;
                match cell {
                    Cell::Empty => {}
                    Cell::Full(progress) => self.flash(place, [down, right], progress),
                    Cell::Fading(kind, progress) => self.fade(corner, down, kind, progress),
                    Cell::Ghost(kind) => self.ghost(corner, kind),
                    Cell::Falling(kind) => {
                        let is_top = !matches!(above, Some(Cell::Falling(_)));
                        self.stack(corner, piece_color(kind), is_top, is_stone);
                    }
                    Cell::Block(kind) => self.stack(corner, piece_color(kind), is_open, is_stone),
                    Cell::Garbage => {
                        self.stack(corner, STONE, is_open, is_stone);
                        // So one can count the rows.
                        let (x, y) = (corner.0, 2 * corner.1 + 2 * self.scale - 1);
                        let line = self.picture.color_at(x, y).unwrap_or(STONE);
                        let line = line.mix(self.look.ink, 0.3);
                        self.picture.paint((x, y), (2 * self.scale, 1), line);
                    }
                }
            }
        }
    }

    fn stack(&mut self, corner: (i32, i32), color: Rgb, is_lit: bool, is_stone: bool) {
        let color = if is_stone {
            self.petrified(color)
        } else {
            color
        };
        self.block(corner, color, is_lit);
    }

    /// Where the piece is going to land. It consists of lines, so that nobody takes it for a block.
    fn ghost(&mut self, (x, row): (i32, i32), kind: usize) {
        let color = self.look.ghost(piece_color(kind));
        for y in (2 * row..2 * (row + self.scale)).step_by(2) {
            self.picture.paint((x, y), (2 * self.scale, 1), color);
        }
    }

    fn petrified(&self, color: Rgb) -> Rgb {
        let stone = STONE.mix(self.look.land, 0.25);
        stone.mix(self.look.ink, 0.15 + 0.35 * color.light())
    }

    /// A cell of a full line.
    fn flash(&mut self, place: (i32, i32), [down, right]: [usize; 2], progress: f32) {
        let step = (progress * FLASH_STEPS) as usize;
        let from_middle = right.max(BOARD_WIDTH - 1 - right) - BOARD_WIDTH / 2;
        // From the third step on, one more cell is gone on both sides with each of them.
        if from_middle + 2 > step {
            let color = if step == 0 { Rgb::WHITE } else { self.look.sun };
            self.cell(place, [down, right], color);
        }
    }

    /// A block of an old stack. It falls apart pixel by pixel, the upper ones first.
    fn fade(&mut self, (x, row): (i32, i32), down: usize, kind: usize, progress: f32) {
        let (size, y) = (2 * self.scale, 2 * row);
        let color = piece_color(kind).mix(BLOSSOM, 0.35 + 0.4 * progress);
        let color = color.mix(self.look.ink, 0.45);
        let start = 0.55 * down as f32 / FIELD_HEIGHT as f32;
        for (x, y) in (y..y + size).flat_map(|y| (x..x + size).map(move |x| (x, y))) {
            let end = start + 0.45 * noise(61, (y * self.picture.width + x) as usize);
            if progress < end {
                self.picture.dot(x, y, color);
            }
        }
    }

    /// The way of a hard drop glows for a moment.
    pub fn trail(
        &mut self,
        place: (i32, i32),
        field: &Field,
        drop: &HardDrop,
        age: Duration,
        clock: &mut Clock,
    ) {
        const STRENGTHS: [f32; 3] = [0.45, 0.22, 0.08];
        let Some(step) = clock.step(age, STRENGTHS.len() as i32) else {
            return;
        };
        let strength = STRENGTHS[step as usize];
        for (row, column) in drop.piece.visible_cells() {
            for row in (row - drop.rows).max(0)..row {
                let [row, column] = [row, column].map(|n| n as usize);
                if field.0.get(row).and_then(|cells| cells.get(column)) == Some(&Cell::Empty) {
                    let color = self
                        .well(column)
                        .mix(piece_color(drop.piece.kind), strength);
                    self.cell(place, [row, column], color);
                }
            }
        }
    }

    /// One of the walls beside a board. There is a lamp on top. When the stack gets too high, it turns
    /// red, and its light runs down the wall.
    pub fn wall(&mut self, (x, row): (i32, i32), danger: f32) {
        let (rim, wall, scale) = (self.look.rim(), self.look.wall(), self.scale);
        self.picture
            .paint((x, 2 * row - 1), (scale, 1), rim.mix(ALERT, danger));
        let light = 16 * scale;
        for y in 0..2 * FIELD_HEIGHT * scale {
            let part = danger * (1.0 - y as f32 / light as f32).max(0.0);
            self.picture
                .paint((x, 2 * row + y), (scale, 1), wall.mix(ALERT, part));
        }
    }

    /// The pieces come down a shaft on one side of the board. The nearest one is the brightest.
    pub fn shaft(&mut self, (x, row): (i32, i32), width: i32, next: &[usize], is_right: bool) {
        let scale = self.scale;
        self.picture
            .fill((x, row), (width, FIELD_HEIGHT * scale), self.look.ink);
        self.picture
            .paint((x, 2 * row - 1), (width, 1), self.look.wall());
        // If they cannot be exactly in the middle, they are a bit further away from the board.
        let left = x + (width - PIECE_WIDTH * scale + i32::from(is_right)) / 2;
        if !next.is_empty() {
            let width = PIECE_WIDTH * scale;
            self.picture
                .write_centered((left, row), width, "Next", self.look.faint());
        }
        for (i, &kind) in (0..).zip(next) {
            let color = piece_color(kind).mix(self.look.ink, 0.06 * i as f32);
            self.piece((left, row + (2 + 3 * i) * scale), kind, color);
        }
    }

    /// The piece on hold. If it cannot be used yet, it is of stone.
    pub fn hold(&mut self, place: (i32, i32), queue: &Queue) {
        if let Some(kind) = queue.hold {
            let color = if queue.hold_used {
                STONE
            } else {
                piece_color(kind)
            };
            self.piece(place, kind, color);
        }
    }

    /// The outline of a tower is half a column wide.
    pub fn edge(&mut self, (x, row): (i32, i32), height: i32, is_right: bool, color: Rgb) {
        for row in row..row + height {
            self.picture
                .quadrants(x, row, if is_right { 0b0101 } else { 0b1010 }, color);
        }
    }

    /// What a tower stands on, half a row high.
    pub fn floor(&mut self, (x, row): (i32, i32), width: i32) {
        self.picture.fill((x, row), (width, 1), self.look.ink);
        self.picture
            .paint((x, 2 * row), (width, 1), self.look.wall());
    }

    /// The water below a tower shows this many rows of what is above the floor.
    pub fn mirror(&mut self, (x, floor): (i32, i32), (width, height): (i32, i32), wave: f32) {
        let top = 2 * floor + 1;
        let bottom = (2 * self.picture.height).min(top + 2 * height);
        for y in top..bottom {
            let depth = (y - top) as f32;
            let shift = (0.8 * (1.9 * (depth / 2.0).floor() + wave).sin()).round() as i32;
            let darkness = 0.7 + 0.25 * depth / (bottom - top) as f32;
            for x in x..x + width {
                if let Some(color) = self.picture.color_at(x, 2 * floor - 1 - (y - top)) {
                    self.picture
                        .dot(x + shift, y, color.mix(self.look.ink, darkness));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, GameMode, Settings};

    fn field() -> Field {
        Field::new(&Game::new(GameMode::Marathon, &Settings::default()).snapshot())
    }

    #[test]
    fn full_lines_open_from_the_middle() {
        let look = Look::at_level(1);
        let mut field = field();
        for (step, expected) in [(0, 0), (1, 0), (2, 2), (3, 4), (6, 10)] {
            field.0[19] = [Cell::Full((step as f32 + 0.5) / FLASH_STEPS); BOARD_WIDTH];
            let mut picture = Picture::new(20, vec![Rgb::BLACK; 20 * 40]);
            let mut brush = Brush {
                picture: &mut picture,
                look,
                scale: 1,
            };
            brush.field((0, 0), &field, 0);
            let is_open = |column: &usize| {
                let color = picture.color_at(2 * *column as i32, 39);
                color == Some(look.wells()[*column % 2])
            };
            assert_eq!((0..BOARD_WIDTH).filter(is_open).count(), expected, "{step}");
            assert_eq!([4, 5].iter().all(is_open), expected > 0);
        }
    }

    #[test]
    fn a_high_stack_is_a_danger() {
        let mut field = field();
        // Not the falling piece, however high it is.
        assert!(!is_in_danger(&field));
        field.0[DANGER_ROWS][3] = Cell::Garbage;
        assert!(!is_in_danger(&field));
        field.0[DANGER_ROWS - 1][3] = Cell::Block(2);
        assert!(is_in_danger(&field));
    }
}
