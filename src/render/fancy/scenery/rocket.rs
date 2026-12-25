//! A rocket on the other bank of a frozen river. The more points somebody has, the larger it is, and
//! when the game is over, it takes off.

use super::super::color::Rgb;
use super::layer::Layer;
use super::winter::{WARM, haze, warmth};
use super::{CALM, Place, Star, Sun, View};
use crate::render::noise::smooth;

/// So many points are enough for each of the rockets, as on the console.
const POINTS: [u32; 4] = [30_000, 50_000, 70_000, 100_000];
/// How high they are, as a part of the sky.
const HEIGHTS: [f32; 4] = [0.12, 0.16, 0.2, 0.21];
/// How far they reach to each side, as a part of their height.
const WIDEST: f32 = 0.28;
const WHITE: Rgb = Rgb::hex(0xe8ecf4);
const GREY: Rgb = Rgb::hex(0x8a93a8);
const RUST: Rgb = Rgb::hex(0xb4653a);
/// Their parts: how far each of them is from the middle, where it begins and where it ends, and half of
/// its width there. They are as high as 1.
const ROCKETS: [&[([f32; 5], Rgb)]; 4] = [
    &[
        ([0.0, 0.0, 0.22, 0.24, 0.1], GREY),
        ([0.0, 0.0, 0.76, 0.11, 0.11], WHITE),
        ([0.0, 0.76, 1.0, 0.11, 0.0], RUST),
    ],
    &[
        ([0.0, 0.0, 0.46, 0.24, 0.1], GREY),
        ([0.0, 0.0, 0.74, 0.09, 0.09], WHITE),
        ([0.0, 0.74, 0.88, 0.1, 0.09], RUST),
        ([0.0, 0.88, 1.0, 0.09, 0.0], WHITE),
    ],
    &[
        ([0.0, 0.0, 0.38, 0.22, 0.16], WHITE),
        ([0.0, 0.38, 0.44, 0.13, 0.13], GREY),
        ([0.0, 0.44, 0.68, 0.14, 0.11], WHITE),
        ([0.0, 0.68, 0.84, 0.08, 0.08], RUST),
        ([0.0, 0.84, 1.0, 0.08, 0.0], WHITE),
    ],
    // This one has a shuttle in front of its tank.
    &[
        ([0.0, 0.0, 0.86, 0.15, 0.15], RUST),
        ([0.0, 0.86, 1.0, 0.15, 0.02], RUST),
        ([-0.22, 0.0, 0.8, 0.055, 0.03], WHITE),
        ([0.22, 0.0, 0.8, 0.055, 0.03], WHITE),
        ([0.0, 0.04, 0.42, WIDEST, 0.08], GREY),
        ([0.0, 0.04, 0.6, 0.1, 0.07], WHITE),
    ],
];
const FIRE: [Rgb; 3] = [Rgb::hex(0xfffbe8), Rgb::hex(0xffdf8a), Rgb::hex(0xffa648)];

/// Steps until it leaves the ground, until nothing of it is in the window any more, and until its smoke
/// does not change any more.
const IGNITION: f32 = 30.0;
const CLIMB: f32 = 190.0;
pub const FLIGHT_STEPS: i32 = 900;

/// Which one there is, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rocket {
    /// The column of its middle.
    x: i32,
    /// Which of them it is, if there are enough points for any.
    stage: Option<usize>,
    /// How many steps ago it has been launched, unless it stands on the ground.
    pub flight: Option<i32>,
    /// How much of it gets lost in the haze, from 0 to 1.
    haze: f32,
}

impl Rocket {
    /// The moon is behind it, but not right behind it.
    pub fn new(moon: &Sun) -> Self {
        Self {
            x: moon.x + (0.12 * moon.x as f32).round() as i32,
            stage: None,
            flight: None,
            haze: 0.0,
        }
    }

    /// With more points, it is larger.
    pub fn build(&mut self, points: u32) {
        let count = POINTS.iter().filter(|least| points >= **least).count();
        self.stage = count.checked_sub(1);
    }

    pub fn is_ready(&self) -> bool {
        self.stage.is_some()
    }

    /// Behind words, it has to be calm.
    pub fn behind(self, horizon: i32, words: &[Place]) -> Self {
        let size = HEIGHTS[self.stage.unwrap_or(0)] * horizon as f32;
        let ends = [-WIDEST, WIDEST].map(|part| self.x as f32 + part * size);
        let shape = (horizon - size as i32..horizon).map(|y| (y, ends));
        Self {
            haze: haze(shape, words),
            ..self
        }
    }
}

