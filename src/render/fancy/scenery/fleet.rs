//! The lanterns on the river. Every line that has been cleared lights one.

use std::iter::repeat_n;

use super::super::look::Flame;
use super::super::picture::Picture;
use super::lantern::{Lantern, SPARK};
use super::layer::Layer;
use super::river::River;
use super::space::Space;
use super::{MIRRORED, Place, Ring, spread};
use crate::render::noise::noise;

/// How many there are at the beginning: those that one can tell apart, and those that are far away.
const FEWEST: [usize; 2] = [8, 10];
/// Where the first one is on the river: a part of the way to the hole, and one of the way from bank to
/// bank.
const START: [f32; 2] = [0.298, 0.056];
/// How far all of them go on with every ten lines, and in every step of the waves: parts of their way.
/// In between, a new one is the only thing that changes.
const DRIFT: [f32; 2] = [0.045, 0.0004];
/// How high they are, compared to how far they are below the horizon.
const SIZE: f32 = 0.18;
/// How many lights there are on a pixel of the way up to the disc at first and after so many lines, and
/// how far they go in every step.
const LIGHTS: [f32; 2] = [0.4, 0.8];
const BRIGHT: f32 = 100.0;
const RISE: f32 = 0.0015;
/// Right behind something to read, no light is as strong as this.
const CALM: f32 = 0.42;

/// More places than that are not tried: they are all too close to others.
const MOST: usize = 500;

pub struct Fleet<'a> {
    river: &'a River,
    lines: usize,
    starts: Vec<Start>,
    sparks: Vec<Spark>,
}

/// Where a lantern has been put on the river.
struct Start {
    number: usize,
    /// How much of the way to the hole that is, and where between the banks, which are at -1 and 1.
    way: f32,
    side: f32,
    /// The line that has lit it, or 0 if it has been there from the beginning.
    line: usize,
}

/// A lantern that is so far away that it is as small as a pixel.
struct Spark {
    place: (i32, i32),
    line: usize,
}

/// Whether the lantern of a line is close. There is not much room for them there, so more and more of
/// them are far away.
fn is_near(line: usize) -> bool {
    let count = |lines: usize| (1.5 * (lines as f32).sqrt()) as usize;
    count(line) > count(line - 1)
}

impl<'a> Fleet<'a> {
    pub fn new(river: &'a River, space: &Space) -> Self {
        let (lines, hidden) = (space.lines, space.hidden);
        let mut fleet = Self {
            river,
            lines,
            starts: Vec::new(),
            sparks: Vec::new(),
        };
        let (mut near, mut far): (Vec<_>, Vec<_>) = (1..=lines).partition(|&line| is_near(line));
        near.splice(0..0, repeat_n(0, FEWEST[0]));
        far.splice(0..0, repeat_n(0, FEWEST[1]));
        far.extend(fleet.launch(near, hidden));
        far.sort_unstable();
        let is_hidden = |place| hidden.is_some_and(|hidden| is_inside(place, hidden));
        let mut places: Vec<(i32, i32)> = Vec::new();
        for (x, y) in (0..MOST).map(|number| fleet.far_away(number)) {
            if places.len() == far.len() {
                break;
            }
            let is_on_water = y > river.horizon as i32;
            // Side by side, two of them would be a spot.
            let is_close =
                |other: &(i32, i32)| (other.0 - x).abs() <= 1 && (other.1 - y).abs() <= 1;
            if is_on_water && !is_hidden((x, y)) && !places.iter().any(is_close) {
                places.push((x, y));
            }
        }
        // As soon as there is no room any more, new ones take the places of those that have been there
        // for the longest time.
        let count = places.len();
        let sparks = places.into_iter().enumerate().map(|(number, place)| {
            let line = far[number..].iter().step_by(count).next_back();
            let line = line.copied().unwrap_or(0);
            Spark { place, line }
        });
        fleet.sparks = sparks.collect();
        fleet
    }

