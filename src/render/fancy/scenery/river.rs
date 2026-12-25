//! A river of light on a sea: lanterns of paper that drift towards a black hole. Far out there, their
//! light leaves the water and rises into the gas around it.
//!
//! The water is in true perspective. What can be seen so many rows of pixels below the horizon is
//! `view` divided by that away, and what floats there is as much larger as it is further below.

use super::super::hole::Arm;
use super::layer::Layer;
use super::path::{Path, bow, steepness};
use super::space::{FORESHORTENED, Space, WARMTH};
use super::{SPREAD, Sun};
use crate::render::noise::noise;

/// How it runs through a window. Places are columns and rows of pixels.
pub struct River {
    pub size: (i32, i32),
    hole: Sun,
    /// The first row of the water, and how many rows there are.
    pub horizon: f32,
    pub deep: f32,
    /// The columns where its middle vanishes and where it comes from.
    ends: [f32; 2],
    view: f32,
    /// How far below the horizon it turns around.
    bend: f32,
    /// How far it is from the middle to each bank.
    pub half: f32,
    /// How far below the horizon its light leaves the water.
    lift: f32,
    /// The way of that light from there into the hole, and how much of it is behind it when it gets to
    /// the disc. What falls into that becomes an arm of it.
    path: Path,
    joint: f32,
    pub arm: Arm,
}

impl River {
    /// In a window of this size, whose water begins at the row `horizon`.
    pub fn new(size: (i32, i32), horizon: i32, hole: Sun, space: &Space) -> Self {
        const FORD: f32 = 0.22;
        let [width, height] = [size.0, size.1].map(|length| length as f32);
        let [ascent, radius] = [space.ascent, hole.radius].map(|length| length as f32);
        let horizon = horizon as f32;
        let deep = (height - horizon).max(1.0);
        let ends = [ascent - 2.1 * radius, 0.97 * width];
        let part = ((space.ford as f32 - ends[0]) / (ends[1] - ends[0])).clamp(0.1, 0.9);
        let more = ((space.lines / 10) as f32 / 20.0).min(1.0);
        let mut river = Self {
            size,
            hole,
            horizon,
            deep,
            ends,
            view: 0.48 * width,
            bend: FORD * deep * (1.0 / part - 1.0).cbrt(),
            half: 1.1 + 0.6 * more,
            lift: 0.0,
            path: Path::default(),
            joint: 0.0,
            arm: Arm::of(&hole),
        };
        river.lift = river.crossing(ascent, [0.06, 0.24].map(|part| part * deep));
        river.rise();
        river
    }

    /// Finds the way of its light into the hole. Gravity bends it towards that all the time, and where
    /// the light gets to the disc, it has the direction of the gas there.
    fn rise(&mut self) {
        const STEPS: usize = 40;
        const NEXT: f32 = 0.01;
        let part = |step: usize| step as f32 / STEPS as f32;
        let [start, next] = [1.0, 0.9].map(|part| {
            let down = part * self.lift;
            [self.middle(down), self.horizon + down]
        });
        let first = steepness(start, next);
        let ends = |arm: &Arm| [0.0, NEXT].map(|way| self.on_arm(arm, way, 1.0));
        // Half of the turn is before the middle of its way, and the other half is after that.
        let is_smooth = |arm: &Arm| {
            let [place, next] = ends(arm);
            let middle = steepness(start, place);
            steepness(place, next) - middle >= middle - first
        };
        let mut arms = (0..=STEPS).map(|step| self.arm.starting(part(step)));
        let arm = arms.find(is_smooth).unwrap_or(self.arm.starting(1.0));
        let [end, next] = ends(&arm);
        let bow = bow([start, end], [first, steepness(end, next)]);

        let mut path = Path::default();
        let radius = self.hole.radius as f32;
        for part in (0..STEPS).map(part) {
            let [place, next] = [part, part + NEXT].map(&bow);
            let (up, left) = steepness(place, next).sin_cos();
            let half = 0.12 * (0.3 + 0.7 * part) * radius;
            path.add(place, [-half * up, half * left]);
        }
        let rise = path.length();
        for part in (0..=STEPS).map(part) {
            let [middle, edge] = [1.0, 1.06 + 0.2 * part].map(|it| self.on_arm(&arm, part, it));
            path.add(middle, [0, 1].map(|axis| edge[axis] - middle[axis]));
        }
        self.joint = rise / path.length();
        (self.path, self.arm) = (path, arm);
    }

    /// How far below the horizon its middle passes a column, between these two places.
    fn crossing(&self, x: f32, [mut low, mut high]: [f32; 2]) -> f32 {
        for _ in 0..12 {
            let half = (low + high) / 2.0;
            if self.middle(half) < x {
                low = half;
            } else {
                high = half;
            }
        }
        low
    }

