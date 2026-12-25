//! The palace of the mountain king.

use super::super::look::Look;
use super::{PALACE_CALM, Star, Sun, View, WINDOW_LIGHTS};
use crate::render::noise::pick;

/// The palace on the other side of a lake: how far its towers and walls are from the middle, half of
/// their width, and how high they and their roofs are. The sky is as high as 1.
const PALACE: [[f32; 4]; 13] = [
    [0.0, 0.05, 0.3, 0.2],
    [0.0, 0.0875, 0.2, 0.0],
    [0.0, 0.2, 0.15, 0.0],
    [0.0, 0.5875, 0.1, 0.0],
    [-0.2, 0.0375, 0.225, 0.15],
    [0.2, 0.0375, 0.225, 0.15],
    [-0.36, 0.0125, 0.15, 0.09],
    [0.35, 0.0125, 0.15, 0.09],
    [-0.5875, 0.0375, 0.14, 0.13],
    [0.5875, 0.0375, 0.14, 0.13],
    [-1.31, 0.03, 0.14, 0.11],
    [1.34, 0.03, 0.12, 0.11],
    [1.34, 0.1, 0.02, 0.05],
];
/// Its windows in the order in which they are lit: how many columns of them each one is away from the
/// middle, and in which storey it is. The first one belongs to the king, and light spreads from there.
/// If they came in pairs, they would look like eyes.
const WINDOWS: [[i32; 2]; 21] = [
    [0, 5],
    [-1, 1],
    [0, 3],
    [1, 2],
    [-3, 3],
    [3, 1],
    [-4, 1],
    [0, 4],
    [3, 3],
    [1, 1],
    [-1, 2],
    [-2, 1],
    [3, 2],
    [4, 1],
    [-3, 2],
    [0, 1],
    [2, 1],
    [-3, 1],
    [0, 2],
    [-5, 1],
    [5, 1],
];

/// Goes up from 0 to 1 and down again in straight lines, once on every way of 1.
fn zigzag(way: f32) -> f32 {
    1.0 - (2.0 * way.rem_euclid(1.0) - 1.0).abs()
}

impl View {
    /// The palace of the mountain king, right in front of the moon. Returns its lights.
    pub(super) fn palace(&mut self, lit: usize) -> Vec<Star> {
        self.valley();
        let ink = self.look.ink;
        let (middle, base) = (self.sun.x, self.horizon);
        let size = |part: f32| (part * base as f32).round() as i32;
        for [x, half, wall, roof] in PALACE {
            let half = size(half).max(1);
            for away in -half..=half {
                // Roofs get steeper and steeper.
                let part = 1.0 - away.abs() as f32 / (half + 1) as f32;
                let top = size(wall) + size(roof * part.powf(1.6));
                self.column(middle + size(x) + away, base - top, ink);
            }
        }
        self.lake(0.5);
        self.moonlight();
        let light = |(i, place): (usize, [i32; 2])| {
            // There would be room for 15 storeys below the upper edge of the window.
            let [right, up] = place.map(|count| size(count as f32 / 15.0));
            Star {
                x: middle + right,
                y: base - up,
                height: self.unit.round().max(1.0) as i32,
                color: WINDOW_LIGHTS[pick(91, i, 2)],
                brightness: 1.0,
                calm: PALACE_CALM,
            }
        };
        let places = WINDOWS.into_iter().take(lit);
        places.enumerate().map(light).collect()
    }

    /// Mountains that leave the middle to the palace, and the shore, which rises to a ridge there.
    fn valley(&mut self) {
        // How far from the middle they begin, how high they are, and how long and where their waves
        // are.
        const RANGES: [[f32; 4]; 2] = [[0.45, 0.5, 0.95, 0.12], [0.75, 0.3, 0.6, 0.4]];
        let Look {
            night, land, ink, ..
        } = self.look;
        let tones = [land.mix(night, 0.5), land];
        let whole = self.horizon as f32;
        for x in 0..self.width {
            let away = (x - self.sun.x) as f32 / whole;
            for ([start, height, length, shift], tone) in RANGES.into_iter().zip(tones) {
                let way = away / length + shift;
                let crest = height * (0.5 + 0.35 * zigzag(way) + 0.15 * zigzag(2.7 * way));
                let slope = 0.85 * (away.abs() - start);
                let top = whole * crest.min(slope).max(0.0);
                self.column(x, self.horizon - top.round() as i32, tone);
            }
            let ridge = 0.1 * (1.0 - away.abs() / 1.2).max(0.0).sqrt();
            let top = whole * ridge.max(0.025);
            self.column(x, self.horizon - top.round() as i32, ink);
        }
    }

    /// The light of the moon lies on the water as a way, on which the palace casts its shadow. The
    /// higher the moon is, the brighter that gets.
    fn moonlight(&mut self) {
        let Look {
            sun, night, ink, ..
        } = self.look;
        let Sun {
            x: middle,
            y: top,
            radius,
        } = self.sun;
        let strength = (self.horizon - top) as f32 / self.horizon as f32;
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32 / (self.height - self.horizon) as f32;
            let sway = 1.5 * (1.9 * (y - self.horizon) as f32 + self.wave).sin();
            let half = (radius as f32 * (0.4 + 0.7 * depth) + sway).round() as i32;
            for x in 0..self.width {
                if self.picture.color_at(x, y) == Some(ink) {
                    // Even there, water is brighter than stone.
                    self.picture.blend(x, y, night, 0.35 * (1.0 - depth));
                } else if (middle - half..middle + half).contains(&x) {
                    let part = strength * (0.5 - 0.25 * depth);
                    self.picture.blend(x, y, sun, part);
                }
            }
        }
    }
}
