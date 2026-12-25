//! A river of light on a bay: lanterns of paper that drift towards a black hole. Out at the horizon,
//! their light leaves the water as a ribbon. It slides onto the disc of gas in the direction in which
//! that turns, and winds inwards.
//!
//! The water is in true perspective. What can be seen so many rows of pixels below the horizon is
//! `view` divided by that away, and what floats there is as much larger as it is further below.

use super::super::super::hole::arm;
use super::super::Sun;
use super::path::{Path, curve, distance, steepness};

/// Its bends: how far below the horizon they are, as a part of the depth of the water, and how far it
/// is from the ford to them, as a part of the way to the right edge of the window.
const BENDS: [[f32; 2]; 4] = [[0.08, 0.32], [0.2, 0.7], [0.48, 0.38], [1.0, 0.86]];
/// How far below the horizon its light leaves the water, and how far down one cannot tell one lantern
/// from the next: parts of that depth as well.
const LIFT: f32 = 0.035;
const FAR: f32 = 0.2;
/// The lanterns come from below the window.
const NEAR: f32 = 1.3;
/// The closer they get to the hole, the faster they are.
const PULL: f32 = 2.4;
/// How far to the right of the hole its light leaves the water, as a multiple of the radius of the
/// hole's shadow. So when the hole rises a little, only the end of the ribbon goes along. If that is
/// high above the water, it is further: the ribbon goes at least so many columns to the left for each
/// row.
const START: f32 = 5.0;
const STEEPEST: f32 = 2.2;
/// Half its width in the end, as a part of the radius of the hole's shadow. It is as thin as the river
/// at first.
const RIBBON: f32 = 0.12;

/// A place through which it runs.
#[derive(Clone, Copy)]
struct Bend {
    /// How many rows below the horizon that is, and in which column.
    down: f32,
    x: f32,
    /// How many columns it goes to the right for each row further down.
    slope: f32,
}

/// How it runs through a window. Places are columns and rows of pixels.
pub struct River {
    pub size: (i32, i32),
    /// The first row of the water, and how many rows there are.
    pub horizon: f32,
    pub deep: f32,
    /// Its light leaves the water at the first one.
    bends: [Bend; BENDS.len() + 1],
    view: f32,
    /// How far it is from the middle to each bank.
    half: f32,
    /// All of its way that is too far away for single lanterns, and how much of that is in front of the
    /// water.
    far: Path,
    pub over_water: f32,
    /// The same until its light leaves the water, which stays where it is when the hole rises.
    pub on_water: f32,
    /// The radius of the hole's shadow.
    radius: f32,
}

/// A piece of the ribbon.
pub struct Strand {
    pub place: [f32; 2],
    /// Half its width.
    pub half: f32,
    /// How much of the way from the horizon to its end is behind it, from 0 to 1.
    pub part: f32,
}

impl Strand {
    /// However thin it is, there is at least one.
    pub fn pixels(&self) -> impl Iterator<Item = (i32, i32)> + use<> {
        let Self { place, half, .. } = *self;
        let ([column, row], reach) = (place.map(|way| way as i32), half.ceil() as i32);
        let rows = row - reach..=row + reach;
        let pixels = rows.flat_map(move |y| (column - reach..=column + reach).map(move |x| (x, y)));
        pixels.filter(move |(x, y)| {
            let middle = [x, y].map(|way| *way as f32 + 0.5);
            (*x, *y) == (column, row) || distance(middle, place) <= half
        })
    }
}

impl River {
    /// In a window of this size, whose water begins at the row `horizon`. `ford` is the first column in
    /// which nothing hides it.
    pub fn new(size: (i32, i32), horizon: i32, hole: &Sun, ford: i32) -> Self {
        let [width, height, horizon, ford] =
            [size.0, size.1, horizon, ford].map(|length| length as f32);
        let deep = (height - horizon).max(1.0);
        let first = ford + BENDS[0][1] * (width - ford);
        // When the hole has set, the light follows it to the horizon.
        let is_up = (hole.y as f32) < horizon;
        let start = if is_up {
            let [x, y] = arm(hole, 0.0);
            let least = x + STEEPEST * (horizon + LIFT * deep - y);
            let usual = hole.x as f32 + START * hole.radius as f32;
            usual.max(least).min(first - 4.0)
        } else {
            hole.x as f32
        };
        let bend = |down, x| Bend {
            down: down * deep,
            x,
            slope: 0.0,
        };
        let bends = BENDS.map(|[down, part]| bend(down, ford + part * (width - ford)));
        let [first, second, third, last] = bends;
        let mut river = Self {
            size,
            horizon,
            deep,
            bends: smooth([bend(LIFT, start), first, second, third, last]),
            view: 0.48 * width,
            half: 0.24,
            far: Path::default(),
            over_water: 1.0,
            on_water: 1.0,
            radius: hole.radius as f32,
        };
        river.flow(is_up.then_some(hole));
        river
    }

