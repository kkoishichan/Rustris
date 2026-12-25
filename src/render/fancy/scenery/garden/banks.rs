//! The banks of the pond: moss and stones on the near one, and trees behind the other one.

use super::super::super::look::Look;
use super::super::View;
use super::boughs::Clump;
use crate::render::noise::{cloud, hill, noise, smooth};

/// Stones at the edge of the near bank: where they are on the way to its end, how far they reach to
/// both sides, and how high they are, in pixels of a window of the usual height.
const STONES: [[f32; 3]; 6] = [
    [0.03, 3.4, 2.4],
    [0.1, 1.5, 1.2],
    [0.46, 1.4, 1.0],
    [0.53, 2.8, 1.8],
    [0.61, 1.3, 0.9],
    [0.94, 1.6, 1.3],
];

impl View {
    /// Trees along the other bank, lower and lower towards the middle and in front of the moon.
    pub(super) fn grove(&mut self) {
        let Look {
            glow,
            night,
            land,
            ink,
            ..
        } = self.look;
        let tones = [
            land.mix(ink, 0.55),
            land.mix(ink, 0.3),
            land.mix(night, 0.4),
            land.mix(glow, 0.14),
        ];
        let (unit, horizon) = (self.unit, self.horizon);
        let half = self.width as f32 / 2.0;
        let mut x = -4.0 * unit;
        for i in 0.. {
            if x > self.width as f32 + 4.0 * unit {
                break;
            }
            let away = ((x - half) / half).abs().min(1.0);
            let near = hill(x - self.sun.x as f32, 1.2 * self.sun.radius as f32);
            let valley = 1.0 - 0.6 * near;
            let high = (1.4 + 5.5 * away.powf(1.8)) * (0.6 + 0.7 * noise(45, i)) * valley * unit;
            let tree = Clump {
                seed: 600 + 3 * i as u32,
                middle: [x, horizon as f32 - 0.5 * high],
                reach: [1.25 * high, 1.4 * high, 0.6 * high],
                rough: 0.8,
            };
            self.clump(&tree, |_, y, side| (y < horizon).then(|| tones[side]));
            x += (0.8 + 1.3 * noise(46, i)) * high.max(1.6 * unit);
        }
    }

    /// A strip of grass in the light of the sky. It is closer on the right.
    pub(super) fn far_bank(&mut self) {
        let Look {
            glow,
            night,
            land,
            ink,
            ..
        } = self.look;
        for x in 0..self.width {
            let right = x as f32 / self.unit;
            let from_edge = (self.width - x) as f32 / self.unit;
            let wave = smooth(41, right / 9.0) + 0.4 * smooth(42, right / 3.0);
            let height = (0.5 + 0.9 * wave + 2.0 * hill(from_edge - 12.0, 20.0)) * self.unit;
            let top = self.horizon - height.round() as i32;
            self.column(x, top, land.mix(ink, 0.5));
            self.picture
                .dot(x, top, land.mix(night, 0.2).mix(glow, 0.1));
        }
    }

    /// The bank on which the cherry tree stands, up to this column. The moon shines on its moss from
    /// above.
    pub(super) fn mossy_bank(&mut self, end: i32) {
        let Look {
            glow, land, ink, ..
        } = self.look;
        let tones = [
            land.mix(glow, 0.4),
            land.mix(glow, 0.16),
            land.mix(ink, 0.18),
            land.mix(ink, 0.42),
            land.mix(ink, 0.58),
        ];
        for x in 0..end {
            let part = x as f32 / end as f32;
            let right = x as f32 / self.unit;
            let height = 4.0 * (1.0 - part * part) + 0.7 * smooth(43, right / 4.0);
            let height = height * (12.0 * (1.0 - part)).min(1.0) * self.unit;
            let top = self.horizon - height.round() as i32;
            for y in top..self.horizon {
                let patch = cloud(48, [right / 2.6, y as f32 / 3.0]) - 0.45;
                let tone = match (y - top) as f32 / self.unit + 1.8 * patch {
                    ..0.4 => 0,
                    ..1.1 => 1,
                    ..2.1 => 2,
                    ..3.4 => 3,
                    _ => 4,
                };
                self.picture.dot(x, y, tones[tone]);
            }
        }
    }

    /// It is closer than the other one, so it ends further down. This is painted after the water.
    pub(super) fn near_bank(&mut self, end: i32) {
        let Look { land, ink, .. } = self.look;
        let unit = self.unit;
        let front = |x: i32| {
            let part = x as f32 / end as f32;
            let bend = 2.2 * (1.0 - part * part) + 0.8 * smooth(44, x as f32 / unit / 5.0) - 0.4;
            (bend * unit).round().max(0.0) as i32
        };
        for x in 0..end {
            let edge = self.horizon + front(x);
            for y in self.horizon..edge {
                let patch = cloud(
                    49,
                    [x as f32 / 4.0, y as f32 / 1.6].map(|place| place / unit),
                );
                let dark = if patch < 0.42 { 0.42 } else { 0.58 };
                self.picture.dot(x, y, land.mix(ink, dark));
            }
            let shadow = (1, (1.6 * unit) as i32);
            self.picture.shade((x, edge), shadow, ink, 0.4);
        }
        for (i, [part, wide, high]) in (0..).zip(STONES) {
            let x = part * end as f32;
            let bottom = self.horizon + front(x as i32) + 1;
            self.boulder([x, wide, high], bottom, 800 + 7 * i);
        }
    }
}
