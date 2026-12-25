//! The shape of the open sea: how close together waves are in perspective, and the long ones that roll
//! in from the horizon. Lengths are in pixels of a window of the usual height.

use super::super::View;
use crate::render::noise::{ease, smooth};

/// Waves in perspective.
pub struct Waves {
    /// How far it is from one to the next at the horizon, and how far below that it is twice as much.
    pub gap: f32,
    pub twice: f32,
}

const SWELL: Waves = Waves {
    gap: 2.2,
    twice: 10.0,
};
/// How many long waves come in every time that the water moves.
const SPEED: f32 = 0.05;
/// None of them bends or reaches further than so many waves.
const NEAR: f32 = 1.1;
/// They are so smooth that it is enough to look at one of so many columns.
pub const COARSE: usize = 2;

impl Waves {
    /// How many of them there are between the horizon and a place so far below it.
    pub fn count(&self, depth: f32) -> f32 {
        self.twice / self.gap * (1.0 + depth / self.twice).ln()
    }

    /// How far below the horizon so many of them end.
    fn depth(&self, count: f32) -> f32 {
        self.twice * ((count * self.gap / self.twice).exp() - 1.0)
    }
}

/// A long wave.
struct LongWave {
    /// Where it was in the beginning, counted in waves from the horizon. The next ones come from above.
    number: f32,
    /// How far it bends away from there, in waves, and how much of it there is, from 0 to 1, for one of
    /// `COARSE` columns.
    columns: Vec<[f32; 2]>,
}

/// All long waves that can be seen at some time.
pub struct Swell {
    /// How many of them have come in since the beginning.
    rolled: f32,
    waves: Vec<LongWave>,
}

/// What a row of pixels has of them.
pub struct Slice<'a> {
    /// Where it is, counted in waves like their numbers, and how much of a wave it is high.
    place: f32,
    high: f32,
    /// Close to the horizon, they are too far away to be seen.
    strength: f32,
    near: Vec<&'a LongWave>,
}

impl Swell {
    /// The row whose middle is so far below the horizon. `high` is how high it is.
    pub fn slice(&self, depth: f32, high: f32) -> Slice<'_> {
        let [top, place, end] =
            [-0.5, 0.0, 0.5].map(|way| SWELL.count(depth + way * high) - self.rolled);
        let is_near = |wave: &&LongWave| (place - wave.number).abs() < NEAR;
        Slice {
            place,
            high: end - top,
            strength: (depth / 9.0).min(1.0),
            near: self.waves.iter().filter(is_near).collect(),
        }
    }
}

impl Slice<'_> {
    /// How much light the long waves have in one of `COARSE` columns: up to 1 where they lean back
    /// towards the sky, and down to -1 where they lean over. In the row between both, there is none.
    pub fn light(&self, place: usize) -> f32 {
        let light = |wave: &&LongWave| {
            let [bend, high] = wave.columns[place];
            let below = self.place - wave.number - bend;
            let light = if below.abs() <= 0.5 * self.high {
                0.0
            } else if below < 0.0 {
                (1.0 + below / 0.45).max(0.0)
            } else {
                (below / 0.5 - 1.0).min(0.0)
            };
            light * high
        };
        let light: f32 = self.near.iter().map(light).sum();
        light.clamp(-1.0, 1.0) * self.strength
    }
}

impl View {
    /// All long waves that can be seen after the water has moved so often.
    pub(super) fn swell(&self, time: i32) -> Swell {
        let rolled = SPEED * time as f32;
        let deepest = (self.height - self.horizon) as f32 / self.unit;
        let first = (-NEAR - rolled).ceil() as i32;
        let last = (SWELL.count(deepest) + NEAR - rolled) as i32;
        let depth = |number: i32| SWELL.depth((number as f32 + rolled).max(0.0));
        let waves = (first..=last).map(|number| self.long_wave(number, depth(number)));
        Swell {
            rolled,
            waves: waves.collect(),
        }
    }

    /// Each of them has a shape of its own, which gets wider as it comes closer.
    fn long_wave(&self, number: i32, depth: f32) -> LongWave {
        let seed = 535 + number.rem_euclid(64) as u32;
        let size = 1.0 + depth / 20.0;
        let column = |x: i32| {
            // Any other part of the noise would do as well.
            let right = 600.0 + (x - self.width / 2) as f32 / self.unit / size;
            let high = (smooth(seed + 128, right / 24.0) - 0.3) / 0.35;
            if high <= 0.0 {
                // The sea is calm there.
                return [0.0; 2];
            }
            let bend = 0.75 * (smooth(seed, right / 30.0) - 0.5)
                + 0.3 * (smooth(seed + 64, right / 10.0) - 0.5);
            [bend, ease(high.min(1.0))]
        };
        LongWave {
            number: number as f32,
            columns: (0..self.width).step_by(COARSE).map(column).collect(),
        }
    }
}
