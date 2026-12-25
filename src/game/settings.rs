use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::piece::MAX_NEXT_COUNT;
use super::{GameMode, classic};

/// The rules of a game, and how it is controlled.
///
/// Players find these names in the file that keeps their settings. Values under a name that no longer
/// exists are lost, and missing ones are the default. They are also part of the network protocol.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub level: u32,
    pub marathon_goal: u32,
    pub sprint_goal: u32,
    pub ultra_time: u32,
    pub level_cap: Option<u32>,
    /// Where Classic starts. The levels there are different ones.
    pub classic_level: u32,
    pub ghost: bool,
    /// How long full lines flash before they go.
    pub clear_delay_ms: u32,
    pub next_count: u32,
    pub bag_randomizer: bool,
    pub srs_enabled: bool,
    pub hold_enabled: bool,
    /// How long a piece rests on the ground before it locks. `None` leaves that to hard drops.
    pub lock_delay_ms: Option<u32>,
    /// How many moves and turns restart the lock delay.
    pub move_reset: Option<u32>,
    /// How long it takes for the next piece to appear.
    pub entry_delay_ms: u32,
    #[serde(flatten)]
    pub handling: Handling,
}

/// What held keys do. That is up to each player, even in a match.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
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
            classic_level: 0,
            ghost: true,
            clear_delay_ms: 300,
            next_count: MAX_NEXT_COUNT,
            bag_randomizer: true,
            srs_enabled: true,
            hold_enabled: true,
            lock_delay_ms: Some(500),
            move_reset: Some(15),
            entry_delay_ms: 100,
            handling: Handling::default(),
        }
    }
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

impl Settings {
    /// Forces every value into the range the settings menu offers.
    pub fn clamped(mut self) -> Self {
        for setting in Setting::all() {
            match setting.slot(&mut self) {
                Slot::Number(value, range) | Slot::Limit(Some(value), range) => {
                    *value = clamp(*value, &range);
                }
                Slot::Limit(None, _) | Slot::Switch(_) => {}
            }
        }
        self
    }