/// One of them on its way.
struct Flight {
    /// For how many steps its fire has been burning.
    age: f32,
    /// Where it has started, and how high it is itself.
    x: i32,
    base: i32,
    size: f32,
}

impl Flight {
    /// How far it has to go until its fire has left the window as well.
    fn way(&self) -> f32 {
        self.base as f32 + 1.1 * self.size
    }

    /// The row in which its foot is.
    fn foot(&self) -> f32 {
        let part = ((self.age - IGNITION) / CLIMB).max(0.0);
        self.base as f32 - self.way() * part * part
    }

    /// For how many steps there has been smoke in a row.
    fn age_at(&self, y: i32) -> f32 {
        let part = (self.base - y).max(0) as f32 / self.way();
        let start = IGNITION + CLIMB * part.sqrt();
        // On the ground, there is smoke from the first moment on.
        let start = if y >= self.base { 0.0 } else { start };
        self.age - start
    }
}

impl View {
    /// Where it stands, and what else there is.
    pub(super) fn launch_pad(&mut self, rocket: &Rocket, snow: Rgb) -> Star {
        let Rocket { x, stage, haze, .. } = *rocket;
        let base = self.horizon - (2.4 * self.unit).round() as i32;
        let size = HEIGHTS[stage.unwrap_or(0)] * self.horizon as f32;
        let mast = x + (0.34 * size).ceil() as i32 + 1;
        let top = base - (1.12 * size).round() as i32;
        let steel = self.look.night.mix(GREY, 0.4);
        self.picture.paint((mast, top), (1, base - top + 2), steel);
        if let Some(parts) = stage.map(|stage| ROCKETS[stage]) {
            for up in [0.35, 0.75] {
                let y = base - (up * size) as i32;
                self.picture.paint((x, y), (mast - x, 1), steel);
            }
            if let Some(steps) = rocket.flight {
                let flight = Flight {
                    age: steps as f32,
                    x,
                    base,
                    size,
                };
                self.smoke(&flight, snow);
                self.fire(&flight);
                self.rocket(parts, (x, flight.foot().round() as i32), size, haze);
            } else {
                let mut lamps = Layer::new((self.width, self.horizon));
                let middle = x as f32 + 0.5;
                lamps.glow(
                    [middle, base as f32],
                    0.3 * (1.0 - haze),
                    [0.9 * size, 0.3 * size],
                );
                self.light_up(&lamps, WARM, warmth);
                self.rocket(parts, (x, base), size, haze);
            }
        }
        Star {
            x: mast,
            y: top - 1,
            height: 1,
            color: Rgb::hex(0xff5a45),
            brightness: 0.75,
            calm: CALM[1],
        }
    }

    /// Light falls on its foot: at first from lamps on the ground, and then from its own fire.
    fn rocket(&mut self, parts: &[([f32; 5], Rgb)], (x, foot): (i32, i32), size: f32, haze: f32) {
        let night = self.look.night;
        for &([aside, from, to, wide, narrow], color) in parts {
            let [low, high] = [from, to].map(|part| (part * size).round() as i32);
            for row in low..high {
                let up = (row - low) as f32 / (high - low) as f32;
                let half = ((wide + (narrow - wide) * up) * size).max(0.3);
                let middle = aside * size;
                let [left, right] = [-half, half].map(|side| (middle + side).round() as i32);
                let light = (1.0 - haze) * (0.3 + 0.62 * (1.0 - row as f32 / size).powf(1.3));
                for right in left..=right {
                    // It is round, and there is a bit more light on its left.
                    let across = (right as f32 - middle) / (half + 0.5);
                    let light = light * (1.0 - 0.4 * (across - 0.1).max(0.0));
                    let tone = night.mix(color.mix(WARM, 0.35 * light), light);
                    self.picture.dot(x + right, foot - 1 - row, tone);
                }
            }
        }
    }

