//! A black hole above a bay with mountains like towers, and a river of light that leads there.

use std::collections::HashMap;

use super::super::color::Rgb;
use super::super::hole::{self, Part, nearness};
use super::super::look::{Flame, Look, gas};
use super::fleet::Fleet;
use super::layer::Layer;
use super::river::River;
use super::towers::Towers;
use super::{Landscape, Place, Ring, Sun, View};
use crate::render::noise::noise;

/// How much of the light of the gas gets lost behind something to read, and how much of the light
/// behind that.
const CALM: f32 = 0.9;
const DARK: f32 = 0.3;

/// What there is in this place, besides the sky and the water.
#[derive(Clone, Debug, PartialEq)]
pub struct Space {
    /// How strong the light of the gas is, and the one of the lanterns.
    pub heat: f32,
    pub flame: f32,
    /// Each of them has lit a lantern.
    pub lines: usize,
    /// The first column in which nothing hides the river.
    pub ford: i32,
    /// Words and pieces. Light gives way to them.
    pub in_front: Vec<Place>,
    pub boards: Vec<Place>,
    /// What is in front of the river all the time during a game. Nobody can see the lanterns behind it.
    pub hidden: Option<Place>,
}

impl Space {
    /// In a window with so many columns.
    pub fn new(width: i32) -> Self {
        Self {
            heat: 1.0,
            flame: 0.96,
            lines: 110,
            ford: width / 2,
            in_front: Vec::new(),
            boards: Vec::new(),
            hidden: None,
        }
    }
}

/// How much of the river's light on its way from the water up to the disc is where something hides it,
/// from 0 to 1.
pub fn hidden_light(
    size: (i32, i32),
    horizon: i32,
    hole: &Sun,
    ford: i32,
    is_hidden: impl Fn((i32, i32)) -> bool,
) -> f32 {
    let rim = hole::arm(hole, 0.0)[0];
    let river = River::new(size, horizon, hole, ford);
    let places = river.ribbon().map(|strand| strand.place);
    let places = places.take_while(|[x, _]| *x > rim);
    let hidden = places.map(|[x, y]| is_hidden((x as i32, y as i32)));
    let hidden: Vec<bool> = hidden.collect();
    let count = hidden.iter().filter(|it| **it).count();
    count as f32 / hidden.len().max(1) as f32
}

impl View {
    pub(super) fn space(&mut self, landscape: &Landscape, tick: i32, rings: &[Ring]) {
        let space = &landscape.space;
        let size = (self.width, self.height);
        let calm = Layer::around(&space.in_front, size);
        let river = River::new(size, self.horizon, &self.sun, space.ford);
        let gas = gas(nearness(landscape.level));
        self.hole(gas, space.heat, &calm);
        self.coast();
        self.ribbon(&river, gas, space.heat, &calm);
        self.lake(0.55);
        let mut clear = calm.clone();
        clear.raise(&space.boards);
        let fleet = Fleet::new(&river, space);
        fleet.draw(
            &mut self.picture,
            (tick, rings),
            space.flame,
            [&calm, &clear],
        );
    }

    /// Without its light, one could still see the shadow. `calm` tells how close something to read is.
    fn hole(&mut self, gas: [Rgb; 4], heat: f32, calm: &Layer) {
        let Look {
            sun, night, ink, ..
        } = self.look;
        let [columns, rows] = hole::area(&self.sun);
        for y in rows.start.max(0)..rows.end.min(self.horizon) {
            for x in columns.clone() {
                let behind = self.picture.color_at(x, y).unwrap_or(night);
                let light = |color| {
                    let behind = behind.mix(night, DARK);
                    behind.mix(night.mix(color, heat), 1.0 - CALM * calm.at(x, y))
                };
                let color = match hole::part_at(&self.sun, (x, y)) {
                    None => continue,
                    Some(Part::Shadow) => ink.mix(Rgb::BLACK, 0.5),
                    Some(Part::Ring) => light(sun),
                    Some(Part::Gas(tone)) => light(gas[tone]),
                };
                self.picture.dot(x, y, color);
            }
        }
    }