    /// The column of its middle so many rows below the horizon.
    fn middle(&self, down: f32) -> f32 {
        let down = down.max(0.02);
        let part = 1.0 / (1.0 + (self.bend / down).powi(3)) - 0.22 * (down / self.deep).powf(1.5);
        self.ends[0] + (self.ends[1] - self.ends[0]) * part
    }

    /// Where something can be seen that floats on it: its column, and how many rows below the horizon.
    /// `side` goes from -1 to 1, from one bank to the other.
    pub fn place(&self, away: f32, side: f32) -> [f32; 2] {
        // Its course on a map.
        let course = |away: f32| (self.middle(self.view / away) - self.ends[0]) * away / self.view;
        let (x, step) = (course(away), 0.03 * away);
        let across = course(away + step) - x;
        let half = side * self.half / across.hypot(step);
        let down = self.view / (away - half * across).max(0.5);
        [self.ends[0] + (x + half * step) * down, down]
    }

    /// Where something is on its way along an arm of the disc.
    fn on_arm(&self, arm: &Arm, way: f32, spread: f32) -> [f32; 2] {
        let [right, down] = arm.place(way, spread);
        let radius = self.hole.radius as f32;
        [
            self.hole.x as f32 + radius * right,
            self.hole.y as f32 + radius * down,
        ]
    }

    /// The image of a place on the way of its light, and how much of that can be seen there. Where it
    /// has just left the water, both are the same.
    fn image_of(&self, [x, y]: [f32; 2], part: f32) -> ([f32; 2], f32) {
        let rest = (1.0 - part / self.joint).max(0.0);
        let foot = (self.horizon + self.lift * rest * rest).max(y);
        let y = foot + (foot - y) / FORESHORTENED;
        let way = (y - self.horizon) / self.deep;
        ([x, y], (WARMTH[0] - WARMTH[1] * way).max(0.0))
    }

    /// The light that rises out of the water, and its image: first it has the colour of lanterns, and
    /// in the end the one of the gas.
    pub fn stream(&self, tick: i32) -> [Layer; 2] {
        // How many soft spots there are on a pixel of the way, and how many sparks.
        const DENSITY: [f32; 2] = [1.6, 0.9];
        // How much of the light of a spark can be seen in the waves, compared to the rest.
        const SMEARED: f32 = 0.55;
        let mut lights = [0, 1].map(|_| Layer::new(self.size));
        let size = (self.hole.radius as f32 / 13.0).sqrt();
        // On the arm, a thread of light turns into gas.
        let end = self.joint + 0.35 * (1.0 - self.joint);
        let [spots, sparks] = DENSITY.map(|density| (density * self.path.length()) as usize);
        for i in 0..spots {
            let part = (i as f32 + 0.5) / spots as f32;
            let wide = (0.78 + 0.7 * part) * size;
            let rest = ((end - part) / (end - 0.75 * self.joint)).clamp(0.0, 1.0);
            let strength = 0.22 * rest / wide;
            let gas = (1.5 * part).min(1.0);
            let place = self.path.at(part, 0.0);
            let (image, seen) = self.image_of(place, part);
            // Waves make it longer.
            let long = 1.0 + part;
            for (light, color) in lights.iter_mut().zip([1.0 - gas, gas]) {
                light.glow(place, color * strength, [wide; 2]);
                light.glow(image, color * seen * strength / long, [wide, wide * long]);
            }
        }
        for i in 0..sparks {
            let part = (0.5 + 0.618_034 * i as f32 + 0.003 * tick as f32).fract();
            let place = self.path.at(part, noise(31, i) + noise(32, i) - 1.0);
            let strength = (0.2 + 0.6 * noise(34, i).powf(1.5)) * (1.0 - 0.75 * part);
            let light = &mut lights[usize::from(noise(33, i) <= 1.5 * part)];
            let (image, seen) = self.image_of(place, part);
            for ([x, y], seen) in [(place, 1.0), (image, SMEARED * seen)] {
                light.add(x.floor() as i32, y.floor() as i32, seen * strength);
            }
        }
        lights
    }

    /// How far away lanterns begin, and how long their way is: they come from below the window, and
    /// leave the water when they are hardly to be seen.
    pub fn course(&self) -> [f32; 2] {
        let [near, far] = [1.3 * self.deep, 1.15 * self.lift].map(|down| self.view / down);
        [near, far - near]
    }