    /// The smoke that it leaves behind gets wider and thinner, and the winds up there take it to all
    /// sides.
    fn smoke(&mut self, flight: &Flight, snow: Rgb) {
        let Flight { x, size, .. } = *flight;
        let foot = flight.foot();
        let night = self.look.night;
        for y in (foot as i32).max(0)..self.horizon {
            let age = flight.age_at(y) / 25.0;
            if age < 0.0 {
                continue;
            }
            // On the ground, it has nowhere to go but to the sides.
            let up = (flight.base - y).max(0) as f32 / size;
            let cloud = 1.3 * (1.0 - (-0.8 * age).exp()) * (-(6.0 * up).powi(2)).exp();
            let puff = smooth(46, 1.7 * up + 0.1);
            let half = size * (0.09 + 0.05 * age.sqrt() + cloud) * (0.7 + 0.6 * puff);
            // Far up, there is more wind, and it comes from somewhere else.
            let wind = 0.5 * (1.4 * up).sin() + 0.35 * (2.9 * up + 1.0).sin() - 0.3 * up;
            let middle = 0.03 * size * age * wind * (0.6 * up).min(1.0);
            let density =
                (0.12 + 0.75 * (-0.17 * age).exp()) * (0.55 + 0.45 * smooth(45, 1.1 * up));
            let warm = 0.8 * (-0.6 * (y as f32 - foot) / size).exp();
            let color = night.mix(snow, 0.42).mix(WARM, warm);
            let [left, right] = [middle - half, middle + half].map(|side| side.round() as i32);
            for right in left..=right {
                let across = (right as f32 - middle) / (half + 0.5);
                let part = density * (1.0 - across * across).max(0.0);
                self.picture.blend(x + right, y, color, part);
            }
        }
    }

    fn fire(&mut self, flight: &Flight) {
        let Flight { x, size, age, .. } = *flight;
        let foot = flight.foot();
        if foot < -size {
            return;
        }
        // It takes a moment until it has its full strength, and it flickers.
        let strength = (age / IGNITION).min(1.0);
        let long = size * strength * (0.95 + 0.1 * (age as i32 / 3 % 3) as f32);
        let mut light = Layer::new((self.width, self.horizon));
        let heart = [x as f32 + 0.5, foot + 0.25 * long];
        light.glow(heart, 0.34 * strength, [0.75 * size; 2]);
        light.glow(heart, 0.3 * strength, [0.32 * size, 0.6 * size]);
        self.light_up(&light, WARM, warmth);
        for row in 0..long as i32 {
            let part = row as f32 / long;
            let half = (0.1 * size * (1.0 - part)).round() as i32;
            let tone = FIRE[((3.0 * part) as usize).min(2)];
            self.picture
                .paint((x - half, foot as i32 + row), (2 * half + 1, 1), tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rocket(points: u32) -> Rocket {
        let mut rocket = Rocket::new(&Sun::new(40, 80, 11, 1.0));
        rocket.build(points);
        rocket
    }

    #[test]
    fn larger_rockets_need_more_points() {
        let stages = [29_999, 30_000, 49_999, 50_000, 70_000, 100_000, 120_000];
        let stages = stages.map(|points| rocket(points).stage);
        let expected = [None, Some(0), Some(0), Some(1), Some(2), Some(3), Some(3)];
        assert_eq!(stages, expected);
        assert!(HEIGHTS.is_sorted());
    }

    /// Nothing but smoke is left in the end.
    #[test]
    fn a_rocket_leaves_the_window() {
        let flight = |age: i32| Flight {
            age: age as f32,
            x: 40,
            base: 80,
            size: 17.0,
        };
        assert_eq!(flight(0).foot(), 80.0);
        assert_eq!(flight(IGNITION as i32).foot(), 80.0);
        let feet: Vec<f32> = (0..=FLIGHT_STEPS).map(|age| flight(age).foot()).collect();
        assert!(feet.is_sorted_by(|before, after| before >= after));
        assert!(flight((IGNITION + CLIMB) as i32).foot() < -17.0);
        // Smoke begins where the rocket is, and is older the lower it is.
        let flight = flight(120);
        assert!(flight.age_at(flight.foot() as i32 - 3) < 0.0);
        assert!(flight.age_at(79) > flight.age_at(60));
    }

    #[test]
    fn a_rocket_gets_lost_behind_words() {
        let rocket = rocket(100_000);
        assert_eq!(rocket.behind(80, &[((60, 0), (30, 80))]).haze, 0.0);
        assert!(rocket.behind(80, &[((30, 60), (30, 8))]).haze > 0.5);
    }
}
