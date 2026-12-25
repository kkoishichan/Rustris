//! A cherry tree. How much of it is in blossom shows how far a game is.

use super::super::super::color::Rgb;
use super::super::super::look::{BLOSSOM, PAPER};
use super::super::{Place, View};
use super::boughs::{Clump, Tree};
use super::is_in;
use crate::render::noise::{noise, pick};

const BARK: Rgb = Rgb::hex(0x6a4a48);
/// The side of the blossoms that is in the shade.
const SHADE: Rgb = Rgb::hex(0x86527c);

/// Its trunk and its boughs: the places through which they run, and how thick they are there. The tree
/// is as high as 1, and its foot is at 0.
const BOUGHS: [&[[f32; 3]]; 10] = [
    &[[0.02, 0.55, 0.03], [0.05, 0.68, 0.025], [0.02, 0.82, 0.015]],
    &[[0.28, 0.5, 0.03], [0.36, 0.62, 0.025], [0.36, 0.76, 0.015]],
    &[
        [-0.12, 0.44, 0.03],
        [-0.16, 0.56, 0.025],
        [-0.12, 0.7, 0.015],
    ],
    &[
        [-0.02, 0.27, 0.06],
        [-0.12, 0.42, 0.045],
        [-0.26, 0.5, 0.03],
        [-0.42, 0.52, 0.015],
    ],
    &[
        [0.04, 0.36, 0.06],
        [0.05, 0.5, 0.045],
        [0.14, 0.66, 0.03],
        [0.17, 0.84, 0.015],
    ],
    &[
        [0.04, 0.35, 0.065],
        [0.17, 0.44, 0.05],
        [0.33, 0.5, 0.04],
        [0.5, 0.54, 0.028],
        [0.68, 0.47, 0.015],
    ],
    &[[0.42, 0.52, 0.025], [0.5, 0.64, 0.015]],
    &[[-0.05, -0.02, 0.05], [-0.01, 0.05, 0.05], [0.0, 0.12, 0.05]],
    &[[0.09, -0.02, 0.05], [0.04, 0.05, 0.05], [0.02, 0.12, 0.05]],
    &[
        [0.02, 0.0, 0.15],
        [0.035, 0.08, 0.115],
        [-0.015, 0.22, 0.1],
        [0.05, 0.38, 0.08],
    ],
];
/// Where its blossoms are, from back to front: the middle of every clump, and how far it reaches to
/// both sides and up.
const BACK: [[f32; 4]; 6] = [
    [-0.28, 0.62, 0.15, 0.1],
    [-0.1, 0.75, 0.17, 0.12],
    [0.12, 0.82, 0.18, 0.12],
    [0.32, 0.75, 0.17, 0.12],
    [0.5, 0.62, 0.15, 0.1],
    [0.14, 0.66, 0.12, 0.08],
];
pub const FRONT: [[f32; 4]; 15] = [
    [0.08, 0.94, 0.13, 0.085],
    [-0.09, 0.87, 0.12, 0.08],
    [0.25, 0.88, 0.12, 0.08],
    [-0.23, 0.74, 0.12, 0.085],
    [0.41, 0.77, 0.12, 0.08],
    [0.1, 0.77, 0.13, 0.085],
    [-0.38, 0.62, 0.12, 0.08],
    [0.58, 0.64, 0.12, 0.08],
    [-0.12, 0.62, 0.11, 0.075],
    [0.3, 0.65, 0.12, 0.075],
    [-0.5, 0.5, 0.09, 0.065],
    [-0.27, 0.51, 0.08, 0.055],
    [0.46, 0.57, 0.09, 0.055],
    [0.72, 0.5, 0.1, 0.065],
    [0.8, 0.41, 0.055, 0.045],
];
/// Where petals gather on the water: to the right of its foot, how far below the shore, and how many.
const DRIFTS: [[f32; 3]; 4] = [
    [0.04, 0.24, 5.0],
    [0.64, 0.3, 5.0],
    [0.34, 0.46, 6.0],
    [0.68, 0.6, 4.0],
];
/// A tree that is not as high as that, in pixels, loses less of them.
const LARGE: f32 = 30.0;
/// How far it reaches to the left and to the right.
pub const CROWN: [f32; 2] = [0.54, 0.8];
/// How many petals are in the air if there is wind, and how many steps they take to the ground.
pub const PETALS: usize = 9;
const FALL: f32 = 45.0;

/// What blossoms look like, from the ones in the shade to the ones right in the light.
pub fn tones(night: Rgb) -> [Rgb; 4] {
    [
        SHADE.mix(night, 0.3),
        BLOSSOM.mix(SHADE, 0.55),
        BLOSSOM,
        BLOSSOM.mix(Rgb::WHITE, 0.5),
    ]
}

/// Every clump is small at first, and swells until it touches the ones beside it.
fn blossoms(tree: &Tree, bloom: f32, number: u32, [right, up, wide, high]: [f32; 4]) -> Clump {
    let size = (0.38 + 0.9 * bloom - 0.28 * noise(79, number as usize)).clamp(0.3, 1.0);
    Clump {
        seed: 280 + 11 * number,
        middle: tree.place([right, up]),
        reach: [wide, high, 0.8 * high].map(|reach| size * reach * tree.height),
        rough: 0.9,
    }
}

