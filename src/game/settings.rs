use std::ops::RangeInclusive;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::GameMode;
use super::piece::MAX_NEXT_COUNT;

const LEVEL: RangeInclusive<u32> = 1..=20;
const MARATHON_GOAL: RangeInclusive<u32> = 10..=300;
const SPRINT_GOAL: RangeInclusive<u32> = 10..=100;
const ULTRA_TIME: RangeInclusive<u32> = 30..=300;
const LOCK_DELAY_MS: RangeInclusive<u32> = 0..=3000;
const MOVE_RESET: RangeInclusive<u32> = 0..=30;
const CLEAR_DELAY_MS: RangeInclusive<u32> = 0..=1000;
const ENTRY_DELAY_MS: RangeInclusive<u32> = 0..=500;
const SLIDE_DELAY_MS: RangeInclusive<u32> = 17..=333;
const REPEAT_INTERVAL_MS: RangeInclusive<u32> = 0..=167;

/// The rules of a game, and how it is controlled.
///
/// The host of a versus match sends the rules as JSON, so the field names are part of the network
/// protocol. Its version 1 does not know the fields that are skipped. Matches use the default entry
/// delay, and each player's own `handling`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub level: u32,
    pub marathon_goal: u32,
    pub sprint_goal: u32,
    pub ultra_time: u32,
    pub level_cap: Option<u32>,
    pub ghost: bool,
    /// How long full lines flash before they go. The protocol only knows whether they do.
    #[serde(rename = "line_clear_anim", with = "on_or_off")]
    pub clear_delay_ms: u32,
    pub next_count: usize,
    pub bag_randomizer: bool,
    pub srs_enabled: bool,
    pub hold_enabled: bool,
    /// How long a piece rests on the ground before it locks. `None` leaves that to hard drops.
    pub lock_delay_ms: Option<u32>,
    /// How many moves and turns restart the lock delay.
    pub move_reset: Option<u32>,
    /// How long it takes for the next piece to appear.
    #[serde(skip, default = "default_entry_delay_ms")]
    pub entry_delay_ms: u32,
    #[serde(skip)]
    pub handling: Handling,
}

/// What held keys do. That is up to each player, even in a match.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handling {
    /// How long left or right is held before the piece starts to slide (delayed auto shift).
    pub slide_delay_ms: u32,
    /// Time per column of a sliding piece (auto repeat rate). Without any, it is at the wall at once.
    pub slide_step_ms: u32,
    /// Time per row of a soft drop. Without any, the piece is on the ground at once.
    pub drop_step_ms: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            level: 1,
            marathon_goal: 150,
            sprint_goal: 40,
            ultra_time: 120,
            level_cap: Some(15),
            ghost: true,
            clear_delay_ms: 300,
            next_count: MAX_NEXT_COUNT,
            bag_randomizer: true,
            srs_enabled: true,
            hold_enabled: true,
            lock_delay_ms: Some(500),
            move_reset: Some(15),
            entry_delay_ms: default_entry_delay_ms(),
            handling: Handling::default(),
        }
    }
}

fn default_entry_delay_ms() -> u32 {
    100
}

impl Default for Handling {
    fn default() -> Self {
        Self {
            slide_delay_ms: 167,
            slide_step_ms: 33,
            drop_step_ms: 33,
        }
    }
}

/// Reduces the line clear delay to whether there is one.
mod on_or_off {
    use super::*;

    pub fn serialize<S: Serializer>(delay_ms: &u32, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*delay_ms > 0)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
        let is_on = bool::deserialize(deserializer)?;
        Ok(if is_on {
            Settings::default().clear_delay_ms
        } else {
            0
        })
    }
}

