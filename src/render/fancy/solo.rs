//! A game for one player. The landscape shows how it goes.

use super::Act;
use super::brush::Brush;
use super::hole;
use super::look::{BLOSSOM, piece_color};
use super::motion::{Clock, Phase};
use super::scenery::{Landscape, Ring, Sun, horizon};
use crate::game::{BOARD_WIDTH, EMPTY, Game, GameMode, Progress, VISIBLE_HEIGHT};
use crate::render::noise::noise;
use crate::render::pages::solo::{Room, is_beside_board};
use crate::render::surface::Surface;
use crate::render::{Ending, SoloState};

/// How much light the landscape loses, and how much if there is a lot to read in front of the sun.
const DIMMED: [f32; 2] = [0.4, 0.47];
/// The same in space, where it is dark anyway. Glowing gas would look like dust without its light.
const DIMMED_SPACE: f32 = 0.2;
/// How red the sun gets on its way down. Something may be called out in front of it.
const HAZE: f32 = 0.7;
/// How high the sun is when only its light can still be seen.
const SUNSET: f32 = -0.4;
/// When the board rises at the beginning of a game, and how long that takes.
const RISE_START: i32 = 5;
const RISE_STEPS: i32 = 8;
/// How long a ring of light can be seen, and when the next one follows.
const RING_STEPS: i32 = 16;
const RING_DISTANCE: i32 = 3;
const SPLASH_STEPS: i32 = 7;
/// How long the petals of an old stack are in the air.
const FLIGHT_STEPS: i32 = 40;

/// On the left of whatever is in the middle of a window.
pub fn sun(size: (i32, i32), height: f32) -> Sun {
    let radius = (0.12 * size.1 as f32).round() as i32;
    let x = (size.0 - 21 * Room::new(size).block) / 4;
    Sun::new(x, horizon(size.1), radius, height)
}

/// A black hole is there as well. Its gas passes between the piece on hold and what is called out.
pub fn black_hole(level: u32, size: (i32, i32), height: f32) -> Sun {
    let Sun { x, .. } = sun(size, height);
    let radius = hole::radius(level, size);
    let room = Room::new(size);
    let highest = room.y + 4 * room.block + 9 * radius / 10;
    let way = (1.0 - height) * size.1 as f32 / 12.0;
    Sun {
        x,
        y: highest + way.round() as i32,
        radius,
    }
}

/// When words are where the sun would be, only its light can still be seen.
pub fn sunset(mode: GameMode, level: u32, size: (i32, i32)) -> Sun {
    if mode != GameMode::Endless {
        return sun(size, SUNSET);
    }
    let hole = black_hole(level, size, SUNSET);
    // Together with its gas, it is much larger.
    let y = horizon(size.1) + 2 * hole::reach(hole.radius);
    Sun { y, ..hole }
}

pub fn landscape(game: &Game, state: &SoloState, size: (i32, i32)) -> Landscape {
    let height = sun_height(game, state);
    let sun = match game.mode {
        GameMode::Endless => black_hole(game.level, size, height),
        _ => sun(size, height),
    };
    let has_high_numbers = Room::new(size).has_high_numbers();
    let mut landscape = Landscape {
        dimmed: DIMMED[usize::from(has_high_numbers)],
        haze: HAZE,
        is_eclipsed: matches!(state, SoloState::Paused(_)),
        // They would stand still in the air.
        petals: 0,
        ..Landscape::new(game.mode, game.level, sun, size)
    };
    // There are more of them with every line, but they never fill the sky.
    match game.mode {
        GameMode::Endless => {
            landscape.stars = (10 + game.lines as usize).min(2 * size.0 as usize);
            landscape.dimmed = DIMMED_SPACE;
            match *state {
                SoloState::Over {
                    ending: Ending::Lost,
                    ..
                } => {
                    landscape.heat = hole::COLD;
                    landscape.look.glow = landscape.look.night;
                }
                // It would be too bright for words in front of it.
                SoloState::Over {
                    ending: Ending::Record,
                    menu,
                } if is_beside_board(size, menu) => landscape.heat = hole::FLARING,
                _ => {}
            }
        }
        GameMode::Zen => landscape.bloom = (0.3 + 0.007 * game.lines as f32).min(1.0),
        _ => {}
    }
    landscape
}