    /// Where one of the lanterns is that nobody can tell apart. The more there are, the more room they
    /// need.
    fn far_away(&self, number: usize) -> (i32, i32) {
        let [way, side] = spread(63, number, 1.0);
        let side = (2.0 * side - 1.0) * (1.0 + number as f32 / 30.0).min(2.4);
        let [x, y] = self.river.light(way * self.river.on_water, side);
        (x as i32, y as i32)
    }

    /// Puts a lantern on the river for each of these lines. Returns those for which there is no room.
    fn launch(&mut self, mut lines: Vec<usize>, hidden: Option<Place>) -> Vec<usize> {
        let mut others = Vec::new();
        let mut count = 0;
        for number in 0..MOST {
            let Some(&line) = lines.get(count) else {
                break;
            };
            let [way, side] = spread(41, number, 0.5);
            let start = Start {
                number,
                way: (way + START[0]) % 1.0,
                side: 2.0 * ((side + START[1]) % 1.0) - 1.0,
                line,
            };
            let lantern = self.lantern(&start, 0, &others);
            if lantern.part <= 0.5 {
                continue;
            }
            // Those that are hidden during a game burn as well, but do not count.
            count += usize::from(self.is_seen(&lantern, hidden));
            self.starts.push(start);
            others.push(lantern);
        }
        lines.split_off(count)
    }

    /// The one that has been put there, beside others.
    fn lantern(&self, start: &Start, tick: i32, others: &[Lantern]) -> Lantern {
        let river = self.river;
        let gone = DRIFT[0] * (self.lines / 10) as f32 + DRIFT[1] * tick as f32;
        let [x, y] = river.place((start.way + gone) % 1.0, start.side);
        // In a low window, they would be too small.
        let size = SIZE * (45.0 / river.deep).max(1.0).powf(0.35);
        let mut lantern = Lantern {
            place: [x, y],
            height: size * (y - river.horizon) * (0.92 + 0.16 * noise(73, start.number)),
            number: start.number,
            part: 1.0,
            flare: 0.0,
        };
        lantern.part = lantern.part_beside(others);
        lantern
    }

    fn is_seen(&self, lantern: &Lantern, hidden: Option<Place>) -> bool {
        let ([x, y], (width, height)) = (lantern.place, self.river.size);
        let is_in_window = (0.0..width as f32).contains(&x) && y < height as f32;
        let is_hidden = hidden.is_some_and(|place| lantern.is_behind(place));
        is_in_window && lantern.part > 0.5 && !is_hidden
    }

    /// Those on the river, from the last one to the first. While the light of cleared lines goes
    /// through the sky, their lanterns flare up.
    fn lanterns(&self, tick: i32, rings: &[Ring]) -> Vec<Lantern> {
        let mut lanterns = Vec::new();
        for start in &self.starts {
            let lantern = self.lantern(start, tick, &lanterns);
            let flare = self.flare(start.line, rings);
            lanterns.push(Lantern { flare, ..lantern });
        }
        lanterns.sort_by(|a, b| a.place[1].total_cmp(&b.place[1]));
        lanterns
    }

    /// The last ring belongs to the last line.
    fn flare(&self, line: usize, rings: &[Ring]) -> f32 {
        let ring = rings.iter().rev().nth(self.lines - line);
        ring.map_or(0.0, |ring| ring.strength)
    }

    /// The light that leaves the water and rises to the disc, and its image.
    fn rise(&self, light: &mut Layer, tick: i32, clear: &Layer) {
        let river = self.river;
        let [first, most] = LIGHTS;
        let lights = first + (most - first) * (self.lines as f32 / BRIGHT).min(1.0);
        for i in 0..(lights * river.length()) as usize {
            let way = (0.5 + 0.618_034 * i as f32 + RISE * tick as f32).fract();
            let [x, y] = river.light(way, noise(31, i) + noise(32, i) - 1.0);
            // It gets lost in the light of the gas.
            let left = (1.0 - 1.5 * river.risen(way)).max(0.0);
            let strength = left * (0.35 + 0.5 * noise(34, i));
            let mut add = |y: f32, strength: f32| {
                let (x, y) = (x as i32, y as i32);
                light.add(x, y, strength * (1.0 - clear.at(x, y)));
            };
            add(y, strength);
            // The image of what is above the water.
            if y < river.horizon {
                let foot = river.horizon + (river.horizon - y) / MIRRORED;
                add(foot, 0.35 * strength);
            }
        }
    }

