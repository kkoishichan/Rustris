use std::time::Duration;

use super::field::Field;
use super::{Event, Game, GameMode, HardDrop, Phase, classic, ms};

/// The least time for which a new piece is seen at the top, even if soft drop is being held.
const GLIMPSE: Duration = Duration::from_millis(33);
/// The same if soft drop locks a piece at once. No tap on a key takes longer than this.
const TAP: Duration = Duration::from_millis(167);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Left,
    Right,
    SoftDrop,
    HardDrop,
    RotateCw,
    RotateCcw,
    Hold,
}

/// A key that is down, and when its action happens again.
struct HeldKey {
    action: Action,
    next: Duration,
}

/// The keys that repeat for as long as they are down.
#[derive(Default)]
pub(super) struct HeldKeys {
    /// Left and right. Only the one pressed last has an effect.
    shifts: Vec<HeldKey>,
    soft_drop: Option<HeldKey>,
}

impl HeldKeys {
    /// `next` is when the action happens again if the key is still down by then.
    pub fn press(&mut self, action: Action, now: Duration, next: Duration) {
        match action {
            Action::Left | Action::Right => {
                self.release(action, now);
                self.shifts.push(HeldKey { action, next });
            }
            Action::SoftDrop => self.soft_drop = Some(HeldKey { action, next }),
            _ => {}
        }
    }

    fn release(&mut self, action: Action, now: Duration) {
        self.soft_drop.take_if(|key| key.action == action);
        let had_effect = self.shifts.last().is_some_and(|key| key.action == action);
        self.shifts.retain(|key| key.action != action);
        if let Some(key) = self.shifts.last_mut().filter(|_| had_effect) {
            // The other direction takes over, but does not make up for the time it had to wait.
            key.next = key.next.max(now);
        }
    }

    /// Whether an action repeats while its key is held, but the key does not count as down.
    fn misses(&self, action: Action) -> bool {
        match action {
            Action::Left | Action::Right => self.shifts.iter().all(|key| key.action != action),
            Action::SoftDrop => self.soft_drop.is_none(),
            _ => false,
        }
    }

    /// The direction that has an effect.
    pub fn direction(&self) -> Option<Action> {
        self.shifts.last().map(|key| key.action)
    }

    /// Whether the key for soft drops is down.
    pub fn is_dropping(&self) -> bool {
        self.soft_drop.is_some()
    }

    /// When the soft drop goes on, if its key is down.
    pub fn next_drop(&self) -> Option<Duration> {
        self.soft_drop.as_ref().map(|key| key.next)
    }

    /// The keys that have an effect at present.
    fn effective(&self) -> impl Iterator<Item = &HeldKey> {
        self.soft_drop.iter().chain(self.shifts.last())
    }

    /// Sets when an action happens again, if its key is down.
    fn schedule(&mut self, action: Action, next: Duration) {
        let mut keys = self.soft_drop.iter_mut().chain(&mut self.shifts);
        if let Some(key) = keys.find(|key| key.action == action) {
            key.next = next;
        }
    }
}

/// Actions for the next piece, from while no piece is in play.
#[derive(Default)]
pub(super) struct Buffered {
    hold: bool,
    rotation: Option<Action>,
    /// Columns to move, negative to the left.
    shift: i32,
}

impl Buffered {
    fn add(&mut self, action: Action) {
        match action {
            Action::Left => self.shift -= 1,
            Action::Right => self.shift += 1,
            Action::RotateCw | Action::RotateCcw => self.rotation = Some(action),
            Action::Hold => self.hold = true,
            // Dropping a piece before it can be seen is never intended.
            Action::SoftDrop | Action::HardDrop => {}
        }
    }
}

impl Game {
    /// The key for an action goes down at game time `now`. It counts as held until `release`.
    pub fn press(&mut self, action: Action, now: Duration) -> Vec<Event> {
        if action == Action::SoftDrop {
            self.pushed_rows = 0;
        }
        self.press_again(action, now)
    }

    /// The same for a key that may have been down all the time. Terminals that do not report releases
    /// turn a held key into many short presses.
    pub fn press_again(&mut self, action: Action, now: Duration) -> Vec<Event> {
        let mut events = Vec::new();
        self.set_time(now);
        if self.mode == GameMode::Classic {
            self.press_on_pad(action, &mut events);
            return events;
        }
        let wait = match action {
            Action::Left | Action::Right => ms(self.settings.handling.slide_delay_ms),
            _ => self.interval(action),
        };
        self.held.press(action, now, now + wait);
        if action == Action::SoftDrop && self.soft_drop_locks() && now < self.drops_from {
            // Like a hard drop, it was meant for the piece that has just locked. And where releases go
            // unreported, holding the key must not drop a piece with every repetition.
            self.delay_soft_drop();
        } else if self.phase == Phase::Falling {
            self.perform(action, &mut events);
        } else {
            self.buffered.add(action);
        }
        events
    }

    /// The key for an action is up again.
    pub fn release(&mut self, action: Action, now: Duration) {
        let slid = self.held.direction().is_some();
        self.held.release(action, now);
        if self.mode == GameMode::Classic {
            self.mind_charge(now);
            if slid && self.held.direction().is_none() && self.phase == Phase::Falling {
                self.charge
                    .let_go(ms(self.settings.handling.slide_delay_ms));
            }
        }
    }

