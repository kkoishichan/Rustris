//! The land around a bay at night: towers of rock one behind the other, with mist between their feet.
//! The gas of the black hole lights them from the left, so their colours change with the level.

use super::super::super::color::Rgb;
use super::super::super::hole;
use super::super::super::look::Look;
use super::super::layer::Layer;
use super::super::terrain::Land;
use super::super::{Place, View};
use super::Space;
use super::limestone::Tower;
use super::river::River;
use super::towers::Tones;
use crate::render::noise::smooth;

/// Bare rock and bushes in the light of the night sky, and bushes in the light of the gas.
const STONE: Rgb = Rgb::hex(0x8c88a4);
const LEAVES: Rgb = Rgb::hex(0x3c6a70);
const LIT_LEAVES: Rgb = Rgb::hex(0x4e8b5a);

/// Where a tower is, half its width, its height and how far it leans to the right. Of all that chance
/// can make of it, the seed gives one that looks good.
const fn tower([place, half, height, lean]: [f32; 4], seed: u32) -> Tower {
    Tower {
        place,
        half,
        height,
        lean,
        foot: 0.1,
        flat: 6,
        seed,
    }
}

const FARTHEST: [Tower; 7] = [
    tower([76.0, 2.4, 2.2, 0.0], 10),
    tower([70.0, 2.8, 3.4, 0.0], 20),
    tower([64.5, 2.4, 2.6, 0.2], 30),
    tower([60.0, 3.0, 5.0, 0.2], 40),
    tower([52.0, 2.6, 6.4, 0.2], 50),
    tower([46.0, 2.8, 8.0, 0.0], 60),
    tower([38.0, 3.0, 11.0, 0.0], 70),
];
const FAR: [Tower; 5] = [
    tower([61.0, 2.2, 3.0, 0.0], 120),
    tower([55.0, 2.6, 5.0, 0.2], 110),
    tower([48.0, 3.4, 8.0, -0.2], 130),
    tower([41.6, 3.4, 11.0, 0.4], 140),
    tower([29.4, 3.6, 13.0, 0.6], 150),
];
const MIDDLE: [Tower; 4] = [
    tower([45.0, 2.2, 4.4, 0.0], 240),
    tower([37.6, 2.8, 8.0, 0.3], 210),
    tower([32.0, 4.0, 18.0, 0.7], 12840),
    tower([7.6, 4.2, 20.5, -0.7], 230),
];
const HIGHEST: Tower = Tower {
    flat: 9,
    ..tower([15.6, 5.7, 26.6, 0.8], 4240)
};
/// The one with the pavilion. In a window of 251 x 63, no star is right next to the roof there: one
/// would take it for a part of that. And what there is to read after a game ends to the left of it.
pub const PEDESTAL: Tower = Tower {
    flat: 14,
    ..tower([24.2, 4.4, 11.0, -0.3], 9440)
};
/// Waves have washed out the foot of this one.
const ISLET: Tower = Tower {
    foot: -0.4,
    ..tower([41.0, 2.5, 6.4, 0.4], 8880)
};
/// Each of them is in front of the ones before.
const NEAR: [Tower; 5] = [
    HIGHEST,
    PEDESTAL,
    tower([0.6, 6.0, 16.5, -0.8], 10300),
    tower([8.4, 3.0, 6.4, 0.2], 14600),
    ISLET,
];

/// Towers that are as far away as each other.
struct Range {
    towers: &'static [Tower],
    /// How much of their colours gets lost on the way.
    haze: f32,
    /// How high the mist in front of them is, in pixels of a window of the usual height.
    mist: f32,
}

/// From back to front.
const RANGES: [Range; 4] = [
    Range {
        towers: &FARTHEST,
        haze: 0.86,
        mist: 3.0,
    },
    Range {
        towers: &FAR,
        haze: 0.72,
        mist: 5.0,
    },
    Range {
        towers: &MIDDLE,
        haze: 0.46,
        mist: 5.0,
    },
    Range {
        towers: &NEAR,
        haze: 0.0,
        mist: 0.0,
    },
];

/// What is between two words or pieces that are one above the other. If rocks got brighter there, one
/// would see stripes.
fn gaps(words: &[Place]) -> Vec<Place> {
    /// So many pixels are between two lines of a page at most.
    const MOST: i32 = 12;
    let below = |((left, top), (width, height)): &Place| {
        let (left, right, foot) = (*left, left + width, top + height);
        words.iter().filter_map(move |((x, y), (width, _))| {
            let (start, end) = (left.max(*x), right.min(x + width));
            let is_gap = start < end && (foot + 1..=foot + MOST).contains(y);
            is_gap.then_some(((start, foot), (end - start, y - foot)))
        })
    };
    words.iter().flat_map(below).collect()
}