    /// Paints them and their light onto the water. `flame` is how strong that is. `calm` tells how
    /// close something to read is at a pixel, and `clear` the same for boards as well.
    pub fn draw(
        &self,
        picture: &mut Picture,
        (tick, rings): (i32, &[Ring]),
        flame: f32,
        [calm, clear]: [&Layer; 2],
    ) {
        let (color, (width, height)) = (Flame::new(), self.river.size);
        let mut light = Layer::new((width, height));
        self.rise(&mut light, tick, clear);
        for (number, spark) in self.sparks.iter().enumerate() {
            let (x, y) = spark.place;
            let strength = 0.4 + 0.35 * noise(65, number);
            light.add(x, y, strength * (1.0 - clear.at(x, y)));
            let middle = [x, y].map(|place| place as f32 + 0.5);
            light.glow(middle, self.flare(spark.line, rings), [2.4, 1.4]);
        }
        let (sparks, lanterns): (Vec<_>, Vec<_>) = self
            .lanterns(tick, rings)
            .into_iter()
            .partition(|lantern| lantern.height < SPARK);
        for Lantern { place: [x, y], .. } in sparks {
            let (x, y) = (x.floor() as i32, y as i32);
            light.add(x, y, 0.5 * (1.0 - clear.at(x, y)));
        }
        // They burn lower on their way past words, and go out before one could see only half of them.
        let lanterns = lanterns.into_iter().map(|lantern| {
            let close = lantern.pixels().map(|(x, y, _)| clear.at(x, y));
            let part = lantern.part * (1.0 - close.fold(0.0, f32::max));
            Lantern { part, ..lantern }
        });
        let lanterns: Vec<_> = lanterns.filter(|lantern| lantern.part > 0.0).collect();
        for lantern in &lanterns {
            lantern.shine(&mut light);
        }
        for (x, y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
            // Where many of them are, it does not get white.
            let strength = flame * light.at(x, y);
            let strength = if strength > 0.6 {
                0.6 + 0.28 * ((strength - 0.6) / 0.5).tanh()
            } else {
                strength
            };
            let strength = calmed(strength, calm.at(x, y));
            if let Some(water) = picture.color_at(x, y).filter(|_| strength > 0.0) {
                picture.dot(x, y, water.lit(color.light(strength)));
            }
        }
        for lantern in &lanterns {
            // Those that go out get dark before they cannot be seen any more.
            let burning = flame * (0.35 + 0.65 * lantern.part);
            for (x, y, strength) in lantern.pixels() {
                let part = (3.0 * lantern.part).min(1.0);
                picture.blend(x, y, color.light(burning * strength), part);
            }
        }
    }
}

/// Close to something to read, light gets weaker: the brighter it is, the more of it is lost. `calm`
/// goes from 0, which is far away, to 1.
fn calmed(strength: f32, calm: f32) -> f32 {
    if calm <= 0.0 {
        return strength;
    }
    let most = CALM * (1.0 - (-strength / CALM).exp());
    strength + (most - strength) * calm
}

