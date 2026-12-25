//! An oasis in the desert.

use std::f32::consts::PI;

use super::{Sun, View, shore};

/// The leaves of a palm: where the way of each one bends, and where it ends, to the right and up from
/// the top. The palm is as high as 1.
const LEAVES: [[f32; 4]; 9] = [
    [0.24, 0.2, 0.52, -0.12],
    [0.18, 0.34, 0.46, 0.14],
    [0.12, 0.06, 0.25, -0.27],
    [-0.24, 0.2, -0.5, -0.14],
    [-0.18, 0.34, -0.44, 0.12],
    [-0.12, 0.06, -0.22, -0.28],
    [0.05, 0.24, 0.25, 0.35],
    [-0.05, 0.26, -0.24, 0.33],
    [0.02, 0.16, 0.03, 0.32],
];

impl View {
    /// Dunes around a lake, and palms on its shore.
    pub(super) fn oasis(&mut self) {
        // How high they are, how much they swing, how long and where their waves are, and how bright.
        const DUNES: [[f32; 5]; 3] = [
            [11.0, 4.0, 27.0, 0.3, 0.5],
            [6.5, 4.0, 35.0, 2.2, 0.3],
            [2.5, 2.2, 43.0, 4.4, 0.12],
        ];
        let (unit, middle, sun) = (self.unit, self.width as f32 / 2.0, self.sun.x);
        for [lift, swing, length, start, brightness] in DUNES {
            let tone = self.look.ink.mix(self.look.land, 2.0 * brightness);
            let height = |x: f32| {
                let angle = 2.0 * (x - middle) / (length * unit) + start;
                (lift + swing * angle.sin() + 1.4 * (2.15 * angle).sin()) * unit
            };
            for x in 0..self.width {
                let top = (self.horizon as f32 - height(x as f32)).round() as i32;
                // Close to the sun, crests shine, and so do the sides that face it. Right below it, no
                // side does.
                let away = (x - sun).abs() as f32 / (0.7 * self.width as f32);
                let shine = brightness * (1.0 - away).max(0.0);
                let sunny = tone.mix(self.look.glow, 0.36 * shine * (6.0 * away).min(1.0));
                for y in top.max(0)..self.horizon {
                    // The ridge between two sides winds down from the crest.
                    let depth = (y - top) as f32 / unit;
                    let ridge = x as f32 - (1.3 * depth + 1.6 * (0.55 * depth).sin()) * unit;
                    let is_rising = height(ridge + 1.0) > height(ridge - 1.0);
                    let is_sunny = is_rising == (x >= sun);
                    self.picture.dot(x, y, if is_sunny { sunny } else { tone });
                }
                self.picture.dot(x, top, tone.mix(self.look.glow, shine));
            }
        }
        for x in 0..self.width {
            self.column(x, shore(self.horizon, x), self.look.ink);
        }
        // As in the garden, the sun is in the middle of the room that there is.
        let Sun { x, radius, .. } = self.sun;
        let (room, radius) = ((2 * x).max(24) as f32, radius as f32);
        let height = (0.56 * self.horizon as f32).min(0.8 * room);
        let foot = (x as f32 - 1.55 * radius).max(0.1 * height);
        self.palm(foot, height, 0.2);
        self.palm(foot - 0.55 * radius, 0.66 * height, -0.16);
        // On the other side, there is something else in the way if the room is small.
        if room > 36.0 {
            let far = self.width as f32 - 0.9 * x as f32;
            self.palm(far, 0.24 * self.horizon as f32, -0.15);
            self.palm(far + 0.4 * radius, 0.17 * self.horizon as f32, 0.2);
        }
        self.lake(0.5);
    }

    /// Its trunk leans to one side.
    fn palm(&mut self, foot: f32, height: f32, lean: f32) {
        let (ink, unit, ground) = (self.look.ink, self.unit, self.horizon as f32);
        let bent = |part: f32| foot + lean * height * part.powf(1.8);
        let steps = height.round() as i32;
        for step in 0..=steps {
            let part = step as f32 / steps as f32;
            let half = 0.5 * unit * (1.5 - 0.7 * part);
            let [left, right] = [-half, half].map(|side| (bent(part) + side).round() as i32);
            let y = (ground - part * height).round() as i32;
            self.picture
                .paint((left, y), ((right - left).max(1), 1), ink);
        }
        for [bend, over, right, up] in LEAVES {
            let steps = (2.0 * height * right.hypot(up)).ceil() as i32;
            let mut last = None;
            for step in 0..=steps {
                let part = step as f32 / steps as f32;
                let [first, second] = [2.0 * part * (1.0 - part), part * part];
                let x = (bent(1.0) + height * (first * bend + second * right)).round() as i32;
                let y = (ground - height * (1.0 + first * over + second * up)).round() as i32;
                // It is as wide as this somewhere in the middle, and looks like a comb below.
                let wide = 0.1 * height * (PI * (0.86 * part + 0.14).min(1.0)).sin();
                let wide = if x.rem_euclid(3) == 0 {
                    1.35 * wide
                } else {
                    0.75 * wide
                };
                let rows = if last == Some(x) || height < 24.0 {
                    1
                } else {
                    wide.round().max(1.0) as i32
                };
                self.picture.paint((x, y), (1, rows), ink);
                last = Some(x);
            }
        }
    }
}
