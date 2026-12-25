//! A match in the city or against the bots of a palace. What the players do to each other runs over the
//! ground between their boards.

use super::Act;
use super::brush::Brush;
use super::look::ALERT;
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
/// How dark the glass between the boards is if the next pieces are right in front of the moon there.
/// The red ones have to stand out from it as well.
const SHADE: f32 = 0.4;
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
/// rises behind the winner.
fn sun(state: &DuelState, size: (i32, i32)) -> Sun {
    let (room, scale) = (Room::new(size), scale_for(size));
    let (x, _) = room.center();
    // It sets as large as it was, or another one would come with a wave when the match begins.
    let radius = match room.words {
        Words::Between => (9 * scale).min((room.middle.end - room.middle.start) / 2),
        _ => 9 * scale,
    };
    match state {
        // As far above the houses as possible, but not behind any pieces.
        DuelState::Countdown { .. } if room.words == Words::Between => {
            let y = room.y + radius - 2;
            Sun { x, y, radius }
        }
        DuelState::Countdown { .. } | DuelState::Playing { .. } | DuelState::Menu(_) => Sun {
            x,
            y: horizon(size.1) + 3 * scale + radius,
            radius,
        },
        // It is as wide as the board. If it were wider, a thin line of it would be left beside that.
        DuelState::Over { won, .. } => Sun {
            x: room.boards[usize::from(*won != Some(true))] + room.board_width() / 2,
            y: room.y + 12 * scale,
            radius: room.board_width() / 2,
        },
    }
}

/// Behind the palace. Every bot that has been beaten raises it by a step.
pub fn moon(level: u32, size: (i32, i32)) -> Sun {
    let (x, _) = Room::new(size).center();
    let horizon = horizon(size.1);
    let radius = (0.2 * horizon as f32).round() as i32;
    let height = level.min(MOON_STEPS) as f32 / MOON_STEPS as f32;
    Sun::new(x, horizon, radius, height)
}

/// Every bot that has been beaten lights a window.
pub fn palace(level: u32, size: (i32, i32)) -> Landscape {
    Landscape {
        dimmed: DIMMED[1],
        has_wind: false,
        lights: level.saturating_sub(1) as usize,
        front: Room::new(size).front(),
        ..Landscape::new(GameMode::Challenge, level, moon(level, size), size)
    }
}

/// Every line lights a window.
fn city(Duel { game, opponent, .. }: &Duel, state: &DuelState, size: (i32, i32)) -> Landscape {
    let lines = [game.lines, opponent.map_or(0, |board| board.lines)];
    Landscape {
        has_wind: false,
        windows: match state {
            DuelState::Over {
                won: Some(true), ..
            } => [PARTY, 0],
            DuelState::Over {
                won: Some(false), ..
            } => [0, PARTY],
            _ => lines.map(|lines| lines as usize),
        },
        front: Room::new(size).front(),
        ..Landscape::new(game.mode, game.level, sun(state, size), size)
    }
}

