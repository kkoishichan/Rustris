//! What is made of stone in the garden: a lantern, and rocks at the edge of the water.

use super::super::super::color::Rgb;
use super::super::light::WARM;
use super::super::{Star, View, WINDOW_LIGHTS};
use super::boughs::Clump;

const GRANITE: Rgb = Rgb::hex(0x9a9c92);
const MOSS: Rgb = Rgb::hex(0x5f8a52);

/// The parts of the lantern from the top down: how high each of them is, and how wide it is where it
/// begins and where it ends, in pixels of a window of the usual height.
const PARTS: [[f32; 3]; 6] = [
    [0.9, 0.6, 1.2],
    [2.2, 2.0, 7.0],
    [2.3, 3.2, 3.2],
    [0.8, 5.0, 4.4],
    [2.1, 1.6, 1.8],
    [1.0, 3.2, 4.4],
];
const ROOF: usize = 1;
const BOX: usize = 2;
const LEDGE: usize = 3;

impl View {
    /// Rocks at the edge of the water: how far each is to the right of this column, how far it reaches
    /// to both sides, and how high it is, in pixels of a window of the usual height.
    pub(super) fn boulders(&mut self, middle: i32, rocks: &[[f32; 3]], seed: u32) {
        for (i, &[right, wide, high]) in (0..).zip(rocks) {
            let x = middle as f32 + right * self.unit;
            self.boulder([x, wide, high], self.horizon, seed + 9 * i);
        }
    }

    /// One that ends in this row: its middle, how far it reaches to both sides, and how high it is.
    pub(super) fn boulder(&mut self, [x, wide, high]: [f32; 3], bottom: i32, seed: u32) {
        let unit = self.unit;
        let light = self.light();
        let ink = self.look.ink;
        let rock = Clump {
            seed,
            middle: [x, bottom as f32 - 0.3 * high * unit],
            reach: [wide, 0.7 * high, 0.7 * high].map(|reach| reach * unit),
            rough: 0.45,
        };
        self.clump(&rock, |_, y, side| {
            (y < bottom).then(|| light.on(GRANITE, side).mix(ink, 0.4))
        });
    }

    /// A lantern with a flame in it, which stands on this row. Returns its light.
    pub(super) fn stone_lantern(&mut self, x: i32, ground: i32) -> Star {
        let unit = self.unit;
        let whole: f32 = PARTS.iter().map(|[high, ..]| high).sum();
        let mut from = ground as f32 - whole * unit;
        let mut flame = (x, ground);
        for (part, [high, start, end]) in PARTS.into_iter().enumerate() {
            let to = from + high * unit;
            let (top, bottom) = (from.round() as i32, to.round() as i32);
            for y in top..bottom.max(top + 1) {
                let down = ((y as f32 + 0.5 - from) / (high * unit)).clamp(0.0, 1.0);
                // The roof gets flatter towards its edge.
                let down = if part == ROOF { down.powf(1.6) } else { down };
                let wide = (start + (end - start) * down) * unit;
                let half = (wide / 2.0 - 0.3).round().max(0.0) as i32;
                self.row_of_stone((x, y), half, part, [y == top, y == bottom - 1]);
            }
            if part == BOX {
                let half = (0.55 * unit).round() as i32;
                self.picture.paint(
                    (x - half, top + (0.4 * unit).round() as i32),
                    (2 * half + 1, (1.5 * unit).round() as i32),
                    WARM,
                );
                flame = (x, (top + bottom) / 2);
            }
            from = to;
        }
        Star::lamp(flame, WINDOW_LIGHTS[1], 0.95)
    }

    /// One of the rows of a part of the lantern. It may be its first one, or its last one.
    fn row_of_stone(&mut self, (x, y): (i32, i32), half: i32, part: usize, ends: [bool; 2]) {
        let light = self.light();
        let ink = self.look.ink;
        let [is_first, is_last] = ends;
        let is_ledge = part == LEDGE && is_first;
        for right in -half..=half {
            let across = right as f32 / (half as f32 + 0.5);
            let across = if self.sun.x < x { across } else { -across };
            // The light of the sky falls on whatever sticks out.
            let is_open = is_first && part >= LEDGE || part == ROOF && across < 0.2;
            let side = match across {
                ..-0.45 => 2,
                ..0.35 => 1,
                _ => 0,
            } + usize::from(is_open);
            let is_mossy = part == ROOF && (!is_last || across.abs() < 0.5);
            let stone = if is_mossy { MOSS } else { GRANITE };
            let [shade, middle, bright] = [0, 2, 3].map(|side| light.on(stone, side));
            let tone = match side {
                0 => shade.mix(middle, 0.4),
                1 => middle,
                2 => middle.mix(bright, 0.45),
                _ => bright,
            };
            // The flame shines on the ledge below it.
            let warm = if is_ledge { 0.3 } else { 0.0 };
            let place = (x + right, y);
            self.picture
                .dot(place.0, place.1, tone.mix(ink, 0.15).mix(WARM, warm));
        }
    }
}
