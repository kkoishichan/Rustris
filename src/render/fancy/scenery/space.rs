//! A black hole above a bay with mountains like towers, and a river of light that leads there.

use super::super::color::Rgb;
use super::super::hole::{self, Part, nearness};
use super::super::look::{Fire, Look, gas};
use super::fleet::Fleet;
use super::layer::Layer;
use super::mountains::{Range, Shape};
use super::river::River;
use super::{Landscape, Place, Ring, Sun, View};
use crate::render::noise::noise;

/// How many pixels around something to read light gives way to it, and how much of the light of the gas
/// gets lost there.
const REACH: i32 = 7;
const CALM: f32 = 0.62;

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

impl View {
    pub(super) fn space(&mut self, landscape: &Landscape, tick: i32, rings: &[Ring]) {
        let space = &landscape.space;
        let size = (self.width, self.height);
        let mut calm = Layer::new(size);
        for place in &space.in_front {
            calm.raise(*place, REACH);
        }
        let river = River::new(size, self.horizon, &self.sun, space.ford);
        let gas = gas(nearness(landscape.level));
        self.hole(gas, space.heat, &calm);
        self.towers();
        self.ribbon(&river, gas, space.heat, &calm);
        self.lake(0.55);
        let mut clear = calm.clone();
        for board in &space.boards {
            clear.raise(*board, REACH);
        }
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
                let light = |color| night.mix(color, heat * (1.0 - CALM * calm.at(x, y)));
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

    /// The light of the lanterns on its way from the water into the gas. First it is as faint as out
    /// there, and one can still see gaps in it. It gets hotter and hotter then, until it cannot be told
    /// from the gas.
    fn ribbon(&mut self, river: &River, gas: [Rgb; 4], heat: f32, calm: &Layer) {
        /// How strong the fire of the lanterns is at first, and how much of the way is behind it when
        /// it is as hot as it can be.
        const FAINT: f32 = 0.62;
        const HOTTEST: f32 = 0.45;
        let (fire, width) = (Fire::of_lanterns(), self.width);
        for strand in river.ribbon() {
            let part = strand.part;
            let flame = fire.light(FAINT + (1.0 - FAINT) * part / HOTTEST);
            let color = flame.mix(gas[1], ((part - HOTTEST) / (1.0 - HOTTEST)).max(0.0));
            let is_gap = |x, y| noise(77, (y * width + x) as usize) > 0.6 + 2.0 * part;
            for (x, y) in strand.pixels() {
                // Where the gas is brighter than that, nobody can see it.
                let is_lost = matches!(
                    hole::part_at(&self.sun, (x, y)),
                    Some(Part::Shadow | Part::Ring | Part::Gas(0))
                );
                if y < self.horizon && !is_lost && !is_gap(x, y) {
                    let light = heat * (1.0 - CALM * calm.at(x, y));
                    self.picture.dot(x, y, self.look.night.mix(color, light));
                }
            }
        }
    }

    /// Mountains one behind the other, further and further away. The hole is above open water, so they
    /// only begin where its disc ends, and get higher from there on.
    fn towers(&mut self) {
        let Look {
            glow,
            night,
            land,
            ink,
            ..
        } = self.look;
        let Sun { x, radius, .. } = self.sun;
        let (start, end) = ((x + 4 * radius) as f32, self.width as f32);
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
            let range = Range {
                seed,
                foot: 0,
                size,
                shape: Shape::Round,
            };
            self.range(&range, tones, |x| {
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
