//! A garden in spring.

use super::super::look::{BLOSSOM, Look, PAPER};
use super::{Sun, View, WINDOW_LIGHTS, shore};
use crate::render::noise::{noise, pick};

/// The branches of the tree in the garden: where they begin, where they end, and how thick they are.
/// It is as high as 1, and its trunk stands at 0.
const BRANCHES: [[f32; 5]; 13] = [
    [0.0, 0.0, 0.06, 0.16, 0.115],
    [0.06, 0.16, 0.02, 0.31, 0.09],
    [0.02, 0.31, 0.1, 0.46, 0.075],
    [0.03, 0.32, -0.12, 0.47, 0.055],
    [-0.12, 0.47, -0.31, 0.53, 0.04],
    [-0.12, 0.47, -0.17, 0.62, 0.03],
    [0.1, 0.46, 0.28, 0.55, 0.055],
    [0.28, 0.55, 0.48, 0.56, 0.04],
    [0.48, 0.56, 0.64, 0.49, 0.03],
    [0.1, 0.46, 0.11, 0.65, 0.05],
    [0.11, 0.65, 0.22, 0.8, 0.035],
    [0.11, 0.62, -0.04, 0.76, 0.035],
    [0.28, 0.55, 0.38, 0.7, 0.035],
];
/// Where its blossoms are: the middle of every cloud of them, and its radius.
const CLOUDS: [[f32; 3]; 9] = [
    [-0.34, 0.57, 0.14],
    [-0.18, 0.66, 0.14],
    [-0.04, 0.8, 0.16],
    [0.12, 0.88, 0.16],
    [0.28, 0.84, 0.16],
    [0.42, 0.73, 0.15],
    [0.54, 0.61, 0.13],
    [0.67, 0.49, 0.11],
    [0.18, 0.7, 0.12],
];
/// How far it reaches to the left and to the right.
const CROWN: [f32; 2] = [0.48, 0.78];
/// How many petals are in the air, unless somebody plays, and how many steps they take to the ground.
pub const PETALS: usize = 9;
const FALL: i32 = 45;

impl View {
    /// A cherry tree and a lantern by a pond. Some petals are on their way down.
    pub(super) fn garden(&mut self, bloom: f32, petals: usize, tick: i32) {
        let Look {
            glow, night, land, ..
        } = self.look;
        // How high the hills are, how much they swing, and how long and where their waves are.
        const HILLS: [[f32; 4]; 2] = [[12.0, 5.0, 52.0, 0.4], [6.0, 3.0, 37.0, 2.9]];
        let middle = self.width as f32 / 2.0;
        let tones = [glow.mix(night, 0.72), land];
        for ([lift, swing, length, start], tone) in HILLS.into_iter().zip(tones) {
            for x in 0..self.width {
                let angle = 2.0 * (x as f32 - middle) / (length * self.unit) + start;
                let height = lift + swing * angle.sin() + 0.8 * (2.3 * angle).sin();
                self.column(x, self.horizon - (height * self.unit).round() as i32, tone);
            }
        }
        for x in 0..self.width {
            self.column(x, shore(self.horizon, x), self.look.ink);
        }
        // The moon is in the middle of the room that there is. In a narrow window, the tree is below
        // something else.
        let Sun { x, radius, .. } = self.sun;
        let (room, radius) = ((2 * x).max(24), radius as f32);
        let height = (self.horizon as f32 / 2.0).min(room as f32 / (CROWN[0] + CROWN[1]));
        let trunk = (x as f32 - 0.8 * radius).max(CROWN[0] * height).round() as i32;
        self.tree(trunk, height, bloom, tick, petals);
        let size = self.unit.round().max(1.0) as i32;
        // It does not stand in the tree.
        let crown = trunk + (CROWN[1] * height).round() as i32;
        let lantern = (x + (1.6 * radius).round() as i32).max(crown + 4 * size);
        if lantern + 4 * size < room {
            self.lantern(lantern, size);
        }
        self.lake(0.58);
    }

