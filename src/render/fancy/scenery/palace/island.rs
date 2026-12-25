//! The rock that carries the fortress.

use super::super::super::color::Rgb;
use super::masonry::Mason;
use crate::render::noise::pick;

const ROCK: Rgb = Rgb::hex(0x90645a);

/// An edge of the rock that runs down from its top: where it is at the water and at its top, how high
/// it is there, and the tone of the face to its right. Lengths are parts of the height of the sky,
/// measured from the middle of the keep. Faces towards the moon are in the light, and it is right
/// behind the middle.
type Edge = (f32, f32, f32, usize);

const CLIFFS: [Edge; 21] = [
    (-0.64, -0.61, 0.025, 0),
    (-0.6, -0.575, 0.07, 1),
    (-0.52, -0.535, 0.086, 3),
    (-0.465, -0.49, 0.08, 1),
    (-0.43, -0.42, 0.06, 2),
    (-0.34, -0.355, 0.068, 3),
    (-0.3, -0.32, 0.086, 0),
    (-0.26, -0.245, 0.088, 1),
    (-0.155, -0.175, 0.076, 2),
    (-0.11, -0.13, 0.05, 1),
    (-0.075, -0.06, 0.064, 2),
    (0.03, 0.015, 0.07, 1),
    (0.07, 0.085, 0.05, 2),
    (0.11, 0.105, 0.078, 1),
    (0.195, 0.18, 0.07, 0),
    (0.23, 0.225, 0.046, 2),
    (0.35, 0.34, 0.04, 1),
    (0.38, 0.395, 0.07, 3),
    (0.415, 0.425, 0.088, 1),
    (0.48, 0.465, 0.078, 0),
    (0.545, 0.515, 0.02, 0),
];

impl Mason<'_> {
    pub fn island(&mut self) {
        let tones = self.tones_of(ROCK, 0.0);
        let (whole, unit) = (self.view.horizon as f32, self.view.unit);
        for (i, pair) in CLIFFS.windows(2).enumerate() {
            let [(foot, top, high, tone), (next_foot, next_top, next_high, _)] = [pair[0], pair[1]];
            // Chance makes steps of the edges, and neighbours share them.
            let edge = |i: usize, [foot, top]: [f32; 2], part: f32, row: i32| {
                let step = pick(55, i * 40 + (row / 2) as usize, 3) as f32 - 1.0;
                (whole * (foot + (top - foot) * part) + 0.4 * unit * step).round() as i32
            };
            let most = self.of_sky(high.max(next_high)).max(1);
            for row in 0..most {
                let part = (row as f32 + 0.5) / most as f32;
                let left = edge(i, [foot, top], part, row);
                let right = edge(i + 1, [next_foot, next_top], part, row);
                for x in left..right {
                    let along = (x - left) as f32 / (right - left) as f32;
                    let height = self.of_sky(high + (next_high - high) * along).max(1);
                    if row < height {
                        self.stone([x; 2], [row, row + 1], tones[tone]);
                    }
                }
            }
        }
    }
}
