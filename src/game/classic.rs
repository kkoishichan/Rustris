//! The rules of a game console from 1989, the Nintendo Entertainment System, where they differ from
//! those of today.
//!
//! There is no hold, no hard drop, no ghost and no wall kick. A piece locks as soon as it cannot fall
//! any further, and what is pressed before the next one comes in has no effect. Everything happens in
//! time with the pictures on the screen, so whatever takes time takes a number of them.

use std::time::Duration;

use rand::Rng;

use super::field::Field;
use super::piece::{
    BUFFER_HEIGHT, KIND_COUNT, KIND_I, KIND_J, KIND_L, KIND_O, KIND_S, KIND_T, KIND_Z, Piece,
    VISIBLE_HEIGHT,
};
use super::scoring::{ClearAction, LINES_PER_LEVEL, Spin};
use super::{Action, Event, Game, Handling, Phase, Settings};

/// Time from one picture to the next. There are 60.0988 of them in a second.
pub(super) const FRAME: Duration = Duration::from_nanos(16_639_263);

/// How many pictures a piece stays in a row, by level. From there on it is two, and one from
/// `FASTEST_LEVEL` on.
const ROW_FRAMES: [u32; 19] = [
    48, 43, 38, 33, 28, 23, 18, 13, 8, 6, 5, 5, 5, 4, 4, 4, 3, 3, 3,
];
const FASTEST_LEVEL: u32 = 29;
/// From here on, a piece that is pushed down falls by itself just as fast.
pub(super) const FAST_LEVEL: u32 = ROW_FRAMES.len() as u32;

/// The order in which the console shows how many pieces of each kind there have been.
pub const COUNTING_ORDER: [usize; KIND_COUNT] =
    [KIND_T, KIND_J, KIND_Z, KIND_O, KIND_S, KIND_L, KIND_I];

/// What the program of the console calls each of them as it comes in, in the same order. It knows every
/// piece in every position by a number.
const NUMBERS: [usize; KIND_COUNT] = [2, 7, 8, 10, 11, 14, 18];

/// What one, two, three and four lines at once are worth at level 0. At every other level, it is that
/// much more often.
const POINTS: [u32; 4] = [40, 100, 300, 1200];

/// What the settings are, whatever the player has chosen for other modes. Only the level is up to them.
pub(super) fn settings(level: u32) -> Settings {
    let ms = |frames: f64| (1000.0 * FRAME.as_secs_f64() * frames).round() as u32;
    Settings {
        level,
        classic_level: level,
        level_cap: None,
        ghost: false,
        // Every fourth picture that the console draws, a full row loses two blocks. So it depends on
        // when that begins: it can be as short as 17 of them and as long as 20.
        clear_delay_ms: ms(18.5),
        next_count: 1,
        bag_randomizer: false,
        srs_enabled: false,
        hold_enabled: false,
        lock_delay_ms: None,
        handling: Handling {
            slide_delay_ms: ms(16.0),
            slide_step_ms: ms(6.0),
            drop_step_ms: ms(2.0),
        },
        ..Settings::default()
    }
}

/// Chooses the piece that comes after `last`: a die with eight sides, one of them blank. If it shows
/// that or the last piece again, it is cast once more, and then anything goes. That time, the console
/// adds the number of the last piece, so some of them follow each other a little more often than
/// others.
pub(super) fn draw(rng: &mut impl Rng, last: Option<usize>) -> usize {
    let last = last.and_then(|last| COUNTING_ORDER.iter().position(|&kind| kind == last));
    let mut cast = || rng.gen_range(0..=KIND_COUNT);
    let mut place = cast();
    if place == KIND_COUNT || Some(place) == last {
        place = (cast() + last.map_or(0, |last| NUMBERS[last])) % KIND_COUNT;
    }
    COUNTING_ORDER[place]
}

/// A new piece comes in right at the top, with its flat side up.
pub(super) fn entering(kind: usize) -> Piece {
    let piece = Piece {
        row: BUFFER_HEIGHT as i32,
        ..Piece::new(kind)
    };
    match kind {
        KIND_I | KIND_O => piece,
        _ => Piece {
            rotation: 2,
            ..piece.moved(0, 1)
        },
    }
}

/// A piece after a turn. I, S and Z only have two positions, so that both ways lead to the same one.
pub(super) fn turned(piece: Piece, clockwise: bool) -> Option<Piece> {
    let to = |rotation, rows| {
        Some(Piece {
            rotation,
            ..piece.moved(rows, 0)
        })
    };
    match (piece.kind, piece.rotation) {
        (KIND_O, _) => None,
        (KIND_I, 0) => to(1, -1),
        (KIND_I, _) => to(0, 1),
        (KIND_S | KIND_Z, rotation) => to(3 - rotation, 0),
        (_, rotation) => to((rotation + if clockwise { 1 } else { 3 }) % 4, 0),
    }
}

/// Time that a piece spends in each row.
pub(super) fn row_time(level: u32) -> Duration {
    let slow = ROW_FRAMES.get(level as usize).copied();
    FRAME * slow.unwrap_or(if level < FASTEST_LEVEL { 2 } else { 1 })
}

/// How long it takes for the next piece to come in after this one has locked. The console draws the
/// board again from there on down, four rows at a time, and does so twice.
pub(super) fn entry_delay(piece: &Piece) -> Duration {
    let is_upright_i = piece.kind == KIND_I && piece.rotation == 1;
    let centre = piece.row + i32::from(is_upright_i) - BUFFER_HEIGHT as i32;
    let rows = VISIBLE_HEIGHT as i32 - (centre - 2).max(0);
    let steps = (rows as u32).div_ceil(4);
    FRAME * (8 + 2 * steps)
}