    /// Whether the game would need to know that the key for this action is down, but does not.
    pub fn misses(&self, action: Action) -> bool {
        self.held.misses(action)
    }

    pub(super) fn perform(&mut self, action: Action, events: &mut Vec<Event>) {
        match action {
            Action::Left | Action::Right => {
                let direction = if action == Action::Left { -1 } else { 1 };
                if self.shift(direction) {
                    events.push(Event::Moved);
                }
            }
            Action::RotateCw | Action::RotateCcw => {
                if self.rotate(action == Action::RotateCw) {
                    events.push(Event::Rotated);
                }
            }
            Action::Hold => {
                if self.hold_piece(events) {
                    events.push(Event::Held);
                }
            }
            Action::SoftDrop if self.mode == GameMode::Classic => self.push_down(events),
            Action::SoftDrop => {
                while self.descend() {
                    self.score = self.score.saturating_add(1);
                    // Without an interval, the piece goes all the way.
                    if !self.interval(action).is_zero() {
                        break;
                    }
                }
            }
            Action::HardDrop if self.time < self.drops_from => {}
            Action::HardDrop => {
                let from = self.current.row;
                while self.descend() {
                    self.score = self.score.saturating_add(2);
                }
                let drop = HardDrop {
                    piece: self.current,
                    rows: self.current.row - from,
                };
                self.history.drop = Some((drop, self.time));
                events.push(Event::HardDropped);
                self.lock_piece(events);
            }
        }
    }

    /// Time between two steps of an action whose key is held.
    pub(super) fn interval(&self, action: Action) -> Duration {
        let handling = &self.settings.handling;
        ms(match action {
            Action::SoftDrop => handling.drop_step_ms,
            _ => handling.slide_step_ms,
        })
    }

    /// Whether the piece has room for one more step.
    pub(super) fn can_repeat(&self, action: Action) -> bool {
        self.board.fits(&match action {
            Action::Left => self.current.moved(0, -1),
            Action::Right => self.current.moved(0, 1),
            _ => self.current.moved(1, 0),
        })
    }

    /// The held key that acts next, and when.
    ///
    /// Without an interval, that is at once, but only while the piece can still move. The key would
    /// be due forever otherwise, and `update` would never end.
    pub(super) fn next_repeat(&self) -> Option<(Duration, Action)> {
        if self.mode == GameMode::Classic {
            return self.next_on_pad();
        }
        self.held
            .effective()
            .filter(|key| !self.interval(key.action).is_zero() || self.can_repeat(key.action))
            .map(|key| (key.next, key.action))
            // If both are due, it is the soft drop's turn. A piece that slides without an interval
            // would pass every gap in the stack otherwise.
            .min_by_key(|(next, _)| self.time.max(*next))
    }

    /// Repeats the action of a held key and returns `true` if that is due. One that has been due for
    /// a while comes up several times in a row.
    pub(super) fn repeat_held_key(&mut self, events: &mut Vec<Event>) -> bool {
        let due = self.next_repeat().filter(|(next, _)| *next <= self.time);
        if let Some((next, action)) = due {
            let interval = self.interval(action);
            self.held.schedule(action, next + interval);
            if self.mode == GameMode::Classic && action != Action::SoftDrop {
                // It makes up for a program that wakes up late, but not for the time that it was
                // blocked.
                let is_late = self.time - next < classic::FRAME;
                self.charge
                    .restart(interval, if is_late { next } else { self.time });
            }
            self.perform(action, events);
        }
        due.is_some()
    }

    /// Whether a piece locks as soon as soft drop has put it down.
    fn soft_drop_locks(&self) -> bool {
        self.interval(Action::SoftDrop).is_zero() && self.settings.lock_delay_ms == Some(0)
    }

    /// A new piece is seen at the top, even if soft drop has been held down since the last one.
    pub(super) fn delay_soft_drop(&mut self) {
        if self.mode == GameMode::Classic {
            // There, the key has to be pressed again.
            self.held.schedule(Action::SoftDrop, Duration::MAX);
            return;
        }
        let wait = if self.soft_drop_locks() {
            // Holding the key a moment too long must not drop the next pieces as well.
            TAP
        } else {
            self.interval(Action::SoftDrop).max(GLIMPSE)
        };
        self.held.schedule(Action::SoftDrop, self.time + wait);
    }

    /// Brings in the next piece and applies what was pressed while waiting for it.
    pub(super) fn enter_next_piece(&mut self, events: &mut Vec<Event>) {
        let buffered = std::mem::take(&mut self.buffered);
        self.spawn_next();
        // This can even save the game, if there is no room for the next piece but for the held one.
        if buffered.hold {
            self.perform(Action::Hold, events);
        }
        self.make_room(events);
        if self.phase != Phase::Falling {
            return;
        }
        if let Some(rotation) = buffered.rotation {
            self.perform(rotation, events);
        }
        let direction = buffered.shift.signum();
        let columns = (0..buffered.shift.abs()).take_while(|_| self.shift(direction));
        if columns.count() > 0 {
            events.push(Event::Moved);
        }
    }
}