impl Settings {
    /// Forces every value into the range the settings menu offers.
    pub fn clamped(self) -> Self {
        let clamp =
            |value: u32, range: RangeInclusive<u32>| value.clamp(*range.start(), *range.end());
        let handling = self.handling;
        Self {
            level: clamp(self.level, LEVEL),
            marathon_goal: clamp(self.marathon_goal, MARATHON_GOAL),
            sprint_goal: clamp(self.sprint_goal, SPRINT_GOAL),
            ultra_time: clamp(self.ultra_time, ULTRA_TIME),
            level_cap: self.level_cap.map(|cap| clamp(cap, LEVEL)),
            clear_delay_ms: clamp(self.clear_delay_ms, CLEAR_DELAY_MS),
            next_count: self.next_count.min(MAX_NEXT_COUNT),
            lock_delay_ms: self.lock_delay_ms.map(|delay| clamp(delay, LOCK_DELAY_MS)),
            move_reset: self.move_reset.map(|resets| clamp(resets, MOVE_RESET)),
            entry_delay_ms: clamp(self.entry_delay_ms, ENTRY_DELAY_MS),
            handling: Handling {
                slide_delay_ms: clamp(handling.slide_delay_ms, SLIDE_DELAY_MS),
                slide_step_ms: clamp(handling.slide_step_ms, REPEAT_INTERVAL_MS),
                drop_step_ms: clamp(handling.drop_step_ms, REPEAT_INTERVAL_MS),
            },
            ..self
        }
    }

    /// Sets everything back to its default except for what `Setting::for_mode` lists.
    pub fn restore_details(&mut self) {
        *self = Self {
            level: self.level,
            marathon_goal: self.marathon_goal,
            sprint_goal: self.sprint_goal,
            ultra_time: self.ultra_time,
            level_cap: self.level_cap,
            next_count: self.next_count,
            ghost: self.ghost,
            hold_enabled: self.hold_enabled,
            ..Self::default()
        };
    }
}

/// One adjustable line of the settings menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Level,
    MarathonGoal,
    SprintGoal,
    UltraTime,
    LevelCap,
    NextCount,
    Ghost,
    Hold,
    LockDelay,
    MoveReset,
    ClearDelay,
    EntryDelay,
    Bag,
    Srs,
    SlideDelay,
    SlideStep,
    DropStep,
}

impl Setting {
    /// The finer points of the rules, in menu order.
    pub const RULES: &[Self] = &[
        Self::LockDelay,
        Self::MoveReset,
        Self::ClearDelay,
        Self::EntryDelay,
        Self::Bag,
        Self::Srs,
    ];
    /// What makes up `Handling`, in menu order.
    pub const HANDLING: &[Self] = &[Self::SlideDelay, Self::SlideStep, Self::DropStep];

    /// The settings that everybody should come across in `mode`, in menu order. The rules of a match
    /// are not up for choice.
    pub fn for_mode(mode: GameMode) -> &'static [Self] {
        use Setting::*;
        match mode {
            GameMode::Marathon => &[Level, MarathonGoal, LevelCap, NextCount, Ghost, Hold],
            GameMode::Endless => &[Level, LevelCap, NextCount, Ghost, Hold],
            GameMode::Sprint => &[SprintGoal, NextCount, Ghost, Hold],
            GameMode::Ultra => &[UltraTime, NextCount, Ghost, Hold],
            GameMode::Versus => &[],
        }
    }

    /// Whether the value is just on or off.
    pub fn is_switch(self) -> bool {
        matches!(self, Self::Ghost | Self::Hold | Self::Bag | Self::Srs)
    }

    /// Changes the value by one step up or down. Switches flip either way.
    pub fn adjust(self, settings: &mut Settings, up: bool) {
        let handling = &mut settings.handling;
        match self {
            Self::Level => step(&mut settings.level, up, 1, LEVEL),
            Self::MarathonGoal => step(&mut settings.marathon_goal, up, 10, MARATHON_GOAL),
            Self::SprintGoal => step(&mut settings.sprint_goal, up, 10, SPRINT_GOAL),
            Self::UltraTime => step(&mut settings.ultra_time, up, 10, ULTRA_TIME),
            Self::LevelCap => step_or_unlimited(&mut settings.level_cap, up, 1, LEVEL),
            Self::NextCount => {
                let count = settings.next_count;
                settings.next_count = if up {
                    (count + 1).min(MAX_NEXT_COUNT)
                } else {
                    count.saturating_sub(1)
                };
            }
            Self::Ghost => settings.ghost = !settings.ghost,
            Self::Hold => settings.hold_enabled = !settings.hold_enabled,
            // Large values need not be chosen as precisely, and "unlimited" is closer that way.
            Self::LockDelay => {
                let delay = &mut settings.lock_delay_ms;
                let size = if goes_beyond(1000, *delay, up) {
                    500
                } else {
                    100
                };
                step_or_unlimited(delay, up, size, LOCK_DELAY_MS);
            }
            Self::MoveReset => {
                let resets = &mut settings.move_reset;
                let size = if goes_beyond(15, *resets, up) { 5 } else { 1 };
                step_or_unlimited(resets, up, size, MOVE_RESET);
            }
            Self::ClearDelay => step(&mut settings.clear_delay_ms, up, 100, CLEAR_DELAY_MS),
            Self::EntryDelay => step(&mut settings.entry_delay_ms, up, 50, ENTRY_DELAY_MS),
            Self::Bag => settings.bag_randomizer = !settings.bag_randomizer,
            Self::Srs => settings.srs_enabled = !settings.srs_enabled,
            Self::SlideDelay => step_frame(&mut handling.slide_delay_ms, up, SLIDE_DELAY_MS),
            Self::SlideStep => step_frame(&mut handling.slide_step_ms, up, REPEAT_INTERVAL_MS),
            Self::DropStep => step_frame(&mut handling.drop_step_ms, up, REPEAT_INTERVAL_MS),
        }
    }
}

