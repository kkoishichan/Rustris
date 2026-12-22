//! How things are written out.

use std::io::ErrorKind;
use std::time::Duration;

use crate::game::{ClearAction, GameMode, Setting, Settings, Spin};
use crate::net::NetError;

/// Shown instead of a rank when the rules are not the default ones.
pub const UNRANKED: &str = "Unranked settings";

pub fn time(time: Duration) -> String {
    let secs = time.as_secs();
    format!(
        "{}:{:02}.{:02}",
        secs / 60,
        secs % 60,
        time.subsec_millis() / 10
    )
}

pub fn mode(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Marathon => "MARATHON",
        GameMode::Sprint => "SPRINT",
        GameMode::Ultra => "ULTRA",
        GameMode::Endless => "ENDLESS",
        GameMode::Versus => "VERSUS",
    }
}

/// A mode that Left and Right change.
pub fn mode_choice(mode: GameMode) -> String {
    format!("< {:^8} >", self::mode(mode))
}

/// How many matches the player and the opponent have won, with the colon in the middle.
pub fn wins([own, opponent]: [u32; 2]) -> String {
    let width = own.max(opponent).to_string().len();
    format!("{own:>width$} : {opponent:<width$}")
}

/// How many seconds are left before a match, in the letters of the title.
pub fn countdown(count: u8) -> Vec<String> {
    let lines = match count {
        3 => [
            "█████╗ ",
            "╚═══██╗",
            " ████╔╝",
            " ╚══██╗",
            "█████╔╝",
            "╚════╝ ",
        ],
        2 => [
            "█████╗ ",
            "╚═══██╗",
            " ████╔╝",
            "██╔══╝ ",
            "██████╗",
            "╚═════╝",
        ],
        1 => [
            "  ██╗  ",
            " ███║  ",
            " ╚██║  ",
            "  ██║  ",
            "  ██║  ",
            "  ╚═╝  ",
        ],
        // The host decides where to start.
        _ => return vec![count.to_string()],
    };
    lines.map(String::from).to_vec()
}

/// What a mode is about.
pub fn objective(mode: GameMode, settings: &Settings) -> String {
    match mode {
        GameMode::Marathon => format!("Clear {} lines", settings.marathon_goal),
        GameMode::Sprint => format!("Race to {} lines", settings.sprint_goal),
        GameMode::Ultra => format!("Score in {} s", settings.ultra_time),
        GameMode::Endless => "As long as you can".to_string(),
        GameMode::Versus => "1 on 1 over LAN".to_string(),
    }
}

/// A line of a settings menu whose value Left and Right change.
pub fn choice(name: &str, value: &str) -> String {
    format!("{name:<8}<{value:^7}>")
}

/// The same where there is less room.
pub fn narrow_choice(name: &str, value: &str) -> String {
    format!("{name} <{value:^5}>")
}

pub fn on_off(on: bool) -> &'static str {
    if on { "ON" } else { "OFF" }
}

/// Name and value of a setting.
pub fn setting(setting: Setting, settings: &Settings) -> (&'static str, String) {
    let unlimited = || "INF".to_string();
    let limit = |value: Option<u32>| value.map_or_else(unlimited, |n| n.to_string());
    let delay = |ms: u32| format!("{ms}ms");
    let handling = &settings.handling;
    match setting {
        Setting::Level => ("Level", settings.level.to_string()),
        Setting::MarathonGoal => ("Goal", settings.marathon_goal.to_string()),
        Setting::SprintGoal => ("Goal", settings.sprint_goal.to_string()),
        Setting::UltraTime => ("Time", format!("{}s", settings.ultra_time)),
        Setting::LevelCap => ("Cap", limit(settings.level_cap)),
        Setting::NextCount => ("Next", settings.next_count.to_string()),
        Setting::Ghost => ("Ghost", on_off(settings.ghost).to_string()),
        Setting::Hold => ("Hold", on_off(settings.hold_enabled).to_string()),
        Setting::LockDelay => ("Lock", settings.lock_delay_ms.map_or_else(unlimited, delay)),
        Setting::MoveReset => ("Resets", limit(settings.move_reset)),
        Setting::ClearDelay => ("Flash", delay(settings.clear_delay_ms)),
        Setting::EntryDelay => ("Entry", delay(settings.entry_delay_ms)),
        Setting::Bag => ("Bag", on_off(settings.bag_randomizer).to_string()),
        Setting::Srs => ("SRS", on_off(settings.srs_enabled).to_string()),
        Setting::SlideDelay => ("DAS", delay(handling.slide_delay_ms)),
        Setting::SlideStep => ("ARR", delay(handling.slide_step_ms)),
        Setting::DropStep => ("Soft", delay(handling.drop_step_ms)),
    }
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
        Setting::Bag => ["Deal pieces evenly", "OFF: pure random"],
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

/// A clear or T-spin in short lines, such as "B2B", "T-Spin Double", "Combo x2", "+1850", "Sent 6".
pub fn action(action: &ClearAction) -> Vec<String> {
    let clear = match action.lines {
        1 => "Single",
        2 => "Double",
        3 => "Triple",
        4 => "Tetris",
        _ => "",
    };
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
    lines.push(format!("+{}", action.points));
    if action.sent > 0 {
        lines.push(format!("Sent {}", action.sent));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::with_changed;
    use crate::render::layout::PANEL_WIDTH;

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
    fn the_digits_of_the_countdown_are_equally_large() {
        for count in 1..=3 {
            let lines = countdown(count);
            assert_eq!(lines.len(), 6);
            assert!(lines.iter().all(|line| line.chars().count() == 7));
        }
        // Whatever else a host counts from.
        assert_eq!(countdown(255), ["255"]);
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
    fn everything_about_a_setting_fits_into_a_panel() {
        for item in Setting::all() {
            for line in about_setting(item) {
                // Text should not touch the box.
                assert!(line.chars().count() <= PANEL_WIDTH - 2, "{line}");
            }
            for up in [true, false] {
                let mut settings = Settings::default();
                for _ in 0..100 {
                    item.adjust(&mut settings, up);
                    // The mark of a changed value needs room as well.
                    let (name, value) = setting(item, &settings);
                    let line = choice(&format!("{name}*"), &value);
                    assert_eq!(line.len(), 17, "{line}");
                }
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
                "+4000",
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
