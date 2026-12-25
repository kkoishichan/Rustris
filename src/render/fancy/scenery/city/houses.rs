//! Houses by the water. Everyone shows a front in the shade and a side in the light.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::{Sun, View};
use super::roofs::{Mast, Roof};

pub const STONE: Rgb = Rgb::hex(0xc8a8a4);
pub const SAND: Rgb = Rgb::hex(0xd8b48c);
pub const BRICK: Rgb = Rgb::hex(0xb0564e);
pub const GLASS: Rgb = Rgb::hex(0x6f86d8);
const SLATE: Rgb = Rgb::hex(0x8a7a9a);

#[derive(Clone, Copy, PartialEq)]
pub enum Front {
    /// Single windows in a wall.
    Holes,
    /// Pillars from the ground to the roof.
    Piers,
    /// Hardly anything but windows.
    Glass,
    Doors,
}

pub struct House {
    wall: Rgb,
    front: Front,
    /// From the ground up: how many windows are side by side, and how high it is there, in pixels of a
    /// window of the usual height.
    parts: &'static [(i32, f32)],
    roof: Roof,
}

impl House {
    pub const fn new(wall: Rgb, front: Front, parts: &'static [(i32, f32)], roof: Roof) -> Self {
        Self {
            wall,
            front,
            parts,
            roof,
        }
    }
}

/// The tones of a wall.
#[derive(Clone, Copy)]
pub struct Tones {
    pub front: Rgb,
    /// Its upper edge.
    pub edge: Rgb,
    /// Its windows, if nobody is at home.
    pub pane: Rgb,
    pub pier: Rgb,
    /// The side in the light: down there, where other houses are in its way, and further up.
    pub side: [Rgb; 3],
}

/// A box of which one sees two sides, in pixels.
#[derive(Clone, Copy)]
pub struct Block {
    pub left: i32,
    /// How wide its front and its side are.
    pub wide: i32,
    pub deep: i32,
    /// Its first row, and the one below it.
    pub top: i32,
    pub foot: i32,
    /// How much higher its far end is.
    rise: i32,
    pub is_lit_right: bool,
    pub front: Front,
    pub tones: Tones,
}

impl Block {
    /// The columns of its front from the lit corner on.
    pub fn columns(&self) -> impl Iterator<Item = (i32, i32)> + use<> {
        let (start, step) = if self.is_lit_right {
            (self.left + self.wide - 1, -1)
        } else {
            (self.left + self.deep, 1)
        };
        (0..self.wide).map(move |i| (i, start + step * i))
    }

    /// The same for its side.
    pub fn side_columns(&self) -> impl Iterator<Item = (i32, i32)> + use<> {
        let (start, step) = if self.is_lit_right {
            (self.left + self.wide, 1)
        } else {
            (self.left + self.deep - 1, -1)
        };
        (0..self.deep).map(move |i| (i, start + step * i))
    }

    /// The first row of its front, so many columns from the lit corner.
    pub fn top_at(&self, column: i32) -> i32 {
        self.top - self.rise * column / self.wide
    }

    /// Another one on top of it.
    pub fn storey(self, high: i32) -> Self {
        Self {
            top: self.top - high,
            foot: self.top,
            ..self
        }
    }

    /// The middle of its front.
    pub fn middle(&self) -> i32 {
        self.left + self.wide / 2 + if self.is_lit_right { 0 } else { self.deep }
    }

    pub fn is_lit(&self, x: i32) -> bool {
        (x > self.middle()) == self.is_lit_right
    }
}

/// How much one sees of the side of a house whose front is so wide.
fn depth(wide: i32) -> i32 {
    ((0.36 * wide as f32).round() as i32).max(1)
}

impl View {
    /// The row where the quay begins that all houses stand on.
    pub(super) fn ground_floor(&self) -> i32 {
        self.horizon - self.in_pixels(1.5)
    }

    pub(super) fn width_of(&self, house: &House) -> i32 {
        let wide = self.width_of_bays(house.parts[0].0);
        wide + depth(wide)
    }

    /// The row where its walls end.
    pub(super) fn top_of(&self, house: &House) -> i32 {
        let highest = house.parts[house.parts.len() - 1];
        self.horizon - self.in_pixels(highest.1)
    }

    pub(super) fn wall_tones(&self, wall: Rgb) -> Tones {
        let Look {
            sun,
            glow,
            night,
            land,
            ink,
        } = self.look;
        let strength = self.light().strength;
        let front = wall.mix(land, 0.62).mix(ink, 0.5);
        let bright = wall.mix(glow.mix(sun, 0.6 * strength), 0.42);
        let shade = 0.38 * (1.0 - strength);
        Tones {
            front,
            pier: front.mix(wall, 0.1),
            pane: front.mix(ink, 0.5),
            edge: front.mix(glow, 0.25),
            side: [0.6, 0.38, 0.12].map(|part| bright.mix(night, shade + (1.0 - shade) * part)),
        }
    }