    /// Raises the shore around `x`. Returns the row of its top.
    fn mound(&mut self, x: i32, reach: f32, height: f32) -> i32 {
        for dx in -reach as i32..=reach as i32 {
            let rise = height * (1.0 - (dx as f32 / reach).powi(2));
            self.column(x + dx, self.horizon - rise.round() as i32, self.look.ink);
        }
        self.horizon - height.round() as i32
    }

    /// A lantern of stone with a light in it.
    fn lantern(&mut self, x: i32, size: i32) {
        // From the top down: how wide the parts are and how high.
        const PARTS: [[i32; 2]; 7] = [[1, 1], [3, 1], [5, 1], [7, 1], [3, 3], [5, 1], [1, 4]];
        let height: i32 = PARTS.iter().map(|[_, height]| height).sum();
        let top = self.mound(x, 6.0 * size as f32, 2.0 * size as f32) - height * size;
        let mut y = top;
        for [width, height] in PARTS {
            let corner = (x - width / 2 * size, y);
            self.picture
                .paint(corner, (width * size, height * size), self.look.ink);
            y += height * size;
        }
        self.picture
            .paint((x, top + 5 * size), (size, size), WINDOW_LIGHTS[0]);
    }

    fn tree(&mut self, trunk: i32, height: f32, bloom: f32, tick: i32, petals: usize) {
        let ground = self.mound(trunk, 0.34 * height, 0.1 * height);
        let place =
            |right: f32, up: f32| (trunk as f32 + height * right, ground as f32 - height * up);
        for [right, up, to_right, to_up, thickness] in BRANCHES {
            let ((x, y), (to_x, to_y)) = (place(right, up), place(to_right, to_up));
            let thickness = (thickness * height).round().max(1.0) as i32;
            let steps = (to_x - x).abs().max((to_y - y).abs()).ceil().max(1.0) as i32;
            for step in 0..=steps {
                let part = step as f32 / steps as f32;
                let (x, y) = (x + (to_x - x) * part, y + (to_y - y) * part);
                let left = x.round() as i32 - thickness / 2;
                self.picture
                    .paint((left, y.round() as i32), (thickness, 1), self.look.ink);
            }
        }
        // The light comes from above.
        let tones = [
            BLOSSOM.mix(PAPER, 0.55),
            BLOSSOM,
            BLOSSOM.mix(self.look.land, 0.35),
        ];
        let size = self.unit.round().max(1.0) as i32;
        let [columns, rows] = [CROWN[0] + CROWN[1], 1.05].map(|part| (part * height) as i32 / size);
        for (row, column) in (0..rows).flat_map(|row| (0..columns).map(move |column| (row, column)))
        {
            let right = (column * size) as f32 / height - CROWN[0];
            let up = (row * size) as f32 / height;
            // Where in a cloud it is, whose edges are at 1.
            let inside = CLOUDS.iter().find_map(|&[x, y, radius]| {
                let (dx, dy) = ((right - x) / radius, (up - y) / (0.8 * radius));
                (dx.hypot(dy) < 1.0).then_some((dx, dy))
            });
            let Some((dx, dy)) = inside else {
                continue;
            };
            let number = (row * columns + column) as usize;
            if noise(71, number) > bloom * (1.25 - 0.85 * (dx * dx + dy * dy)) {
                continue;
            }
            let tone = match dy + 0.8 * (noise(72, number) - 0.5) {
                0.25.. => tones[0],
                -0.35.. => tones[1],
                _ => tones[2],
            };
            let (x, y) = place(right, up);
            self.picture
                .paint((x.round() as i32, y.round() as i32), (size, size), tone);
        }
        for i in 0..petals {
            let step = (tick + pick(73, i, FALL as usize) as i32) % FALL;
            let part = step as f32 / FALL as f32;
            let (x, y) = place(1.1 * noise(74, i) - 0.4 + 0.6 * part, 0.75 * (1.0 - part));
            let sway = 1.5 * (0.6 * step as f32 + i as f32).sin();
            let tone = tones[i % tones.len()];
            self.picture
                .dot((x + sway).round() as i32, y.round() as i32, tone);
        }
    }
}