fn ending(state: &SoloState) -> Option<Ending> {
    match state {
        SoloState::Over { ending, .. } => Some(*ending),
        _ => None,
    }
}

/// From 0 to 1.
fn sun_height(game: &Game, state: &SoloState) -> f32 {
    let Progress { level, goal } = Progress::of(game);
    match ending(state) {
        Some(Ending::Record) => 1.0,
        Some(Ending::Lost) => SUNSET,
        // It is the clock: when it has sunk into the sea, the time is up.
        _ if game.mode == GameMode::Ultra => 1.0 - 1.35 * goal.unwrap_or(1.0),
        // The moon is in no hurry.
        _ if game.mode == GameMode::Zen => 0.75,
        _ => 0.1 + 0.9 * level.or(goal).unwrap_or(1.0),
    }
}

/// Every line that has been cleared sends a ring of light through the sky.
pub fn rings(game: &Game, clock: &mut Clock) -> Vec<Ring> {
    let Some((action, age)) = game.last_action() else {
        return Vec::new();
    };
    let count = action.lines as i32;
    let Some(step) = clock.step(age, RING_STEPS + RING_DISTANCE * count) else {
        return Vec::new();
    };
    let steps = (0..count).map(|i| step - RING_DISTANCE * i);
    let steps = steps.filter(|step| (0..RING_STEPS).contains(step));
    let ring = |step| Ring {
        distance: 3.5 * step as f32,
        strength: 0.6 * (1.0 - step as f32 / RING_STEPS as f32),
    };
    steps.map(ring).collect()
}

/// Paints what is behind the board, and finds out how that stands there.
pub fn draw_behind(brush: &mut Brush, game: &Game, state: &SoloState, act: &Phase<Act>) {
    let room = Room::new(brush.size());
    if !matches!(game.mode, GameMode::Sprint | GameMode::Endless) {
        brush.add_water(room.floor());
    }
    if !matches!(state, SoloState::Playing { .. }) {
        return;
    }
    if let Some((stack, age)) = game.last_stack() {
        if let Some(step) = brush.clock.step(age, FLIGHT_STEPS) {
            draw_petals(brush, &room, stack, step);
        }
    }
    // The board rises out of the water, but the game does not wait for it.
    if act.before == Some(Act::Main) {
        let steps = RISE_START + RISE_STEPS;
        if let Some(step) = brush.clock.step(brush.age, steps) {
            // Above it, there is a piece that is coming in.
            let height = (VISIBLE_HEIGHT as i32 + 1) * room.block;
            let whole = (height + 1) / 2 + 1;
            brush.depth = whole * (steps - step).min(RISE_STEPS) / RISE_STEPS;
        }
    }
}

/// A hard drop makes light run over the ground, away from the board.
pub fn draw_in_front(brush: &mut Brush, game: &Game, state: &SoloState) {
    let (Some((drop, age)), SoloState::Playing { .. }) = (game.last_drop(), state) else {
        return;
    };
    let Some(step) = brush.clock.step(age, SPLASH_STEPS) else {
        return;
    };
    let room = Room::new(brush.size());
    let strength = 0.9 - 0.12 * step as f32;
    let left = room.x - 6 - 5 * step;
    let right = room.x + room.width() + 2 + 5 * step;
    for x in (left..left + 4).chain(right..right + 4) {
        brush.glint((x, room.floor()), drop.piece.kind, strength);
    }
}

