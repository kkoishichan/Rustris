use std::time::Duration;

use super::board::Board;
use super::field::Field;
use super::piece::{BOARD_HEIGHT, Piece};
use super::{Event, Game, GameMode, Phase, classic, ms};

/// Gravity acts at most 60 times a second; faster levels fall several rows at a time.
const MIN_FALL_STEP: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// Pieces this fast (20 rows per step) reach the floor at once.
const INSTANT_ROW_TIME: Duration = Duration::from_nanos(1_000_000_000 / 60 / 20);
/// Gravity has peaked by this level. Far above it the guideline formula turns negative.
const MAX_GRAVITY_LEVEL: u32 = 20;

/// How a piece got to where it is. This decides about T-spins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum LastMove {
    Fall,
    Shift,
    Rotate {
        /// Only the last and longest of the wall kicks made the piece fit.
        far_kick: bool,
    },
}

/// Countdown until a landed piece locks.
pub(super) struct LockTimer {
    /// Whether the piece has touched the ground.
    landed: bool,
    /// When the countdown started. It does not run while a kick has lifted the piece up again.
    since: Option<Duration>,
    /// How often shifting or rotating has restarted the countdown.
    resets: u32,
    /// Deepest row that any part of the piece has reached. Below it, there is a fresh countdown.
    lowest_row: i32,
}

impl LockTimer {
    pub fn new(piece: &Piece) -> Self {
        Self {
            landed: false,
            since: None,
            resets: 0,
            lowest_row: piece.bottom(),
        }
    }
}

impl Game {
    fn take_next(&mut self) -> usize {
        let fresh = self.dealer.next();
        match self.next_queue.pop_front() {
            Some(kind) => {
                self.next_queue.push_back(fresh);
                kind
            }
            None => fresh,
        }
    }

    /// Puts a new piece at the top. If there is no room for it, the game is over.
    pub(super) fn spawn(&mut self, kind: usize) {
        if std::mem::take(&mut self.drops_garbage) {
            self.board.remove_garbage();
        }
        let entry = match self.mode {
            // Even without any room, it can still get away as long as it does not lock.
            GameMode::Classic => Some(self.mode.new_piece(kind)),
            _ => self.board.entry(kind),
        };
        self.phase = if entry.is_some() {
            Phase::Falling
        } else {
            Phase::Over
        };
        self.current = entry.unwrap_or(Piece::new(kind));
        self.last_move = LastMove::Fall;
        self.last_fall = self.time;
        self.lock = LockTimer::new(&self.current);
        self.pushed_rows = 0;
        self.delay_soft_drop();
        self.notice_landing();
    }

    pub(super) fn spawn_next(&mut self) {
        let kind = self.take_next();
        self.hold_used = false;
        self.spawn(kind);
    }

    /// Goes on with an empty board if there was no room for the piece, unless the game can be lost.
    pub(super) fn make_room(&mut self, events: &mut Vec<Event>) {
        if self.phase == Phase::Over && !self.mode.can_be_lost() {
            self.empty_board(events);
            self.spawn(self.current.kind);
        }
    }

    /// Takes everything off the board.
    pub(super) fn empty_board(&mut self, events: &mut Vec<Event>) {
        let stack = std::mem::replace(&mut self.board, Board::new());
        self.history.stack = Some((stack, self.time));
        events.push(Event::Emptied);
    }

    pub(super) fn hold_piece(&mut self, events: &mut Vec<Event>) -> bool {
        if !self.settings.hold_enabled || self.hold_used {
            return false;
        }
        let kind = match self.hold.replace(self.current.kind) {
            Some(held) => held,
            None => self.take_next(),
        };
        self.hold_used = true;
        self.spawn(kind);
        self.make_room(events);
        true
    }

