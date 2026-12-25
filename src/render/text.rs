//! How things are written out.

use std::io::ErrorKind;
use std::time::Duration;

use super::Value;
use crate::game::{ClearAction, GameMode, Setting, Settings, Spin};
use crate::net::NetError;
use crate::storage::{ScoreRecord, is_ranked_by_time};

/// Shown instead of a rank when the rules are not the default ones.
pub const UNRANKED: &str = "Unranked settings";
pub const NO_RECORD: &str = "No record yet";
pub const WAITING: &str = "Waiting for player";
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
    let ending = if number == 1 { "" } else { "s" };
    format!("{} {noun}{ending}", grouped(number))
}

/// A number for a place with this many columns. If there is not enough room, it does without the
/// commas. An opponent can claim anything, so there may even be digits missing.
pub fn grouped_within(columns: usize, number: u32) -> String {
    let text = grouped(number);
    if text.len() <= columns {
        text
    } else {
        number.to_string().chars().take(columns).collect()
    }
}

pub fn mode(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Marathon => "MARATHON",
        GameMode::Sprint => "SPRINT",
        GameMode::Ultra => "ULTRA",
        GameMode::Endless => "ENDLESS",
        GameMode::Zen => "ZEN",
        GameMode::Versus => "VERSUS",
    }
}

/// What the leaderboard of a mode is ordered by.
pub fn result(record: &ScoreRecord, mode: GameMode) -> String {
    if is_ranked_by_time(mode) {
        time(Duration::from_millis(record.time.unwrap_or(0)))
    } else {
        grouped(record.score)
    }
}

/// How many matches the player and the opponent have won, with the colon in the middle.
pub fn wins([own, opponent]: [u32; 2]) -> String {
    let width = own.max(opponent).to_string().len();
    format!("{own:>width$} : {opponent:<width$}")
}

/// What a mode is about.
pub fn objective(mode: GameMode, settings: &Settings) -> String {
    match mode {
        GameMode::Marathon => format!("Clear {} lines", settings.marathon_goal),
        GameMode::Sprint => format!("Race to {} lines", settings.sprint_goal),
        GameMode::Ultra => format!("Score in {} s", settings.ultra_time),
        GameMode::Endless => "As long as you can".to_string(),
        GameMode::Zen => "No rush, no game over".to_string(),
        GameMode::Versus => "1 on 1 over LAN".to_string(),
    }
}

/// Name and value of a setting.
pub fn setting(setting: Setting, settings: &Settings) -> (&'static str, Value) {
    let unlimited = || "INF".to_string();
    let limit = |value: Option<u32>| value.map_or_else(unlimited, |n| n.to_string());
    let delay = |ms: u32| format!("{ms}ms");
    let handling = &settings.handling;
    let (name, value) = match setting {
        Setting::Level => ("Level", settings.level.to_string()),
        Setting::MarathonGoal => ("Goal", settings.marathon_goal.to_string()),
        Setting::SprintGoal => ("Goal", settings.sprint_goal.to_string()),
        Setting::UltraTime => ("Time", format!("{}s", settings.ultra_time)),
        Setting::LevelCap => ("Cap", limit(settings.level_cap)),
        Setting::NextCount => ("Next", settings.next_count.to_string()),
        Setting::Ghost => return ("Ghost", Value::switch(settings.ghost)),
        Setting::Hold => return ("Hold", Value::switch(settings.hold_enabled)),
        Setting::LockDelay => ("Lock", settings.lock_delay_ms.map_or_else(unlimited, delay)),
        Setting::MoveReset => ("Resets", limit(settings.move_reset)),
        Setting::ClearDelay => ("Flash", delay(settings.clear_delay_ms)),
        Setting::EntryDelay => ("Entry", delay(settings.entry_delay_ms)),
        Setting::Bag => return ("Bag", Value::switch(settings.bag_randomizer)),
        Setting::Srs => return ("SRS", Value::switch(settings.srs_enabled)),
        Setting::SlideDelay => ("DAS", delay(handling.slide_delay_ms)),
        Setting::SlideStep => ("ARR", delay(handling.slide_step_ms)),
        Setting::DropStep => ("Soft", delay(handling.drop_step_ms)),
    };
    (name, Value::Amount(value, setting.position(settings)))
}