pub fn landscape(duel: &Duel, state: &DuelState, size: (i32, i32)) -> Landscape {
    let mut landscape = match duel.game.mode {
        GameMode::Challenge => palace(duel.game.level, size),
        _ => city(duel, state, size),
    };
    landscape.dimmed = match state {
        DuelState::Countdown { .. } => DIMMED[0],
        DuelState::Playing { .. } | DuelState::Menu(_) => DIMMED[1],
        DuelState::Over { .. } => DIMMED[2],
    };
    // Before and after a match, there are none.
    if matches!(state, DuelState::Playing { .. } | DuelState::Menu(_)) {
        landscape.numbers = landscape.front[0].clone();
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
    if duel.game.mode == GameMode::Challenge && room.words == Words::BelowBoards {
        let start = room.boards[0] + room.board_width() + 1;
        let size = (room.boards[1] - 1 - start, room.floor() + 1 - room.y);
        let ink = brush.look.ink;
        brush.picture.shade((start, room.y), size, ink, SHADE);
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
    use crate::game::{Game, Settings};
    use crate::render::Panel;
    use crate::render::fancy::main_menu;
    use crate::render::fancy::picture::Picture;
    use crate::render::fancy::tests::home;
    use crate::render::tests::{IN_A_MATCH, counting, duel};

    /// Windows that somebody could have, and some strange ones.
    const SIZES: [(i32, i32); 9] = [
        (80, 48),
        (81, 50),
        (100, 68),
        (125, 126),
        (160, 100),
        (211, 110),
        (251, 126),
        (400, 52),
        (90, 240),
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
        let painting = landscape.at_rest(size);
        let mut picture = painting.picture.clone();
        painting.light_stars(&mut picture, &[], &[]);
        picture
    }

    fn pixels_of((width, height): (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
        (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
    }

    /// How many pixels the palace is high, so far away from the moon.
    fn height_of_palace(landscape: &Landscape, picture: &Picture, away: f32) -> i32 {
        let Landscape { horizon, look, .. } = *landscape;
        let x = landscape.sun.x + (away * horizon as f32).round() as i32;
        let is_free = |y: &i32| picture.color_at(x, *y) != Some(look.ink);
        horizon - (0..horizon).take_while(is_free).count() as i32
    }

    /// If it were not the same one, it would not sink when the match begins, but go in a wave.
    #[test]
    fn the_sun_that_counts_down_is_the_one_that_sets() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        for size in SIZES {
            let states = [counting(Some(1)), IN_A_MATCH];
            let [before, after] = states.map(|state| landscape(&duel, &state, size));
            assert!(after.is_like(&before), "{size:?}");
            let Sun { y, radius, .. } = after.sun;
            assert!(y - radius > after.horizon, "{size:?}");
        }
    }

    #[test]
    fn the_sun_rises_behind_the_winner() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let opponent = game.snapshot();
        let page = Panel::new("END").item((), "Menu");
        for size in SIZES {
            for (won, winner) in [(true, 0), (false, 1)] {
                let (won, menu) = (Some(won), page.at(()));
                let state = DuelState::Over { won, menu };
                let landscape = landscape(&duel(&game, &opponent), &state, size);
                let side = usize::from(2 * landscape.sun.x > size.0);
                assert_eq!(side, winner, "{size:?}");
                let lit = landscape.windows;
                assert!(lit[winner] > lit[1 - winner], "{lit:?}");
            }
        }
    }

    /// Its highest tower is in the middle, and there are lower ones on both sides.
    #[test]
    fn the_palace_stands_in_every_window() {
        for size in SIZES {
            let home = main_menu::landscape(&home(GameMode::Challenge), size);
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
                let colors = picture.colors_in(((0, 0), (size.0, landscape.horizon)));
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

    /// It would be a bright spot there while it is low.
    #[test]
    fn the_moon_is_not_behind_the_numbers_of_a_narrow_window() {
        for size in [(80, 90), (84, 126), (103, 144)] {
            for level in 1..=MOON_STEPS {
                let landscape = palace(level, size);
                let picture = painted(&landscape, size);
                let [numbers, _] = &landscape.front;
                let mut colors = numbers.iter().flat_map(|place| picture.colors_in(*place));
                let is_bright = colors.any(|color| color == landscape.look.sun);
                assert!(!is_bright, "level {level} in {size:?}");
            }
        }
    }

    #[test]
    fn every_beaten_bot_lights_a_window() {
        for size in SIZES {
            let start = palace(1, size);
            let dark = painted(&start, size);
            let mut before = dark.clone();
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
                    // It has been dark, and it does not touch any other one: beside it, there is still
                    // the wall that was there in the beginning.
                    let was = before.color_at(x, y);
                    assert_eq!(was, Some(start.look.ink), "{level} in {size:?}");
                    let [now, then] =
                        [&picture, &dark].map(|p| [x - 1, x + 1].map(|x| p.color_at(x, y)));
                    assert_eq!(now, then, "{level} in {size:?}");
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
        let size = (160, 100);
        let landscape = palace(2, size);
        let (dark, lit) = (landscape.at_rest(size), painted(&landscape, size));
        let is_light = |(x, y): &(i32, i32)| lit.color_at(*x, *y) != dark.picture.color_at(*x, *y);
        let (x, y) = pixels_of(size).find(is_light).unwrap();
        let is_lit = |draw: &dyn Fn(&mut Picture), words: &[(i32, i32)]| {
            let mut picture = dark.picture.clone();
            draw(&mut picture);
            let before = picture.color_at(x, y);
            dark.light_stars(&mut picture, words, &[]);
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
