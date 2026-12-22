//! How things are written out.

use std::io::ErrorKind;
use std::time::Duration;

use crate::game::{ClearAction, GameMode, Setting, Settings, Spin};
use crate::net::NetError;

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
    format!("{name:<8}< {value:^4} >")
}

/// Like `choice`, for a value that cannot be changed.
pub fn fixed(name: &str, value: &str) -> String {
    format!("{name:<8}  {value:^4}  ")
}

pub fn on_off(on: bool) -> &'static str {
    if on { "ON" } else { "OFF" }
}

/// Name and value of a setting.
pub fn setting(setting: Setting, settings: &Settings) -> (&'static str, String) {
    let limit = |value: Option<u32>| value.map_or("INF".to_string(), |n| n.to_string());
    match setting {
        Setting::Level => ("Level", settings.level.to_string()),
        Setting::MarathonGoal => ("Goal", settings.marathon_goal.to_string()),
        Setting::SprintGoal => ("Goal", settings.sprint_goal.to_string()),
        Setting::UltraTime => ("Time", format!("{}s", settings.ultra_time)),
        Setting::LevelCap => ("Cap", limit(settings.level_cap)),
        Setting::NextCount => ("Next", settings.next_count.to_string()),
        Setting::LockDelay => {
            let secs = f64::from(settings.lock_delay_ms) / 1000.0;
            ("Lock", format!("{secs:.1}s"))
        }
        Setting::MoveReset => ("Reset", limit(settings.move_reset)),
        Setting::Ghost => ("Ghost", on_off(settings.ghost).to_string()),
        Setting::LineClearAnim => ("Anim", on_off(settings.line_clear_anim).to_string()),
        Setting::Bag => ("Bag", on_off(settings.bag_randomizer).to_string()),
        Setting::Srs => ("SRS", on_off(settings.srs_enabled).to_string()),
        Setting::Hold => ("Hold", on_off(settings.hold_enabled).to_string()),
    }
}

/// What a setting does. The menu itself only has room for a short name.
pub fn about_setting(setting: Setting) -> &'static str {
    match setting {
        Setting::Level => "Starting level",
        Setting::MarathonGoal | Setting::SprintGoal => "Lines to clear",
        Setting::UltraTime => "Time limit",
        Setting::LevelCap => "Highest level",
        Setting::NextCount => "Pieces to preview",
        Setting::LockDelay => "Lock delay",
        Setting::MoveReset => "Lock delay resets",
        Setting::Ghost => "Show landing spot",
        Setting::LineClearAnim => "Flash full lines",
        Setting::Bag => "Deal pieces evenly",
        Setting::Srs => "Wall kicks",
        Setting::Hold => "Set a piece aside",
    }
}

/// Why there is no (longer a) match, short enough for a panel.
pub fn net_error(error: NetError) -> String {
    let text = match error {
        NetError::Disconnected => "Opponent left",
        NetError::Unresponsive => "Connection lost",
        NetError::InvalidMessage => "Not a Rustris game",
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
    let spin = match action.spin {
        Spin::None => "",
        Spin::Mini => "Mini T-Spin",
        Spin::Full => "T-Spin",
    };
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
    lines.push(format!("{spin} {clear}").trim().to_string());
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
    fn every_setting_has_a_short_name_and_a_value() {
        let settings = Settings {
            level_cap: None,
            ghost: false,
            ..Settings::default()
        };
        let shown = |item| {
            let (name, value) = setting(item, &settings);
            format!("{name} {value}")
        };
        let all: Vec<_> = Setting::for_mode(GameMode::Marathon).map(shown).collect();
        assert_eq!(
            all.join(", "),
            "Level 1, Goal 150, Cap INF, Next 6, Lock 0.5s, Reset 15, \
             Ghost OFF, Anim ON, Bag ON, SRS ON, Hold ON"
        );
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
                "Mini T-Spin Double",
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