impl View {
    /// `gas` is what lights the land. `calm` tells how close something to read is, and `clear` how
    /// close that or a board is.
    pub(super) fn bay(
        &mut self,
        space: &Space,
        gas: [Rgb; 4],
        river: &River,
        [calm, clear]: [&Layer; 2],
    ) {
        let mut calm = calm.clone();
        calm.raise(&gaps(&space.in_front));
        let tones = self.tones_of_rock(gas, space.heat);
        let lanterns = self.light_from_water(river, space.flame);
        let start = self.end_of_open_water(river);
        let (width, unit) = (self.width as f32, self.unit);
        let is_there = |tower: &Tower| width - (tower.place + 1.3 * tower.half) * unit > start;
        for (range, seed) in RANGES.iter().zip(91..) {
            let Range { towers, haze, mist } = *range;
            if haze == 0.0 && is_there(&PEDESTAL) {
                self.pavilion(&PEDESTAL, &tones.rock, clear);
            }
            let tones = tones.in_mist(haze);
            self.land(|view| {
                let mut land = Land::new(view);
                for tower in towers.iter().filter(|tower| is_there(tower)) {
                    view.tower_of_rock(&mut land, tower, &tones, haze, [&calm, &lanterns]);
                }
                land
            });
            self.mist_on_water(seed, start, mist, tones.mist);
        }
    }

    /// The first column that is free for land: it hides neither the gas nor the light of the river,
    /// which leaves the water somewhat further to the right.
    fn end_of_open_water(&self, river: &River) -> f32 {
        let [columns, _] = hole::area(&self.sun);
        let [ribbon, _] = river.light(river.on_water, 0.0);
        ribbon.max(columns.end as f32) + self.unit
    }

    /// Deep blue in the shade, and the warmer the more light there is.
    fn tones_of_rock(&self, gas: [Rgb; 4], heat: f32) -> Tones {
        let Look {
            glow, night, ink, ..
        } = self.look;
        let lit = |part: f32| night.mix(gas[2], heat * part);
        Tones {
            rock: [
                night.mix(ink, 0.16),
                night.mix(STONE, 0.12),
                night.mix(STONE, 0.3).mix(gas[3], 0.12 * heat),
                lit(0.42).mix(STONE, 0.2),
                lit(0.56).mix(gas[1], 0.2 * heat),
            ],
            leaves: [
                night.mix(ink, 0.2).mix(LEAVES, 0.08),
                night.mix(LEAVES, 0.2),
                night.mix(LEAVES, 0.42),
                night
                    .mix(LIT_LEAVES, 0.2 + 0.38 * heat)
                    .mix(gas[2], 0.11 * heat),
            ],
            mist: night.mix(glow, 0.5),
        }
    }

    /// How much light of the lanterns falls on the foot of a rock in every column. It comes from all of
    /// those far away, no matter how many there are, so it stays the same during a game.
    fn light_from_water(&self, river: &River, flame: f32) -> Layer {
        const STRENGTH: f32 = 0.1;
        /// Half of it is left if they are so far in front of the rock.
        const HALF: f32 = 2.5;
        let mut light = Layer::new((self.width, 1));
        let steps = (river.length() / 5.0) as i32;
        for step in 0..steps {
            let way = river.on_water * step as f32 / steps as f32;
            let [x, y] = river.light(way, 0.0);
            let away = (y - river.horizon) / self.unit;
            let strength = flame * STRENGTH / (1.0 + (away / HALF).powi(2));
            light.glow([x, 0.5], strength, [2.2 * self.unit, 1.0]);
        }
        light
    }