fn step(value: &mut u32, up: bool, size: u32, range: RangeInclusive<u32>) {
    let moved = if up {
        value.saturating_add(size)
    } else {
        value.saturating_sub(size)
    };
    *value = moved.clamp(*range.start(), *range.end());
}

/// Like `step`, by a frame of 1/60 s, which is what players count in: 0, 17, 33, 50, 67 and so on.
fn step_frame(ms: &mut u32, up: bool, range: RangeInclusive<u32>) {
    let mut frame = (*ms * 60 + 500) / 1000;
    step(&mut frame, up, 1, 0..=u32::MAX);
    *ms = ((frame * 1000 + 30) / 60).clamp(*range.start(), *range.end());
}

/// Like `step`, with "unlimited" as one more position above the maximum.
fn step_or_unlimited(value: &mut Option<u32>, up: bool, size: u32, range: RangeInclusive<u32>) {
    *value = match *value {
        Some(n) if up && n >= *range.end() => None,
        Some(mut n) => {
            step(&mut n, up, size, range);
            Some(n)
        }
        None if up => None,
        None => Some(*range.end()),
    };
}

/// Whether the step up or down from `value` is one above `limit`.
fn goes_beyond(limit: u32, value: Option<u32>, up: bool) -> bool {
    value.is_some_and(|n| n > limit || (up && n == limit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::all_settings;

    fn basic_settings() -> impl Iterator<Item = Setting> {
        GameMode::ALL
            .into_iter()
            .flat_map(Setting::for_mode)
            .copied()
    }

    fn details() -> impl Iterator<Item = Setting> {
        Setting::RULES.iter().chain(Setting::HANDLING).copied()
    }

    /// All values from the lowest to the highest, as the menu goes through them.
    fn ascent(setting: Setting) -> Vec<Settings> {
        let mut settings = Settings::default();
        for _ in 0..100 {
            setting.adjust(&mut settings, false);
        }
        let mut seen = vec![settings];
        loop {
            setting.adjust(&mut settings, true);
            if seen.last() == Some(&settings) {
                return seen;
            }
            seen.push(settings);
            // As would happen to a switch that `is_switch` does not know.
            assert!(seen.len() <= 100, "{setting:?} has no highest value");
        }
    }

    #[test]
    fn the_menu_goes_up_and_down_in_the_same_steps() {
        for setting in all_settings().filter(|setting| !setting.is_switch()) {
            let seen = ascent(setting);
            assert!(seen.contains(&Settings::default()), "{setting:?}");
            let mut settings = *seen.last().unwrap();
            for expected in seen.into_iter().rev() {
                assert_eq!(settings, expected, "{setting:?}");
                assert_eq!(settings, settings.clamped(), "{setting:?}");
                setting.adjust(&mut settings, false);
            }
        }
    }

    #[test]
    fn switches_flip_either_way() {
        for setting in all_settings().filter(|setting| setting.is_switch()) {
            for up in [true, false] {
                let mut settings = Settings::default();
                setting.adjust(&mut settings, up);
                assert_ne!(settings, Settings::default(), "{setting:?}");
                setting.adjust(&mut settings, up);
                assert_eq!(settings, Settings::default(), "{setting:?}");
            }
        }
    }

    #[test]
    fn unlimited_comes_after_the_maximum() {
        let resets = ascent(Setting::MoveReset).into_iter();
        let mut expected: Vec<_> = (0..=15).chain([20, 25, 30]).map(Some).collect();
        expected.push(None);
        assert_eq!(resets.map(|s| s.move_reset).collect::<Vec<_>>(), expected);

        let delays = ascent(Setting::LockDelay).into_iter();
        let long = [1500, 2000, 2500, 3000];
        let mut expected: Vec<_> = (0..=10).map(|n| n * 100).chain(long).map(Some).collect();
        expected.push(None);
        assert_eq!(
            delays.map(|s| s.lock_delay_ms).collect::<Vec<_>>(),
            expected
        );
    }

    #[test]
    fn held_keys_are_set_in_frames() {
        let steps = ascent(Setting::SlideStep).into_iter();
        assert_eq!(
            steps.map(|s| s.handling.slide_step_ms).collect::<Vec<_>>(),
            [0, 17, 33, 50, 67, 83, 100, 117, 133, 150, 167]
        );
        let delays = ascent(Setting::SlideDelay);
        let delays: Vec<_> = delays.iter().map(|s| s.handling.slide_delay_ms).collect();
        assert_eq!((delays.len(), delays[0], delays[19]), (20, 17, 333));
    }

    #[test]
    fn restoring_the_details_leaves_everything_else_alone() {
        for setting in basic_settings() {
            let mut basic = Settings::default();
            setting.adjust(&mut basic, false);
            setting.adjust(&mut basic, false);
            setting.adjust(&mut basic, true);
            let mut settings = basic;
            for detail in details() {
                let before = settings;
                detail.adjust(&mut settings, true);
                assert_ne!(settings, before, "{detail:?}");
            }
            settings.restore_details();
            assert_eq!(settings, basic, "{setting:?}");
        }
    }

    #[test]
    fn wild_values_are_forced_into_range() {
        let wild = |n: u32| Settings {
            level: n,
            marathon_goal: n,
            sprint_goal: n,
            ultra_time: n,
            level_cap: Some(n),
            clear_delay_ms: n,
            next_count: n as usize,
            lock_delay_ms: Some(n),
            move_reset: Some(n),
            entry_delay_ms: n,
            handling: Handling {
                slide_delay_ms: n,
                slide_step_ms: n,
                drop_step_ms: n,
            },
            ..Settings::default()
        };
        let low = Settings {
            level: 1,
            marathon_goal: 10,
            sprint_goal: 10,
            ultra_time: 30,
            level_cap: Some(1),
            handling: Handling {
                slide_delay_ms: 17,
                ..wild(0).handling
            },
            ..wild(0)
        };
        assert_eq!(wild(0).clamped(), low);
        let high = Settings {
            level: 20,
            marathon_goal: 300,
            sprint_goal: 100,
            ultra_time: 300,
            level_cap: Some(20),
            clear_delay_ms: 1000,
            next_count: 6,
            lock_delay_ms: Some(3000),
            move_reset: Some(30),
            entry_delay_ms: 500,
            handling: Handling {
                slide_delay_ms: 333,
                slide_step_ms: 167,
                drop_step_ms: 167,
            },
            ..Settings::default()
        };
        assert_eq!(wild(u32::MAX).clamped(), high);
        assert_eq!(Settings::default().clamped(), Settings::default());

        // The menu goes just as far.
        let furthest = |up| {
            let mut settings = Settings::default();
            for setting in all_settings().filter(|setting| !setting.is_switch()) {
                (0..100).for_each(|_| setting.adjust(&mut settings, up));
            }
            settings
        };
        assert_eq!(furthest(false), low);
        let unlimited = Settings {
            level_cap: None,
            lock_delay_ms: None,
            move_reset: None,
            ..high
        };
        assert_eq!(furthest(true), unlimited);
    }
}
