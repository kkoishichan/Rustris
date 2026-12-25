//! A match in the city. What the players do to each other runs over the ground between their boards.

use super::Act;
use super::brush::Brush;
use super::look::{ALERT, Look};
use super::motion::{Clock, Phase};
use super::scenery::{Landscape, Ring, Sun, horizon};
use crate::game::{GameMode, VISIBLE_HEIGHT};
use crate::render::pages::duel::{Room, Words};
use crate::render::pages::scale_for;
use crate::render::surface::Surface;
use crate::render::{Duel, DuelState};

/// How much light the landscape loses before, during and after a match. The verdict is close to where
/// the sun rises.
const DIMMED: [f32; 3] = [0.15, 0.34, 0.5];
/// How long a line of garbage is on its way, and how many steps later the next one follows.
const FLIGHT_STEPS: i32 = 7;
const FLIGHT_DISTANCE: i32 = 2;
/// How long the ring can be seen that comes with every second of the countdown.
const RING_STEPS: i32 = 10;
/// How many windows of the city are lit on the side of the winner.
const PARTY: usize = 60;

/// It counts down between the boards if there is room for it. During the match, it has set, and then it
/// rises behind the winner.
fn sun(state: &DuelState, (width, rows): (i32, i32)) -> Sun {
    let size = (width, 2 * rows);
    let (room, scale) = (Room::new(size), scale_for(size));
    let (x, _) = room.center();
    match state {
        // As far above the houses as possible, but not behind any pieces.
        DuelState::Countdown { .. } if room.words == Words::Between => {
            let radius = (9 * scale).min((room.middle.end - room.middle.start) / 2);
            let y = room.y + radius - 2;
            Sun { x, y, radius }
        }
        DuelState::Countdown { .. } | DuelState::Playing { .. } | DuelState::Menu(_) => Sun {
            x,
            y: horizon(2 * rows) + 12 * scale,
            radius: 9 * scale,
        },
        DuelState::Over { won, .. } => Sun {
            x: room.boards[usize::from(!won)] + room.board_width() / 2,
            y: room.y + 12 * scale,
            radius: 11 * scale,
        },
    }
}

/// In a window with these columns and rows.
pub fn landscape(duel: &Duel, state: &DuelState, size: (i32, i32)) -> Landscape {
    let look = Look::of(GameMode::Versus, 1);
    let mut landscape = Landscape::new(GameMode::Versus, look, sun(state, size), size);
    landscape.dimmed = match state {
        DuelState::Countdown { .. } => DIMMED[0],
        DuelState::Playing { .. } | DuelState::Menu(_) => DIMMED[1],
        DuelState::Over { .. } => DIMMED[2],
    };
    let lines = [
        duel.game.lines,
        duel.opponent.map_or(0, |board| board.lines),
    ];
    // Every line lights a window.
    landscape.windows = lines.map(|lines| lines as usize);
    if let DuelState::Over { won, .. } = state {
        landscape.windows = if *won { [PARTY, 0] } else { [0, PARTY] };
    }
    landscape
}

/// Every second of the countdown, the sun sends out a ring.
pub fn rings(act: &Phase<Act>, clock: &mut Clock) -> Vec<Ring> {
    if !matches!(act.current, Act::Countdown(_)) {
        return Vec::new();
    }
    let ring = |step| Ring {
        distance: 3.0 * step as f32,
        strength: 0.5 * (1.0 - step as f32 / RING_STEPS as f32),
    };
    let step = clock.step(act.age(clock.now), RING_STEPS);
    step.map(ring).into_iter().collect()
}

/// Attacks of the player are on their way for a moment, and so are those of the opponent. They pass
/// behind the words about them.
pub fn draw_behind(brush: &mut Brush, duel: &Duel, state: &DuelState) {
    let room = Room::new(brush.size());
    brush.add_water(room.floor());
    if matches!(state, DuelState::Over { .. }) {
        return;
    }
    let sent = duel.game.last_action();
    let sent = sent.map(|(action, age)| (action.sent, age));
    let received = duel.game.last_attack();
    let received = received.map(|(lines, age)| (*lines, age));
    for (is_own, attack) in [(true, sent), (false, received)] {
        let Some((lines, age)) = attack.filter(|(lines, _)| *lines > 0) else {
            continue;
        };
        let lines = lines.min(VISIBLE_HEIGHT as u32) as i32;
        let steps = FLIGHT_STEPS + FLIGHT_DISTANCE * lines;
        if let Some(step) = brush.clock.step(age, steps) {
            draw_attack(brush, &room, lines, step, is_own);
        }
    }
}

/// Every line of garbage is a red block with a tail.
fn draw_attack(brush: &mut Brush, room: &Room, lines: i32, step: i32, is_own: bool) {
    let size = room.block;
    let [from, to] = [room.middle.start, room.middle.end - size];
    for i in 0..lines {
        let step = step - FLIGHT_DISTANCE * i;
        if !(0..FLIGHT_STEPS).contains(&step) {
            continue;
        }
        for tail in 0..4 {
            let way = (to - from) * step / FLIGHT_STEPS - size * tail;
            if way >= 0 {
                let x = if is_own { from + way } else { to - way };
                let place = (x, room.floor() - size);
                let part = 1.0 - 0.28 * tail as f32;
                brush.picture.shade(place, (size, size), ALERT, part);
            }
        }
    }
}
