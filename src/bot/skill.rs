//! How well a bot plays. Everything that depends on the level is in here.

use std::time::Duration;

use super::paths::Reach;
use super::taste::Taste;
use crate::game::{Handling, Settings};

/// How many pieces per second nobody gets past.
const TOP_PACE: f32 = 5.0;
/// How many seconds of a piece nobody can speed up. With the default rules, lines flash before they are
/// gone, and new pieces take a moment to come.
const WAITING: f32 = 0.19;
/// A look at a new piece takes as long as so many keys. The first key comes right after it.
const LOOK: f32 = 2.8;
/// How many keys most pieces take after that.
const MORE_KEYS: f32 = 3.7;
/// Keeping more ideas in mind only takes longer.
const MOST_IDEAS: f32 = 16.0;
/// There are hardly ever more pieces in sight.
const FARTHEST: f32 = 6.0;
/// More keys than this on the ground lead to hardly any new places, but there are a lot of ways to
/// press them.
const MOST_SLIDES: f32 = 3.0;

/// What makes one bot better than another.
#[derive(Clone, Copy, Debug)]
pub struct Skill {
    /// How long it looks at a new piece.
    pub think: Duration,
    /// How long it takes from one key to the next.
    pub key: Duration,
    /// How many ways to go on it keeps in mind, and how many pieces it thinks ahead. Both are averages.
    /// With whole numbers, some levels would be much better than the one before and others hardly at
    /// all.
    pub width: f32,
    pub depth: f32,
    /// How often it does not look closely.
    pub slips: f32,
    /// How many keys it dares to press once a piece is on the ground.
    pub slides: u32,
    pub taste: Taste,
}

impl Skill {
    /// Every level is a small step from the one before, and there is always a next one.
    pub fn of(level: u32) -> Self {
        let steps = level.saturating_sub(1) as f32;
        let key = (1.0 / pace(steps) - WAITING) / (LOOK + MORE_KEYS);
        Self {
            think: Duration::from_secs_f32(LOOK * key),
            key: Duration::from_secs_f32(key),
            width: (1.0 + 0.7 * steps).min(MOST_IDEAS),
            depth: (1.0 + 0.25 * steps).min(FARTHEST),
            slips: 0.42 / (1.0 + 0.12 * steps).powi(2),
            slides: steps.min(MOST_SLIDES) as u32,
            // Stacking comes first. T-spins are for those who can do that.
            taste: Taste::BEGINNER
                .towards(&Taste::STACKER, steps / 4.0)
                .towards(&Taste::EXPERT, (steps - 4.0) / 6.0),
        }
    }

    /// Soft drop is fast enough for what comes after it, but slow enough to be seen.
    pub fn handling(&self) -> Handling {
        Handling {
            drop_step_ms: (self.key.as_millis() as u32 / 6).min(33),
            ..Handling::default()
        }
    }

    /// What it can do with a piece under these rules.
    pub fn reach(&self, rules: &Settings) -> Reach {
        // Some keys take longer than others.
        let key = self.key.mul_f32(1.3);
        let in_time = rules.lock_delay_ms.map_or(u32::MAX, |delay| {
            Duration::from_millis(delay.into()).div_duration_f32(key) as u32
        });
        // If the first key is in time, the others get more of it, as often as the rules allow that.
        let resets = rules.move_reset.unwrap_or(u32::MAX);
        let keys_on_ground = match in_time {
            0 => 0,
            keys => keys.saturating_add(resets),
        };
        Reach {
            has_kicks: rules.srs_enabled,
            keys_on_ground: keys_on_ground.min(self.slides),
        }
    }
}

/// How many pieces a bot places in a second, if it is so many steps above the first level. This grows
/// evenly, until it gets close to what is possible.
fn pace(steps: f32) -> f32 {
    let pace = 0.325 + 0.173 * steps;
    TOP_PACE / (1.0 + (TOP_PACE / pace).powi(6)).powf(1.0 / 6.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_is_better_than_the_one_before() {
        for level in 1..60 {
            let [this, next] = [level, level + 1].map(Skill::of);
            assert!(next.key < this.key);
            assert!(next.slips < this.slips);
            assert!(next.width > this.width || this.width == MOST_IDEAS);
            assert!(next.depth > this.depth || this.depth == FARTHEST);
        }
        assert!(Skill::of(u32::MAX).key > Duration::ZERO);
    }

    /// It takes about 50 ms from one key to the next.
    #[test]
    fn it_does_not_dare_more_than_there_is_time_for() {
        for (lock_delay_ms, move_reset, keys) in [
            (Some(0), None, 0),
            (Some(50), None, 0),
            (Some(100), Some(0), 1),
            (Some(100), Some(1), 2),
            (Some(100), None, 3),
            (Some(500), Some(0), 3),
            (None, Some(0), 3),
        ] {
            let rules = Settings {
                lock_delay_ms,
                move_reset,
                ..Settings::default()
            };
            assert_eq!(Skill::of(10).reach(&rules).keys_on_ground, keys);
        }
    }
}
