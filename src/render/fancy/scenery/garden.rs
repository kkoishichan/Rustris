//! A garden by a pond, in a spring night. The moon rises behind a cherry tree, and there is light in a
//! tea house.

mod banks;
mod boughs;
mod cherry;
mod lilies;
mod pine;
mod placing;
mod stones;
mod teahouse;

use super::super::look::Look;
use super::terrain::Terrain;
use super::water::Water;
use super::{Landscape, Motion, Place, Star, Sun, View, opposite};
use crate::render::noise::hill;
use boughs::Tree;
use cherry::CROWN;
use lilies::Lilies;

/// Hills, one range behind the other.
struct Range {
    seed: u32,
    /// How high they are in the middle of the window, and at its edges.
    height: [f32; 2],
    /// How far it is from one hill to the next.
    gap: f32,
    /// How much of the light of the sky they have, and how high the mist at their feet is.
    pale: f32,
    mist: f32,
}

const RANGES: [Range; 2] = [
    Range {
        seed: 31,
        height: [9.0, 26.0],
        gap: 24.0,
        pale: 0.3,
        mist: 11.0,
    },
    Range {
        seed: 34,
        height: [4.0, 15.0],
        gap: 15.0,
        pale: 0.15,
        mist: 7.0,
    },
];

/// From back to front. In a narrow window, the first ones would be between the next pieces.
const LILIES: [Lilies; 3] = [
    Lilies {
        place: [0.73, 0.54],
        side: -1.0,
        leaves: 5,
        is_in_flower: true,
    },
    Lilies {
        place: [0.04, 0.74],
        side: -1.0,
        leaves: 3,
        is_in_flower: false,
    },
    Lilies {
        place: [0.88, 0.8],
        side: 1.0,
        leaves: 7,
        is_in_flower: true,
    },
];
const POND: Water = Water {
    dark: [0.37, 0.82],
    // Below the tea house it is still, or nobody would recognise the windows in it.
    rough: [0.0, 1.4],
    glitter: 0.42,
};
/// A window is narrow if it has fewer columns than that, in pixels of a window of the usual height.
const NARROW: f32 = 120.0;
/// In a window where everything is smaller than that, nobody could tell what the lantern is.
const SMALL: f32 = 0.6;
/// Where the bridge begins and ends, to the right of the middle of the tea house.
const BRIDGE: [f32; 2] = [-28.4, -13.4];
/// Rocks at the end of the bridge and beside the tea house, and the ones around the lantern: how far
/// each is to the right, how far it reaches to both sides, and how high it is.
const ROCKS: [[f32; 3]; 3] = [[-31.0, 3.2, 2.8], [-28.4, 2.2, 1.6], [16.6, 2.6, 2.2]];
const LANTERN_ROCKS: [[f32; 3]; 3] = [[-4.2, 2.4, 2.2], [3.4, 1.8, 1.4], [5.6, 1.2, 0.8]];

/// What has to be calm: where words are, and so many columns and rows around them. Leaves and blossoms
/// would look like a part of them there.
fn calm(words: &[Place]) -> Vec<Place> {
    let (right, down) = (6, 3);
    let around = |&((x, y), (width, height)): &Place| {
        let size = (width + 2 * right, height + 2 * down);
        ((x - right, y - down), size)
    };
    words.iter().map(around).collect()
}

/// Whether something that begins and ends in these columns and rows is in one of these places.
pub fn is_in(places: &[Place], columns: [f32; 2], rows: [f32; 2]) -> bool {
    let [left, right] = columns;
    let [top, bottom] = rows.map(f32::floor);
    places.iter().any(|&((x, y), (width, height))| {
        let is_beside = right <= x as f32 || left >= (x + width) as f32;
        !is_beside && bottom > y as f32 && top < (y + height) as f32
    })
}

/// The one below the moon, and what stands on it.
struct Bank {
    tree: Tree,
    /// The column of the lantern, if there is room for it.
    lantern: Option<i32>,
    /// The column where it ends.
    end: i32,
}

