//! A lighthouse on a headland, and the house of its keeper. Lengths are in pixels of a window of the
//! usual height, and `shore` is the lowest row of the land.

use super::super::super::color::Rgb;
use super::super::super::look::{Look, PAPER};
use super::super::layer::Layer;
use super::super::light::{Light, WARM, round_side};
use super::super::{Star, Sun, View, WINDOW_LIGHTS};

const PLASTER: Rgb = Rgb::hex(0xf0e8dc);
const RED: Rgb = Rgb::hex(0xb8483c);
const IRON: Rgb = Rgb::hex(0x5a5560);
const TILES: Rgb = Rgb::hex(0x96504a);
const BRICK: Rgb = Rgb::hex(0xa07060);
/// How high the tower is up to its gallery.
const TOWER: f32 = 20.0;
/// How high the windows of the tower are, as a part of that, and how far they are to the right.
const WINDOWS: [[f32; 2]; 3] = [[0.24, 0.3], [0.5, 0.2], [0.74, 0.15]];
/// How far the house is to the right of the tower, how wide it is and how high its walls and its roof
/// are.
const HOUSE: [f32; 4] = [5.5, 10.5, 3.3, 3.0];
/// How wide the gable of the house is, which faces the sun.
const GABLE: f32 = 2.4;
/// How far the beam of the lamp reaches to both sides.
const BEAM: f32 = 34.0;

/// How bright the lamp is, from 0 to 1. The lower the sun is, the less time is left, and the more light
/// there is. That changes in a few steps.
pub fn lamp(sun: &Sun, horizon: i32) -> f32 {
    const STEPS: f32 = 5.0;
    let up = (horizon - sun.y) as f32 / horizon as f32;
    (STEPS * ((0.45 - up) / 0.6).clamp(0.0, 1.0)).round() / STEPS
}

impl View {
    /// Returns the middle of its lamp.
    pub(super) fn tower(&mut self, x: i32, shore: i32, lamp: f32, light: &Light) -> (i32, i32) {
        let unit = self.unit;
        let base = self.hilltop(shore) + (1.3 * unit) as i32;
        let rows = self.in_pixels(TOWER);
        for row in 0..rows {
            let down = 1.0 - row as f32 / rows as f32;
            let half = (1.6 + 0.9 * down.powf(1.8)) * unit;
            self.tower_row((x, base - 1 - row), half, PLASTER, light);
        }
        let dark = light.on(PLASTER, 0).mix(self.look.ink, 0.55);
        for [up, right] in WINDOWS {
            let up = (up * rows as f32) as i32;
            let place = (x + (right * unit).round() as i32, base - up);
            self.picture.paint(place, (1, self.in_pixels(1.0)), dark);
        }
        self.lamp_room((x, base - rows), lamp, light)
    }

    /// A row of something round, with half of its width.
    fn tower_row(&mut self, (x, y): (i32, i32), half: f32, color: Rgb, light: &Light) {
        let end = half.round() as i32;
        for right in -end..=end {
            let side = round_side(right as f32 / (half + 0.5));
            self.picture.dot(x + right, y, light.on(color, side));
        }
    }

    /// The gallery on top of the tower, the room of the lamp and its roof. Returns the middle of it.
    fn lamp_room(&mut self, (x, top): (i32, i32), lamp: f32, light: &Light) -> (i32, i32) {
        let Look {
            sun, glow, night, ..
        } = self.look;
        let [wide, rail, room, high, roof, rod] =
            [2.6, 1.1, 1.05, 2.9, 1.7, 1.3].map(|length| self.in_pixels(length));
        let glass = night.mix(glow, 0.3).mix(sun, 0.95 * lamp);
        let floor = top - 1;
        for right in -wide..=wide {
            let side = round_side(right as f32 / wide as f32);
            let iron = light.on(IRON, side);
            let (column, is_end) = (x + right, right.abs() == wide);
            self.picture.dot(column, floor, iron);
            if right.abs() <= room {
                let is_glass = right.abs() < room;
                let tone = if is_glass {
                    glass
                } else {
                    iron.mix(sun, 0.4 * lamp)
                };
                self.picture.paint((column, floor - high), (1, high), tone);
            }
            if is_end {
                self.picture.paint((column, floor - rail), (1, rail), iron);
            } else {
                self.picture.blend(column, floor - rail, iron, 0.55);
                // In the shade below the floor.
                self.picture
                    .dot(column, top, light.on(IRON, side.saturating_sub(1)));
            }
        }
        let eaves = floor - 1 - high;
        for row in 0..=roof {
            let part = row as f32 / (roof as f32 + 0.6);
            let half = (room as f32 + 1.1) * (1.0 - part * part).sqrt();
            self.tower_row((x, eaves - row), half.round(), RED, light);
        }
        self.picture
            .paint((x, eaves - roof - rod), (1, rod), light.on(IRON, 2));
        (x, floor - high / 2)
    }