    /// Follows its middle from where one cannot tell its lanterns apart any more to the horizon,
    /// together with one of its banks, and from there on into a hole.
    fn flow(&mut self, hole: Option<&Sun>) {
        const STEPS: i32 = 40;
        let parts = |count: i32| (0..=count).map(move |step| step as f32 / count as f32);
        let mut path = Path::default();
        for part in parts(STEPS) {
            let away = self.view / (self.deep * FAR * (LIFT / FAR).powf(part));
            let [middle, bank] = [0.0, 1.0].map(|side| self.floating(away, side));
            path.add(middle, [0, 1].map(|axis| bank[axis] - middle[axis]));
        }
        if let Some(hole) = hole {
            let on_water = path.length();
            let mut over_water = on_water;
            let Bend { down, x, .. } = self.bends[0];
            let ends = [[x, self.horizon + down], arm(hole, 0.0)];
            let rise = curve(ends, [0.0, steepness(ends[1], arm(hole, 0.03))]);
            let places = parts(STEPS).skip(1).map(rise);
            for place in places.chain(parts(2 * STEPS).skip(1).map(|part| arm(hole, part))) {
                path.add(place, [0.0; 2]);
                if place[1] >= self.horizon {
                    over_water = path.length();
                }
            }
            self.over_water = over_water / path.length();
            self.on_water = on_water / path.length();
        }
        self.far = path;
    }

    /// The column of its middle so many rows below the horizon.
    fn middle(&self, down: f32) -> f32 {
        let next = self.bends.partition_point(|bend| bend.down <= down);
        let next = next.clamp(1, self.bends.len() - 1);
        let [from, to] = [next - 1, next].map(|bend| self.bends[bend]);
        let rows = to.down - from.down;
        let part = ((down - from.down) / rows).clamp(0.0, 1.0);
        let rest = 1.0 - part;
        let start = from.x * (1.0 + 2.0 * part) + from.slope * rows * part;
        let end = to.x * (1.0 + 2.0 * rest) - to.slope * rows * rest;
        start * rest * rest + end * part * part
    }

    /// Where something can be seen that floats on it so far away. `side` goes from -1 to 1, from one
    /// bank to the other.
    fn floating(&self, away: f32, side: f32) -> [f32; 2] {
        // Its course on a map.
        let course = |away: f32| self.middle(self.view / away) * away / self.view;
        let (x, step) = (course(away), 0.03 * away);
        let across = course(away + step) - x;
        let half = side * self.half / across.hypot(step);
        let down = self.view / (away - half * across).max(0.5);
        [(x + half * step) * down, self.horizon + down]
    }

    /// The same for a lantern when so much of its way is behind it, from 0 to 1.
    pub fn place(&self, way: f32, side: f32) -> [f32; 2] {
        let [near, far] = [NEAR, 1.15 * LIFT].map(|part| self.view / (part * self.deep));
        self.floating(near + (far - near) * way.powf(PULL), side)
    }

    /// Where light is that has so much of its way from afar behind it, from 0 to 1.
    pub fn light(&self, way: f32, side: f32) -> [f32; 2] {
        self.far.at(way, side)
    }

    /// How many pixels there are on that way.
    pub fn length(&self) -> f32 {
        self.far.length()
    }

    /// How much of its way from the horizon into the light of the gas is behind it then.
    pub fn risen(&self, way: f32) -> f32 {
        ((way - self.over_water) / (1.0 - self.over_water).max(f32::EPSILON)).clamp(0.0, 1.0)
    }

    /// The ribbon, from the horizon to its end.
    pub fn ribbon(&self) -> impl Iterator<Item = Strand> {
        let steps = (2.0 * self.length()) as i32;
        let ways = (0..steps).map(move |step| step as f32 / steps as f32);
        let ways = ways.filter(|way| *way > self.over_water);
        ways.map(|way| {
            let part = self.risen(way);
            Strand {
                place: self.light(way, 0.0),
                half: RIBBON * self.radius * (1.6 * part).min(1.0),
                part,
            }
        })
    }
}