/// What has been a stack leaves the board as petals, which the wind takes away to the left.
fn draw_petals(brush: &mut Brush, room: &Room, stack: &[[u8; BOARD_WIDTH]], step: i32) {
    let blocks = stack.iter().flatten().enumerate();
    for (i, &id) in blocks.filter(|(_, id)| **id != EMPTY) {
        let [down, right] = [i / BOARD_WIDTH, i % BOARD_WIDTH].map(|n| n as f32);
        // The upper ones start first.
        let start = 9.0 * down / VISIBLE_HEIGHT as f32 + 6.0 * noise(62, i);
        let time = step as f32 - start;
        let life = 14.0 + 11.0 * noise(63, i);
        if !(0.0..life).contains(&time) {
            continue;
        }
        let scale = room.block as f32 / 2.0;
        let speed = (1.1 + 0.9 * noise(64, i)) * scale;
        let x = room.x as f32 + 2.0 * scale * right - speed * time - 0.05 * time * time;
        let sway = 1.6 * (0.35 * time + 6.0 * noise(65, i)).sin();
        let y = room.y as f32 + (2.0 * down + 0.25 * time + sway) * scale;
        let color = piece_color(usize::from(id) - 1).mix(BLOSSOM, (0.4 + 0.1 * time).min(1.0));
        let part = (2.0 * (1.0 - time / life)).min(1.0);
        brush.picture.blend(x as i32, y as i32, color, part);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::game::{Action, Settings};
    use crate::render::Panel;
    use crate::render::board::Field;
    use crate::render::fancy::look::Look;
    use crate::render::fancy::tests::draw_at_rest;
    use crate::render::tests::playing;

    const PLAYING: SoloState = SoloState::Playing {
        is_waiting: false,
        keys: "",
    };

    /// In most modes it rises along with the lines, but it is the clock of Ultra.
    #[test]
    fn the_sun_shows_how_far_the_player_is() {
        // Rows are counted from the top.
        let height = |game: &Game, state| -landscape(game, &state, (100, 68)).sun.y;
        let menu = Panel::new("").item((), "Menu");
        for mode in [GameMode::Marathon, GameMode::Endless, GameMode::Sprint] {
            let mut game = Game::new(mode, &Settings::default());
            let start = height(&game, PLAYING);
            game.lines = 9;
            let later = height(&game, PLAYING);
            assert!(start < later, "{mode:?}");
            let over = |ending| SoloState::Over {
                ending,
                menu: menu.at(()),
            };
            assert!(height(&game, over(Ending::Lost)) < start, "{mode:?}");
            assert_eq!(height(&game, over(Ending::Done)), later, "{mode:?}");
            assert!(height(&game, over(Ending::Record)) > later, "{mode:?}");
        }
        let mut game = Game::new(GameMode::Ultra, &Settings::default());
        let start = height(&game, PLAYING);
        for seconds in [1, 60] {
            game.update(Duration::from_secs(seconds));
        }
        assert!(height(&game, PLAYING) < start);
    }

    #[test]
    fn walls_glow_if_there_is_something_to_lose() {
        let size = (100, 34);
        let room = Room::new((100, 68));
        let wall = |game: &Game| -> Vec<_> {
            let frame = draw_at_rest(&playing(game), size);
            let rows = frame.rows().skip(room.y as usize / 2).take(5);
            rows.map(|cells| cells[room.x as usize - 1].background)
                .collect()
        };
        for mode in [GameMode::Marathon, GameMode::Zen] {
            let mut game = Game::new(mode, &Settings::default());
            let low = wall(&game);
            let mut now = Duration::ZERO;
            while !Field::of_player(&game).is_in_danger() {
                now += Duration::from_millis(50);
                game.update(now);
                game.press(Action::HardDrop, now);
            }
            assert_eq!(wall(&game) != low, mode.can_be_lost(), "{mode:?}");
        }
    }

    #[test]
    fn every_line_makes_the_tree_blossom() {
        let size = (100, 68);
        let mut game = Game::new(GameMode::Zen, &Settings::default());
        let look = Look::of(GameMode::Zen, 1);
        let blossoms = [0, 30, 60, 100].map(|lines| {
            game.lines = lines;
            let landscape = landscape(&game, &PLAYING, size);
            let blossom = BLOSSOM.mix(look.ink, landscape.dimmed);
            let picture = landscape.paint(size, 0, &[]).picture;
            let pixels = (0..size.1).flat_map(|y| (0..size.0).map(move |x| (x, y)));
            let colors = pixels.filter_map(|(x, y)| picture.color_at(x, y));
            colors.filter(|color| *color == blossom).count()
        });
        assert!(blossoms[0] > 0, "{blossoms:?}");
        assert!(blossoms.is_sorted_by(|a, b| a < b), "{blossoms:?}");
    }
}
