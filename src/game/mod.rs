//! The rules of the game. Nothing in here reads a clock or does I/O: callers pass in the current
//! game time and get back the events to react to.

mod board;
mod control;
mod garbage;
mod movement;
mod piece;
mod scoring;
mod settings;
mod snapshot;
mod types;

#[cfg(test)]
pub(crate) mod tests;

use std::collections::VecDeque;
use std::time::Duration;

use board::Board;
use control::{Buffered, HeldKeys};
use garbage::GarbageQueue;
use movement::{LastMove, LockTimer};
use piece::{Bag, Piece};

pub use control::Action;
pub use garbage::GarbageAttack;
pub use piece::{
    BOARD_WIDTH, BUFFER_HEIGHT, EMPTY, GARBAGE_CELL, KIND_COUNT, PIECE_STATES, VISIBLE_HEIGHT,
};
pub use scoring::{ClearAction, Spin};
pub use settings::{Handling, Setting, Settings};
pub use snapshot::{BoardSnapshot, Queue};
pub use types::{Event, GameMode, Lock, Phase};

/// Steps of the line clear animation.
const FLASH_STEPS: u32 = 3;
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
    bag: Bag,
    last_move: LastMove,
    lock: LockTimer,
    last_fall: Duration,
    held: HeldKeys,
    buffered: Buffered,
    /// Drops that lock a piece are ignored until then.
    drops_from: Duration,
    /// Consecutive pieces that cleared lines.
    streak: u32,
    back_to_back: bool,
    /// The latest line clear or T-spin and when it happened.
    last_action: Option<(ClearAction, Duration)>,
    /// Garbage waiting for the next piece that locks without clearing a line.
    incoming: GarbageQueue,
}

impl Game {
    pub fn new(mode: GameMode, settings: &Settings) -> Self {
        Self::seeded(mode, settings, rand::random())
    }

    /// Games with the same seed deal the same pieces.
    pub fn seeded(mode: GameMode, settings: &Settings, seed: u64) -> Self {
        // Sprint and Ultra always run at level 1.
        let level = match mode {
            GameMode::Sprint | GameMode::Ultra => 1,
            GameMode::Marathon | GameMode::Endless | GameMode::Versus => settings.level,
        };
        let mut bag = Bag::new(settings.bag_randomizer, seed);
        let current = Piece::new(bag.next());
        let next_queue = (0..settings.next_count).map(|_| bag.next()).collect();
        Self {
            mode,
            settings: *settings,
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
            bag,
            last_move: LastMove::Fall,
            lock: LockTimer::new(&current),
            last_fall: Duration::ZERO,
            held: HeldKeys::default(),
            buffered: Buffered::default(),
            drops_from: Duration::ZERO,
            streak: 0,
            back_to_back: false,
            last_action: None,
            incoming: GarbageQueue::default(),
        }
    }

    /// Advances the game to `now`.
    pub fn update(&mut self, now: Duration) -> Vec<Event> {
        let mut events = Vec::new();
        self.set_time(now);
        // One thing can lead straight to the next, like landing and locking without a lock delay.
        while self.next_deadline().is_some_and(|due| due <= now) {
            self.step(&mut events);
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
                    self.apply_gravity();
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
                    self.phase = if self.board.reaches_buffer() {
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
            // Every flash is a reason to draw. `step` only gets to run after the last one.
            Phase::Clearing { since, .. } => {
                *since + self.flash_time() * (self.flash_step(*since) + 1).min(FLASH_STEPS)
            }
            Phase::Rising { risen, since, .. } => *since + GARBAGE_ROW_TIME * (*risen as u32 + 1),
            Phase::Entry { since } => *since + ms(self.settings.entry_delay_ms),
            Phase::Over => return None,
        };
        Some(self.time_limit().map_or(phase, |limit| phase.min(limit)))
    }

    fn set_time(&mut self, now: Duration) {
        self.time = now;
        if self.time_limit().is_some_and(|limit| now >= limit) {
            self.phase = Phase::Over;
        }
    }

    /// How long each step of the line clear animation lasts.
    fn flash_time(&self) -> Duration {
        ms(self.settings.clear_delay_ms) / FLASH_STEPS
    }

    fn flash_step(&self, since: Duration) -> u32 {
        (self.time.saturating_sub(since).as_nanos() / self.flash_time().as_nanos()) as u32
    }

    /// Rows being cleared and the animation step (0-2) they are in.
    pub fn flashing_rows(&self) -> Option<(&[usize], u32)> {
        match &self.phase {
            Phase::Clearing { rows, since } => Some((rows, self.flash_step(*since))),
            _ => None,
        }
    }

    pub fn receive_attack(&mut self, attack: GarbageAttack) {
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

    /// Whether the line goal of Marathon or Sprint was reached.
    pub fn cleared(&self) -> bool {
        self.finished_at.is_some()
    }

    /// Lines to clear in modes that end after a number of them.
    pub fn goal(&self) -> Option<u32> {
        match self.mode {
            GameMode::Marathon => Some(self.settings.marathon_goal),
            GameMode::Sprint => Some(self.settings.sprint_goal),
            GameMode::Ultra | GameMode::Endless | GameMode::Versus => None,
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

    /// The last action, for as long as it is worth showing.
    pub fn recent_action(&self) -> Option<&ClearAction> {
        const SHOWN_FOR: Duration = Duration::from_secs(3);
        let (action, at) = self.last_action.as_ref()?;
        (self.time.saturating_sub(*at) < SHOWN_FOR).then_some(action)
    }
}