/// What a setting does, in two lines. The menu itself only has room for a short name.
pub fn about_setting(setting: Setting) -> [&'static str; 2] {
    match setting {
        Setting::Level => ["Starting level", ""],
        Setting::MarathonGoal | Setting::SprintGoal => ["Lines to clear", ""],
        Setting::UltraTime => ["Time limit", ""],
        Setting::LevelCap => ["Highest level", ""],
        Setting::NextCount => ["Pieces to preview", ""],
        Setting::Ghost => ["Show landing spot", ""],
        Setting::Hold => ["Set a piece aside", ""],
        Setting::LockDelay => ["Time until a piece", "locks by itself"],
        Setting::MoveReset => ["How many moves and", "turns restart Lock"],
        Setting::ClearDelay => ["Full lines flash", "this long, 0: off"],
        Setting::EntryDelay => ["Pause before the", "next piece appears"],
        Setting::Bag => ["Deals evenly, OFF:", "purely at random"],
        Setting::Srs => ["Wall kicks: pieces", "move aside to turn"],
        Setting::SlideDelay => ["Hold ←→ this long", "to slide a piece"],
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

/// A clear or T-spin in short lines, such as "B2B", "T-Spin Double", "Combo x2", "+1850", "Sent 6".
pub fn action(action: &ClearAction) -> Vec<String> {
    let clear = clear(action.lines);
    let mut lines = Vec::new();
    if action.back_to_back {
        lines.push("B2B".to_string());
    }
    match action.spin {
        Spin::None => lines.push(clear.to_string()),
        Spin::Full => lines.push(format!("T-Spin {clear}").trim_end().to_string()),
        // In a single line, this is too long for the middle of a match.
        Spin::Mini => {
            lines.push("Mini T-Spin".to_string());
            if !clear.is_empty() {
                lines.push(clear.to_string());
            }
        }
    }
    if action.all_clear {
        lines.push("ALL CLEAR".to_string());
    }
    if action.combo > 0 {
        lines.push(format!("Combo x{}", action.combo));
    }
    lines.push(format!("+{}", grouped(action.points)));
    if action.sent > 0 {
        lines.push(format!("Sent {}", action.sent));
    }
    lines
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
        let numbers = [0, 999, 1000, 24_120, 312_480, 1_000_000, u32::MAX];
        let expected = [
            "0",
            "999",
            "1,000",
            "24,120",
            "312,480",
            "1,000,000",
            "4,294,967,295",
        ];
        assert_eq!(numbers.map(grouped), expected);
        for (number, expected) in [
            (999_999, "999,999"),
            (1_000_000, "1000000"),
            (u32::MAX, "42949672"),
        ] {
            assert_eq!(grouped_within(8, number), expected);
        }
        for (number, expected) in [(0, "0 lines"), (1, "1 line"), (1024, "1,024 lines")] {
            assert_eq!(count(number, "line"), expected);
        }
    }

    #[test]
    fn the_colon_between_the_wins_stays_in_the_middle() {
        for (won, expected) in [
            ([0, 0], "0 : 0"),
            ([1, 10], " 1 : 10"),
            ([99, 3], "99 : 3 "),
        ] {
            assert_eq!(wins(won), expected);
        }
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
        let basic = Setting::for_mode(GameMode::Marathon);
        let all = [basic, Setting::RULES, Setting::HANDLING].concat();
        assert_eq!(
            all.iter().map(shown).collect::<Vec<_>>().join(", "),
            "Level 1, Goal 150, Cap INF, Next 6, Ghost OFF, Hold ON, \
             Lock INF, Resets 15, Flash 1000ms, Entry 100ms, Bag ON, SRS ON, \
             DAS 167ms, ARR 33ms, Soft 33ms"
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

    #[test]
    fn actions_name_what_made_them_special() {
        let single = ClearAction {
            lines: 1,
            spin: Spin::None,
            back_to_back: false,
            combo: 0,
            all_clear: false,
            points: 100,
            sent: 0,
        };
        assert_eq!(action(&single), ["Single", "+100"]);
        let everything = ClearAction {
            lines: 2,
            spin: Spin::Mini,
            back_to_back: true,
            combo: 3,
            all_clear: true,
            points: 4000,
            sent: 10,
        };
        assert_eq!(
            action(&everything),
            [
                "B2B",
                "Mini T-Spin",
                "Double",
                "ALL CLEAR",
                "Combo x3",
                "+4,000",
                "Sent 10"
            ]
        );
        let spin = ClearAction {
            lines: 0,
            spin: Spin::Full,
            ..single
        };
        assert_eq!(action(&spin), ["T-Spin", "+100"]);
    }
}