/// Where it goes on in the same direction, it does so without a corner. It never gets further to the
/// side than the places are where it turns around.
fn smooth<const COUNT: usize>(mut bends: [Bend; COUNT]) -> [Bend; COUNT] {
    let slope = |a: &Bend, b: &Bend| (b.x - a.x) / (b.down - a.down);
    bends[0].slope = slope(&bends[0], &bends[1]);
    for i in 1..COUNT - 1 {
        let [above, below] = [i - 1, i].map(|i| slope(&bends[i], &bends[i + 1]));
        if above * below > 0.0 {
            bends[i].slope = 2.0 * above * below / (above + below);
        }
    }
    bends
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (i32, i32) = (251, 126);
    const HOLES: [Sun; 5] = [
        sun(44, 62, 13),
        sun(36, 53, 19),
        sun(12, 70, 6),
        sun(60, 55, 16),
        sun(20, 60, 4),
    ];

    const fn sun(x: i32, y: i32, radius: i32) -> Sun {
        Sun { x, y, radius }
    }

    /// So many places on the way of its light, from afar to the disc.
    fn way_of(river: &River, count: usize) -> Vec<[f32; 2]> {
        let parts = (0..=count).map(|i| i as f32 / count as f32);
        parts.map(|part| river.light(part, 0.0)).collect()
    }

    #[test]
    fn lanterns_get_smaller_on_their_way() {
        let river = River::new(SIZE, 80, &HOLES[0], 157);
        let ways = (0..=50).map(|i| river.place(i as f32 / 50.0, 0.0));
        let ways: Vec<[f32; 2]> = ways.collect();
        assert!(ways.is_sorted_by(|a, b| a[1] > b[1]), "{ways:?}");
        // They come from below the window, and get as far as the horizon.
        assert!(ways[0][1] > 126.0 && (80.0..83.0).contains(&ways[50][1]));
        // Nothing hides them.
        let is_free = |place: &[f32; 2]| place[1] < 84.0 || (157.0..251.0).contains(&place[0]);
        assert!(ways.iter().all(is_free), "{ways:?}");
    }

    /// It has the same direction as the gas there, and never turns back or around a corner.
    #[test]
    fn its_light_slides_onto_the_disc() {
        for hole in HOLES {
            let river = River::new(SIZE, 80, &hole, 157);
            let way = way_of(&river, 200);
            assert!(distance(way[200], arm(&hole, 1.0)) < 0.1, "{hole:?}");
            let back = way.windows(2).map(|pair| pair[1][0] - pair[0][0]);
            assert!(back.fold(0.0, f32::max) < 0.05, "{hole:?}");
            let rim = arm(&hole, 0.0);
            let arrival = way.iter().position(|place| distance(*place, rim) < 1.5);
            let turns = way.windows(3).map(|places| {
                let [first, second] = [0, 1].map(|step| steepness(places[step], places[step + 1]));
                (second - first).abs().to_degrees()
            });
            // It comes from a bend, and goes around the hole in the end.
            let turns = turns.take(arrival.expect("it gets there") + 5).skip(5);
            assert!(turns.fold(0.0, f32::max) < 4.0, "{hole:?}");
        }
    }

    /// Nobody can see where the river ends and the ribbon begins.
    #[test]
    fn its_light_gets_wider_bit_by_bit() {
        for hole in HOLES {
            let river = River::new(SIZE, 80, &hole, 157);
            let strands: Vec<Strand> = river.ribbon().collect();
            let widths = strands.windows(2).map(|pair| pair[1].half - pair[0].half);
            assert!(strands[0].half < 0.1, "{hole:?}");
            assert!(widths.fold(0.0, f32::max) < 0.1, "{hole:?}");
            let last = strands.last().map(|strand| strand.half);
            assert_eq!(last, Some(RIBBON * hole.radius as f32));
        }
    }

    /// Then nobody can see the disc any more.
    #[test]
    fn its_light_stays_on_the_water_when_the_hole_has_set() {
        let hole = Sun { y: 110, ..HOLES[0] };
        let river = River::new(SIZE, 80, &hole, 157);
        let way = way_of(&river, 100);
        assert!(way.iter().all(|place| place[1] >= 80.0), "{way:?}");
    }
}
