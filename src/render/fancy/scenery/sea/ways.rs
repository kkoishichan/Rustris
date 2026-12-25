//! The way of the sun over the open sea, and the light of the lamp on it.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::super::picture::Picture;
use super::super::View;
use super::super::light::warmth;
use super::swell::Row;
use crate::render::noise::{cloud, hill};

/// How much fainter the way is at the lower edge of the window, and how much of its bright colours has
/// turned into the dim one there.
const FADE: f32 = 0.45;
const WARMER: f32 = 0.75;
/// How much more of the light the back of a long wave catches, and how much less its front.
const TURNED: f32 = 0.45;

/// How far the light of the lamp reaches over the water, in pixels of a window of the usual height, and
/// what it looks like where there is little and where there is a lot of it.
const LENGTH: f32 = 48.0;
const FAINT: Rgb = Rgb::hex(0xf0903c);
const STRONG: Rgb = Rgb::hex(0xffe0a8);

/// The way of the sun over the water.
pub struct Way {
    /// The column that it is below, and its first row.
    start: (i32, i32),
    /// How far it reaches to both sides there, and at the lower edge of the window, in pixels.
    wide: [f32; 2],
    /// How many ripples catch it at both ends. With 1, nearly all of them do in the middle of it.
    dense: [f32; 2],
    /// From dim to bright: how much light it takes, its colour, and how much of that there is.
    tones: [(f32, Rgb, f32); 4],
}

impl Way {
    /// Its light at a place in a window of this height: a colour, and how much of that. `swell` is how
    /// much light the long waves have there, and `quiet` how much of all light words let through.
    pub fn light(
        &self,
        x: i32,
        row: &Row,
        height: i32,
        swell: f32,
        quiet: impl Fn() -> f32,
    ) -> Option<(Rgb, f32)> {
        let (middle, start) = self.start;
        let below = (row.y - start) as f32 / (height - start) as f32;
        let between = |[from, to]: [f32; 2]| from + (to - from) * below;
        let right = x as f32 + 0.5 - middle as f32 + 0.2 * row.sway;
        let away = (right / between(self.wide)).powi(2);
        // Most places are too far away from it.
        if below < 0.0 || away > 3.0 {
            return None;
        }
        // The light in a ripple belongs together, but in the middle, every row has its own ends.
        let near = (-away).exp();
        let y = row.y as f32;
        let ripple = [
            right / row.long + 0.37 * row.ripple,
            3.1 * row.ripple + 0.1 * row.time,
        ];
        let own = [
            right / (0.55 * row.long) + 0.41 * y,
            2.3 * y + 0.1 * row.time,
        ];
        let [ripple, own] = [cloud(483, ripple), cloud(484, own)];
        let chance = 1.3 * (ripple + (own - ripple) * 0.62 * near) - 0.15 + 0.3 * (row.near - 0.5);
        let catch = quiet() * (1.0 + TURNED * swell);
        let light = chance + between(self.dense) * near * catch - 1.0;
        let (_, color, part) = self.tones.iter().rfind(|(least, ..)| light > *least)?;
        let color = color.mix(self.tones[0].1, WARMER * below);
        Some((color, part * (1.0 - FADE * below)))
    }
}

/// The light of a lamp on the water.
pub struct Gleam {
    /// The column that it is in, and its first row.
    pub start: (i32, i32),
    /// How bright the lamp is, from 0 to 1.
    pub lamp: f32,
}

impl Gleam {
    /// Adds it to the colours of a row. The waves bend it and take some of it away, but they do not
    /// tear it apart. `quiet` tells how much of it words let through in a column.
    pub fn shine(&self, colors: &mut [Rgb], row: &Row, unit: f32, quiet: impl Fn(i32) -> f32) {
        let (x, start) = self.start;
        let part = (row.y - start) as f32 / unit / LENGTH;
        if self.lamp == 0.0 || !(0.0..1.0).contains(&part) {
            return;
        }
        let own = |seed: u32| cloud(seed, [2.3 * row.y as f32, 0.3 * row.time]);
        let bright = (0.3 + 0.9 * self.lamp) * (0.65 + 0.35 * own(487)) * (1.0 - part);
        let wide = (2.0 - 0.7 * part) * (0.7 + 0.6 * own(486)) * unit;
        // It is where the image of the lamp is, but far down, that would sway too much.
        let middle = x as f32 + 0.5 - (1.0 - 0.4 * part) * row.sway;
        let ends = [-2.0, 2.0].map(|end| (middle + end * wide).max(0.0) as usize);
        for (x, color) in colors
            .iter_mut()
            .enumerate()
            .take(ends[1] + 1)
            .skip(ends[0])
        {
            let light = bright * hill(x as f32 + 0.5 - middle, wide) * quiet(x as i32);
            let light = warmth(light.min(1.0));
            *color = color.mix(FAINT.mix(STRONG, light), light);
        }
    }
}

impl View {
    pub(super) fn way_of_the_sun(&self, sky: &Picture, is_eclipsed: bool) -> Way {
        let Look {
            sun, glow, night, ..
        } = self.look;
        let radius = self.sun.radius as f32;
        // How much of the sun is above the water.
        let above = (self.horizon - self.sun.y) as f32 / (2.0 * radius) + 0.5;
        let above = above.clamp(0.0, 1.0);
        // It gets darker after sunset, but it does not fall apart.
        let bright = 0.45 + 0.55 * (2.0 * above).min(1.0);
        // During an eclipse, there is only the light around the disc.
        let [side, middle] = if is_eclipsed {
            [glow; 2]
        } else {
            let row = (self.sun.y - self.sun.radius / 2).min(self.horizon - 1);
            let disc = sky.color_at(self.sun.x, row).unwrap_or(night);
            [disc.mix(glow, 0.6), disc.mix(sun, 0.4)]
        };
        Way {
            start: (self.sun.x, self.horizon),
            wide: [1.1 * radius, 0.6 * radius],
            dense: [1.15, 0.98].map(|dense| dense * (0.55 + 0.35 * above)),
            tones: [
                (0.0, glow, 0.45 * bright),
                (0.16, side, 0.72 * bright),
                (0.4, middle, 0.86 * bright),
                (0.75, middle, bright),
            ],
        }
    }
}