    /// Paints everything of a house but its windows and its mast.
    pub(super) fn house(&mut self, house: &House, middle: i32) -> (Vec<Block>, Option<Mast>) {
        let tones = self.wall_tones(house.wall);
        let mut blocks: Vec<Block> = Vec::new();
        for &(bays, height) in house.parts {
            let wide = self.width_of_bays(bays);
            let deep = depth(wide);
            let has_slope = house.roof == Roof::Slope;
            let block = Block {
                left: middle - (wide + deep) / 2,
                wide,
                deep,
                top: self.horizon - self.in_pixels(height),
                foot: blocks.last().map_or(self.horizon, |below| below.top),
                rise: if has_slope { wide / 2 } else { 0 },
                is_lit_right: self.sun.x > middle,
                front: house.front,
                tones,
            };
            self.block(&block);
            blocks.push(block);
        }
        let highest = blocks.last();
        let mast = highest.and_then(|block| self.top_off(house.roof, block));
        (blocks, mast)
    }

    pub(super) fn block(&mut self, block: &Block) {
        let &Block {
            top, foot, tones, ..
        } = block;
        for (i, x) in block.columns() {
            let top = block.top_at(i);
            self.picture.paint((x, top), (1, foot - top), tones.front);
            self.picture.dot(x, top, tones.edge);
        }
        for (i, x) in block.side_columns() {
            let [top, foot] = [top, foot].map(|y| self.further(y, x, i + 1));
            for y in top..foot {
                let tone = tones.side[self.tier(y)];
                self.picture.dot(x, y, tone);
            }
        }
    }

    /// How high above the ground a row is: 0 is right there.
    pub(super) fn tier(&self, y: i32) -> usize {
        let up = (self.horizon - y) as f32 / self.unit;
        usize::from(up > 5.0) + usize::from(up > 13.0)
    }

    /// Where a row goes that leads away from us, to where the sun is, so many columns after a corner.
    pub(super) fn further(&self, y: i32, x: i32, columns: i32) -> i32 {
        let away = (x - self.sun.x).abs() + columns + self.in_pixels(12.0);
        self.horizon - ((self.horizon - y) * (away - columns) + away / 2) / away
    }

    /// A low one with a long roof, whose gable is in the light.
    pub(super) fn warehouse(&mut self, columns: [i32; 2]) -> Block {
        let [left, right] = columns;
        let whole = right - left;
        let [high, roof] = [3.4, 2.2].map(|length| self.in_pixels(length));
        let deep = (2 * roof + 1).min(whole / 2);
        let block = Block {
            left,
            wide: whole - deep,
            deep,
            top: self.ground_floor() - high,
            foot: self.horizon,
            rise: 0,
            is_lit_right: self.sun.x > (left + right) / 2,
            front: Front::Doors,
            tones: self.low_tones(BRICK, columns),
        };
        let slate = self.low_tones(SLATE, columns);
        self.long_roof(&block, roof, &slate);
        let Block { top, tones, .. } = block;
        let foot = block.foot - top;
        for (_, x) in block.columns() {
            self.picture.paint((x, top), (1, foot), tones.front);
        }
        for (i, x) in block.side_columns() {
            let slope = (i + 1).min(deep - i).min(roof);
            let place = (x, top - slope);
            self.picture.paint(place, (1, foot + slope), tones.side[1]);
        }
        block
    }

    /// Above the front of a block, and so high. It ends with a slope at the far end.
    fn long_roof(&mut self, block: &Block, high: i32, slate: &Tones) {
        let tiles = slate.front.mix(slate.side[0], 0.35);
        for (i, x) in block.columns() {
            let missing = (high - (block.wide - 1 - i)).max(0);
            let place = (x, block.top - high + missing);
            self.picture.paint(place, (1, high - missing), tiles);
            if missing == 0 {
                self.picture.dot(x, block.top - high, slate.side[0]);
            }
        }
    }

    /// The tones of something low between two columns. If it is in front of the sun, only its sides in
    /// the shade can be seen.
    fn low_tones(&self, wall: Rgb, [left, right]: [i32; 2]) -> Tones {
        let Sun { x, y, radius } = self.sun;
        let is_in_front = left <= x + radius && right >= x - radius;
        let mut tones = self.wall_tones(wall);
        if is_in_front && y < self.horizon {
            tones.side = tones.side.map(|tone| tone.mix(tones.front, 0.72));
        }
        tones
    }
}
