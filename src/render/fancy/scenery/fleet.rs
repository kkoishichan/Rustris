//! The lanterns on the river, and those far out on the sea. Every line that has been cleared lights
//! one.

use std::iter::repeat_n;

use super::super::hole::calmed;
use super::super::look::Fire;
use super::super::picture::Picture;
use super::lantern::{Lantern, SPARK};
use super::layer::Layer;
use super::river::River;
use super::space::Space;
use super::{Place, Ring, spread};
use crate::render::noise::noise;

/// How many there are at the beginning: on the river, and out on the sea.
const FEWEST: [usize; 2] = [9, 6];
/// Where the first one is on the river: a part of the way to the hole, and one of the way from bank to
/// bank.
const START: [f32; 2] = [0.298, 0.056];
/// How far all of them go on with every ten lines, and in every step of the waves. In between, a new
/// one is the only thing that changes.
const DRIFT: [f32; 2] = [0.5, 0.004];
/// How high they are, compared to how far they are below the horizon.
const SIZE: f32 = 0.21;
/// How far out they are only sparks: parts of the way from the horizon to the lower edge of the window.
const FAR: [f32; 2] = [0.03, 0.2];

pub struct Fleet<'a> {
    river: &'a River,
    lines: usize,
    starts: Vec<Start>,
    sparks: Vec<Spark>,
}

/// Where a lantern has been put on the river.
struct Start {
    number: usize,
    /// How far that is on the way to the hole, and where between the banks, which are at -1 and 1.
    way: f32,
    side: f32,
    /// The line that has lit it, or 0 if it has been there from the beginning.
    line: usize,
}

/// A lantern out on the sea, which is as small as a pixel.
struct Spark {
    place: (i32, i32),
    line: usize,
}

