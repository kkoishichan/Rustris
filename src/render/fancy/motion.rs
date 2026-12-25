//! When things move.
//!
//! Every effect is drawn from the time that has passed since something happened. So nothing ever waits
//! for an effect, and a frame that comes too late just skips a part of it.

use std::f32::consts::TAU;
use std::time::Duration;

/// How long each picture of a movement can be seen.
const STEP: Duration = Duration::from_millis(40);
/// The same for clouds, stars and waves.
const DRIFT_STEP: Duration = Duration::from_millis(200);
/// How many of those it takes until the water has moved in all rows of cells.
pub const WATER_STEPS: i32 = 4;

/// Knows what time it is, and finds out when the next frame has to look different.
pub struct Clock {
    pub now: Duration,
    /// How long clouds, stars and waves have been moving, unless they rest right now.
    drift: Duration,
    is_drifting: bool,
    lasts: Option<Duration>,
}

impl Clock {
    pub fn new(now: Duration, drift: Duration, is_drifting: bool) -> Self {
        Self {
            now,
            drift,
            is_drifting,
            lasts: None,
        }
    }

    /// How long the frame can be seen, if it does not stay as it is.
    pub fn lasts(&self) -> Option<Duration> {
        self.lasts
    }

    pub fn refresh_after(&mut self, time: Duration) {
        self.lasts = Some(self.lasts.map_or(time, |lasts| lasts.min(time)));
    }

    /// How many steps a movement has made since it started, unless it is over after `count` of them.
    pub fn step(&mut self, age: Duration, count: i32) -> Option<i32> {
        if age >= STEP * count as u32 {
            return None;
        }
        let step = (age.as_millis() / STEP.as_millis()) as i32;
        self.refresh_after(STEP * (step as u32 + 1) - age);
        Some(step)
    }

    /// How much of such a movement is done, from 0 to 1.
    pub fn progress(&mut self, age: Duration, count: i32) -> f32 {
        let step = self.step(age, count);
        step.map_or(1.0, |step| (step + 1) as f32 / (count + 1) as f32)
    }

    /// How many letters of a word there are to see yet that has been called out this long ago.
    pub fn letters(&mut self, age: Duration) -> usize {
        const LONGEST: i32 = 14;
        self.step(age, LONGEST)
            .map_or(usize::MAX, |step| step as usize + 1)
    }

    /// Goes up and down between 0.1 and 1 once per second.
    pub fn pulse(&mut self) -> f32 {
        let angle = self.tick(Duration::from_millis(100)) as f32 / 10.0 * TAU;
        0.55 - 0.45 * angle.cos()
    }

    /// Counts intervals of this length, for what never stops.
    pub fn tick(&mut self, interval: Duration) -> i32 {
        self.count(self.now, interval)
    }

    /// The same for clouds, stars and waves.
    pub fn drift(&mut self) -> i32 {
        if self.is_drifting {
            self.count(self.drift, DRIFT_STEP)
        } else {
            (self.drift.as_millis() / DRIFT_STEP.as_millis()) as i32
        }
    }

    fn count(&mut self, time: Duration, interval: Duration) -> i32 {
        let [time, length] = [time, interval].map(|time| time.as_millis() as u64);
        self.refresh_after(Duration::from_millis(length - time % length));
        (time / length) as i32
    }
}

/// Where waves are after so many steps, as an angle.
pub fn wave(steps: i32) -> f32 {
    0.7 * steps as f32
}

/// How many steps the waves in a row of pixels have made after so many of everything that drifts. They
/// are slow, and a row of cells only moves in one of a few steps, so a slow terminal can keep up.
pub fn wave_in_row(drift: i32, y: i32) -> i32 {
    (drift + y / 2 % WATER_STEPS).div_euclid(WATER_STEPS)
}

/// Something that stays the same for a while, and what it has been before.
pub struct Phase<T> {
    pub current: T,
    pub before: Option<T>,
    since: Duration,
}

impl<T> Phase<T> {
    pub fn new(current: T, now: Duration) -> Self {
        Self {
            current,
            before: None,
            since: now,
        }
    }

    /// Starts the next phase.
    pub fn change(&mut self, next: T, now: Duration) {
        self.before = Some(std::mem::replace(&mut self.current, next));
        self.since = now;
    }

    pub fn age(&self, now: Duration) -> Duration {
        now.saturating_sub(self.since)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_last_until_something_moves() {
        let ms = Duration::from_millis;
        let mut clock = Clock::new(ms(1050), ms(370), false);
        assert_eq!(clock.step(ms(90), 2), None);
        assert_eq!(clock.drift(), 1);
        assert_eq!(clock.lasts(), None);
        assert_eq!(clock.tick(ms(200)), 5);
        assert_eq!(clock.lasts(), Some(ms(150)));
        assert_eq!(clock.step(ms(90), 3), Some(2));
        assert_eq!(clock.lasts(), Some(ms(30)));
        assert_eq!(
            [ms(0), ms(80), ms(120)].map(|age| clock.progress(age, 3)),
            [0.25, 0.75, 1.0]
        );
        let mut clock = Clock::new(ms(1050), ms(370), true);
        assert_eq!((clock.drift(), clock.lasts()), (1, Some(ms(30))));
    }

    #[test]
    fn phases_have_an_age() {
        let ms = Duration::from_millis;
        let mut phase = Phase::new("dusk", ms(100));
        assert_eq!((phase.before, phase.age(ms(250))), (None, ms(150)));
        phase.change("dawn", ms(300));
        assert_eq!((phase.current, phase.before), ("dawn", Some("dusk")));
        assert_eq!(phase.age(ms(300)), Duration::ZERO);
    }
}
