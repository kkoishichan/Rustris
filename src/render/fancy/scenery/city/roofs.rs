//! What is on top of the houses of the city.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::View;
use super::houses::Block;
use crate::render::pages::duel::Room;

const COPPER: Rgb = Rgb::hex(0x30b08c);
const WOOD: Rgb = Rgb::hex(0x9a6440);

/// Lengths are in pixels of a window of the usual height.
#[derive(Clone, Copy, PartialEq)]
pub enum Roof {
    /// A mast on a small room.
    Mast(f32),
    /// Smaller and smaller blocks, and a mast.
    Spire(f32),
    /// Water in a barrel of wood.
    Tank,
    Dome,
    /// A storey with a clock, and a pyramid.
    Clock,
    Slope,
}

/// It is so thin that its image in the water would only be noise.
pub struct Mast {
    x: i32,
    /// The row below it.
    foot: i32,
    high: i32,
    tone: Rgb,
    /// Whether there is a red lamp on it.
    is_lit: bool,
}

impl View {
    /// Paints a roof on the highest block of a house, except for its mast.
    pub(super) fn top_off(&mut self, roof: Roof, block: &Block) -> Option<Mast> {
        match roof {
            Roof::Mast(height) => Some(self.small_room(block, height)),
            Roof::Spire(height) => Some(self.steps(block, height)),
            Roof::Tank => {
                self.tank(block);
                None
            }
            Roof::Dome => Some(self.copper_dome(block)),
            Roof::Clock => Some(self.clock_tower(block)),
            Roof::Slope => None,
        }
    }

    /// Returns the places of the lamps on them.
    pub(super) fn masts(&mut self, masts: &[Mast]) -> Vec<(i32, i32)> {
        for mast in masts {
            let place = (mast.x, mast.foot - mast.high);
            self.picture.paint(place, (1, mast.high), mast.tone);
        }
        let lamps = masts.iter().filter(|mast| mast.is_lit);
        lamps.map(|mast| (mast.x, mast.foot - mast.high)).collect()
    }

    fn mast(&self, (x, foot): (i32, i32), height: f32, tone: Rgb) -> Mast {
        Mast {
            x,
            foot,
            high: self.in_pixels(height),
            tone,
            // Nobody hits the small ones.
            is_lit: height > 2.5,
        }
    }

    fn small_room(&mut self, block: &Block, height: f32) -> Mast {
        let (half, high) = (block.wide / 4, self.in_pixels(1.6));
        let (middle, top) = (block.middle(), block.top - high);
        let tone = block.tones.front;
        let place = (middle - half, top);
        self.picture.paint(place, (2 * half + 1, high), tone);
        self.mast((middle, top), height, tone)
    }

    fn steps(&mut self, block: &Block, height: f32) -> Mast {
        let Block { wide, tones, .. } = block;
        let (middle, high) = (block.middle(), self.in_pixels(1.2));
        let mut top = block.top;
        for half in (1..wide / 2).rev() {
            top -= high;
            for x in middle - half..=middle + half {
                let is_lit = block.is_lit(x);
                let tone = if is_lit { tones.side[2] } else { tones.front };
                self.picture.paint((x, top), (1, high), tone);
            }
        }
        self.mast((middle, top), height, tones.pier)
    }

    fn tank(&mut self, block: &Block) {
        let wood = self.wall_tones(WOOD);
        let [half, high, legs] = [1.1, 2.0, 1.0].map(|length| self.in_pixels(length));
        let (x, foot) = (block.middle() - block.wide / 6, block.top - legs);
        for post in [x - half, x + half] {
            let tone = block.tones.front;
            self.picture.paint((post, foot), (1, legs), tone);
        }
        for right in -half..=half {
            let is_lit = right.signum() == if block.is_lit_right { 1 } else { -1 };
            let tone = if is_lit { wood.side[2] } else { wood.front };
            // Its lid is a cone.
            let high = high + (half + 1 - right.abs()) / 2 + 1;
            self.picture
                .paint((x + right, foot - high), (1, high), tone);
        }
    }

    fn copper_dome(&mut self, block: &Block) -> Mast {
        let copper = self.wall_tones(COPPER);
        let (half, drum) = (block.wide / 2 - 1, self.in_pixels(1.2));
        let (middle, top) = (block.middle(), block.top - drum);
        let (place, wide) = ((middle - half, top), 2 * half + 1);
        self.picture.paint(place, (wide, drum), block.tones.front);
        self.picture.paint(place, (wide, 1), block.tones.edge);
        for row in 0..half {
            let up = (row as f32 + 0.5) / half as f32;
            let reach = half as f32 * (1.0 - up * up).sqrt();
            let side = if block.is_lit_right { 1.0 } else { -1.0 };
            for right in -(reach.round() as i32)..=reach.round() as i32 {
                let tone = match side * right as f32 / (reach + 0.5) + 0.35 * up {
                    0.5.. => copper.side[2],
                    0.1.. => copper.side[1],
                    -0.35.. => copper.side[0].mix(copper.front, 0.4),
                    _ => copper.front,
                };
                self.picture.dot(middle + right, top - 1 - row, tone);
            }
        }
        self.mast((middle, top - half), 1.8, copper.side[1])
    }

    fn clock_tower(&mut self, block: &Block) -> Mast {
        let copper = self.wall_tones(COPPER);
        let &Block {
            left, wide, deep, ..
        } = block;
        let storey = block.storey(self.in_pixels(5.2));
        self.block(&storey);
        self.clock((block.middle(), (storey.top + storey.foot) / 2));
        let (half, high) = ((wide + deep) / 2, self.in_pixels(6.2));
        let axis = left + half;
        for row in 0..high {
            let reach = half - half * row / high;
            let corner = reach - 2 * reach * deep / (wide + deep);
            for right in -reach..=reach {
                let across = if block.is_lit_right { right } else { -right };
                let is_lit = across > corner;
                let tone = if is_lit { copper.side[2] } else { copper.front };
                self.picture.dot(axis + right, storey.top - 1 - row, tone);
            }
        }
        self.mast((axis, storey.top - high), 2.2, copper.front)
    }

    fn clock(&mut self, (x, y): (i32, i32)) {
        let Look {
            sun, night, ink, ..
        } = self.look;
        let half = self.in_pixels(1.2);
        let is_large = half > 1;
        // While somebody plays, the sun is between the boards. What is on hold takes about 20 columns
        // beside them. If there were a lamp in the clock there, it would look like a part of that.
        let room = Room::new((self.width, self.height));
        let is_dark = self.sun.x == room.center().0 && x >= room.boards[0] - 24;
        let dial = sun.mix(night, if is_dark { 0.7 } else { 0.3 });
        for down in -half..=half {
            // Its corners are round.
            let reach = half - i32::from(is_large && down.abs() == half);
            let place = (x - reach, y + down);
            self.picture.paint(place, (2 * reach + 1, 1), dial);
        }
        if is_large {
            // It is nine, so the night has only just begun.
            for (right, up) in [(0, 0), (0, 1), (-1, 0)] {
                self.picture.dot(x + right, y - up, ink.mix(night, 0.4));
            }
        }
    }
}