    /// The light of its lamp in the air: a glow around it, and a beam to both sides. There is little of
    /// it behind words.
    pub(super) fn lamp_beam(&mut self, (x, y): (i32, i32), lamp: f32) {
        if lamp == 0.0 {
            return;
        }
        let (unit, reach) = (self.unit, BEAM * self.unit);
        let mut light = Layer::new((self.width, self.height));
        for (strength, size) in [(0.5, [2.6, 2.2]), (0.16, [8.0, 6.0])] {
            let middle = [x as f32 + 0.5, y as f32 + 0.5];
            self.spot(&mut light, middle, strength * lamp, size);
        }
        for right in -reach as i32..=reach as i32 {
            // It gets wider and fainter on its way.
            let way = right.abs() as f32 / reach;
            let half = (0.7 + 4.6 * way) * unit;
            let strength = 0.36 * lamp * (1.0 - way).powf(1.5);
            for down in -half.ceil() as i32..=half.ceil() as i32 {
                let across = (1.0 - (down as f32 / half).abs().powi(3)).max(0.0);
                light.add(x + right, y + down, strength * across);
            }
        }
        light.fade(&self.calm, 0.8);
        let tone = |light: f32| (32.0 * light).round() / 32.0;
        self.light_up(&light, WARM.mix(PAPER, 0.45), tone);
    }

    /// Returns its windows. It is only there if all of it is inside of the window.
    pub(super) fn keepers_house(&mut self, x: i32, shore: i32, light: &Light) -> Vec<Star> {
        let x = x + (HOUSE[0] * self.unit) as i32;
        let base = self.hilltop(shore) + (0.9 * self.unit) as i32;
        let [wide, wall, roof] = [1, 2, 3].map(|i| self.in_pixels(HOUSE[i]));
        if x + wide >= self.width {
            return Vec::new();
        }
        let gable = self.in_pixels(GABLE);
        let top = base - wall;
        // The long side is in the shade, most of all below the roof.
        for (size, side) in [((wide, wall), 1), ((wide, 1), 0), ((gable, wall), 3)] {
            self.picture.paint((x, top), size, light.on(PLASTER, side));
        }
        self.house_roof((x, top), [wide, gable, roof], light);
        let along = |part: f32| x + (part * wide as f32) as i32;
        for part in [0.3, 0.88] {
            let corner = (along(part), top - roof - self.in_pixels(1.2));
            let (wide, high) = (self.in_pixels(1.0), self.in_pixels(1.5));
            self.picture.paint(corner, (wide, high), light.on(BRICK, 1));
            self.picture.paint(corner, (1, high), light.on(BRICK, 3));
        }
        let door = (self.in_pixels(0.9), self.in_pixels(2.2));
        let dark = light.on(PLASTER, 0).mix(self.look.ink, 0.6);
        self.picture.paint((along(0.62), base - door.1), door, dark);
        let (y, wide, height) = (
            base - self.in_pixels(2.3),
            self.in_pixels(0.9),
            self.in_pixels(1.2),
        );
        let window = |(part, color): (f32, Rgb)| {
            let brightness = 0.95 * (1.0 - light.haze);
            (0..wide).map(move |right| Star {
                height,
                ..Star::lamp((along(part) + right, y), color, brightness)
            })
        };
        let places = [0.4, 0.8].into_iter().zip(WINDOW_LIGHTS);
        places.flat_map(window).collect()
    }

    /// The upper part of the gable, and the tiles behind it. The sun shines along their upper edge.
    fn house_roof(&mut self, (x, top): (i32, i32), [wide, gable, high]: [i32; 3], light: &Light) {
        for row in 0..=high {
            let part = row as f32 / high as f32;
            let lean = gable as f32 / 2.0 * part;
            let ends = [lean, gable as f32 - lean, (wide + 1) as f32 - lean];
            let [start, edge, end] = ends.map(|end| end.round() as i32);
            let side = match part {
                1.0.. => 3,
                0.45.. => 2,
                _ => 1,
            };
            let y = top - row;
            self.picture
                .paint((x + start, y), (edge - start, 1), light.on(PLASTER, 3));
            self.picture
                .paint((x + edge, y), (end - edge, 1), light.on(TILES, side));
        }
    }
}