    /// Three banks of mist from this column on. All of them lie on the water, so it is the denser the
    /// further down.
    fn mist_on_water(&mut self, seed: u32, start: f32, height: f32, tone: Rgb) {
        const HEIGHTS: [f32; 3] = [1.0, 0.64, 0.32];
        const DENSITIES: [f32; 3] = [0.32, 0.54, 0.69];
        for x in start as i32..self.width {
            let [away, right] = [x as f32 - start, (self.width - x) as f32].map(|x| x / self.unit);
            let wave = 0.6 * smooth(seed, right / 9.0) + 0.4 * smooth(seed + 10, right / 3.0);
            let high = height * self.unit * (0.25 + 1.1 * wave) * (away / 16.0).min(1.0);
            let rows = HEIGHTS.map(|part| (part * high).round() as i32);
            for up in 1..=rows[0] {
                let banks = rows.iter().filter(|rows| up <= **rows).count();
                let y = self.horizon - up;
                self.picture.blend(x, y, tone, DENSITIES[banks - 1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::super::super::{HEIGHT, HORIZON, Landscape, Place, Sun, horizon, sky};
    use super::*;
    use crate::game::GameMode;

    const SIZE: (i32, i32) = (251, 126);
    const HOLE: Sun = Sun {
        x: 40,
        y: 54,
        radius: 16,
    };

    /// A piece of the highest tower, from the light into the shade.
    fn on_highest() -> Place {
        let ground = horizon(SIZE.1);
        let size = |length: f32| (length * ground as f32 / (HORIZON * HEIGHT)) as i32;
        let [place, half, height] = [HIGHEST.place, HIGHEST.half, HIGHEST.height].map(size);
        let corner = (SIZE.0 - place - half, ground - height * 2 / 3);
        (corner, (2 * half, height / 3))
    }

    /// The brightest and the darkest colour there.
    fn ends(level: u32, heat: f32, words: &[Place]) -> [Rgb; 2] {
        let mut landscape = Landscape::new(GameMode::Endless, level, HOLE, SIZE);
        landscape.space.heat = heat;
        landscape.space.in_front = words.to_vec();
        let picture = landscape.at_rest(SIZE).picture;
        let mut colors: Vec<Rgb> = picture.colors_in(on_highest()).collect();
        colors.sort_by(|a, b| b.light().total_cmp(&a.light()));
        [colors[0], colors[colors.len() - 1]]
    }

    #[test]
    fn rocks_have_the_light_of_the_gas() {
        let light = |level, heat| ends(level, heat, &[])[0];
        let [Rgb(warm), Rgb(cold)] = [1, 20].map(|level| light(level, 1.0));
        assert!(
            warm[0] > warm[2] + 20 && cold[2] > cold[0] + 20,
            "{warm:?} {cold:?}"
        );
        // When a game is lost, both of them get dark.
        for level in [1, 10, 20] {
            let [lost, usual] = [0.45, 1.0].map(|heat| light(level, heat).light());
            assert!(lost < 0.75 * usual, "{lost} {usual} at level {level}");
        }
    }

    #[test]
    fn rocks_are_calm_behind_words() {
        for level in [1, 20] {
            let contrast = |words: &[Place]| {
                let [bright, dark] = ends(level, 1.0, words);
                bright.contrast(dark)
            };
            let [usual, calm] = [contrast(&[]), contrast(&[on_highest()])];
            assert!(usual > 3.0 && calm < 1.8, "{usual} {calm} at level {level}");
        }
    }

    /// Otherwise, there would be bright stripes between two lines.
    #[test]
    fn it_is_as_calm_between_two_lines_as_behind_them() {
        let line = |left, top| ((left, top), (40, 7));
        let calm = |words: &[Place]| {
            let mut layer = Layer::around(words, (120, 60));
            layer.raise(&gaps(words));
            layer
        };
        let two = calm(&[line(20, 10), line(30, 28)]);
        for y in 10..35 {
            assert_eq!(two.at(45, y), two.at(45, 12), "row {y}");
        }
        // Only one of them is there, or they are far from each other.
        assert!(two.at(24, 26) < two.at(24, 12));
        assert_eq!(calm(&[line(20, 2), line(20, 40)]).at(40, 24), 0.0);
    }

    /// It hides neither the gas nor the light of the river on its way there.
    #[test]
    fn land_begins_behind_the_light_of_the_river() {
        let small = |y| Sun {
            x: 12,
            y,
            radius: 6,
        };
        for (size, hole) in [(SIZE, HOLE), ((84, 126), small(66)), ((125, 62), small(26))] {
            let landscape = Landscape::new(GameMode::Endless, 8, hole, size);
            let horizon = landscape.horizon;
            let river = River::new(size, horizon, &hole, landscape.space.ford);
            let light: HashSet<_> = river.ribbon().flat_map(|it| it.pixels()).collect();
            let end = light.iter().map(|(x, _)| *x).max().unwrap();
            let (picture, sky) = (landscape.at_rest(size).picture, sky(&landscape, size, &[]));
            let places = (0..horizon).flat_map(|y| (0..size.0).map(move |x| (x, y)));
            let land = places.filter(|&(x, y)| {
                let is_sky = picture.color_at(x, y) == Some(sky[(y * size.0 + x) as usize]);
                !is_sky && !light.contains(&(x, y)) && hole::part_at(&hole, (x, y)).is_none()
            });
            let columns: Vec<i32> = land.map(|(x, _)| x).collect();
            assert!(columns.len() as i32 > size.0, "hardly any land in {size:?}");
            let start = columns.iter().min().unwrap();
            assert!(
                *start > end,
                "land at {start} and light at {end} in {size:?}"
            );
        }
    }
}