    /// The light of the lanterns on its way from the water into the gas. At first it is as faint as out
    /// there, and one can still see gaps in it. It gets denser and hotter then, until it cannot be told
    /// from the gas.
    fn ribbon(&mut self, river: &River, gas: [Rgb; 4], heat: f32, calm: &Layer) {
        /// How strong the flame of the lanterns is at first, and how much gets lost behind it.
        const FAINT: f32 = 0.5;
        const THIN: f32 = 0.55;
        /// How much of the way is behind it when one cannot look through it any more, when it is as hot
        /// as a flame can be, and when it is almost as hot as the brightest gas.
        const DENSE: f32 = 0.3;
        const HOT: f32 = 0.45;
        const HOTTEST: f32 = 0.72;
        let (flame, width, night) = (Flame::new(), self.width, self.look.night);
        for ((x, y), part) in self.pixels_of_ribbon(river) {
            // Where the gas is brighter than that, nobody can see it.
            let is_lost = matches!(
                hole::part_at(&self.sun, (x, y)),
                Some(Part::Shadow | Part::Ring | Part::Gas(0))
            );
            let is_gap = noise(77, (y * width + x) as usize) > 0.5 + 2.5 * part;
            let behind = self.picture.color_at(x, y);
            let Some(behind) = behind.filter(|_| y < self.horizon && !is_lost && !is_gap) else {
                continue;
            };
            let way = |from: f32, to: f32| ((part - from) / (to - from)).clamp(0.0, 1.0);
            let color = flame.light(FAINT + (1.0 - FAINT) * way(0.0, HOT));
            let color = color.mix(gas[0], 0.7 * way(HOT, HOTTEST));
            let color = color.mix(gas[1], way(HOTTEST, 1.0));
            let density = THIN + (1.0 - THIN) * way(0.0, DENSE);
            // Close to words, it would get grey in front of the sky. Darker gas does not.
            let near = calm.at(x, y);
            let color = color.mix(gas[2], (1.6 * near).min(1.0));
            // It loses as much of its light as the gas, so that it still ends in the same colour.
            let color = night.mix(color, heat);
            let light = density * (1.0 - CALM * near);
            self.picture.dot(x, y, behind.mix(color, light));
        }
    }

    /// Where the ribbon is, and how much of its way is behind it there.
    fn pixels_of_ribbon(&self, river: &River) -> HashMap<(i32, i32), f32> {
        let strands = river.ribbon();
        let pixels = strands.flat_map(|strand| strand.pixels().map(move |at| (at, strand.part)));
        // Many strands go through each of them.
        let mut pixels: HashMap<_, _> = pixels.collect();
        // A single pixel of darker gas between it and brighter one would look like a hole in the light.
        let alone = pixels.iter().filter_map(|(&(x, y), &part)| {
            let gas = |at| hole::part_at(&self.sun, at).filter(|_| !pixels.contains_key(&at));
            let same = gas((x, y - 1))?;
            let around = [(x - 1, y - 1), (x + 1, y - 1), (x, y - 2)];
            let is_alone = around.iter().all(|at| gas(*at) != Some(same));
            is_alone.then_some(((x, y - 1), part))
        });
        let alone: Vec<_> = alone.collect();
        pixels.extend(alone);
        pixels
    }

