//! The way that the light of the moon makes over the water, and the shadow of the palace on it.

use std::ops::Range;

use super::super::super::look::Look;
use super::super::super::picture::Picture;
use super::super::{MIRRORED, View};
use crate::render::noise::{hill, noise, pick};

/// How bright the way is between the waves that catch the light. Without that, it would fall apart.
const BETWEEN: f32 = 0.4;
/// How much of it there is in the shadow.
const IN_THE_SHADOW: f32 = 0.05;

impl View {
    /// `sky` is what there is without the palace, and `image` what the water mirrors. Wherever something
    /// is in front of the sky, it casts its shadow.
    pub(super) fn moonlight(&mut self, sky: &Picture, image: &Picture) {
        let Look { sun, glow, .. } = self.look;
        let rows = (self.height - self.horizon) as f32;
        for y in self.horizon + 1..self.height {
            let depth = (y - self.horizon) as f32;
            let part = depth / rows;
            let source = self.horizon - 1 - (MIRRORED * depth) as i32;
            let wide = (0.75 + 1.05 * part) * self.sun.radius as f32;
            let color = sun.mix(glow, 0.25 * part);
            let strength = 0.66 - 0.28 * part;
            let waves = self.bright_waves(y, part, wide);
            let reach = (1.7 * wide) as i32;
            for x in self.sun.x - reach..self.sun.x + reach {
                let here = waves.iter().filter(|(columns, _)| columns.contains(&x));
                let bright = here.fold(BETWEEN, |most, (_, bright)| most.max(*bright));
                let near = hill((x - self.sun.x) as f32, wide);
                let is_shadow = sky.color_at(x, source) != image.color_at(x, source);
                let rest = if is_shadow { IN_THE_SHADOW } else { 1.0 };
                self.picture
                    .blend(x, y, color, strength * near * bright * rest);
            }
        }
    }

    /// The waves that catch the light in a row of pixels: where they are, and how bright. `part` is how
    /// close that row is, and the way is so wide there.
    fn bright_waves(&self, y: i32, part: f32, wide: f32) -> Vec<(Range<i32>, f32)> {
        let count = (wide / (1.6 * self.unit) * (1.0 - 0.6 * part)) as usize + 1;
        let sway = (1.2 * (self.ripple(y) + 2.7 * y as f32).sin()).round();
        let wave = |i| {
            let place = y as usize * 300 + i;
            let away = 1.35 * wide * (noise(23, place) + noise(24, place) - 1.0);
            let middle = self.sun.x as f32 + away + sway;
            let length = (1.0 + 2.0 * part + 4.5 * noise(25, place)) * self.unit;
            let columns = (middle - length / 2.0) as i32..(middle + length / 2.0) as i32;
            (columns, [0.6, 0.8, 1.0][pick(26, place, 3)])
        };
        (0..count).map(wave).collect()
    }
}
