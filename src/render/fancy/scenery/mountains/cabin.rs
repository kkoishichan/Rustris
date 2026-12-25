//! A cabin on a shore, and what belongs to it.

use std::ops::Range;

use super::super::super::color::Rgb;
use super::super::super::look::{Look, PAPER};
use super::super::super::motion::wave;
use super::super::light::Light;
use super::super::{Place, Star, View, WINDOW_LIGHTS};

const LOGS: Rgb = Rgb::hex(0x9a6440);
const SHINGLES: Rgb = Rgb::hex(0x6a4a5a);
const STONES: Rgb = Rgb::hex(0x8a7f86);

/// A lamp, or a window with light in it. Such light gets lost in the haze like that of the sun.
fn lamp(place: (i32, i32), tone: usize, light: &Light) -> Star {
    Star::lamp(place, WINDOW_LIGHTS[tone], 0.95 * (1.0 - light.haze))
}

impl View {
    /// A cabin whose gable faces the sun. Returns its windows, and where smoke leaves its chimney.
    pub(super) fn cabin(&mut self, x: i32, words: &[Place]) -> (Vec<Star>, (i32, i32)) {
        let Look { land, ink, .. } = self.look;
        let base = self.horizon - self.in_pixels(0.8);
        let [half, side, wall, roof] = [2.9, 9.0, 3.4, 3.9].map(|length| self.in_pixels(length));
        let light = self.low_light([x - half, x + side + 2 * half], wall + roof, words);
        let (front, back) = (light.on(LOGS, 3), light.on(LOGS, 0));
        let shingles = [1, 2, 3].map(|side| light.on(SHINGLES, side));
        self.picture
            .paint((x, base - wall), (side + half + 1, wall), back);
        // The roof slopes down from its ridge towards the lake, and further than the wall.
        for row in 0..=roof {
            let shift = half - half * row / roof;
            let tone = shingles[if row == roof { 2 } else { row % 2 } as usize];
            self.picture
                .paint((x + shift, base - wall - row + 1), (side + 2, 1), tone);
        }
        let slope = |right: i32| wall + (roof * (half - right) + half / 2) / half;
        for right in -half..=half {
            let high = slope(right.abs());
            self.picture
                .paint((x + right, base - high), (1, high), front);
        }
        for right in 0..=half + 1 {
            let y = base - slope(right);
            self.picture.dot(x - right, y, shingles[2]);
            self.picture.dot(x + right, y, shingles[0]);
        }
        // The bank that it stands on.
        for right in -2 * half..side + 3 * half {
            self.column(x + right, base, land.mix(ink, 0.72));
        }
        let [wide, high] = [1.1, 2.6].map(|length| self.in_pixels(length));
        let chimney = (
            x + side - self.in_pixels(1.4),
            base - wall - roof - high + 1,
        );
        self.picture
            .paint(chimney, (wide, high), light.on(STONES, 1));
        self.picture.paint(chimney, (1, high), light.on(STONES, 3));
        let door = (x + half + side / 2 - wide / 2, base - self.in_pixels(2.3));
        self.picture
            .paint(door, (wide, self.in_pixels(2.3)), back.mix(ink, 0.6));
        let window = |right: i32, tone: usize| Star {
            height: self.in_pixels(1.3),
            ..lamp((x + right, base - self.in_pixels(2.4)), tone, &light)
        };
        let mut lights = vec![window(0, 1)];
        for right in [
            half + self.in_pixels(1.5),
            half + side - self.in_pixels(2.4),
        ] {
            lights.extend((0..wide).map(|i| window(right + i, (i % 2) as usize)));
        }
        (lights, (chimney.0 + wide / 2, chimney.1))
    }

    /// A jetty with a lamp at its end, and a boat beside it. Returns the lamp.
    pub(super) fn jetty(&mut self, end: i32, words: &[Place]) -> Star {
        let ink = self.look.ink;
        let (length, y) = (self.in_pixels(13.0), self.horizon + self.in_pixels(1.2) - 1);
        let light = self.low_light([end - 2 * length, end], self.in_pixels(2.0), words);
        let post = self.in_pixels(1.9);
        for i in 0..5 {
            let x = end - length + i * (length - 1) / 4;
            self.picture.paint((x, y), (1, post), ink);
            self.picture.shade((x, y + post), (1, post), ink, 0.45);
        }
        self.picture
            .paint((end - length - 1, y), (length + 2, 1), light.on(LOGS, 2));
        self.picture
            .shade((end - length - 1, y + 1), (length + 2, 1), ink, 0.75);
        let top = (end - length, y - self.in_pixels(3.2));
        self.picture.paint(top, (1, self.in_pixels(3.2)), ink);
        self.boat(
            (end - length - self.in_pixels(7.4), y + self.in_pixels(1.2)),
            &light,
        );
        lamp(top, 1, &light)
    }

    /// A rowing boat, lower in the middle than at its ends. The second number is the row of the water.
    fn boat(&mut self, (x, water): (i32, i32), light: &Light) {
        let ink = self.look.ink;
        let [half, deep] = [4.4, 1.6].map(|length| self.in_pixels(length));
        for right in -half..=half {
            let part = right as f32 / half as f32;
            let rim = (0.9 * part * part * self.unit).round() as i32;
            let keel = ((1.0 - part.powi(4)) * deep as f32).round().max(1.0) as i32;
            let (x, top) = (x + right, water - deep - rim);
            self.picture
                .paint((x, top), (1, rim + keel), light.on(LOGS, 0));
            self.picture.dot(x, top, light.on(LOGS, 3));
            self.picture
                .shade((x, top + rim + keel), (1, deep), ink, 0.5);
        }
    }

    /// Smoke that rises from a chimney, with the wind from the side of the sun. Returns the columns that
    /// it is in.
    pub(super) fn smoke_above(&mut self, (x, y): (i32, i32)) -> Range<i32> {
        let tone = self.look.glow.mix(PAPER, 0.35);
        let rows = (9.0 * self.unit) as i32;
        let mut columns = x..x;
        for row in 0..rows {
            let part = row as f32 / rows as f32;
            let sway = 5.0 * part * part + 0.9 * (7.0 * part - wave(self.tick)).sin();
            let left = x + (sway * self.unit).round() as i32;
            let wide = self.in_pixels(0.6 + 1.5 * part);
            self.picture
                .shade((left, y - row), (wide, 1), tone, 0.42 * (1.0 - part));
            columns = columns.start.min(left)..columns.end.max(left + wide);
        }
        columns
    }
}
