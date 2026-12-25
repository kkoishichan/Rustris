//! Firs, alone or in a wood, and reeds.

use super::super::color::Rgb;
use super::super::look::Look;
use super::super::motion::wave;
use super::View;
use crate::render::noise::{noise, pick};

/// Firs along a shore. Lengths are in pixels of a window of the usual height.
pub struct Wood {
    pub seed: u32,
    /// How far it is at least from one to the next, and at most.
    pub gap: [f32; 2],
    /// The same for their heights.
    pub height: [f32; 2],
    /// How far behind the shore they stand.
    pub behind: f32,
    /// How dark they are, and how much light there is on the side of the sun, both from 0 to 1.
    pub dark: f32,
    pub shine: f32,
}

/// The upper edge of a shore that ends at this row of pixels.
fn shore(base: i32, x: i32) -> i32 {
    let x = x as f32;
    base - 1 - (1.5 * (x / 9.0).sin() + 1.2 * (x / 4.1).sin()).round() as i32
}

impl View {
    /// Three quarters of the places are taken, so there are gaps.
    pub(super) fn wood(&mut self, wood: &Wood) {
        let Look {
            glow, land, ink, ..
        } = self.look;
        let needles = land.mix(ink, wood.dark);
        let lit = needles.mix(glow, wood.shine);
        let chance = |seed: u32, i: usize, [low, high]: [f32; 2]| {
            low + (high - low) * noise(wood.seed + seed, i)
        };
        let (horizon, back) = (self.horizon, (wood.behind * self.unit).round() as i32);
        let base = |x: i32| shore(horizon, x) - back;
        for x in 0..self.width {
            self.column(x, base(x), needles);
        }
        let mut x = -2.0;
        for i in 0.. {
            if x > self.width as f32 + 2.0 {
                break;
            }
            let place = x as i32;
            // Right in front of the sun, both sides are in the shade.
            let away = (place - self.sun.x) as f32 / self.sun.radius as f32;
            let tones = match away {
                ..-0.8 => [needles, needles, lit],
                0.8.. => [needles, lit, needles],
                _ => [needles; 3],
            };
            if noise(wood.seed + 2, i) < 0.75 {
                let height = (chance(1, i, wood.height) * self.unit).round() as i32;
                self.fir((place, base(place) + 1), height, tones);
            }
            x += chance(3, i, wood.gap) * self.unit;
        }
    }

    /// `tones` are the ones of its needles, and of the tips of its branches on the left and on the
    /// right.
    pub(super) fn fir(
        &mut self,
        (x, base): (i32, i32),
        height: i32,
        [needles, left, right]: [Rgb; 3],
    ) {
        let half_of = |row: i32| (0.22 * row as f32 + 0.5 * (row % 3) as f32) as i32;
        for row in 0..height {
            let half = half_of(row);
            for away in -half..=half {
                let is_covered = row > 0 && away.abs() <= half_of(row - 1);
                let tone = match away {
                    _ if is_covered => needles,
                    ..=0 => left,
                    _ => right,
                };
                self.picture.dot(x + away, base - height + row, tone);
            }
        }
    }

    /// Reeds in front of everything else, at the lower edge of the window. `size` is how far they reach
    /// to both sides, and how high.
    pub(super) fn reeds(&mut self, middle: i32, [reach, height]: [f32; 2]) {
        let Look {
            glow, land, ink, ..
        } = self.look;
        let tones = [ink.mix(land, 0.3), ink.mix(land, 0.12), ink];
        let unit = self.unit;
        let bottom = self.height - 1;
        for i in 0..(2.4 * reach) as usize {
            let right = 2.0 * noise(65, i) - 1.0;
            let is_stalk = i % 4 == 3;
            let tall = height * (1.0 - 0.7 * right * right) * (0.45 + 0.4 * noise(66, i));
            let tall = if is_stalk { 1.25 * tall } else { tall };
            // Leaves bend, stalks hardly do.
            let bend = (noise(67, i) - 0.42) * if is_stalk { 0.16 } else { 1.0 };
            let sway = 0.03 * (wave(self.tick) + 0.7 * i as f32).sin();
            let foot = middle as f32 + right * reach * unit;
            let at = |part: f32| {
                let x = foot + (bend * part.powf(2.2) + sway * part) * tall * unit;
                let drop = 0.55 * bend.abs() * part.powi(4);
                let y = bottom as f32 - (part - drop) * tall * unit;
                (x.round() as i32, y.round() as i32)
            };
            let steps = (1.5 * tall * unit) as i32;
            for step in 0..=steps {
                let (x, y) = at(step as f32 / steps as f32);
                self.picture.dot(x, y, tones[pick(68, i, 3)]);
            }
            if is_stalk {
                let (x, y) = at(0.94);
                let [wide, high] = [0.9, 3.0].map(|length| self.in_pixels(length));
                self.picture.paint((x, y), (wide, high), tones[2]);
                self.picture
                    .paint((x + wide, y), (1, high), ink.mix(glow, 0.32));
            }
        }
    }
}