impl View {
    /// Its lights are the ones of the tea house and of the lantern.
    pub(super) fn garden(&mut self, landscape: &Landscape) -> Motion {
        let Landscape {
            bloom,
            words,
            has_wind,
            ..
        } = landscape;
        if !landscape.is_eclipsed {
            self.seas();
        }
        for range in &RANGES {
            self.hazy_hills(range);
        }
        self.mist(61, 7.0, 1.0);
        self.grove();
        self.far_bank();
        let [mut lights, windows] = self.house_and_bridge(words);
        let bank = self.bank_below_moon(landscape);
        self.mossy_bank(bank.end);
        lights.extend(bank.lantern.map(|x| self.lantern_and_rocks(x)));
        // The water mirrors the tree as well, but that must not be in the way of words.
        let bare = self.picture.clone();
        self.cherry(&bank.tree, *bloom);
        self.calm_water(&POND, &bare);
        let (bloom, has_wind) = (*bloom, *has_wind);
        let calm = calm(&landscape.all_words());
        let is_narrow = (self.width as f32) < NARROW * self.unit;
        Box::new(move |view| {
            view.waves(&POND);
            view.near_bank(bank.end);
            view.lamplight(&[&windows[..], &lights].concat(), 1.0);
            view.swimming_petals(&bank.tree, bloom, &calm);
            for group in &LILIES[usize::from(is_narrow)..] {
                view.lilies(group, &calm);
            }
            if has_wind {
                view.falling_petals(&bank.tree, &calm);
            }
            lights.clone()
        })
    }

    /// The tea house opposite the moon, and what is around it. Returns its lamp, and the light behind
    /// its windows.
    fn house_and_bridge(&mut self, words: &[Place]) -> [Vec<Star>; 2] {
        let unit = self.unit;
        let house = opposite(&self.sun, self.width);
        self.pine(&Tree {
            foot: [house as f32 + 9.0 * unit, (self.horizon - 1) as f32],
            height: 37.0 * unit,
        });
        let ends = BRIDGE.map(|right| house + (right * unit).round() as i32);
        self.arched_bridge(ends, words);
        let lights = self.tea_house(house, words);
        self.boulders(house, &ROCKS, 700);
        lights
    }

    /// Returns its light.
    fn lantern_and_rocks(&mut self, x: i32) -> Star {
        let light = self.stone_lantern(x, self.horizon - (1.6 * self.unit).round() as i32);
        self.boulders(x, &LANTERN_ROCKS, 750);
        light
    }

    /// In a wide window, the moon is in the middle of the room that there is for the tree and the
    /// lantern.
    fn bank_below_moon(&self, landscape: &Landscape) -> Bank {
        let Sun { x, radius, .. } = self.sun;
        let tree = self.place_of_cherry(landscape);
        // It does not stand in the tree.
        let [crown, _] = tree.place([CROWN[1], 0.0]);
        let lantern = (x as f32 + 1.6 * radius as f32).max(crown + 4.0 * self.unit);
        let is_free = lantern + 4.0 * self.unit < (2 * x) as f32 && self.unit > SMALL;
        Bank {
            tree,
            lantern: is_free.then_some(lantern as i32),
            end: (lantern + 9.0 * self.unit) as i32,
        }
    }

