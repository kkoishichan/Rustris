//! How things are written out.

use std::io::ErrorKind;
use std::time::Duration;

use super::Value;
use crate::game::{GameMode, Setting, Settings};
use crate::net::NetError;
use crate::storage::{ScoreRecord, is_ranked_by_time};

/// Shown instead of a result when the rules are not the default ones.
pub const UNRANKED: &str = "Unranked";
pub const NO_RECORD: &str = "No record yet";
pub const WAITING: &str = "Waiting for a player";
/// For hosts who wait in vain.
pub const FIREWALL_HINT: [&str; 3] = ["Nobody can join?", "Open this port", "in your firewall"];

pub fn time(time: Duration) -> String {
    let secs = time.as_secs();
    format!(
        "{}:{:02}.{:02}",
        secs / 60,
        secs % 60,
        time.subsec_millis() / 10
    )
}

/// A number with a comma after every third digit from the right.
pub fn grouped(number: u32) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// So many of something, like "1 line" and "1,234 lines".
pub fn count(number: u32, noun: &str) -> String {
    let ending = match number {
        1 => "",
        _ if noun.ends_with("ch") => "es",
        _ => "s",
    };
    format!("{} {noun}{ending}", grouped(number))
}

/// A long time, as precisely as anybody wants to know.
pub fn duration(time: Duration) -> String {
    let secs = time.as_secs();
    let (hours, minutes) = (secs / 3600, secs / 60 % 60);
    match hours {
        0 if minutes == 0 => format!("{secs}s"),
        0 => format!("{minutes}m {}s", secs % 60),
        1..100 => format!("{hours}h {minutes}m"),
        _ => format!("{}h", grouped(hours.try_into().unwrap_or(u32::MAX))),
    }
}

pub fn mode(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Marathon => "Marathon",
        GameMode::Sprint => "Sprint",
        GameMode::Ultra => "Ultra",
        GameMode::Endless => "Endless",
        GameMode::Classic => "Classic",
        GameMode::Zen => "Zen",
        GameMode::Challenge => "Challenge",
        GameMode::Versus => "Versus",
    }
}

/// What the leaderboard of a mode is ordered by.
pub fn result(record: &ScoreRecord, mode: GameMode) -> String {
    value(record.value(mode), mode)
}

/// The same if there is nothing left of a game but that.
pub fn value(value: u32, mode: GameMode) -> String {
    if is_ranked_by_time(mode) {
        time(Duration::from_millis(value.into()))
    } else {
        grouped(value)
    }
}

/// The place of a result among the others. `rank` counts from 0.
pub fn place(rank: usize) -> String {
    let ending = match rank {
        0 => "st",
        1 => "nd",
        2 => "rd",
        _ => "th",
    };
    format!("{}{ending} place", rank + 1)
}

/// How many matches the player and the opponent have won.
pub fn wins([own, opponent]: [u32; 2]) -> String {
    format!("{own} : {opponent}")
}

