use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::game::{BOARD_WIDTH, BoardSnapshot, GarbageAttack, Handling, Settings};

pub(super) const PROTOCOL_VERSION: u8 = 1;

/// How the match ended for the host, who has the last word on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchOutcome {
    Win,
    Lose,
}

impl MatchOutcome {
    pub fn from_win(won: bool) -> Self {
        if won { Self::Win } else { Self::Lose }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum NetMessage {
    Hello { version: u8 },
    LobbySettings(#[serde(with = "SettingsV1")] Settings),
    Ready,
    Countdown(u8),
    GameStart,
    GarbageAttack(GarbageAttack),
    BoardState(BoardSnapshot),
    PlayerDead,
    MatchResult(MatchOutcome),
    RematchRequest,
    RematchAccept,
    Disconnect,
}

impl NetMessage {
    /// Forces the numbers that get into the player's own game into the ranges it works with. A peer
    /// can send anything. `BoardState` is only drawn and passed on as it is, so do not trust it.
    pub(super) fn sanitized(self) -> Self {
        match self {
            Self::LobbySettings(settings) => Self::LobbySettings(settings.clamped()),
            Self::GarbageAttack(attack) => Self::GarbageAttack(GarbageAttack {
                hole_column: attack.hole_column.min(BOARD_WIDTH - 1),
                ..attack
            }),
            other => other,
        }
    }
}

/// What version 1 of the protocol knows of the settings. The rest is skipped: matches use the default
/// entry delay, and each player's own `handling`.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Settings")]
struct SettingsV1 {
    level: u32,
    marathon_goal: u32,
    sprint_goal: u32,
    ultra_time: u32,
    level_cap: Option<u32>,
    ghost: bool,
    #[serde(rename = "line_clear_anim", with = "on_or_off")]
    clear_delay_ms: u32,
    next_count: u32,
    bag_randomizer: bool,
    srs_enabled: bool,
    hold_enabled: bool,
    lock_delay_ms: Option<u32>,
    move_reset: Option<u32>,
    #[serde(skip, default = "default_entry_delay_ms")]
    entry_delay_ms: u32,
    #[serde(skip)]
    handling: Handling,
}

fn default_entry_delay_ms() -> u32 {
    Settings::default().entry_delay_ms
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Queue;

    /// Exactly what version 1 of the protocol looks like. Changing any of this locks out players
    /// with other releases, and calls for a new `PROTOCOL_VERSION`.
    #[test]
    fn the_wire_format_is_that_of_version_1() {
        let limits = Settings {
            level_cap: None,
            clear_delay_ms: 0,
            move_reset: None,
            ..Settings::default()
        };
        let snapshot = BoardSnapshot {
            board: vec![0, 1, 8],
            current_cells: vec![(-1, 4), (0, 5)],
            current_kind: 2,
            score: 1200,
            lines: 7,
            pending_garbage: 3,
            queue: None,
        };
        let with_queue = BoardSnapshot {
            board: Vec::new(),
            current_cells: Vec::new(),
            queue: Some(Queue {
                next: vec![6, 0],
                hold: Some(1),
                hold_used: true,
            }),
            ..snapshot.clone()
        };
        let attack = GarbageAttack {
            lines: 4,
            hole_column: 2,
        };
        for (message, json) in [
            (
                NetMessage::Hello { version: 1 },
                r#"{"Hello":{"version":1}}"#,
            ),
            (
                NetMessage::LobbySettings(Settings::default()),
                r#"{"LobbySettings":{"level":1,"marathon_goal":150,"sprint_goal":40,"ultra_time":120,"level_cap":15,"ghost":true,"line_clear_anim":true,"next_count":6,"bag_randomizer":true,"srs_enabled":true,"hold_enabled":true,"lock_delay_ms":500,"move_reset":15}}"#,
            ),
            (
                NetMessage::LobbySettings(limits),
                r#"{"LobbySettings":{"level":1,"marathon_goal":150,"sprint_goal":40,"ultra_time":120,"level_cap":null,"ghost":true,"line_clear_anim":false,"next_count":6,"bag_randomizer":true,"srs_enabled":true,"hold_enabled":true,"lock_delay_ms":500,"move_reset":null}}"#,
            ),
            (NetMessage::Ready, r#""Ready""#),
            (NetMessage::Countdown(3), r#"{"Countdown":3}"#),
            (NetMessage::GameStart, r#""GameStart""#),
            (
                NetMessage::GarbageAttack(attack),
                r#"{"GarbageAttack":{"lines":4,"hole_column":2}}"#,
            ),
            (
                NetMessage::BoardState(snapshot),
                r#"{"BoardState":{"board":[0,1,8],"current_cells":[[-1,4],[0,5]],"current_kind":2,"score":1200,"lines":7,"pending_garbage":3}}"#,
            ),
            // Releases up to 0.7.0 skip what they do not know.
            (
                NetMessage::BoardState(with_queue),
                r#"{"BoardState":{"board":[],"current_cells":[],"current_kind":2,"score":1200,"lines":7,"pending_garbage":3,"queue":{"next":[6,0],"hold":1,"hold_used":true}}}"#,
            ),
            (NetMessage::PlayerDead, r#""PlayerDead""#),
            (
                NetMessage::MatchResult(MatchOutcome::Win),
                r#"{"MatchResult":"Win"}"#,
            ),
            (
                NetMessage::MatchResult(MatchOutcome::Lose),
                r#"{"MatchResult":"Lose"}"#,
            ),
            (NetMessage::RematchRequest, r#""RematchRequest""#),
            (NetMessage::RematchAccept, r#""RematchAccept""#),
            (NetMessage::Disconnect, r#""Disconnect""#),
        ] {
            assert_eq!(serde_json::to_string(&message).unwrap(), json);
            assert_eq!(serde_json::from_str::<NetMessage>(json).unwrap(), message);
        }
    }

    #[test]
    fn wild_values_are_forced_into_range() {
        let attack = NetMessage::GarbageAttack(GarbageAttack {
            lines: u32::MAX,
            hole_column: usize::MAX,
        });
        let NetMessage::GarbageAttack(attack) = attack.sanitized() else {
            unreachable!()
        };
        assert_eq!(attack.hole_column, 9);
        let settings = NetMessage::LobbySettings(Settings {
            next_count: u32::MAX,
            ..Settings::default()
        });
        assert_eq!(
            settings.sanitized(),
            NetMessage::LobbySettings(Settings::default())
        );
    }
}