    /// They fade towards their feet, where mist lies between them.
    fn hazy_hills(&mut self, range: &Range) {
        let Look { glow, night, .. } = self.look;
        let mist = night.mix(glow, 0.46);
        let [low, high] = range.height;
        let half = self.width as f32 / 2.0 / self.unit;
        let moon = (self.sun.x as f32 - self.width as f32 / 2.0) / self.unit;
        let reach = 2.0 * self.sun.radius as f32 / self.unit;
        let hills = Terrain {
            seed: range.seed,
            middle: self.width / 2,
            foot: 0.0,
            gap: range.gap,
            depth: 30.0,
            tilt: 2.0,
            rough: 0.5,
            details: 3,
        };
        let tones = [-0.05, 0.0, 0.05, 0.1].map(|part| night.mix(glow, range.pale + part));
        self.terrain(
            &hills,
            |right| {
                // The moon rises in a valley.
                let valley = 1.0 - 0.75 * hill(right - moon, reach);
                (low + (high - low) * (right.abs() / half).min(1.0).powf(1.3)) * valley
            },
            |spot| {
                let deep = (1.0 - spot.height / range.mist).clamp(0.0, 1.0);
                tones[spot.side].mix(mist, 0.9 * (5.0 * deep).round() / 5.0)
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::cherry::PETALS;
    use crate::render::fancy::color::Rgb;
    use crate::render::fancy::look::BLOSSOM;

    const SIZE: (i32, i32) = (251, 126);

    fn landscape(bloom: f32) -> Landscape {
        let sun = Sun::new(41, horizon(SIZE.1), 15, 0.75);
        Landscape {
            bloom,
            ..Landscape::new(GameMode::Zen, 1, sun, SIZE)
        }
    }

    /// How many blossoms are on the left, in the middle and on the right of the tree.
    fn blossoms(bloom: f32) -> [usize; 3] {
        let picture = landscape(bloom).at_rest(SIZE).picture;
        [0, 20, 40].map(|left| {
            let colors = picture.colors_in(((left, 0), (20, 80)));
            colors.filter(|color| *color == BLOSSOM).count()
        })
    }

    /// It looks like spring from the first line on, and not as if something was missing.
    #[test]
    fn the_whole_tree_is_in_blossom_from_the_start() {
        let [first, last] = [0.3, 1.0].map(blossoms);
        for (first, last) in first.into_iter().zip(last) {
            assert!((5..last).contains(&first), "{first} {last}");
        }
    }

    /// It falls on the water as well, right where that shows the lamp.
    #[test]
    fn there_is_light_in_the_tea_house() {
        let landscape = landscape(1.0);
        let painting = landscape.at_rest(SIZE);
        let house = opposite(&landscape.sun, SIZE.0);
        let lights = painting.stars.iter().filter(|star| star.x > house - 35);
        let Star { x, y, .. } = lights.max_by_key(|star| star.brightness as i32).unwrap();
        let image = landscape.view(sky(&landscape, SIZE)).image_of(*y);
        for y in [*y, image - 2, image + 2] {
            let Rgb([red, _, blue]) = painting.picture.color_at(*x, y).unwrap();
            assert!(red > blue, "{x} {y}");
        }
    }

    /// Or it would be pink right behind them.
    #[test]
    fn the_water_loses_the_image_of_the_tree_behind_words() {
        let mut landscape = landscape(1.0);
        let words = ((5, 100), (40, 8));
        let pink = |landscape: &Landscape| -> f32 {
            let picture = landscape.at_rest(SIZE).picture;
            let more_red = |Rgb([red, green, _])| f32::from(red) - f32::from(green);
            let colors = picture.colors_in(words);
            colors.map(|color| more_red(color).max(0.0)).sum()
        };
        let before = pink(&landscape);
        landscape.give_way(vec![words]);
        let after = pink(&landscape);
        assert!(after < 0.3 * before, "{after} {before}");
    }

    /// Not even where three rows would be free between them.
    #[test]
    fn lilies_keep_away_from_words() {
        let mut landscape = landscape(1.0);
        let flowers = |landscape: &Landscape| {
            let picture = landscape.at_rest(SIZE).picture;
            let pixels = (100..SIZE.1).flat_map(|y| (195..SIZE.0).map(move |x| (x, y)));
            let is_pink = |&(x, y): &(i32, i32)| {
                let Rgb([red, ..]) = picture.color_at(x, y).unwrap();
                red > 160
            };
            pixels.filter(is_pink).collect::<Vec<_>>()
        };
        let (x, top) = flowers(&landscape)[0];
        landscape.give_way(vec![((x - 3, top - 9), (6, 6))]);
        assert_eq!(flowers(&landscape), []);
    }

    /// They do not arrive all at once.
    #[test]
    fn petals_are_high_and_low_at_any_time() {
        let falling = landscape(1.0);
        let still = Landscape {
            has_wind: false,
            ..landscape(1.0)
        };
        for tick in (0..45).step_by(5) {
            let [with, without] =
                [&falling, &still].map(|landscape| landscape.at_step(SIZE, tick).picture);
            let pixels = (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y)));
            let petals = pixels.filter(|&(x, y)| with.color_at(x, y) != without.color_at(x, y));
            let (high, low): (Vec<_>, Vec<_>) = petals.partition(|(_, y)| *y < 58);
            assert!(!high.is_empty() && !low.is_empty(), "{tick}");
            assert!(high.len() + low.len() <= PETALS, "{tick}");
        }
    }
}