/// Whether the lantern of a line is on the river. That gets full, so more and more of them are out on
/// the sea.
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
        let ford = space.ford as f32;
        let size = [river.size.0 as f32 - ford, (FAR[1] - FAR[0]) * river.deep];
        let place = |number: usize| {
            let [across, down] = spread(63, number, 1.0);
            let y = river.horizon + FAR[0] * river.deep + size[1] * down;
            ((ford + size[0] * across) as i32, y as i32)
        };
        let is_free = |place: &(i32, i32)| !hidden.is_some_and(|hidden| is_inside(*place, hidden));
        // It would be nothing but light if there were a lantern for every one of its pixels.
        far.truncate((0.3 * size[0] * size[1]) as usize);
        let places = (0..).map(place).filter(is_free);
        let sparks = far.into_iter().zip(places);
        fleet.sparks = sparks.map(|(line, place)| Spark { place, line }).collect();
        fleet
    }

    /// Puts a lantern on the river for each of these lines. Returns those for which there is no room.
    fn launch(&mut self, mut lines: Vec<usize>, hidden: Option<Place>) -> Vec<usize> {
        // Beyond that, all places are too close to others.
        const MOST: usize = 500;
        let mut others = Vec::new();
        let mut count = 0;
        for number in 0..MOST {
            let Some(&line) = lines.get(count) else {
                break;
            };
            let start = self.start(number, line);
            if self
                .starts
                .iter()
                .any(|other| self.are_in_a_row(&start, other))
            {
                continue;
            }
            let lantern = self.lantern(&start, 0, &others);
            // Those that are hidden during a game burn as well, but do not count.
            count += usize::from(self.is_seen(&lantern, hidden));
            self.starts.push(start);
            others.push(lantern);
        }
        lines.split_off(count)
    }

    fn start(&self, number: usize, line: usize) -> Start {
        let [way, side] = spread(41, number, 0.5);
        let way = (way + START[0]) % 1.0;
        let side = 2.0 * ((side + START[1]) % 1.0) - 1.0;
        Start {
            number,
            way: way * self.river.course()[1],
            side: side * (0.45 + 0.55 * side.abs()),
            line,
        }
    }

    /// Whether one of them would be right behind the other.
    fn are_in_a_row(&self, one: &Start, other: &Start) -> bool {
        let least = 1.5 * (30.0 / (one.number + 1) as f32).min(1.0).sqrt();
        let between = (one.way - other.way).abs();
        let between = between.min(self.river.course()[1] - between);
        (one.side - other.side).abs() * self.river.half < 0.3 && between < least
    }

    /// The one that has been put there, beside others.
    fn lantern(&self, start: &Start, tick: i32, others: &[Lantern]) -> Lantern {
        let river = self.river;
        let gone = DRIFT[0] * (self.lines / 10) as f32 + DRIFT[1] * tick as f32;
        let [near, whole] = river.course();
        let [x, down] = river.place(near + (start.way + gone) % whole, start.side);
        // In a low window, they would be too small.
        let size = SIZE * (45.0 / river.deep).max(1.0).powf(0.35);
        let mut lantern = Lantern {
            place: [x, river.horizon + down],
            height: size * down * (0.92 + 0.16 * noise(73, start.number)),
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

    /// Paints them and the light of the river onto the water. `flame` is how strong that is. `calm`
    /// tells how close something to read is at a pixel, and `clear` the same for boards as well.
    pub fn draw(
        &self,
        picture: &mut Picture,
        (tick, rings): (i32, &[Ring]),
        (fire, flame): (&Fire, f32),
        [calm, clear]: [&Layer; 2],
    ) {
        let (width, height) = self.river.size;
        let mut light = Layer::new((width, height));
        self.river.shine(&mut light, calm, clear);
        for (number, spark) in self.sparks.iter().enumerate() {
            let (x, y) = spark.place;
            // The horizon is not a sharp line of light.
            let down = (y as f32 - self.river.horizon) / self.river.deep / FAR[1];
            let strength = (0.12 + 0.36 * down) * (0.7 + 0.6 * noise(65, number));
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
            light.add(x, y, 0.32 * (1.0 - clear.at(x, y)));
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
        for y in self.river.horizon as i32..height {
            for x in 0..width {
                // Where many of them are, it does not get white.
                let strength = flame * light.at(x, y);
                let strength = if strength > 0.6 {
                    0.6 + 0.28 * ((strength - 0.6) / 0.5).tanh()
                } else {
                    strength
                };
                let strength = calmed(strength, calm.at(x, y));
                if let Some(water) = picture.color_at(x, y).filter(|_| strength > 0.0) {
                    picture.dot(x, y, water.lit(fire.light(strength)));
                }
            }
        }
        for lantern in &lanterns {
            // Those that go out get dark before they cannot be seen any more.
            let burning = flame * (0.35 + 0.65 * lantern.part);
            for (x, y, strength) in lantern.pixels() {
                let part = (3.0 * lantern.part).min(1.0);
                picture.blend(x, y, fire.light(burning * strength), part);
            }
        }
    }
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
            ..Space::new(SIZE.0, &HOLE)
        }
    }

    fn river(lines: usize) -> River {
        River::new(SIZE, 80, HOLE, &space(lines, None))
    }

    /// During a level, nothing else changes, and one can always see it.
    #[test]
    fn every_line_lights_a_lantern() {
        for lines in (1..200).filter(|lines| lines % 10 > 0) {
            let river = river(lines);
            let [before, after] =
                [lines - 1, lines].map(|lines| Fleet::new(&river, &space(lines, Some(HIDDEN))));
            let [old, new] = [&before, &after].map(|fleet| fleet.lanterns(0, &[]));
            let places = |fleet: &Fleet| -> Vec<_> {
                fleet.sparks.iter().map(|spark| spark.place).collect()
            };
            assert!(places(&after).starts_with(&places(&before)));
            for lantern in &old {
                let same = new.iter().find(|one| one.number == lantern.number);
                let same = same.expect("it burns");
                assert_eq!((same.place, same.part), (lantern.place, lantern.part));
            }
            let is_new = |lantern: &&Lantern| old.iter().all(|one| one.number != lantern.number);
            let on_river = new.iter().filter(is_new);
            let on_river = on_river.filter(|lantern| after.is_seen(lantern, Some(HIDDEN)));
            let at_sea = after.sparks.len() - before.sparks.len();
            assert_eq!(on_river.count() + at_sea, 1, "after {lines} lines");
        }
    }

    /// They only go out bit by bit.
    #[test]
    fn no_lantern_burns_in_front_of_another() {
        let river = river(150);
        let fleet = Fleet::new(&river, &space(150, None));
        let mut before = fleet.lanterns(0, &[]);
        for tick in 1..400 {
            let lanterns = fleet.lanterns(tick, &[]);
            // The others are only sparks.
            let is_lantern = |(_, one): &(usize, &Lantern)| one.height >= SPARK;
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
        let river = river(74);
        let fleet = Fleet::new(&river, &space(74, Some(HIDDEN)));
        let rings = [0.2, 0.5].map(|strength| Ring {
            distance: 5.0,
            strength,
        });
        let flares = [74, 73, 72, 0].map(|line| fleet.flare(line, &rings));
        assert_eq!(flares, [0.5, 0.2, 0.0, 0.0]);
        assert_eq!(fleet.flare(74, &[]), 0.0);
    }
}
