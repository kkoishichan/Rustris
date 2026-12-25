//! The rules of the game. Nothing in here reads a clock or does I/O: callers pass in the current
//! game time and get back the events to react to.

mod board;
mod classic;
mod control;
mod field;
mod garbage;
mod history;
mod movement;
mod piece;
mod progress;
mod scoring;
mod settings;
mod snapshot;
mod tally;
mod types;

#[cfg(test)]
pub(crate) mod tests;

use std::collections::VecDeque;
use std::time::Duration;

use board::Board;
use classic::Charge;
use control::{Buffered, HeldKeys};
use garbage::GarbageQueue;
use history::History;
use movement::{LastMove, LockTimer};
use piece::{Deal, Dealer};

pub use classic::COUNTING_ORDER;
pub use control::Action;
pub use field::Field;
pub use garbage::{GarbageAttack, calculate_attack};
pub use history::HardDrop;
pub use piece::{
    BOARD_HEIGHT, BOARD_WIDTH, BUFFER_HEIGHT, EMPTY, GARBAGE_CELL, KIND_COUNT, KIND_I, KIND_S,
    KIND_T, KIND_Z, MAX_NEXT_COUNT, PIECE_STATES, Piece, VISIBLE_HEIGHT,
};
pub use progress::Progress;
pub use scoring::{Chain, ClearAction, Spin};
pub use settings::{Handling, Setting, Settings};
pub use snapshot::{BoardSnapshot, Queue};
pub use tally::Tally;
pub use types::{Event, GameMode, Lock, Phase};

/// Blocks in this many rows from the top are a danger.
pub const DANGER_ROWS: usize = 5;
/// When so little time is left, every second of it counts.
pub const LAST_SECONDS: u64 = 10;

const GARBAGE_ROW_TIME: Duration = Duration::from_millis(40);
/// For how long drops that lock a piece are ignored after a lock delay has run out. They were meant
/// for that piece, not for the next, which may be there already.
const LATE_DROP_TIME: Duration = Duration::from_millis(100);

/// For values from the settings.
fn ms(millis: u32) -> Duration {
    Duration::from_millis(millis.into())
}

pub struct Game {
    pub mode: GameMode,
    pub settings: Settings,
    pub phase: Phase,
    board: Board,
    pub current: Piece,
    pub next_queue: VecDeque<usize>,
    pub hold: Option<usize>,
    pub hold_used: bool,
    pub score: u32,
    pub lines: u32,
    pub level: u32,
    /// Game time as of the last `press` or `update`.
    time: Duration,
    /// When the line goal was reached. The clock shown to the player stops there.
    finished_at: Option<Duration>,
    dealer: Dealer,
    last_move: LastMove,
    lock: LockTimer,
    last_fall: Duration,
    held: HeldKeys,
    buffered: Buffered,
    /// Drops that lock a piece are ignored until then.
    drops_from: Duration,
    pub chain: Chain,
    history: History,
    /// Garbage waiting for the next piece that locks without clearing a line.
    incoming: GarbageQueue,
    /// Whether all garbage leaves the board when the next piece comes in.
    drops_garbage: bool,
    /// Only for the rules of the console: how close a held direction is to its next step, and how many
    /// rows the present soft drop has pushed the piece down.
    charge: Charge,
    pushed_rows: u32,
    tally: Tally,
}

impl Game {
    pub fn new(mode: GameMode, settings: &Settings) -> Self {
        Self::seeded(mode, settings, rand::random())
    }

    /// Games with the same seed deal the same pieces.
    pub fn seeded(mode: GameMode, settings: &Settings, seed: u64) -> Self {
        let settings = settings.in_mode(mode);
        // Some modes stay at level 1 all the time.
        let level = match mode {
            GameMode::Sprint | GameMode::Ultra | GameMode::Zen => 1,
            GameMode::Marathon
            | GameMode::Endless
            | GameMode::Classic
            | GameMode::Challenge
            | GameMode::Versus => settings.level,
        };
        let deal = match mode {
            GameMode::Classic => Deal::Classic,
            _ if settings.bag_randomizer => Deal::Bag,
            _ => Deal::Random,
        };
        let mut dealer = Dealer::new(deal, seed);
        let current = mode.new_piece(dealer.next());
        let next_queue = (0..settings.next_count).map(|_| dealer.next()).collect();
        Self {
            mode,
            settings,
            phase: Phase::Falling,
            board: Board::new(),
            current,
            next_queue,
            hold: None,
            hold_used: false,
            score: 0,
            lines: 0,
            level,
            time: Duration::ZERO,
            finished_at: None,
            dealer,
            last_move: LastMove::Fall,
            lock: LockTimer::new(&current),
            last_fall: Duration::ZERO,
            held: HeldKeys::default(),
            buffered: Buffered::default(),
            drops_from: Duration::ZERO,
            chain: Chain::default(),
            history: History::default(),
            incoming: GarbageQueue::default(),
            drops_garbage: false,
            charge: Charge::new(&settings),
            pushed_rows: 0,
            tally: Tally::default(),
        }
    }

    /// Advances the game to `now`.
    pub fn update(&mut self, now: Duration) -> Vec<Event> {
        let mut events = Vec::new();
        self.set_time(now);
        // One thing can lead straight to the next, like landing and locking without a lock delay.
        while self.next_deadline().is_some_and(|due| due <= now) {
            self.step(&mut events);
            if self.mode == GameMode::Classic {
                self.mind_charge(now);
            }
        }
        events
    }

