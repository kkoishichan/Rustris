use serde::{Deserialize, Serialize};

use crate::game::{BOARD_WIDTH, BoardSnapshot, GarbageAttack, Settings};

/// Players can only meet if this is the same for both. Whoever has the older one is told to update, so
/// the greeting must always look the same.
pub(super) const PROTOCOL_VERSION: u8 = 2;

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
    Hello {
        version: u8,
    },
    LobbySettings(Settings),
    /// Confirms that the settings have arrived, or a `Rematch`.
    Ready,
    Countdown(u8),
    GameStart,
    GarbageAttack(GarbageAttack),
    BoardState(BoardSnapshot),
    PlayerDead,
    MatchResult(MatchOutcome),
    /// The next match begins once both have said so.
    Rematch,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Queue;

    /// Exactly what is sent. Changing any of this calls for a new `PROTOCOL_VERSION`.
    #[test]
    fn the_wire_format_is_that_of_version_2() {
        let snapshot = BoardSnapshot {
            board: vec![0, 1, 8],
            current_cells: vec![(-1, 4), (0, 5)],
            current_kind: 2,
            lines: 7,
            pending_garbage: 3,
            queue: Queue {
                next: vec![6, 0],
                hold: Some(1),
                hold_used: true,
            },
        };
        let attack = GarbageAttack {
            lines: 4,
            hole_column: 2,
        };
        assert_eq!(PROTOCOL_VERSION, 2);
        for (message, json) in [
            (
                NetMessage::Hello { version: 2 },
                r#"{"Hello":{"version":2}}"#,
            ),
            (
                NetMessage::LobbySettings(Settings::default()),
                r#"{"LobbySettings":{"level":1,"marathon_goal":150,"sprint_goal":40,"ultra_time":120,"level_cap":15,"classic_level":0,"ghost":true,"clear_delay_ms":300,"next_count":6,"bag_randomizer":true,"srs_enabled":true,"hold_enabled":true,"lock_delay_ms":500,"move_reset":15,"entry_delay_ms":100,"slide_delay_ms":167,"slide_step_ms":33,"drop_step_ms":33}}"#,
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
                r#"{"BoardState":{"board":[0,1,8],"current_cells":[[-1,4],[0,5]],"current_kind":2,"lines":7,"pending_garbage":3,"queue":{"next":[6,0],"hold":1,"hold_used":true}}}"#,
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
            (NetMessage::Rematch, r#""Rematch""#),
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
