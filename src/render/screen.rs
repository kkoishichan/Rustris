use super::duel::Duel;
use super::panel::Menu;
use crate::game::{Game, GameMode};
use crate::storage::ScoreRecord;

/// What there is to see, whatever it looks like.
pub enum Screen<'a> {
    /// The first item of the menu starts a game, the others lead to everything else.
    Main(MainMenu<'a>, Menu<'a>),
    /// A menu or a message.
    Panel(Menu<'a>),
    /// The settings for games in this mode, which start with this level or have reached it.
    Settings(GameMode, u32, Menu<'a>),
    /// The ways to a match.
    Versus(Menu<'a>),
    /// The leaderboard of a mode, best result first.
    Records(GameMode, &'a [ScoreRecord]),
    /// What the keys do, and which release this is.
    Controls(&'a [(&'a str, &'a str)], &'a str),
    /// Waiting for somebody to join.
    Lobby(Lobby<'a>),
    /// A game for one player.
    Solo(&'a Game, SoloState<'a>),
    /// A match.
    Duel(&'a Duel<'a>, DuelState<'a>),
}

/// What the main menu says about the mode that is selected.
pub struct MainMenu<'a> {
    pub mode: GameMode,
    /// The level that a game would start with.
    pub level: u32,
    pub objective: &'a str,
    /// The best result, or why there is none.
    pub best: &'a str,
    /// Something that went wrong, if anything did.
    pub alert: &'a str,
}

/// Where others can find the host.
pub struct Lobby<'a> {
    pub ip: &'a str,
    pub port: u16,
    /// Why the last one who tried could not join. Empty if nobody has tried.
    pub error: &'a str,
}

/// What is going on in a game for one player.
pub enum SoloState<'a> {
    /// These are the keys to press. The game may wait until the player is ready.
    Playing { is_waiting: bool, keys: &'a str },
    /// All pieces are out of sight.
    Paused(Menu<'a>),
    /// `rank` is the place among the records, counted from 0.
    Over { rank: Option<usize>, menu: Menu<'a> },
}

/// What is going on in a match.
pub enum DuelState<'a> {
    /// How many seconds are left, once the host has told.
    Countdown(Option<u8>),
    Playing {
        keys: &'a str,
    },
    /// The match goes on while the player looks at a menu.
    Menu(Menu<'a>),
    Over {
        won: bool,
        menu: Menu<'a>,
    },
}

impl Screen<'_> {
    /// Whether a piece is under the player's control, so that nothing else may move it.
    pub fn is_playing(&self) -> bool {
        matches!(
            self,
            Self::Solo(_, SoloState::Playing { .. }) | Self::Duel(_, DuelState::Playing { .. })
        )
    }

    /// Which keys there are to press.
    pub(super) fn keys(&self) -> &str {
        match self {
            Self::Main(_, menu)
            | Self::Panel(menu)
            | Self::Settings(_, _, menu)
            | Self::Versus(menu)
            | Self::Solo(_, SoloState::Paused(menu) | SoloState::Over { menu, .. })
            | Self::Duel(_, DuelState::Menu(menu) | DuelState::Over { menu, .. }) => {
                &menu.content.keys
            }
            Self::Solo(_, SoloState::Playing { keys, .. })
            | Self::Duel(_, DuelState::Playing { keys }) => keys,
            Self::Records(..) => "←→ Mode   Esc Back",
            Self::Controls(..) | Self::Lobby(_) => "Esc Back",
            Self::Duel(_, DuelState::Countdown(_)) => "Esc Cancel",
        }
    }
}