/// Whether a petal of this length can be there.
fn is_free(calm: &[Place], (x, y): (i32, i32), long: i32) -> bool {
    let [columns, rows] = [[x, x + long], [y, y + 1]].map(|ends| ends.map(|end| end as f32));
    !is_in(calm, columns, rows)
}

impl View {
    pub(super) fn cherry(&mut self, tree: &Tree, bloom: f32) {
        let tones = tones(self.look.night);
        self.twigs(tree, bloom);
        for (i, clump) in (0..).zip(BACK) {
            let clump = blossoms(tree, bloom, i, clump);
            self.clump(&clump, |_, _, side| Some(tones[side.saturating_sub(1)]));
        }
        let light = self.light();
        self.boughs(
            tree,
            &BOUGHS,
            &[0, 1, 2, 3].map(|side| light.on(BARK, side)),
        );
        for (i, clump) in (20..).zip(FRONT) {
            let clump = blossoms(tree, bloom, i, clump);
            self.clump(&clump, |_, _, side| Some(tones[side]));
        }
    }

    /// Thin twigs full of buds, which can be seen as long as there are few blossoms in front of them.
    fn twigs(&mut self, tree: &Tree, bloom: f32) {
        let tone = SHADE.mix(BARK, 0.5).mix(self.look.glow, 0.12);
        for (i, [right, up, wide, high]) in BACK.iter().chain(&FRONT).enumerate() {
            let from = tree.place([right - 0.3 * wide * right.signum(), up - 0.9 * high]);
            for twig in 0..4 {
                let [chance, longer] = [83, 84].map(|seed| noise(seed, 5 * i + twig));
                let lean = (twig as f32 - 1.5) / 1.9 + 0.3 * (chance - 0.5);
                let long = (1.04 + 0.3 * longer - 0.75 * bloom) * (1.0 - 0.4 * lean * lean);
                let to = tree.place([right + lean * wide, up + long * high]);
                let steps = (1.5 * tree.height * (wide + high)).ceil() as i32;
                for step in 0..=steps {
                    let part = step as f32 / steps as f32;
                    // They bend upwards.
                    let x = from[0] + (to[0] - from[0]) * part * (0.4 + 0.6 * part);
                    let y = from[1] + (to[1] - from[1]) * part;
                    self.picture.dot(x as i32, y as i32, tone);
                }
            }
        }
    }

    /// Petals that swim below the tree, more and more of them the more of it is in blossom. There are
    /// none where it has to be calm.
    pub(super) fn swimming_petals(&mut self, tree: &Tree, bloom: f32, calm: &[Place]) {
        if tree.foot[0] < 0.0 {
            // Only a bough is in the window. Most of them are where the tree is.
            return;
        }
        let tones = [BLOSSOM.mix(SHADE, 0.55), BLOSSOM.mix(SHADE, 0.2)];
        // They stay together below a small tree in a high window.
        let rows = ((self.height - self.horizon) as f32).min(1.8 * tree.height);
        let share = bloom * (tree.height / LARGE).min(1.0);
        for (drift, [right, down, count]) in DRIFTS.into_iter().enumerate() {
            for i in 0..(count * share).round() as usize {
                let i = 10 * drift + i;
                let [dx, dy] = [85, 86].map(|seed| noise(seed, i) + noise(seed + 2, i) - 1.0);
                let x = tree.foot[0] + tree.height * (right + 0.22 * dx + 0.09 * dy);
                let (x, y) = (x as i32, self.horizon + (rows * (down + 0.07 * dy)) as i32);
                let long = 1 + pick(89, i, 2) as i32;
                if is_free(calm, (x, y), long) {
                    let tone = tones[pick(90, i, 2)].mix(self.look.night, 0.2);
                    self.picture.paint((x, y), (long, 1), tone);
                }
            }
        }
    }

    /// Petals on their way down.
    pub(super) fn falling_petals(&mut self, tree: &Tree, calm: &[Place]) {
        let tones = [BLOSSOM.mix(PAPER, 0.6), BLOSSOM, BLOSSOM.mix(SHADE, 0.55)];
        for i in 0..PETALS {
            // One after the other, or some of them would arrive at the same time.
            let start = (i as f32 + noise(73, i)) / PETALS as f32;
            let part = (self.tick as f32 / FALL + start).rem_euclid(1.0);
            let [x, y] = tree.place([1.1 * noise(74, i) - 0.4 + 0.6 * part, 0.75 * (1.0 - part)]);
            let sway = 1.5 * (0.6 * FALL * part + i as f32).sin();
            let (x, y) = ((x + sway).round() as i32, y.round() as i32);
            if is_free(calm, (x, y), 1) {
                self.picture.dot(x, y, tones[i % tones.len()]);
            }
        }
    }
}
