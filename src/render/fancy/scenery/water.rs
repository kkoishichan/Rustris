//! Calm water: what is above it, upside down, and the light that small waves catch.

use std::ops::Range;

use super::super::color::{Rgb, mix_rows};
use super::super::look::Look;
use super::super::motion::{wave, wave_in_row};
use super::super::picture::Picture;
use super::{MIRRORED, View};
use crate::render::noise::{noise, pick, smooth};

pub struct Water {
    /// How much of the image gets lost in the dark: at the shore, and at the lower edge of the window.
    pub dark: [f32; 2],
    /// How far its waves tear the image apart there, in pixels of a window of the usual height.
    pub rough: [f32; 2],
    /// How much light its waves catch below the sun, from 0 to 1.
    pub glitter: f32,
}

/// Nobody knows how things go on above the window, so their images get lost in so many rows of pixels
/// below its upper edge.
const CUT_OFF: f32 = 8.0;

impl View {
    /// How many steps the waves in a row of pixels have made.
    pub(super) fn wave_in_row(&self, y: i32) -> i32 {
        wave_in_row(self.tick, y)
    }

    /// Where they are after that.
    pub(super) fn ripple(&self, y: i32) -> f32 {
        wave(self.wave_in_row(y))
    }

    /// The row in which water shows again what is in one above it.
    pub(super) fn image_of(&self, y: i32) -> i32 {
        self.horizon + ((self.horizon - 1 - y) as f32 / MIRRORED) as i32
    }

    /// Fills everything below the horizon with an image of what is above it. There are no waves yet, so
    /// this only has to be done once for whatever stands still.
    pub(super) fn still_water(&mut self, water: &Water) {
        self.reflect(water, &self.picture.clone(), 0..self.width);
    }

    /// The same, but whatever has been painted since the picture was like `before` has no image behind
    /// words. It would look like a stain there.
    pub(super) fn calm_water(&mut self, water: &Water, before: &Picture) {
        let mut above = self.picture.clone();
        above.fade(before, 0..self.horizon, |x, y| {
            let cut = 1.0 - y as f32 / CUT_OFF;
            self.calm.at(x, self.image_of(y)).max(cut)
        });
        self.reflect(water, &above, 0..self.width);
    }

    /// Fills these columns below the horizon with an image of what is above it in another picture. The
    /// closer the water is, the softer and darker the image gets.
    pub(super) fn reflect(&mut self, water: &Water, above: &Picture, columns: Range<i32>) {
        let (unit, rows) = (self.unit, (self.height - self.horizon) as f32);
        let [start, end] = [columns.start, columns.end].map(|x| x.clamp(0, self.width) as usize);
        let columns = start..end;
        let ink = vec![self.look.ink.0; columns.len()];
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32;
            let part = depth / rows;
            let source = self.horizon as f32 - 1.0 - MIRRORED * depth;
            let blur = 2.2 * part * unit;
            let [low, middle, high] = [-blur, 0.0, blur].map(|way| {
                let row = (source + way).round() as i32;
                &above.row(row.clamp(0, self.horizon - 1))[columns.clone()]
            });
            let [shore, edge] = water.dark;
            let mut image = low.to_vec();
            mix_rows(&mut image, high, 0.5);
            mix_rows(&mut image, middle, 0.4);
            mix_rows(&mut image, &ink, shore + (edge - shore) * part);
            self.picture.put((start as i32, y), &image);
        }
    }

    /// Waves tear the image apart, and some of them catch light.
    pub(super) fn waves(&mut self, water: &Water) {
        let rows = (self.height - self.horizon) as f32;
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32;
            let wave = self.ripple(y);
            let sway = (1.9 * depth + wave).sin() + 0.5 * (0.73 * depth - wave).sin();
            let ([shore, edge], part) = (water.rough, depth / rows);
            let rough = shore + (edge - shore) * part;
            self.picture
                .shift(y, (rough * self.unit * sway).round() as i32);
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
    use crate::render::fancy::motion::WATER_STEPS;

    const SIZE: (i32, i32) = (160, 100);

    fn landscape(mode: GameMode) -> Landscape {
        let sun = Sun::new(30, horizon(SIZE.1), 12, 0.2);
        Landscape::new(mode, 1, sun, SIZE)
    }

    #[test]
    fn a_row_of_cells_only_moves_in_one_of_a_few_steps() {
        // The image of northern lights never rests.
        let modes = GameMode::ALL.into_iter();
        for mode in modes.filter(|mode| *mode != GameMode::Classic) {
            let mut landscape = landscape(mode);
            // Neither do lanterns, but there are none behind a board.
            landscape.space.boards = vec![((0, landscape.horizon), SIZE)];
            let picture = |tick| landscape.at_step(SIZE, tick).picture;
            // No cloud moves in these steps, but reeds do on the left, and smoke and ships on the
            // right.
            for tick in 1..=WATER_STEPS {
                let [before, after] = [tick - 1, tick].map(picture);
                let moves =
                    |y: &i32| (30..110).any(|x| before.color_at(x, *y) != after.color_at(x, *y));
                let rows: Vec<_> = (landscape.horizon..SIZE.1).filter(moves).collect();
                assert!(!rows.is_empty(), "{mode:?} {tick}");
                assert!(
                    rows.iter().all(|y| (tick + y / 2) % WATER_STEPS == 0),
                    "{mode:?} {tick}: {rows:?}"
                );
            }
        }
    }

    #[test]
    fn the_sun_leaves_a_way_on_it() {
        let landscape = landscape(GameMode::Marathon);
        let picture = landscape.at_rest(SIZE).picture;
        let light = |middle: i32| -> f32 {
            let top = landscape.horizon + 4;
            let colors = picture.colors_in(((middle - 8, top), (16, SIZE.1 - top)));
            colors.map(Rgb::light).sum()
        };
        assert!(light(landscape.sun.x) > 1.5 * light(SIZE.0 / 2));
    }
}