fn is_inside((x, y): (i32, i32), ((left, top), (width, height)): Place) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::super::Sun;
    use super::super::space::Space;
    use super::*;

    const SIZE: (i32, i32) = (251, 126);
    /// A board in the middle, and the pieces on its right.
    const HIDDEN: Place = ((104, 26), (58, 81));

    const HOLE: Sun = Sun {
        x: 40,
        y: 56,
        radius: 13,
    };

    fn space(lines: usize, hidden: Option<Place>) -> Space {
        Space {
            lines,
            hidden,
            ford: 157,
            ..Space::new(SIZE.0)
        }
    }

    fn river() -> River {
        River::new(SIZE, 80, &HOLE, 157)
    }

    /// The same after so many lines. The hole rises along with them.
    fn river_after(lines: usize) -> River {
        let y = HOLE.y - lines as i32 % 10 / 2;
        River::new(SIZE, 80, &Sun { y, ..HOLE }, 157)
    }

    /// During a level, nothing else changes, and one can always see it. When the river is full, it
    /// takes the place of an old one.
    #[test]
    fn every_line_lights_a_lantern() {
        for lines in (1..200).filter(|lines| lines % 10 > 0) {
            let rivers = [lines - 1, lines].map(river_after);
            let fleet = |river, lines| Fleet::new(river, &space(lines, Some(HIDDEN)));
            let [before, after] = [fleet(&rivers[0], lines - 1), fleet(&rivers[1], lines)];
            let [old, new] = [&before, &after].map(|fleet| fleet.lanterns(0, &[]));
            let places = |fleet: &Fleet| -> Vec<_> {
                fleet.sparks.iter().map(|spark| spark.place).collect()
            };
            assert!(places(&after).starts_with(&places(&before)));
            assert!(before.sparks.iter().all(|spark| spark.line < lines));
            for lantern in &old {
                let same = new.iter().find(|one| one.number == lantern.number);
                let same = same.expect("it burns");
                assert_eq!((same.place, same.part), (lantern.place, lantern.part));
            }
            let is_new = |lantern: &&Lantern| old.iter().all(|one| one.number != lantern.number);
            let on_river = new.iter().filter(is_new);
            let on_river = on_river.filter(|lantern| after.is_seen(lantern, Some(HIDDEN)));
            let far = after.sparks.iter().filter(|spark| spark.line == lines);
            assert_eq!(on_river.count() + far.count(), 1, "after {lines} lines");
        }
    }

    /// They only go out bit by bit.
    #[test]
    fn no_lantern_burns_in_front_of_another() {
        let river = river();
        let fleet = Fleet::new(&river, &space(150, None));
        let mut before = fleet.lanterns(0, &[]);
        for tick in 1..400 {
            let lanterns = fleet.lanterns(tick, &[]);
            // The others are only sparks, or still below the window.
            let is_lantern = |(_, one): &(usize, &Lantern)| {
                one.height >= SPARK && one.place[1] - one.height < SIZE.1 as f32
            };
            for (i, one) in lanterns.iter().enumerate().filter(is_lantern) {
                let old = before.iter().find(|old| old.number == one.number).unwrap();
                // Those that have reached the end begin once more.
                let is_new = one.place[1] > old.place[1] + 9.0;
                let change = (one.part - old.part).abs();
                assert!(is_new || change < 0.25, "{change} at {:?}", one.place);
                let is_close = |other: &&Lantern| {
                    let across = (one.place[0] - other.place[0]).abs();
                    let down = (one.place[1] - other.place[1]).abs();
                    across < 0.42 * (one.height + other.height)
                        && down < one.height.min(other.height)
                };
                let others = lanterns[i + 1..].iter().filter(is_close);
                let parts = others.map(|other| one.part + other.part);
                assert!(parts.fold(0.0, f32::max) < 1.05);
            }
            before = lanterns;
        }
    }

    /// Only the lanterns of the lines whose light is still on its way through the sky.
    #[test]
    fn new_lanterns_flare_up() {
        let river = river();
        let fleet = Fleet::new(&river, &space(74, Some(HIDDEN)));
        let rings = [0.2, 0.5].map(|strength| Ring {
            distance: 5.0,
            strength,
        });
        let flares = [74, 73, 72, 0].map(|line| fleet.flare(line, &rings));
        assert_eq!(flares, [0.5, 0.2, 0.0, 0.0]);
        assert_eq!(fleet.flare(74, &[]), 0.0);
    }

    #[test]
    fn light_gives_way_to_words() {
        let strengths = [0.0, 0.1, 0.3, 0.6, 1.0];
        assert_eq!(strengths.map(|light| calmed(light, 0.0)), strengths);
        let behind = strengths.map(|light| calmed(light, 1.0));
        assert!(behind.is_sorted_by(|a, b| a < b) && behind[4] < CALM);
        // What is faint anyway stays as it is.
        assert!((behind[1] - 0.1).abs() < 0.02, "{behind:?}");
        assert!(behind[2] < calmed(0.3, 0.5) && calmed(0.3, 0.5) < 0.3);
    }
}