/// A time without fractions, as clocks show it.
fn minutes(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// What a mode is about.
pub fn objective(mode: GameMode, settings: &Settings) -> String {
    match mode {
        GameMode::Marathon => format!("Clear {} lines", settings.marathon_goal),
        GameMode::Sprint => format!("Race to {} lines", settings.sprint_goal),
        GameMode::Ultra => format!("Most points in {}", minutes(settings.ultra_time)),
        GameMode::Endless => "As long as you can".to_string(),
        GameMode::Classic => "The rules of 1989".to_string(),
        GameMode::Zen => "No rush, no game over".to_string(),
        GameMode::Challenge => "Beat bot after bot".to_string(),
        GameMode::Versus => "1 on 1 over LAN".to_string(),
    }
}

/// Name and value of a setting.
pub fn setting(setting: Setting, settings: &Settings) -> (&'static str, Value) {
    let unlimited = || "INF".to_string();
    let limit = |value: Option<u32>| value.map_or_else(unlimited, |n| n.to_string());
    let delay = |ms: u32| format!("{ms}ms");
    let handling = &settings.handling;
    let (name, text, widest) = match setting {
        Setting::Level => ("Level", settings.level.to_string(), "20"),
        Setting::MarathonGoal => ("Goal", settings.marathon_goal.to_string(), "300"),
        Setting::SprintGoal => ("Goal", settings.sprint_goal.to_string(), "100"),
        Setting::UltraTime => ("Time", minutes(settings.ultra_time), "5:00"),
        Setting::LevelCap => ("Level cap", limit(settings.level_cap), "INF"),
        Setting::ClassicLevel => ("Level", settings.classic_level.to_string(), "19"),
        Setting::NextCount => ("Next", settings.next_count.to_string(), "6"),
        Setting::Ghost => return ("Ghost", Value::switch(settings.ghost)),
        Setting::Hold => return ("Hold", Value::switch(settings.hold_enabled)),
        Setting::LockDelay => (
            "Lock delay",
            settings.lock_delay_ms.map_or_else(unlimited, delay),
            "3000ms",
        ),
        Setting::MoveReset => ("Lock resets", limit(settings.move_reset), "INF"),
        Setting::ClearDelay => ("Flash", delay(settings.clear_delay_ms), "1000ms"),
        Setting::EntryDelay => ("Entry delay", delay(settings.entry_delay_ms), "500ms"),
        Setting::Bag => return ("Bag", Value::switch(settings.bag_randomizer)),
        Setting::Srs => return ("SRS", Value::switch(settings.srs_enabled)),
        Setting::SlideDelay => ("DAS", delay(handling.slide_delay_ms), "333ms"),
        Setting::SlideStep => ("ARR", delay(handling.slide_step_ms), "167ms"),
        Setting::DropStep => ("Soft drop", delay(handling.drop_step_ms), "167ms"),
    };
    let value = Value::Amount {
        text,
        widest,
        part: setting.position(settings),
    };
    (name, value)
}

/// What a setting does, in two lines. The menu itself only has room for a short name.
pub fn about_setting(setting: Setting) -> [&'static str; 2] {
    match setting {
        Setting::Level => ["The level that", "a game starts with"],
        Setting::MarathonGoal => ["Lines to clear", "in Marathon"],
        Setting::SprintGoal => ["Lines to clear", "in Sprint"],
        Setting::UltraTime => ["Time limit", "in Ultra"],
        Setting::LevelCap => ["Highest level in", "Marathon, Endless"],
        Setting::ClassicLevel => ["The level that", "Classic starts with"],
        Setting::NextCount => ["Pieces to preview", ""],
        Setting::Ghost => ["Show landing spot", ""],
        Setting::Hold => ["Set a piece aside", ""],
        Setting::LockDelay => ["Time until a piece", "locks by itself"],
        Setting::MoveReset => ["Moves, turns that", "reset the delay"],
        Setting::ClearDelay => ["Full lines flash", "this long, 0: off"],
        Setting::EntryDelay => ["Pause before the", "next piece comes"],
        Setting::Bag => ["Deals evenly, Off:", "purely at random"],
        Setting::Srs => ["Wall kicks: pieces", "shift to turn"],
        Setting::SlideDelay => ["Hold ← → this long", "to slide"],
        Setting::SlideStep => ["Sliding time per", "column, 0: at once"],
        Setting::DropStep => ["Soft drop time per", "row, 0: at once"],
    }
}

/// Why there is no (longer a) match, short enough for a panel.
pub fn net_error(error: NetError) -> String {
    let text = match error {
        NetError::Disconnected => "Opponent left",
        NetError::Unresponsive => "Connection lost",
        NetError::InvalidMessage => "Not Rustris",
        NetError::Outdated => "Update your Rustris",
        NetError::PeerOutdated => "Opponent must update",
        NetError::Io(kind) => match kind {
            ErrorKind::ConnectionRefused => "Nobody is hosting",
            ErrorKind::TimedOut => "No answer",
            ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => "Host unreachable",
            ErrorKind::AddrInUse => "Already in use",
            ErrorKind::PermissionDenied => "Not allowed",
            _ => return format!("{kind:?}"),
        },
    };
    text.to_string()
}

/// What it is called if this many lines go at once.
pub fn clear(lines: u32) -> &'static str {
    match lines {
        1 => "Single",
        2 => "Double",
        3 => "Triple",
        4 => "Tetris",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::with_changed;

    #[test]
    fn times_have_minutes_seconds_and_hundredths() {
        for (millis, expected) in [
            (0, "0:00.00"),
            (58_239, "0:58.23"),
            (60_000, "1:00.00"),
            (754_320, "12:34.32"),
        ] {
            assert_eq!(time(Duration::from_millis(millis)), expected);
        }
    }

    #[test]
    fn long_numbers_are_easy_to_read() {
        for (number, expected) in [
            (0, "0"),
            (999, "999"),
            (1000, "1,000"),
            (24_120, "24,120"),
            (312_480, "312,480"),
            (1_000_000, "1,000,000"),
            (u32::MAX, "4,294,967,295"),
        ] {
            assert_eq!(grouped(number), expected);
        }
        for (number, expected) in [(0, "0 lines"), (1, "1 line"), (1024, "1,024 lines")] {
            assert_eq!(count(number, "line"), expected);
        }
        assert_eq!([1, 2].map(|n| count(n, "match")), ["1 match", "2 matches"]);
    }

    #[test]
    fn long_times_are_easy_to_read() {
        for (secs, expected) in [
            (0, "0s"),
            (59, "59s"),
            (60, "1m 0s"),
            (3599, "59m 59s"),
            (3600, "1h 0m"),
            (45_296, "12h 34m"),
            (359_999, "99h 59m"),
            (4_446_000, "1,235h"),
        ] {
            assert_eq!(duration(Duration::from_secs(secs)), expected);
        }
    }

    #[test]
    fn every_mode_says_what_it_is_about() {
        let settings = Settings {
            sprint_goal: 100,
            ultra_time: 90,
            ..Settings::default()
        };
        let line = |mode| format!("{}: {}", super::mode(mode), objective(mode, &settings));
        assert_eq!(
            GameMode::ALL.map(line).join(", "),
            "Marathon: Clear 150 lines, Sprint: Race to 100 lines, Ultra: Most points in 1:30, \
             Endless: As long as you can, Classic: The rules of 1989, \
             Zen: No rush, no game over, \
             Challenge: Beat bot after bot, Versus: 1 on 1 over LAN"
        );
    }

    #[test]
    fn every_setting_has_a_short_name_and_a_value() {
        let settings = Settings {
            level_cap: None,
            ghost: false,
            clear_delay_ms: 1000,
            lock_delay_ms: None,
            ..Settings::default()
        };
        let shown = |item: &Setting| {
            let (name, value) = setting(*item, &settings);
            format!("{name} {value}")
        };
        let [about, help] = Setting::for_mode(GameMode::Marathon);
        let all = [about, help, Setting::RULES, Setting::HANDLING].concat();
        assert_eq!(
            all.iter().map(shown).collect::<Vec<_>>().join(", "),
            "Level 1, Goal 150, Level cap INF, Next 6, Ghost Off, Hold On, \
             Lock delay INF, Lock resets 15, Entry delay 100ms, Flash 1000ms, Bag On, SRS On, \
             DAS 167ms, ARR 33ms, Soft drop 33ms"
        );
    }

    #[test]
    fn every_setting_shows_its_own_value() {
        let shown = |item, settings: &Settings| setting(item, settings).1;
        for changed in Setting::all() {
            let settings = with_changed(changed);
            for item in Setting::all() {
                let is_same = shown(item, &settings) == shown(item, &Settings::default());
                assert_eq!(is_same, item != changed, "{item:?} after {changed:?}");
            }
        }
    }
}