    /// Does what is due in the current phase.
    fn step(&mut self, events: &mut Vec<Event>) {
        let now = self.time;
        match &mut self.phase {
            Phase::Falling => {
                // A slide without an interval is complete before the piece locks.
                if self.repeat_held_key(events) {
                    return;
                }
                if self.lock_deadline().is_some_and(|deadline| now >= deadline) {
                    self.drops_from = now + LATE_DROP_TIME;
                    self.lock_piece(events);
                } else {
                    self.apply_gravity(events);
                }
            }
            Phase::Clearing { rows, .. } => {
                self.board.remove_rows(rows);
                self.phase = Phase::Entry { since: now };
            }
            Phase::Rising {
                holes,
                risen,
                since,
            } => {
                self.board.push_garbage(holes[*risen]);
                *risen += 1;
                if *risen == holes.len() {
                    // The entry delay runs while the garbage rises.
                    let since = *since;
                    // There is room again as soon as the garbage of a beaten opponent is gone.
                    self.phase = if self.board.reaches_buffer() && !self.drops_garbage {
                        Phase::Over
                    } else {
                        Phase::Entry { since }
                    };
                }
            }
            Phase::Entry { .. } => {
                if self.cleared() {
                    self.phase = Phase::Over;
                } else {
                    self.enter_next_piece(events);
                }
            }
            Phase::Over => {}
        }
    }

    /// Game time at which `update` next has something to do. Always in the future right after an
    /// `update`, so waiting for it never turns into a busy loop.
    pub fn next_deadline(&self) -> Option<Duration> {
        let phase = match &self.phase {
            Phase::Falling => [
                self.lock_deadline(),
                self.next_repeat().map(|(next, _)| next),
            ]
            .into_iter()
            .flatten()
            .fold(self.next_fall(), Duration::min),
            Phase::Clearing { since, .. } => *since + ms(self.settings.clear_delay_ms),
            Phase::Rising { risen, since, .. } => *since + GARBAGE_ROW_TIME * (*risen as u32 + 1),
            Phase::Entry { since } => *since + self.entry_delay(),
            Phase::Over => return None,
        };
        Some(self.time_limit().map_or(phase, |limit| phase.min(limit)))
    }

    /// How long it takes from one piece to the next.
    fn entry_delay(&self) -> Duration {
        match self.mode {
            GameMode::Classic => classic::entry_delay(&self.current),
            _ => ms(self.settings.entry_delay_ms),
        }
    }

    fn set_time(&mut self, now: Duration) {
        self.time = now;
        if self.time_limit().is_some_and(|limit| now >= limit) {
            self.phase = Phase::Over;
        }
    }

    /// Full rows that are about to go, and how much of the time until then has passed, from 0 to 1.
    pub fn clearing(&self) -> Option<(&[usize], f32)> {
        let Phase::Clearing { rows, since } = &self.phase else {
            return None;
        };
        let passed = self.time.saturating_sub(*since);
        let delay = ms(self.settings.clear_delay_ms);
        Some((rows, passed.div_duration_f32(delay).min(1.0)))
    }

    /// What the player has done so far.
    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// How many pieces of a kind have come in, the one in play included.
    pub fn dealt(&self, kind: usize) -> u32 {
        // By the rules of the console, a game is over when a piece has not found any room.
        let has_not_locked = matches!(self.phase, Phase::Falling | Phase::Over);
        self.tally.pieces[kind] + u32::from(has_not_locked && self.current.kind == kind)
    }

    pub fn receive_attack(&mut self, attack: GarbageAttack) {
        self.history.attack = Some((attack.lines, self.time));
        self.incoming.push(attack);
    }

    /// Garbage that will still hit this board: queued plus not yet risen.
    pub fn pending_garbage(&self) -> u32 {
        let rising = match &self.phase {
            Phase::Rising { holes, risen, .. } => holes.len() - risen,
            _ => 0,
        };
        self.incoming.total_pending() + rising as u32
    }

    /// The board, for whoever has to find out where a piece can go.
    pub fn field(&self) -> &impl Field {
        &self.board
    }

    /// Whether the stack is so high that the game may be over soon.
    pub fn is_in_danger(&self) -> bool {
        let rows = &self.board.visible_rows()[..DANGER_ROWS];
        self.mode.can_be_lost() && rows.iter().flatten().any(|&cell| cell != EMPTY)
    }

    /// What the level means for the pieces and points of the player. In Challenge, it says how good the
    /// opponent is.
    fn own_level(&self) -> u32 {
        match self.mode {
            GameMode::Challenge => 1,
            _ => self.level,
        }
    }

    /// Whether the line goal of Marathon or Sprint was reached.
    pub fn cleared(&self) -> bool {
        self.finished_at.is_some()
    }

    /// Whether it has a score that can be compared to others. Whoever only pushes the first piece down
    /// a bit has not played.
    pub fn has_points(&self) -> bool {
        self.score > 0 && self.tally.total_pieces() > 0
    }

    /// Lines to clear in modes that end after a number of them.
    pub fn goal(&self) -> Option<u32> {
        match self.mode {
            GameMode::Marathon => Some(self.settings.marathon_goal),
            GameMode::Sprint => Some(self.settings.sprint_goal),
            GameMode::Ultra
            | GameMode::Endless
            | GameMode::Classic
            | GameMode::Zen
            | GameMode::Challenge
            | GameMode::Versus => None,
        }
    }

    fn time_limit(&self) -> Option<Duration> {
        (self.mode == GameMode::Ultra).then(|| Duration::from_secs(self.settings.ultra_time.into()))
    }

    /// Play time. Stands still once the line goal is reached.
    pub fn elapsed(&self) -> Duration {
        self.finished_at.unwrap_or(self.time)
    }

    pub fn time_remaining(&self) -> Option<Duration> {
        Some(self.time_limit()?.saturating_sub(self.time))
    }
}
