use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::GameMode;
use super::piece::MAX_NEXT_COUNT;

const LEVEL: RangeInclusive<u32> = 1..=20;
const MARATHON_GOAL: RangeInclusive<u32> = 10..=300;
const SPRINT_GOAL: RangeInclusive<u32> = 10..=100;
const ULTRA_TIME: RangeInclusive<u32> = 30..=300;
const LOCK_DELAY_MS: RangeInclusive<u32> = 0..=2000;
const MOVE_RESET: RangeInclusive<u32> = 0..=30;

/// Gameplay settings. The host of a versus match sends them as JSON, so field names are part of
/// the network protocol.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub level: u32,
    pub marathon_goal: u32,
    pub sprint_goal: u32,
    pub ultra_time: u32,
    pub level_cap: Option<u32>,
    pub ghost: bool,
    pub line_clear_anim: bool,
    pub next_count: usize,
    pub bag_randomizer: bool,
    pub srs_enabled: bool,
    pub hold_enabled: bool,
    pub lock_delay_ms: u32,
    pub move_reset: Option<u32>,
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
            line_clear_anim: true,
            next_count: MAX_NEXT_COUNT,
            bag_randomizer: true,
            srs_enabled: true,
            hold_enabled: true,
            lock_delay_ms: 500,
            move_reset: Some(15),
        }
    }
}

impl Settings {
    /// Forces every value into the range the settings menu offers.
    pub fn clamped(self) -> Self {
        let clamp =
            |value: u32, range: RangeInclusive<u32>| value.clamp(*range.start(), *range.end());
        Self {
            level: clamp(self.level, LEVEL),
            marathon_goal: clamp(self.marathon_goal, MARATHON_GOAL),
            sprint_goal: clamp(self.sprint_goal, SPRINT_GOAL),
            ultra_time: clamp(self.ultra_time, ULTRA_TIME),
            level_cap: self.level_cap.map(|cap| clamp(cap, LEVEL)),
            next_count: self.next_count.min(MAX_NEXT_COUNT),
            lock_delay_ms: clamp(self.lock_delay_ms, LOCK_DELAY_MS),
            move_reset: self.move_reset.map(|resets| clamp(resets, MOVE_RESET)),
            ..self
        }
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
    LockDelay,
    MoveReset,
    Ghost,
    LineClearAnim,
    Bag,
    Srs,
    Hold,
}

impl Setting {
    /// The settings that matter in `mode`, in menu order.
    pub fn for_mode(mode: GameMode) -> impl Iterator<Item = Self> {
        let specific: &[Self] = match mode {
            GameMode::Marathon => &[Self::Level, Self::MarathonGoal, Self::LevelCap],
            GameMode::Endless => &[Self::Level, Self::LevelCap],
            GameMode::Sprint => &[Self::SprintGoal],
            GameMode::Ultra => &[Self::UltraTime],
            GameMode::Versus => &[Self::Level],
        };
        let common = [
            Self::NextCount,
            Self::LockDelay,
            Self::MoveReset,
            Self::Ghost,
            Self::LineClearAnim,
            Self::Bag,
            Self::Srs,
            Self::Hold,
        ];
        specific.iter().copied().chain(common)
    }

    /// Whether the value is just on or off.
    pub fn is_switch(self) -> bool {
        matches!(
            self,
            Self::Ghost | Self::LineClearAnim | Self::Bag | Self::Srs | Self::Hold
        )
    }

    /// Changes the value by one step up or down. Switches flip either way.
    pub fn adjust(self, settings: &mut Settings, up: bool) {
        match self {
            Self::Level => step(&mut settings.level, up, 1, LEVEL),
            Self::MarathonGoal => step(&mut settings.marathon_goal, up, 10, MARATHON_GOAL),
            Self::SprintGoal => step(&mut settings.sprint_goal, up, 10, SPRINT_GOAL),
            Self::UltraTime => step(&mut settings.ultra_time, up, 10, ULTRA_TIME),
            Self::LevelCap => step_or_unlimited(&mut settings.level_cap, up, LEVEL),
            Self::NextCount => {
                let count = settings.next_count;
                settings.next_count = if up {
                    (count + 1).min(MAX_NEXT_COUNT)
                } else {
                    count.saturating_sub(1)
                };
            }
            Self::LockDelay => step(&mut settings.lock_delay_ms, up, 100, LOCK_DELAY_MS),
            Self::MoveReset => step_or_unlimited(&mut settings.move_reset, up, MOVE_RESET),
            Self::Ghost => settings.ghost = !settings.ghost,
            Self::LineClearAnim => settings.line_clear_anim = !settings.line_clear_anim,
            Self::Bag => settings.bag_randomizer = !settings.bag_randomizer,
            Self::Srs => settings.srs_enabled = !settings.srs_enabled,
            Self::Hold => settings.hold_enabled = !settings.hold_enabled,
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

/// Like `step`, with "unlimited" as one more position above the maximum.
fn step_or_unlimited(value: &mut Option<u32>, up: bool, range: RangeInclusive<u32>) {
    *value = match *value {
        Some(n) if up && n >= *range.end() => None,
        Some(mut n) => {
            step(&mut n, up, 1, range);
            Some(n)
        }
        None if up => None,
        None => Some(*range.end()),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_cannot_leave_the_valid_range() {
        for mode in GameMode::ALL {
            for setting in Setting::for_mode(mode) {
                for up in [true, false] {
                    let mut settings = Settings::default();
                    for _ in 0..100 {
                        setting.adjust(&mut settings, up);
                        assert_eq!(settings, settings.clamped(), "{setting:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn one_step_up_and_down_changes_nothing() {
        for setting in Setting::for_mode(GameMode::Marathon) {
            let mut settings = Settings {
                next_count: 3,
                ..Settings::default()
            };
            let before = settings;
            setting.adjust(&mut settings, true);
            assert_ne!(settings, before, "{setting:?}");
            setting.adjust(&mut settings, false);
            assert_eq!(settings, before, "{setting:?}");
        }
    }

    #[test]
    fn unlimited_comes_after_the_maximum() {
        let mut settings = Settings {
            move_reset: Some(29),
            ..Settings::default()
        };
        let mut seen = Vec::new();
        for up in [true, true, true, false, false] {
            Setting::MoveReset.adjust(&mut settings, up);
            seen.push(settings.move_reset);
        }
        assert_eq!(seen, [Some(30), None, None, Some(30), Some(29)]);
    }

    #[test]
    fn wild_values_are_forced_into_range() {
        let wild = |n: u32| Settings {
            level: n,
            marathon_goal: n,
            sprint_goal: n,
            ultra_time: n,
            level_cap: Some(n),
            next_count: n as usize,
            lock_delay_ms: n,
            move_reset: Some(n),
            ..Settings::default()
        };
        let low = Settings {
            level: 1,
            marathon_goal: 10,
            sprint_goal: 10,
            ultra_time: 30,
            level_cap: Some(1),
            ..wild(0)
        };
        assert_eq!(wild(0).clamped(), low);
        let high = Settings {
            level: 20,
            marathon_goal: 300,
            sprint_goal: 100,
            ultra_time: 300,
            level_cap: Some(20),
            next_count: 6,
            lock_delay_ms: 2000,
            move_reset: Some(30),
            ..Settings::default()
        };
        assert_eq!(wild(u32::MAX).clamped(), high);
        assert_eq!(Settings::default().clamped(), Settings::default());
    }
}