    /// The light on the water far away, where nobody can tell one lantern from the next.
    pub fn shine(&self, light: &mut Layer, calm: &Layer, clear: &Layer) {
        let (width, height) = self.size;
        for y in (self.horizon + self.lift) as i32..height {
            let down = y as f32 + 0.5 - self.horizon;
            let strength = 0.07 * (1.6 - 2.5 * down / self.deep).clamp(0.0, 1.0);
            let (middle, half) = (self.middle(down), 0.8 * (self.half * down.max(1.0) + 1.0));
            for x in 0..width {
                let away = (x as f32 + 0.5 - middle) / half;
                light.add(x, y, strength * (-away * away).exp());
            }
        }
        // A thread that is as wide as a pixel, in every column between these places.
        let ends = [self.lift, 0.24 * self.deep];
        let [start, end] = ends.map(|down| self.middle(down));
        let count = (end - start).max(1.0) as i32;
        for i in 0..count {
            let (part, x) = (i as f32 / count as f32, start + i as f32 + 0.5);
            let (y, rest) = (self.horizon + self.crossing(x, ends), 1.0 - part);
            let strength = 0.5 * rest.powf(1.5) * (1.0 - 0.75 * calm.at(x as i32, y as i32));
            light.glow([x, y], strength, [0.78 + 0.7 * part; 2]);
            light.glow([x, y + 1.6], 0.05 * rest, [1.84; 2]);
        }
        let far = [1.15 / 0.6 * self.lift, self.lift].map(|down| self.view / down);
        for i in 0..2 * width as usize / 5 {
            let [way, side] = SPREAD.map(|step| (0.5 + step * i as f32).fract());
            let [x, down] = self.place(far[0] + (far[1] - far[0]) * way, 2.0 * side - 1.0);
            let (x, y) = (x.floor() as i32, (self.horizon + down) as i32);
            light.add(x, y, (0.2 + 0.35 * noise(62, i)) * (1.0 - clear.at(x, y)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::path::distance;
    use super::*;
    use std::f32::consts::PI;

    const SIZE: (i32, i32) = (251, 126);

    fn river() -> River {
        let hole = Sun {
            x: 40,
            y: 56,
            radius: 13,
        };
        let space = Space {
            ford: 157,
            ..Space::new(SIZE.0, &hole)
        };
        River::new(SIZE, 80, hole, &space)
    }

    /// On their way, they get smaller and smaller, until their light leaves the water.
    #[test]
    fn it_leads_to_the_hole() {
        let river = river();
        let ways = [5.0, 8.0, 12.0, 18.0].map(|away| river.place(away, 0.0));
        assert!(
            ways.is_sorted_by(|a, b| a[0] > b[0] && a[1] > b[1]),
            "{ways:?}"
        );
        // It passes below the hole on its way to the left, goes around the left end of the disc, and
        // gets closer there.
        let ways = [0.0, river.joint, 1.0].map(|part| river.path.at(part, 0.0));
        let [start, joint, end] = ways;
        assert_eq!(start, [river.middle(river.lift), 80.0 + river.lift]);
        assert!(start[0] > 40.0 + 13.0 && joint[0] < 40.0 - 13.0, "{ways:?}");
        assert!(joint[1] > 56.0 && end[1] < 56.0, "{ways:?}");
        assert!(distance(end, [40.0, 56.0]) < 2.0 * 13.0, "{ways:?}");
        let left = (0..=100).map(|i| river.path.at(i as f32 / 100.0, 0.0)[0]);
        assert!((1.0..12.0).contains(&left.fold(f32::MAX, f32::min)));
    }

    /// From the water on, its light turns towards the hole all the time, and never at a corner.
    #[test]
    fn gravity_bends_its_way() {
        for (x, y, radius) in [
            (40, 56, 13),
            (15, 40, 13),
            (17, 34, 7),
            (20, 50, 16),
            (90, 45, 20),
        ] {
            let hole = Sun { x, y, radius };
            let river = River::new(SIZE, 80, hole, &Space::new(SIZE.0, &hole));
            let down = [1.04, 1.0].map(|part| part * river.lift);
            let water = down.map(|down| [river.middle(down), river.horizon + down]);
            let first = steepness(water[0], water[1]);
            // Beyond the left end of the disc, what one sees of that is bent as well.
            let count = (river.path.length() / 2.0) as usize;
            let parts = (0..=count).map(|step| step as f32 / count as f32);
            let parts: Vec<f32> = parts.collect();
            let mut before = first;
            for pair in parts.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(|part| river.path.at(part, 0.0));
                let way = steepness(from, to);
                let turn = (way - before + PI).rem_euclid(2.0 * PI) - PI;
                let turn = turn.to_degrees();
                let least = if pair[1] < river.joint { -0.5 } else { -9.0 };
                assert!(
                    (least..45.0).contains(&turn),
                    "{turn} at {from:?} with {hole:?}"
                );
                before = way;
            }
        }
    }

    /// It begins at the same place, and the window ends below it.
    #[test]
    fn its_light_has_an_image_in_the_water() {
        let river = river();
        for part in (0..=20).map(|i| i as f32 / 20.0) {
            let place = river.path.at(part, 0.0);
            let (image, rest) = river.image_of(place, part);
            assert!(image[1] >= place[1] && image[1] < 126.0 && rest < 1.0);
            assert!(part > 0.0 || image == place);
        }
    }
}
