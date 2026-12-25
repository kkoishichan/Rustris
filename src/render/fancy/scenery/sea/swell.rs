//! The open sea: the ripples on its long waves, what they mirror, and the ways of light over them.
//! Lengths are in pixels of a window of the usual height, unless they are said to be in pixels.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::ops::Range;

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::super::motion::WATER_STEPS;
use super::super::super::picture::Picture;
use super::super::{MIRRORED, View};
use super::waves::{COARSE, Slice, Swell, Waves};
use super::ways::{Gleam, Way};
use crate::render::noise::cloud;

const RIPPLES: Waves = Waves {
    gap: 0.9,
    twice: 30.0,
};
/// How far around the image of the sun there is only its light.
const GLARE: f32 = 7.0;
/// How much of what is on the water is gone behind words.
const QUIET: f32 = 0.9;

/// What all pixels of a row have in common.
pub struct Row<'a> {
    pub y: i32,
    /// How often the water has moved there.
    pub time: f32,
    swell: Slice<'a>,
    /// The number of its ripple, and how close it is to the middle of that, from 0 to 1.
    pub ripple: f32,
    pub near: f32,
    /// How long ripples are, and how far they shift what they mirror, in pixels.
    pub long: f32,
    pub sway: f32,
    /// The colour of the water itself, and how much of the sky it mirrors.
    body: Rgb,
    mirrored: f32,
    /// Which row of the sky that is, and in which columns the sun is too close there.
    above: i32,
    dazzled: Range<i32>,
}

/// Everything that decides what the water looks like.
struct Sea<'a> {
    view: &'a View,
    /// The sky without clouds, and the picture before something was put into the water.
    sky: &'a Picture,
    behind: &'a Picture,
    /// The first row below what stands in the water, in every column.
    feet: Vec<Option<i32>>,
    /// The long waves now, and once all rows have moved one more time. Some of them already have.
    swells: [OnceCell<Swell>; 2],
    way: &'a Way,
    gleam: &'a Gleam,
}

impl View {
    /// It mirrors the pure `sky`, and whatever has been painted since the picture was like `behind`.
    /// `rows` are the ones of the last time, each with how often the water had moved there. In most of
    /// them, it has not moved since.
    pub(super) fn open_sea(
        &mut self,
        [sky, behind]: [&Picture; 2],
        way: &Way,
        gleam: &Gleam,
        rows: &mut BTreeMap<i32, (i32, Vec<Rgb>)>,
    ) {
        let is_thing = |view: &Self, x: i32, y: i32| {
            y < view.foot_of_cliff() && view.picture.color_at(x, y) != behind.color_at(x, y)
        };
        let foot = |x: i32| {
            let mut rows = (self.horizon..=self.foot_of_cliff()).rev();
            rows.find(|y| is_thing(self, x, y - 1))
        };
        let sea = Sea {
            view: self,
            sky,
            behind,
            feet: (0..self.width).map(foot).collect(),
            swells: Default::default(),
            way,
            gleam,
        };
        for y in self.horizon..self.height {
            let time = self.wave_in_row(y);
            if rows.get(&y).is_none_or(|(last, _)| *last != time) {
                rows.insert(y, (time, sea.colors(y)));
            }
        }
        for (&y, (_, colors)) in rows.iter() {
            for (x, color) in (0..).zip(colors) {
                if !is_thing(self, x, y) {
                    self.picture.dot(x, y, *color);
                }
            }
        }
    }
}