    fn try_move(&mut self, target: Piece, by: LastMove) -> bool {
        if !self.board.fits(&target) {
            return false;
        }
        self.current = target;
        self.last_move = by;
        if target.bottom() > self.lock.lowest_row {
            self.lock = LockTimer::new(&target);
        } else if by != LastMove::Fall {
            self.restart_lock_timer();
        }
        self.notice_landing();
        true
    }

    /// Moving a piece that has landed restarts the countdown, as often as the settings allow. After
    /// that it keeps running, even if a wall kick lifts the piece off the ground.
    fn restart_lock_timer(&mut self) {
        let resets = self.lock.resets;
        if self.lock.landed && self.settings.move_reset.is_none_or(|limit| resets < limit) {
            self.lock.resets += 1;
            self.lock.since = None;
        }
    }

    /// Starts the countdown if the piece is on the ground.
    fn notice_landing(&mut self) {
        if self.board.is_on_ground(&self.current) {
            self.lock.landed = true;
            self.lock.since.get_or_insert(self.time);
        }
    }

    pub(super) fn shift(&mut self, direction: i32) -> bool {
        self.try_move(self.current.moved(0, direction), LastMove::Shift)
    }

    pub(super) fn descend(&mut self) -> bool {
        self.try_move(self.current.moved(1, 0), LastMove::Fall)
    }

    pub(super) fn rotate(&mut self, clockwise: bool) -> bool {
        let turned = match self.mode {
            // It either fits right there or not at all.
            GameMode::Classic => {
                classic::turned(self.current, clockwise).map(|piece| (piece, false))
            }
            _ => {
                let has_kicks = self.settings.srs_enabled;
                self.board.turn(self.current, clockwise, has_kicks)
            }
        };
        turned.is_some_and(|(piece, far_kick)| self.try_move(piece, LastMove::Rotate { far_kick }))
    }

    /// Where the falling piece would land.
    pub fn ghost(&self) -> Piece {
        self.board.landing(self.current)
    }

    /// Time a piece takes to fall one row.
    fn row_time(&self) -> Duration {
        if self.mode == GameMode::Classic {
            return classic::row_time(self.level);
        }
        // The formula of the guideline.
        let n = f64::from(self.own_level().clamp(1, MAX_GRAVITY_LEVEL) - 1);
        Duration::from_secs_f64((0.8 - n * 0.007).powf(n))
    }

    pub(super) fn next_fall(&self) -> Duration {
        self.last_fall + self.row_time().max(MIN_FALL_STEP)
    }

    pub(super) fn apply_gravity(&mut self, events: &mut Vec<Event>) {
        if self.time < self.next_fall() {
            return;
        }
        let row_time = self.row_time();
        // A program that was suspended does not make up for all of the lost time.
        let waited = (self.time - self.last_fall).min(2 * row_time.max(MIN_FALL_STEP));
        let rows = if row_time <= INSTANT_ROW_TIME {
            BOARD_HEIGHT as u128
        } else {
            waited.as_nanos() / row_time.as_nanos()
        };
        self.last_fall = self.time;
        for _ in 0..rows {
            if !self.descend() {
                if self.mode == GameMode::Classic {
                    if self.level >= classic::FAST_LEVEL {
                        // The console always takes the last push for the one that has met the ground.
                        self.pushed_rows = self.pushed_rows.saturating_sub(1);
                    }
                    self.settle(events);
                }
                return;
            }
        }
        // Keep the fraction of a row that is left over, or levels above 13 fall too slowly.
        let leftover = waited.as_nanos() % row_time.as_nanos();
        self.last_fall -= Duration::from_nanos(leftover as u64);
    }

    /// When the piece locks if nothing moves it. `None` while it is in the air, or if only hard
    /// drops lock it.
    pub(super) fn lock_deadline(&self) -> Option<Duration> {
        let since = self.lock.since?;
        let delay = ms(self.settings.lock_delay_ms?);
        let is_on_ground = self.board.is_on_ground(&self.current);
        is_on_ground.then_some(since + delay)
    }
}