    /// What a game in this mode goes by.
    pub fn in_mode(&self, mode: GameMode) -> Self {
        match mode {
            GameMode::Classic => classic::settings(self.classic_level),
            _ => *self,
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
            classic_level: self.classic_level,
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
    ClassicLevel,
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

/// Where the value of a setting is, and what it can be.
#[derive(PartialEq)]
enum Slot<'a> {
    Switch(&'a mut bool),
    Number(&'a mut u32, RangeInclusive<u32>),
    /// `None` means unlimited.
    Limit(&'a mut Option<u32>, RangeInclusive<u32>),
}

impl Setting {
    /// The finer points of the rules, in menu order.
    pub const RULES: &[Self] = &[
        Self::LockDelay,
        Self::MoveReset,
        Self::EntryDelay,
        Self::ClearDelay,
        Self::Bag,
        Self::Srs,
    ];
    /// What makes up `Handling`, in menu order.
    pub const HANDLING: &[Self] = &[Self::SlideDelay, Self::SlideStep, Self::DropStep];

    /// The settings that everybody should come across in `mode`, in menu order: what a game is about,
    /// and what helps the player. The rules of a match are not up for choice.
    pub fn for_mode(mode: GameMode) -> [&'static [Self]; 2] {
        use Setting::*;
        let about: &[Self] = match mode {
            GameMode::Marathon => &[Level, MarathonGoal, LevelCap],
            GameMode::Endless => &[Level, LevelCap],
            // Nothing else is up for choice there.
            GameMode::Classic => return [&[ClassicLevel], &[]],
            GameMode::Sprint => &[SprintGoal],
            GameMode::Ultra => &[UltraTime],
            GameMode::Challenge => &[Level],
            GameMode::Zen => &[],
            GameMode::Versus => return [&[], &[]],
        };
        [about, &[NextCount, Ghost, Hold]]
    }

    /// Every line of the menu. What several modes have in common comes up more than once.
    pub fn all() -> impl Iterator<Item = Self> {
        let basic = GameMode::ALL.into_iter().flat_map(Self::for_mode);
        let basic = basic.flatten();
        basic.chain(Self::RULES).chain(Self::HANDLING).copied()
    }

    fn slot(self, settings: &mut Settings) -> Slot<'_> {
        let handling = &mut settings.handling;
        match self {
            Self::Level => Slot::Number(&mut settings.level, 1..=20),
            Self::MarathonGoal => Slot::Number(&mut settings.marathon_goal, 10..=300),
            Self::SprintGoal => Slot::Number(&mut settings.sprint_goal, 10..=100),
            Self::UltraTime => Slot::Number(&mut settings.ultra_time, 30..=300),
            Self::LevelCap => Slot::Limit(&mut settings.level_cap, 1..=20),
            Self::ClassicLevel => Slot::Number(&mut settings.classic_level, 0..=19),
            Self::NextCount => Slot::Number(&mut settings.next_count, 0..=MAX_NEXT_COUNT),
            Self::Ghost => Slot::Switch(&mut settings.ghost),
            Self::Hold => Slot::Switch(&mut settings.hold_enabled),
            Self::LockDelay => Slot::Limit(&mut settings.lock_delay_ms, 0..=3000),
            Self::MoveReset => Slot::Limit(&mut settings.move_reset, 0..=30),
            Self::ClearDelay => Slot::Number(&mut settings.clear_delay_ms, 0..=1000),
            Self::EntryDelay => Slot::Number(&mut settings.entry_delay_ms, 0..=500),
            Self::Bag => Slot::Switch(&mut settings.bag_randomizer),
            Self::Srs => Slot::Switch(&mut settings.srs_enabled),
            Self::SlideDelay => Slot::Number(&mut handling.slide_delay_ms, 17..=333),
            Self::SlideStep => Slot::Number(&mut handling.slide_step_ms, 0..=167),
            Self::DropStep => Slot::Number(&mut handling.drop_step_ms, 0..=167),
        }
    }

    /// Whether the value is just on or off.
    pub fn is_switch(self) -> bool {
        matches!(self.slot(&mut Settings::default()), Slot::Switch(_))
    }

    pub fn is_default(self, settings: &Settings) -> bool {
        let (mut settings, mut default) = (*settings, Settings::default());
        self.slot(&mut settings) == self.slot(&mut default)
    }

    /// Where the value is between the lowest (0) and the highest (1), which can be "unlimited".
    pub fn position(self, settings: &Settings) -> f32 {
        let position = |value: u32, range: RangeInclusive<u32>, steps_above: u32| {
            let (start, end) = (*range.start(), *range.end() + steps_above);
            value.saturating_sub(start) as f32 / (end - start) as f32
        };
        match self.slot(&mut settings.clone()) {
            Slot::Switch(on) => f32::from(u8::from(*on)),
            Slot::Number(value, range) => position(*value, range, 0),
            Slot::Limit(None, _) => 1.0,
            Slot::Limit(Some(value), range) => position(*value, range, 1),
        }
    }

    /// Changes the value by one step up or down. Switches flip either way.
    pub fn adjust(self, settings: &mut Settings, up: bool) {
        match self.slot(settings) {
            Slot::Switch(on) => *on = !*on,
            Slot::Number(value, range) => *value = clamp(self.next(*value, up), &range),
            // "Unlimited" is one more position above the maximum.
            Slot::Limit(limit, range) => {
                *limit = match *limit {
                    Some(value) if up && value >= *range.end() => None,
                    Some(value) => Some(clamp(self.next(value, up), &range)),
                    None if up => None,
                    None => Some(*range.end()),
                };
            }
        }
    }

    /// What comes after `value` on the way up or down, regardless of the range.
    fn next(self, value: u32, up: bool) -> u32 {
        let goes_beyond = |limit| value > limit || (up && value == limit);
        let step = match self {
            Self::MarathonGoal | Self::SprintGoal | Self::UltraTime => 10,
            // Large values need not be chosen as precisely, and "unlimited" is closer that way.
            Self::LockDelay if goes_beyond(1000) => 500,
            Self::MoveReset if goes_beyond(15) => 5,
            Self::LockDelay | Self::ClearDelay => 100,
            Self::EntryDelay => 50,
            Self::SlideDelay | Self::SlideStep | Self::DropStep => return next_frame(value, up),
            _ => 1,
        };
        stepped(value, step, up)
    }
}

fn clamp(value: u32, range: &RangeInclusive<u32>) -> u32 {
    value.clamp(*range.start(), *range.end())
}

fn stepped(value: u32, step: u32, up: bool) -> u32 {
    if up {
        value.saturating_add(step)
    } else {
        value.saturating_sub(step)
    }
}

/// Goes by frames of 1/60 s, which is what players count in: 0, 17, 33, 50, 67 and so on.
fn next_frame(ms: u32, up: bool) -> u32 {
    let frame = stepped((ms * 60 + 500) / 1000, 1, up);
    (frame * 1000 + 30) / 60
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basic_settings() -> impl Iterator<Item = Setting> {
        let basic = GameMode::ALL.into_iter().flat_map(Setting::for_mode);
        basic.flatten().copied()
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
            // Otherwise this would never end.
            assert!(seen.len() <= 100, "{setting:?} has no highest value");
        }
    }

    #[test]
    fn steps_are_small_enough_to_choose_and_large_enough_to_get_there() {
        use Setting::*;
        for (setting, values) in [
            (Level, 20),
            (MarathonGoal, 30),
            (SprintGoal, 10),
            (UltraTime, 28),
            (LevelCap, 21),
            (ClassicLevel, 20),
            (NextCount, 7),
            (ClearDelay, 11),
            (EntryDelay, 11),
        ] {
            assert_eq!(ascent(setting).len(), values, "{setting:?}");
        }
    }

    #[test]
    fn the_menu_goes_up_and_down_in_the_same_steps() {
        for setting in Setting::all().filter(|setting| !setting.is_switch()) {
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
        for setting in Setting::all().filter(|setting| setting.is_switch()) {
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
            classic_level: n,
            clear_delay_ms: n,
            next_count: n,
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
            classic_level: 19,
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
            for setting in Setting::all().filter(|setting| !setting.is_switch()) {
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
