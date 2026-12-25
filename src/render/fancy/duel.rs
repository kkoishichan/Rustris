//! A match in the city or against the bots of a palace. What the players do to each other runs over the
//! ground between their boards.

use super::Act;
use super::brush::Brush;
use super::look::{ALERT, Look};
use super::motion::{Clock, Phase};
use super::scenery::{Landscape, Ring, Sun, horizon};
use crate::game::{Game, GameMode, VISIBLE_HEIGHT};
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
/// In how many steps the moon rises above the highest tower of the palace.
pub const MOON_STEPS: u32 = 13;

/// It counts down between the boards if there is room for it. During the match, it has set, and then it
/// rises behind the winner. The moon behind the palace stays where it is.
fn sun(game: &Game, state: &DuelState, (width, rows): (i32, i32)) -> Sun {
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
        _ if game.mode == GameMode::Challenge => moon(game.level, (width, rows)),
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

/// Behind the palace. Every bot that has been beaten raises it by a step.
pub fn moon(level: u32, (width, rows): (i32, i32)) -> Sun {
    let (x, _) = Room::new((width, 2 * rows)).center();
    let horizon = horizon(2 * rows);
    let radius = (0.2 * horizon as f32).round() as i32;
    let height = level.min(MOON_STEPS) as f32 / MOON_STEPS as f32;
    Sun::new(x, horizon, radius, height)
}

/// In a window with these columns and rows.
pub fn landscape(duel: &Duel, state: &DuelState, size: (i32, i32)) -> Landscape {
    let Game { mode, level, .. } = *duel.game;
    let look = Look::of(mode, level);
    let mut landscape = Landscape::new(mode, look, sun(duel.game, state, size), size);
    // Every bot that has been beaten lights a window of the palace.
    landscape.lights = level.saturating_sub(1) as usize;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Settings;
    use crate::render::fancy::main_menu;
    use crate::render::fancy::picture::Picture;
    use crate::render::tests::{IN_A_MATCH, duel};

    /// Columns and rows of windows that somebody could have, and of some strange ones.
    const SIZES: [(i32, i32); 9] = [
        (80, 24),
        (81, 25),
        (100, 34),
        (125, 63),
        (160, 50),
        (211, 55),
        (251, 63),
        (400, 26),
        (90, 120),
    ];

    /// What is behind a match against the bot of this level, with all of its light.
    fn palace(level: u32, size: (i32, i32)) -> Landscape {
        let mut game = Game::new(GameMode::Challenge, &Settings::default());
        game.level = level;
        let opponent = game.snapshot();
        Landscape {
            dimmed: 0.0,
            ..landscape(&duel(&game, &opponent), &IN_A_MATCH, size)
        }
    }

    fn painted(landscape: &Landscape, size: (i32, i32)) -> Picture {
        let painting = landscape.paint(size, 0, &[]);
        let mut picture = painting.picture.clone();
        painting.light_stars(&mut picture, &[]);
        picture
    }

    fn pixels_of((width, rows): (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
        (0..2 * rows).flat_map(move |y| (0..width).map(move |x| (x, y)))
    }

    /// How many pixels the palace is high, so far away from the moon.
    fn height_of_palace(landscape: &Landscape, picture: &Picture, away: f32) -> i32 {
        let Landscape { horizon, look, .. } = *landscape;
        let x = landscape.sun.x + (away * horizon as f32).round() as i32;
        let is_free = |y: &i32| picture.color_at(x, *y) != Some(look.ink);
        horizon - (0..horizon).take_while(is_free).count() as i32
    }

    /// Its highest tower is in the middle, and there are lower ones on both sides.
    #[test]
    fn the_palace_stands_in_every_window() {
        for size in SIZES {
            let home = main_menu::landscape(GameMode::Challenge, 1, size);
            for landscape in [palace(1, size), home] {
                let picture = painted(&landscape, size);
                let heights = [-0.2, -0.125, 0.0, 0.125, 0.2]
                    .map(|away| height_of_palace(&landscape, &picture, away));
                let [left, hall, middle, ..] = heights;
                let is_palace = 0 < hall && hall < left && left < middle;
                assert!(is_palace, "{heights:?} in {size:?}");
                assert_eq!(heights, [left, hall, middle, hall, left], "{size:?}");
            }
        }
    }

    /// At first, there is only its edge to see, but in the end, no tower reaches it.
    #[test]
    fn every_beaten_bot_raises_the_moon() {
        for size in SIZES {
            // Rows are counted from the top.
            let rows: Vec<_> = (1..=MOON_STEPS).map(|level| moon(level, size).y).collect();
            assert!(rows.is_sorted_by(|a, b| a > b), "{rows:?} in {size:?}");
            assert_eq!(moon(u32::MAX, size), moon(MOON_STEPS, size));
            let visible = |level| {
                let landscape = palace(level, size);
                let picture = painted(&landscape, size);
                let pixels = pixels_of(size).filter(|(_, y)| *y < landscape.horizon);
                let colors = pixels.filter_map(|(x, y)| picture.color_at(x, y));
                colors.filter(|color| *color == landscape.look.sun).count()
            };
            let (edge, whole) = (visible(1), visible(MOON_STEPS));
            assert!((1..whole / 9).contains(&edge), "{edge} in {size:?}");
            let landscape = palace(MOON_STEPS, size);
            let tower = height_of_palace(&landscape, &painted(&landscape, size), 0.0);
            let Sun { y, radius, .. } = landscape.sun;
            assert!(y + radius <= landscape.horizon - tower, "{size:?}");
        }
    }

    #[test]
    fn every_beaten_bot_lights_a_window() {
        for size in SIZES {
            let start = palace(1, size);
            let mut before = painted(&start, size);
            for level in 2..=20 {
                let landscape = Landscape {
                    sun: start.sun,
                    ..palace(level, size)
                };
                let picture = painted(&landscape, size);
                let is_new =
                    |(x, y): &(i32, i32)| picture.color_at(*x, *y) != before.color_at(*x, *y);
                let window: Vec<_> = pixels_of(size).filter(is_new).collect();
                assert!(!window.is_empty(), "{level} in {size:?}");
                for &(x, y) in &window {
                    assert_eq!(x, window[0].0, "{level} in {size:?}");
                    // It has been dark, and it does not touch any other one.
                    let beside = [x - 1, x + 1].map(|x| picture.color_at(x, y));
                    let walls = [before.color_at(x, y), beside[0], beside[1]];
                    assert_eq!(walls, [Some(start.look.ink); 3], "{level} in {size:?}");
                }
                before = picture;
            }
            // There are only so many of them.
            painted(&palace(u32::MAX, size), size);
        }
    }

    /// Close to a word, they would look like points, and next to a piece like a part of it.
    #[test]
    fn lights_of_the_palace_do_not_pretend_to_be_something_else() {
        let size = (160, 50);
        let landscape = palace(2, size);
        let (dark, lit) = (landscape.paint(size, 0, &[]), painted(&landscape, size));
        let is_light = |(x, y): &(i32, i32)| lit.color_at(*x, *y) != dark.picture.color_at(*x, *y);
        let (x, y) = pixels_of(size).find(is_light).unwrap();
        let is_lit = |draw: &dyn Fn(&mut Picture), words: &[(i32, i32)]| {
            let mut picture = dark.picture.clone();
            draw(&mut picture);
            let before = picture.color_at(x, y);
            dark.light_stars(&mut picture, words);
            picture.color_at(x, y) != before
        };
        let block =
            |away: i32| move |picture: &mut Picture| picture.paint((x + away, y), (3, 3), ALERT);
        assert!(is_lit(&block(2), &[]));
        assert!(!is_lit(&block(1), &[]));
        assert!(is_lit(&|_| {}, &[(x + 10, y / 2)]));
        assert!(!is_lit(&|_| {}, &[(x + 9, y / 2)]));
        // It does not shine through the line of a menu either.
        assert!(!is_lit(
            &|picture| picture.shade((x - 9, y - 3), (19, 7), ALERT, 0.2),
            &[]
        ));
    }
}
