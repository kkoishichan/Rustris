//! Calm water: what is above it, upside down, and the light that small waves catch.

use super::super::color::Rgb;
use super::super::look::Look;
use super::super::motion::wave;
use super::{MIRRORED, View};
use crate::render::noise::{noise, pick, smooth};

pub struct Water {
    /// How much of the image gets lost in the dark: at the shore, and at the lower edge of the window.
    pub dark: [f32; 2],
    /// How far its waves tear the image apart there, in pixels of a window of the usual height.
    pub rough: f32,
    /// How much light its waves catch below the sun, from 0 to 1.
    pub glitter: f32,
}

impl View {
    /// Where the waves are in a row of pixels. They are slow, and only a third of the rows moves with
    /// every step.
    fn ripple(&self, y: i32) -> f32 {
        wave((self.tick + y).div_euclid(3))
    }

    /// Fills everything below the horizon. The closer the water is, the softer the image gets.
    pub(super) fn water(&mut self, water: &Water) {
        let Look { night, ink, .. } = self.look;
        let (unit, rows) = (self.unit, (self.height - self.horizon) as f32);
        let above = self.picture.clone();
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32;
            let part = depth / rows;
            let source = self.horizon as f32 - 1.0 - MIRRORED * depth;
            let blur = 2.2 * part * unit;
            let sources = [-blur, 0.0, blur].map(|way| {
                let row = (source + way).round() as i32;
                row.clamp(0, self.horizon - 1)
            });
            let wave = self.ripple(y);
            let sway = (1.9 * depth + wave).sin() + 0.5 * (0.73 * depth - wave).sin();
            let shift = ((0.7 + water.rough * part) * unit * sway).round() as i32;
            let dark = water.dark[0] + (water.dark[1] - water.dark[0]) * part;
            for x in 0..self.width {
                let from = (x + shift).clamp(0, self.width - 1);
                let [low, middle, high] =
                    sources.map(|row| above.color_at(from, row).unwrap_or(night));
                let image = low.mix(high, 0.5).mix(middle, 0.4);
                self.picture.dot(x, y, image.mix(ink, dark));
            }
        }
        // Where it touches the land, some of it shines.
        for x in 0..self.width {
            let part = smooth(27, x as f32 / (2.6 * self.unit)) - 0.55;
            if part > 0.0 {
                let share = 0.7 * part.min(0.3);
                self.picture.blend(x, self.horizon, self.look.glow, share);
            }
        }
        self.glitter(water.glitter);
    }

    /// Short stripes of light, most of them on the way of the sun over the water.
    fn glitter(&mut self, strength: f32) {
        let Look { sun, glow, .. } = self.look;
        // How much of the sun is above the water.
        let above = (self.horizon - self.sun.y) as f32 / (2.0 * self.sun.radius as f32) + 0.5;
        let shining = strength * (0.25 + 0.75 * above.clamp(0.0, 1.0));
        let rows = (self.height - self.horizon) as f32;
        for y in self.horizon + 1..self.height {
            let part = (y - self.horizon) as f32 / rows;
            let wide = (0.7 + 1.1 * part) * self.sun.radius as f32;
            let count = (self.width as f32 / 14.0 * (1.0 - 0.6 * part)) as usize;
            for i in 0..count {
                let place = y as usize * 400 + i;
                // Half of them are where the sun is.
                let x = if i % 2 == 0 {
                    let way = noise(23, place) + noise(24, place) - 1.0;
                    self.sun.x as f32 + 1.6 * way * wide
                } else {
                    noise(23, place) * self.width as f32
                };
                let sway = (1.2 * (self.ripple(y) + 2.7 * y as f32).sin()).round();
                let length = (1.0 + 2.0 * part + 4.0 * noise(25, place) * self.unit) as i32;
                let x = (x + sway) as i32 - length / 2;
                let away = ((x + length / 2 - self.sun.x) as f32 / wide).powi(2);
                let light: Rgb = if away < 1.0 { sun } else { glow };
                let near = 0.1 + 0.9 * (-away).exp();
                let bright = [0.5, 0.75, 1.0][pick(26, place, 3)];
                let share = shining * near * bright * (0.62 - 0.35 * part);
                for x in x..x + length {
                    self.picture.blend(x, y, light, share);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::game::GameMode;

    const SIZE: (i32, i32) = (160, 100);

    fn landscape() -> Landscape {
        let sun = Sun::new(30, horizon(SIZE.1), 12, 0.2);
        Landscape::new(GameMode::Marathon, 1, sun, SIZE)
    }

    /// So a slow terminal can keep up.
    #[test]
    fn only_some_rows_move_at_the_same_time() {
        let landscape = landscape();
        let [before, after] = [4, 5].map(|tick| landscape.at_step(SIZE, tick).picture);
        let start = landscape.horizon + 1;
        let moves = |y: i32| (30..120).any(|x| before.color_at(x, y) != after.color_at(x, y));
        let count = (start..SIZE.1).filter(|y| moves(*y)).count();
        assert!(
            (4..=(SIZE.1 - start) as usize / 2).contains(&count),
            "{count}"
        );
    }

    #[test]
    fn the_sun_leaves_a_way_on_it() {
        let landscape = landscape();
        let picture = landscape.at_rest(SIZE).picture;
        let light = |middle: i32| {
            let rows = landscape.horizon + 4..SIZE.1;
            let pixels = rows.flat_map(|y| (middle - 8..middle + 8).map(move |x| (x, y)));
            pixels
                .map(|(x, y)| picture.color_at(x, y).unwrap().light())
                .sum::<f32>()
        };
        assert!(light(landscape.sun.x) > 1.5 * light(SIZE.0 / 2));
    }
}