    /// Mountains one behind the other, further and further away. The hole is above open water, so they
    /// only begin where its disc ends, and get higher from there on.
    fn coast(&mut self) {
        let Look {
            glow,
            night,
            land,
            ink,
            ..
        } = self.look;
        let [columns, _] = hole::area(&self.sun);
        let (start, end) = (columns.end as f32, self.width as f32);
        let far = |part: f32| glow.mix(night, part);
        // Where each range begins, and how low its first mountains are, both as parts.
        let ranges = [
            (550, [9.0, 7.0], [0.0, 0.7], [far(0.7), far(0.58)]),
            (650, [18.0, 9.0], [0.3, 0.75], [far(0.92), far(0.8)]),
            (
                750,
                [30.0, 11.0],
                [0.62, 0.75],
                [land.mix(ink, 0.45), land.mix(ink, 0.2)],
            ),
        ];
        for (seed, size, [first, low], tones) in ranges {
            let row = Towers { seed, size, tones };
            self.towers(&row, |x| {
                let part = ((x - start) / (end - start) - first) / (1.0 - first);
                if part < 0.0 {
                    0.0
                } else {
                    low + (1.0 - low) * part
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::river::Strand;
    use super::*;
    use crate::game::GameMode;

    const SIZE: (i32, i32) = (251, 126);
    const HOLE: Sun = Sun {
        x: 40,
        y: 54,
        radius: 16,
    };

    /// The light of the river on its way from the horizon into the gas: what it looks like after such a
    /// part of that, and which pixel that is. There is something to read at these places.
    fn ribbon(level: u32, heat: f32, words: &[Place]) -> impl Fn(f32) -> (Rgb, (i32, i32)) {
        let mut landscape = Landscape::new(GameMode::Endless, level, HOLE, SIZE);
        landscape.space.heat = heat;
        landscape.space.in_front = words.to_vec();
        let picture = landscape.at_rest(SIZE).picture;
        let river = River::new(SIZE, landscape.horizon, &HOLE, landscape.space.ford);
        let strands: Vec<Strand> = river.ribbon().collect();
        move |part| {
            let strand = strands
                .iter()
                .min_by_key(|it| ((it.part - part).abs() * 1e4) as i32);
            let [x, y] = strand.unwrap().place.map(|way| way as i32);
            (picture.color_at(x, y).unwrap(), (x, y))
        }
    }

    /// One can follow it, and nobody can tell where it ends and the gas begins.
    #[test]
    fn light_of_the_river_turns_into_gas_bit_by_bit() {
        for level in [1, 10, 20] {
            let sky = Look::of(GameMode::Endless, level).night;
            let ribbon = ribbon(level, 1.0, &[]);
            let color = |percent: i32| ribbon(percent as f32 / 100.0).0;
            // Out there, there are gaps in it.
            let mean = |tenth: i32| {
                let lights = (10 * tenth..10 * (tenth + 1)).map(&color);
                lights.map(|color| color.contrast(sky)).sum::<f32>() / 10.0
            };
            let means: Vec<f32> = (0..5).map(mean).collect();
            assert!(means.is_sorted() && means[0] < means[4] / 2.0, "{means:?}");
            assert!((20..=100).all(|percent| color(percent).contrast(sky) > 5.0));
            let steps = (20..100).map(|percent| color(percent).contrast(color(percent + 1)));
            assert!(steps.fold(1.0, f32::max) < 1.6, "level {level}");
            // It is the light of lanterns, whatever colour the gas has.
            let Rgb([red, _, blue]) = color(45);
            assert!(red > blue + 60, "{red} {blue} at level {level}");
            // When a game is lost, both of them get dark.
            for heat in [0.45, 0.92, 1.0] {
                let (end, _) = self::ribbon(level, heat, &[])(1.0);
                let gas = sky.mix(gas(nearness(level))[1], heat);
                let is_close = (0..3).all(|part| end.0[part].abs_diff(gas.0[part]) < 5);
                assert!(is_close, "{end:?} instead of {gas:?} with {heat}");
            }
        }
    }

    #[test]
    fn light_of_the_river_gives_way_to_words() {
        let sky = Look::of(GameMode::Endless, 1).night;
        let (light, (x, y)) = ribbon(1, 1.0, &[])(0.45);
        let (lost, _) = ribbon(1, 1.0, &[((x - 2, y - 2), (5, 5))])(0.45);
        let [light, lost] = [light, lost].map(|color| color.contrast(sky));
        assert!(light > 3.0 * lost, "{light} {lost}");
    }

    #[test]
    fn hidden_light_is_a_part_of_all_of_it() {
        let Landscape { horizon, space, .. } = Landscape::new(GameMode::Endless, 1, HOLE, SIZE);
        let part = |edge: i32| hidden_light(SIZE, horizon, &HOLE, space.ford, |(x, _)| x >= edge);
        assert_eq!([part(0), part(SIZE.0)], [1.0, 0.0]);
        let half = part(HOLE.x + 3 * HOLE.radius);
        assert!((0.2..0.8).contains(&half), "{half}");
    }
}
