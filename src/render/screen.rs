use std::time::Duration;

use super::duel::Duel;
use super::panel::Menu;
use crate::game::{Game, GameMode};
use crate::storage::{ScoreRecord, Statistics};

/// What there is to see, whatever it looks like.
pub enum Screen<'a> {
    /// The first item of the menu starts a game, the others lead to everything else.
    Main(MainMenu<'a>, Menu<'a>),
    /// A menu or a message.
    Panel(Menu<'a>),
    /// The settings for games in this mode, which start with this level or have reached it.
    Settings(GameMode, u32, Menu<'a>),
    /// The leaderboard of a mode, best result first. The menu has a title, but nothing to choose.
    Records(ModeSlide, &'a [ScoreRecord], Menu<'a>),
    /// What the player has done so far. The same goes for the menu.
    Statistics(Overview<'a>, Menu<'a>),
    /// What the keys do, and what else is good to know. Those texts come in parts, which are below each
    /// other in a narrow window.
    Controls(Menu<'a>, &'a [&'a [&'a str]]),
    /// Waiting for somebody to join, with such a menu as well.
    Lobby(Lobby<'a>, Menu<'a>),
    /// A game for one player.
    Solo(&'a Game, SoloState<'a>),
    /// A match.
    Duel(&'a Duel<'a>, DuelState<'a>),
}

/// The one of several modes that can be seen, or something else that is among them.
#[derive(Clone, Copy)]
pub struct Slide<T> {
    pub mode: T,
    /// How long ago the player has turned to it, and whether it is the one after the last one that
    /// could be seen, not the one before it.
    pub arrival: Option<(bool, Duration)>,
}

pub type ModeSlide = Slide<GameMode>;

/// What the player has done so far, in one mode or in all of them.
pub struct Overview<'a> {
    pub slide: Slide<Option<GameMode>>,
    /// The mode that the player comes from. All of them together have no place of their own.
    pub home: GameMode,
    pub statistics: &'a Statistics,
}

/// What the main menu says about the mode that is selected.
pub struct MainMenu<'a> {
    pub mode: ModeSlide,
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
    /// The result, beside the last board.
    Over { ending: Ending, menu: Menu<'a> },
}

/// How a game for one player has ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    Lost,
    /// The goal has been reached, the time is up, or the player has had enough.
    Done,
    /// However that was, something has been better than ever before.
    Record,
}

/// What is going on in a match.
pub enum DuelState<'a> {
    /// How many seconds are left, once the host has told. The player may have been asked whether to
    /// leave already.
    Countdown { count: Option<u8>, is_leaving: bool },
    /// These are the keys to press. A match against a bot may wait until the player is ready.
    Playing { is_waiting: bool, keys: &'a str },
    /// The match goes on while the player looks at a menu.
    Menu(Menu<'a>),
    /// `won` is `None` if nobody has lost, or if a new record matters more.
    Over { won: Option<bool>, menu: Menu<'a> },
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
            | Self::Records(_, _, menu)
            | Self::Statistics(_, menu)
            | Self::Controls(menu, _)
            | Self::Lobby(_, menu)
            | Self::Solo(_, SoloState::Paused(menu) | SoloState::Over { menu, .. })
            | Self::Duel(_, DuelState::Menu(menu) | DuelState::Over { menu, .. }) => {
                &menu.content.keys
            }
            Self::Solo(_, SoloState::Playing { keys, .. })
            | Self::Duel(_, DuelState::Playing { keys, .. }) => keys,
            Self::Duel(_, DuelState::Countdown { is_leaving, .. }) => {
                if *is_leaving {
                    "Esc again to leave"
                } else {
                    "Esc Cancel"
                }
            }
        }
    }
}
