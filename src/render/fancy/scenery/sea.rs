//! The open sea.

use super::super::look::Look;
use super::clouds::Cloud;
use super::{MIRRORED, View};
use crate::render::noise::pick;

const CLOUDS: [Cloud; 3] = [
    Cloud::new(81, [0.3, 0.3], [30.0, 6.0]),
    Cloud::new(82, [0.86, 0.4], [26.0, 7.0]),
    Cloud::new(83, [0.6, 0.7], [34.0, 4.5]),
];

impl View {
    /// The sun leaves a way on it, and small waves catch some of its light.
    pub(super) fn sea(&mut self, drift: i32) {
        self.clouds(&CLOUDS, drift);
        // How much of the sky the water mirrors in the distance. The rest gets lost between the waves.
        const MIRROR: f32 = 0.24;
        let Look {
            sun,
            glow,
            land,
            ink,
            ..
        } = self.look;
        // How much of the sun is above the water.
        let radius = self.sun.radius as f32;
        let shining = (self.horizon - self.sun.y) as f32 / (2.0 * radius) + 0.5;
        let strength = 0.3 + 0.7 * shining.clamp(0.0, 1.0);
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32 / (self.height - self.horizon) as f32;
            let tone = land.mix(ink, 0.1 + (5.0 * depth).floor() / 5.0);
            let source = self.horizon - 1 - (MIRRORED * (y - self.horizon) as f32).round() as i32;
            for x in 0..self.width {
                let above = self.picture.color_at(x, source.max(0)).unwrap_or(tone);
                self.picture
                    .dot(x, y, tone.mix(above, MIRROR * (1.0 - depth)));
            }
            for i in 0..self.width / 20 {
                let place = (y * self.width + i) as usize;
                let shift = (1.5 * (self.wave + y as f32).sin()).round() as i32;
                let x = pick(21, place, self.width as usize) as i32 + shift;
                // Fewer waves catch the light far away from the sun.
                let away = (x - self.sun.x).abs() as f32 / self.width as f32;
                for x in x..x + 2 + pick(22, place, 6) as i32 {
                    self.picture.blend(x, y, glow, 0.15 * (1.0 - away));
                }
            }
            // The way of the sun over the water.
            if (y - self.horizon) % 5 != 3 {
                let narrow = if y % 2 == 0 { 1.0 } else { 0.55 };
                let half = radius * (1.1 - 0.5 * depth) * narrow;
                let half = (half + 1.6 * (2.3 * y as f32 + self.wave).sin()).round() as i32;
                let color = tone.mix(sun, strength * (0.66 - 0.4 * depth));
                self.picture
                    .paint((self.sun.x - half, y), (2 * half, 1), color);
            }
        }
    }
}
