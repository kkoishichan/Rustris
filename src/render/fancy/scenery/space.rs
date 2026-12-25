//! A black hole above a sea without a shore, and a river of light that leads there.

use super::super::color::Rgb;
use super::super::hole::{self, Sight};
use super::super::look::{Fire, Look};
use super::fleet::Fleet;
use super::layer::Layer;
use super::river::River;
use super::{Landscape, Place, Ring, Sun, View};
use crate::render::noise::noise;

/// In how many steps the sky gets brighter on its way down to the sea.
const SKY_TONES: f32 = 12.0;
/// How much higher something is than its image in the water.
pub const FORESHORTENED: f32 = 1.25;
/// How much of its heat the image of a light keeps in the distance. It gets redder instead of grey, and
/// towards the lower edge it goes out.
pub const WARMTH: [f32; 2] = [0.66, 0.6];
/// How many pixels around something to read light gives way to it.
const REACH: i32 = 7;

/// What there is in this place, besides the sky and the sea.
#[derive(Clone, Debug, PartialEq)]
pub struct Space {
    /// How strong the light of the hole is, and the one of the lanterns.
    pub heat: f32,
    pub flame: f32,
    /// Each of them has lit a lantern.
    pub lines: usize,
    /// The column that the river passes when it is still far away, and the one where its light leaves
    /// the water.
    pub ford: i32,
    pub ascent: i32,
    /// Words and pieces. Light gives way to them.
    pub in_front: Vec<Place>,
    pub boards: Vec<Place>,
    /// What is in front of the river all the time during a game. Nobody can see the lanterns behind it.
    pub hidden: Option<Place>,
}

impl Space {
    /// Around this hole, in a window with so many columns.
    pub fn new(width: i32, hole: &Sun) -> Self {
        Self {
            heat: 0.95,
            flame: 0.96,
            lines: 110,
            ford: width / 2,
            ascent: hole.x + 12 * hole.radius / 5,
            in_front: Vec::new(),
            boards: Vec::new(),
            hidden: None,
        }
    }
}

/// A row of the sea. Small waves smear what it mirrors, more and more the closer they are.
struct Swell {
    /// Which row of the sky it mirrors, and how far away from there light comes from as well.
    source: i32,
    shift: i32,
    blur: i32,
    /// How much of its heat light keeps, and how much of the sky gets lost.
    heat: f32,
    darkness: f32,
    /// Its waves: how strong they are, how long, where they begin, and what else tells them apart.
    strength: f32,
    length: i32,
    start: i32,
    seed: u32,
}

impl Swell {
    /// Of the row that is so far below the horizon, in a sea that has so many of them.
    fn new(row: i32, rows: i32, horizon: i32, tick: i32) -> Self {
        let depth = row as f32;
        let way = depth / rows as f32;
        let swing = (0.4 + 2.2 * way) * (1.9 * depth + 0.12 * tick as f32).sin();
        Self {
            source: (horizon - 1 - (FORESHORTENED * depth).round() as i32).max(0),
            shift: (swing + 0.6 * (0.7 * depth).sin()).round() as i32,
            blur: 1 + (4.0 * way) as i32,
            heat: (WARMTH[0] - WARMTH[1] * way).max(0.0),
            darkness: 0.1 + 0.8 * way.powf(0.7),
            strength: (0.15 + 2.5 * way).min(1.0),
            length: 3 + (9.0 * way) as i32,
            start: (20.0 * noise(18, row as usize)) as i32,
            seed: 17 + row as u32,
        }
    }

    /// How high a wave is there, from -0.5 to 0.5.
    fn wave(&self, x: i32) -> f32 {
        let number = (x + self.start) / self.length;
        self.strength * (noise(self.seed, number as usize) - 0.5)
    }
}

impl View {
    pub(super) fn space(&mut self, landscape: &Landscape, tick: i32, rings: &[Ring]) {
        let space = &landscape.space;
        let size = (self.width, self.height);
        let mut calm = Layer::new(size);
        for place in &space.in_front {
            calm.raise(*place, REACH);
        }
        let mut clear = calm.clone();
        for board in &space.boards {
            clear.raise(*board, REACH);
        }
        let river = River::new(size, self.horizon, self.sun, space);
        let stream = river.stream(tick);
        let gas = Fire::of_gas(hole::nearness(landscape.level));
        let fires = [Fire::of_lanterns(), gas];

        let sight = |(x, y)| {
            let mut sight = hole::sight(&self.sun, &river.arm, (x, y), 0.1 * tick as f32);
            if !sight.is_shadow {
                sight.behind += self.light_of(rings, (x, y));
            }
            sight
        };
        let places = (0..self.horizon).flat_map(|y| (0..self.width).map(move |x| (x, y)));
        let sights: Vec<Sight> = places.map(sight).collect();
        let sight = |x: i32, y: i32| {
            let (x, y) = (x.clamp(0, self.width - 1), y.clamp(0, self.horizon - 1));
            sights[(y * self.width + x) as usize]
        };
        let Look {
            night, land, ink, ..
        } = self.look;
        let sky = |y: i32| {
            let part = (y as f32 / self.horizon as f32).powf(1.6);
            night.mix(land, (SKY_TONES * part).round() / SKY_TONES)
        };
        // What rises out of the water is in front of all that. Behind words, a line as thin as that
        // would be in the way even if it were faint.
        let color = |color: Rgb, (x, y): (i32, i32), calm: f32| {
            let heat = space.heat * (1.0 - 0.75 * calm);
            let lights = fires.iter().zip(&stream);
            lights.fold(color, |color, (fire, stream)| {
                color.lit(fire.light(stream.at(x, y) * heat))
            })
        };
        for y in 0..self.horizon {
            let sky = sky(y);
            for x in 0..self.width {
                let calm = calm.at(x, y);
                let behind = sight(x, y).in_front_of(sky, &fires[1], space.heat, calm);
                self.picture.dot(x, y, color(behind, (x, y), calm));
            }
        }
        for y in self.horizon..self.height {
            let row = y - self.horizon;
            let swell = Swell::new(row, self.height - self.horizon, self.horizon, tick);
            let (source, shift, blur) = (swell.source, swell.shift, swell.blur);
            let sky = sky(source);
            for x in 0..self.width {
                let image = Sight::mix([
                    (sight(x + shift, source), 0.5),
                    (sight(x + shift, source + blur), 0.25),
                    (sight(x - shift, source - blur), 0.25),
                ]);
                let (wave, calm) = (swell.wave(x), calm.at(x, y));
                let water = sky.mix(ink, (swell.darkness + 0.15 * wave).min(0.92));
                let heat = space.heat * swell.heat * (1.0 + 0.3 * wave);
                let behind = image.in_front_of(water, &fires[1], heat, calm);
                let color = color(behind, (x + shift, y), calm);
                self.picture.dot(x, y, color);
            }
        }
        let fleet = Fleet::new(&river, space);
        let fire = (&fires[0], space.flame);
        fleet.draw(&mut self.picture, (tick, rings), fire, [&calm, &clear]);
    }

    /// How much light of cleared lines there is on its way through the sky.
    fn light_of(&self, rings: &[Ring], (x, y): (i32, i32)) -> f32 {
        let away = self.sun.distance(x, y) - self.sun.radius as f32;
        let lights = rings.iter().map(|ring| {
            let way = (away - ring.distance) / 2.0;
            ring.strength * (-way * way).exp()
        });
        lights.sum()
    }
}