/// The number of lines that leads from level `start` to the next one. After that, it takes ten more
/// every time.
fn first_level_up(start: u32) -> u32 {
    // That it takes less from level 10 on is a mistake in the program, but everybody plays by it.
    let intended = LINES_PER_LEVEL * (start + 1);
    intended.min((LINES_PER_LEVEL * start).saturating_sub(50).max(100))
}

/// The level that a game has reached which has begun at `start`.
pub(super) fn level(start: u32, lines: u32) -> u32 {
    match lines.checked_sub(first_level_up(start)) {
        Some(more) => start + 1 + more / LINES_PER_LEVEL,
        None => start,
    }
}

/// How much of the way to the next level is done, from 0 to 1.
pub(super) fn level_progress(start: u32, lines: u32) -> f32 {
    let first = first_level_up(start);
    match lines.checked_sub(first) {
        Some(more) => (more % LINES_PER_LEVEL) as f32 / LINES_PER_LEVEL as f32,
        None => lines as f32 / first as f32,
    }
}

/// What so many lines at once earn at a level, if there are any.
pub(super) fn clear(lines: u32, level: u32) -> Option<ClearAction> {
    let base = POINTS.get(lines.checked_sub(1)? as usize)?;
    Some(ClearAction {
        lines,
        spin: Spin::None,
        back_to_back: false,
        combo: 0,
        all_clear: false,
        points: base.saturating_mul(level + 1),
        sent: 0,
    })
}

/// How close a held direction is to pushing the piece another column.
///
/// Both directions share it, and it outlasts the piece: whoever holds one of them when the next piece
/// comes in goes on where they were. Only pressing one while a piece is in play makes it start over.
pub(super) struct Charge {
    /// How much longer it takes, as of `since`.
    left: Duration,
    /// Since when it has been building up. `None` while it stays as it is.
    since: Option<Duration>,
}

impl Charge {
    pub fn new(settings: &Settings) -> Self {
        Self {
            left: super::ms(settings.handling.slide_delay_ms),
            since: None,
        }
    }

    /// When it is complete, if nothing gets in the way.
    fn due(&self) -> Option<Duration> {
        Some(self.since? + self.left)
    }

    /// Starts over at `now`, with so much time left.
    pub fn restart(&mut self, left: Duration, now: Duration) {
        self.left = left;
        self.since = self.since.map(|_| now);
    }

    /// The key is up again. The console has not counted the picture in which it went down.
    pub fn let_go(&mut self, full: Duration) {
        if !self.left.is_zero() {
            self.left = (self.left + FRAME).min(full);
        }
    }

    /// Lets it build up from `now` on, or leaves it as it is by then.
    fn build_up(&mut self, does: bool, now: Duration) {
        if does && self.since.is_some() {
            return;
        }
        if let Some(due) = self.due() {
            self.left = due.saturating_sub(now);
        }
        self.since = does.then_some(now);
    }
}

impl Game {
    /// A key goes down on the pad of the console.
    pub(super) fn press_on_pad(&mut self, action: Action, events: &mut Vec<Event>) {
        let now = self.time;
        let is_direction = matches!(action, Action::Left | Action::Right);
        if is_direction {
            // A thumb cannot push down and to the side. What it does last counts.
            self.release(Action::SoftDrop, now);
        }
        // The console takes one step longer until it begins to push. Here, even the shortest tap does
        // so, and what follows comes at the same time as there.
        self.held
            .press(action, now, now + 2 * self.interval(action));
        self.mind_charge(now);
        if self.phase != Phase::Falling {
            return;
        }
        match action {
            Action::Left | Action::Right => {
                // At a wall, it is complete at once, so that the piece slips into the first gap.
                let left = if self.can_repeat(action) {
                    super::ms(self.settings.handling.slide_delay_ms)
                } else {
                    Duration::ZERO
                };
                self.charge.restart(left, now);
                self.perform(action, events);
            }
            Action::SoftDrop | Action::RotateCw | Action::RotateCcw => self.perform(action, events),
            Action::HardDrop | Action::Hold => {}
        }
        self.mind_charge(now);
    }

    /// Lets the charge build up only while a direction is held that has an effect.
    pub(super) fn mind_charge(&mut self, now: Duration) {
        let has_effect = self.phase == Phase::Falling && !self.held.is_dropping();
        let is_held = self.held.direction().is_some();
        self.charge.build_up(has_effect && is_held, now);
    }

    /// The held key that acts next, and when.
    pub(super) fn next_on_pad(&self) -> Option<(Duration, Action)> {
        if let Some(next) = self.held.next_drop() {
            return Some((next, Action::SoftDrop));
        }
        let direction = self.held.direction()?;
        let due = self.charge.due()?;
        // The console looks once per picture: where a piece has come to in one, it slides in the next.
        let next = if due > self.last_fall {
            due
        } else {
            self.last_fall + FRAME
        };
        self.can_repeat(direction).then_some((next, direction))
    }

    /// Soft drop takes the piece down a row. If there is no way down, it locks.
    pub(super) fn push_down(&mut self, events: &mut Vec<Event>) {
        self.last_fall = self.time;
        if self.descend() {
            self.pushed_rows += 1;
        } else {
            self.settle(events);
        }
    }

    /// The piece has come to rest. If it has not even found room, that was the last one.
    pub(super) fn settle(&mut self, events: &mut Vec<Event>) {
        if self.board.fits(&self.current) {
            self.lock_piece(events);
        } else {
            self.phase = Phase::Over;
        }
    }
}
