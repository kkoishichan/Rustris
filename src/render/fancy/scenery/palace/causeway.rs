//! The gate of the fortress, the causeway that leads to it over the lake, and torches.

use super::super::super::color::Rgb;
use super::super::layer::Layer;
use super::super::light::warmth;
use super::super::{MIRRORED, Star, View};
use super::masonry::Mason;
use crate::render::noise::rise;

/// The flame of a torch, and its light. Both are redder than those of windows.
const FLAME: Rgb = Rgb::hex(0xff9440);
pub const EMBER: Rgb = Rgb::hex(0xff6e30);
/// Nothing is so close to a torch, or it would look like a part of it.
const TORCH_CALM: (i32, i32) = (2, 2);
/// The gatehouse: where it begins and ends, and how high it is.
const GATEHOUSE: [f32; 3] = [0.235, 0.36, 0.185];
/// Where the gate is, half of its width, and how high it is.
const GATE: [f32; 3] = [0.28, 0.028, 0.11];
/// How high its torches are.
const TORCHES: f32 = 0.09;
/// The tower beside it: its middle, half of its width, and how high it is.
const GATE_TOWER: [f32; 3] = [0.365, 0.027, 0.205];
/// From the gate to the shore on the right, and how high the causeway is above the water. Far away, it
/// gets lost in the mist.
const CAUSEWAY: [f32; 3] = [0.25, 1.0, 0.05];
const LOST: [f32; 2] = [0.5, 0.95];
/// How far it is from one of its piers to the next one.
const SPAN: f32 = 0.105;

impl Mason<'_> {
    /// Paints the gate and the tower beside it, and returns its torches.
    pub fn gate(&mut self) -> Vec<Star> {
        let stone = self.stone_tones(0.0);
        let [left, right, top] = GATEHOUSE.map(|part| self.of_sky(part));
        self.stone([left, right], [0, top], stone[2]);
        self.stone([left, right], [top - 1, top], stone[4]);
        self.merlons([left, right], top, stone[3]);
        let [middle, half, high] = GATE.map(|part| self.of_sky(part));
        let dark = stone[0].mix(self.view.look.ink, 0.5);
        for right in -half..=half {
            let arch = high - i32::from(right.abs() == half);
            self.stone([middle + right; 2], [0, arch], dark);
        }
        self.gate_tower();
        let up = self.of_sky(TORCHES);
        let torches = [-1, 1].map(|side| self.view.torch([middle + side * (half + 1), up]));
        torches.into()
    }

    fn gate_tower(&mut self) {
        let stone = self.stone_tones(0.0);
        let [middle, half, top] = GATE_TOWER.map(|part| self.of_sky(part));
        let half = half.max(1);
        self.round_wall([middle, half], [0, top], &stone, -1);
        self.gallery([middle, half], top, &stone);
    }

    /// Low arches over the water, which end somewhere in the mist.
    pub fn causeway(&mut self) {
        let stone = self.stone_tones(0.05);
        let [left, right, top] = CAUSEWAY.map(|part| self.of_sky(part));
        let span = self.of_sky(SPAN).max(4);
        for x in left..=right {
            let place = (x - left).rem_euclid(span);
            // An arch is higher in its middle.
            let arch = match place {
                0 | 1 => 0,
                2 => top - 2,
                _ if place == span - 1 => top - 2,
                _ => top - 1,
            };
            let there = 1.0 - rise(LOST[0], LOST[1], x as f32 / self.view.horizon as f32);
            for up in arch.max(0)..top {
                let tone = if up == top - 1 || place == 0 { 3 } else { 2 };
                let (x, y) = (self.view.sun.x + x, self.view.horizon - 1 - up);
                self.view.picture.blend(x, y, stone[tone], there);
            }
        }
    }
}

impl View {
    /// A torch so far from the middle of the fortress and from the water.
    pub(super) fn torch(&self, [right, up]: [i32; 2]) -> Star {
        let place = (self.sun.x + right, self.horizon - up);
        Star {
            calm: TORCH_CALM,
            ..Star::lamp(place, FLAME, 0.95)
        }
    }

    /// The light of torches and windows falls on the walls around them, and the water draws it out.
    pub(super) fn gleam(&mut self, lights: &[Star], color: Rgb, strength: f32) {
        let mut layer = Layer::new((self.width, self.height));
        for light in lights {
            let (x, up) = (light.x as f32 + 0.5, (self.horizon - light.y) as f32);
            let image = self.horizon as f32 + 1.0 + up / MIRRORED;
            let strength = strength * light.brightness;
            let spots = [
                ([x, light.y as f32 + 0.5], 0.42, [2.4, 1.9]),
                ([x, image + 1.2 * self.unit], 0.4, [0.6, 1.9]),
            ];
            for (place, part, size) in spots {
                self.spot(&mut layer, place, part * strength, size);
            }
        }
        self.light_up(&layer, color, warmth);
    }
}