impl Sea<'_> {
    fn row(&self, y: i32) -> Row<'_> {
        let View {
            unit,
            tick,
            horizon,
            height,
            sun,
            look: Look { land, ink, .. },
            ..
        } = *self.view;
        // Ripples of less than a pixel would only be noise.
        let ripples = Waves {
            gap: RIPPLES.gap.max(1.2 / unit),
            ..RIPPLES
        };
        let down = (y - horizon) as f32 + 0.5;
        let part = down / (height - horizon) as f32;
        let depth = down / unit;
        let time = self.view.wave_in_row(y);
        let swell = &self.swells[(time - tick.div_euclid(WATER_STEPS)) as usize];
        let swell = swell.get_or_init(|| self.view.swell(time));
        let time = time as f32;
        let count = ripples.count(depth);
        let ripple = count.floor();
        // A ripple shifts all of it, and each row a little more or less.
        let shift = |seed: u32, place: f32| 2.0 * cloud(seed, [place, 0.21 * time]) - 1.0;
        let sway = 0.7 * shift(481, 7.3 * ripple) + 0.5 * shift(485, 2.3 * y as f32);
        let above = (horizon - 1 - (MIRRORED * down) as i32).max(0);
        let glare = sun.radius as f32 + GLARE * unit;
        let wide = glare * glare - ((above - sun.y) as f32 + 0.5).powi(2);
        let wide = wide.max(0.0).sqrt().round() as i32;
        Row {
            y,
            time,
            swell: swell.slice(depth, 1.0 / unit),
            ripple,
            near: 1.0 - (2.0 * (count - ripple) - 1.0).abs(),
            long: ((3.0 + 0.1 * depth) * unit).max(3.0),
            sway: sway * (0.8 + 0.035 * depth) * unit,
            body: land.mix(ink, 0.45 + 0.4 * part),
            mirrored: 0.42 - 0.3 * part.sqrt(),
            above,
            dazzled: sun.x - wide..sun.x + wide,
        }
    }

    /// What it mirrors, and in front of that the light of the sun and of the lamp.
    fn colors(&self, y: i32) -> Vec<Rgb> {
        let row = self.row(y);
        let columns = 0..self.view.width;
        let quiet = |x: i32| 1.0 - QUIET * self.view.calm.at(x, y);
        let places = 0..columns.len().div_ceil(COARSE);
        let swells: Vec<_> = places.map(|place| row.swell.light(place)).collect();
        let mut colors = self.mirrored(&row, &swells, quiet);
        let light = |x: i32| {
            let swell = swells[x as usize / COARSE];
            // Only few places need to know how quiet it is, and looking that up takes a while.
            self.way
                .light(x, &row, self.view.height, swell, || quiet(x))
        };
        let lights: Vec<_> = columns.map(light).collect();
        let last = lights.len() - 1;
        for (x, color) in colors.iter_mut().enumerate() {
            // Single pixels of light would look like dust.
            let is_single =
                (1..last).contains(&x) && ![lights[x - 1], lights[x + 1]].contains(&lights[x]);
            if let Some((light, part)) = lights[x - usize::from(is_single)] {
                *color = color.mix(light, part);
            }
        }
        self.gleam.shine(&mut colors, &row, self.view.unit, quiet);
        colors
    }

    /// The water with what it mirrors. `swells` is how much light the long waves have.
    fn mirrored(&self, row: &Row, swells: &[f32], quiet: impl Fn(i32) -> f32) -> Vec<Rgb> {
        let columns = 0..self.view.width;
        let waves = columns.clone().step_by(COARSE).zip(swells);
        let waves: Vec<_> = waves.map(|(x, swell)| self.wave(x, row, *swell)).collect();
        let color = |x: i32| {
            let wave = waves[x as usize / COARSE];
            let image = self.image(x, row);
            image.map_or(wave, |(thing, part)| wave.mix(thing, part * quiet(x)))
        };
        let mut colors: Vec<_> = columns.map(color).collect();
        // Waves draw it out into strokes: where all neighbours are different, the first colour goes on.
        for x in 1..colors.len() - 1 {
            if colors[x] != colors[x - 1] && colors[x] != colors[x + 1] {
                colors[x] = colors[x - 1];
            }
        }
        colors
    }

    /// The water with the light of the sky on it, in few tones.
    fn wave(&self, x: i32, row: &Row, swell: f32) -> Rgb {
        const TONES: f32 = 4.0;
        let sky = self.sky_above(x, row);
        let color = row.body.mix(sky, row.mirrored);
        let tone = (TONES * swell).round() / TONES;
        if tone > 0.0 {
            color.mix(sky, 0.8 * tone)
        } else if tone < 0.0 {
            color.mix(self.view.look.ink, -0.4 * tone)
        } else {
            color
        }
    }

    /// What it mirrors of the sky. The sun leaves a way on it and no image.
    fn sky_above(&self, x: i32, row: &Row) -> Rgb {
        let look = &self.view.look;
        let x = (x + (5.0 * row.sway) as i32).clamp(0, self.view.width - 1);
        if row.dazzled.contains(&x) {
            return look.glow;
        }
        self.sky.color_at(x, row.above).unwrap_or(look.night)
    }

    /// What it mirrors of the things that stand in it, and how much of that.
    fn image(&self, x: i32, row: &Row) -> Option<(Rgb, f32)> {
        let from = (x as f32 + 0.5 + row.sway) as i32;
        let foot = (*self.feet.get(usize::try_from(from).ok()?)?)?;
        let below = (row.y - foot) as f32;
        if below < 0.0 {
            return None;
        }
        let source = foot - 1 - (MIRRORED * below) as i32;
        let thing_at = |y: i32| {
            let color = self.view.picture.color_at(from, y);
            color.filter(|_| color != self.behind.color_at(from, y))
        };
        let thing = thing_at(source)?;
        // The further down, the more waves are in between, and the softer and fainter it gets.
        let far = (below / self.view.unit / 26.0).min(1.0);
        let blur = (0.6 + 2.0 * far) * self.view.unit;
        let [low, high] = [-blur, blur].map(|way| thing_at(source + way as i32).unwrap_or(thing));
        let thing = low.mix(high, 0.5).mix(thing, 0.4);
        let place = [
            x as f32 / row.long / 0.45,
            5.3 * row.ripple + 0.1 * row.time,
        ];
        let open = cloud(482, place) + 0.2 * (row.near - 0.5);
        let clear = if open > 0.05 + 0.45 * far { 1.0 } else { 0.6 };
        Some((thing, clear * (0.75 - 0.5 * far)))
    }
}
