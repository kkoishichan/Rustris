use std::time::Duration;

use super::{Event, Game, Phase};

/// How long left or right is held before the piece starts to slide (delayed auto shift).
const SLIDE_DELAY: Duration = Duration::from_millis(167);
/// Time between the steps of a piece that slides or drops softly (auto repeat rate).
const REPEAT_INTERVAL: Duration = Duration::from_millis(33);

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
    fn press(&mut self, action: Action, now: Duration) {
        match action {
            Action::Left | Action::Right => {
                self.release(action, now);
                let next = now + SLIDE_DELAY;
                self.shifts.push(HeldKey { action, next });
            }
            Action::SoftDrop => {
                let next = now + REPEAT_INTERVAL;
                self.soft_drop = Some(HeldKey { action, next });
            }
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

    /// The next piece is seen at the top, even if soft drop has been held down since the last one.
    fn delay_soft_drop(&mut self, now: Duration) {
        if let Some(key) = &mut self.soft_drop {
            key.next = now + REPEAT_INTERVAL;
        }
    }

    pub fn next_repeat(&self) -> Option<Duration> {
        let effective = self.shifts.last().into_iter().chain(&self.soft_drop);
        effective.map(|key| key.next).min()
    }

    /// An action that is due. One that has been due for a while comes up several times in a row.
    fn take_due(&mut self, now: Duration) -> Option<Action> {
        let mut effective = self
            .shifts
            .last_mut()
            .into_iter()
            .chain(&mut self.soft_drop);
        let key = effective.find(|key| key.next <= now)?;
        key.next += REPEAT_INTERVAL;
        Some(key.action)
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
        let mut events = Vec::new();
        self.set_time(now);
        self.held.press(action, now);
        if self.phase == Phase::Falling {
            self.perform(action, &mut events);
        } else {
            self.buffered.add(action);
        }
        events
    }

    /// The key for an action is up again.
    pub fn release(&mut self, action: Action, now: Duration) {
        self.held.release(action, now);
    }

    /// Whether the game would need to know that the key for this action is down, but does not.
    pub fn misses(&self, action: Action) -> bool {
        self.held.misses(action)
    }

    fn perform(&mut self, action: Action, events: &mut Vec<Event>) {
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
                if self.hold_piece() {
                    events.push(Event::Held);
                }
            }
            Action::SoftDrop => {
                if self.descend() {
                    self.score = self.score.saturating_add(1);
                }
            }
            Action::HardDrop => {
                while self.descend() {
                    self.score = self.score.saturating_add(2);
                }
                events.push(Event::HardDropped);
                self.lock_piece(events);
            }
        }
    }

    /// Repeats the action of a held key if that is due.
    pub(super) fn repeat_held_key(&mut self, events: &mut Vec<Event>) {
        if let Some(action) = self.held.take_due(self.time) {
            self.perform(action, events);
        }
    }

    /// Brings in the next piece and applies what was pressed while waiting for it.
    pub(super) fn enter_next_piece(&mut self, events: &mut Vec<Event>) {
        let buffered = std::mem::take(&mut self.buffered);
        self.spawn_next();
        self.held.delay_soft_drop(self.time);
        // This can even save the game, if there is no room for the next piece but for the held one.
        if buffered.hold {
            self.perform(Action::Hold, events);
        }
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
