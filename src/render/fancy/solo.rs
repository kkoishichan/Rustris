//! A game for one player. The landscape shows how it goes.

use super::Act;
use super::brush::Brush;
use super::look::{BLOSSOM, piece_color};
use super::motion::{Clock, Phase};
use super::scenery::{Landscape, Ring, Site, Sun, horizon, opposite};
use super::{duel, hole};
use crate::game::{BOARD_WIDTH, EMPTY, Game, GameMode, Progress, VISIBLE_HEIGHT};
use crate::render::noise::noise;
use crate::render::pages::solo::Room;
use crate::render::surface::Surface;
use crate::render::{Ending, SoloState};

/// How much light the landscape loses, and how much if there is a lot to read in front of the sun.
const DIMMED: [f32; 2] = [0.4, 0.47];
/// The same beside a black hole, where it is dark anyway.
const DIMMED_SPACE: f32 = 0.3;
const DIMMED_WINTER: f32 = 0.28;
/// How much of the moon gets lost behind thin clouds if there is something to read in front of it.
const VEIL: f32 = 0.5;
/// How far above the water the middle of a black hole is, as a multiple of its radius. There is just a
/// little sky below the lower end of its disc.
pub const ABOVE_WATER: f32 = 1.65;
/// How strong its light and the one of the lanterns are during a game, when that has been lost, and
/// after a record.
const GLOW: [f32; 2] = [0.92, 0.96];
const EMBERS: [f32; 2] = [0.45, 0.5];
const BLAZE: [f32; 2] = [1.0, 1.08];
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
pub fn sun(mode: GameMode, size: (i32, i32), height: f32) -> Sun {
    let room = Room::new(size, mode);
    let x = (size.0 - 21 * room.block) / 4;
    let radius = |part: f32| (part * size.1 as f32).round() as i32;
    let (x, radius) = match mode {
        GameMode::Classic => {
            // A moon in a clear sky looks smaller than a sun that is low. Where it can, it goes out of
            // the way of the counts and of the number above them.
            let radius = radius(0.085);
            let [lines, counts, ..] = room.sides_of_console().map(|((x, _), _)| x);
            let free = lines.min(counts) - radius - 1;
            (x.min(free).max(radius / 3), radius)
        }
        _ => (x, radius(0.12)),
    };
    Sun::new(x, horizon(size.1), radius, height)
}

/// The radius of the shadow of a black hole when it is as near as it can be, and how much of that there
/// is at a level.
pub fn largest_hole(height: i32) -> f32 {
    0.15 * height as f32
}

pub fn growth(level: u32) -> f32 {
    0.7 + 0.3 * hole::nearness(level)
}

/// On the left of the board as well, above the water. `rise` is how much of a level has been completed.
fn black_hole(level: u32, size: (i32, i32), rise: f32) -> Sun {
    let room = Room::new(size, GameMode::Endless);
    let height = size.1 as f32;
    // If there is a lot of room, it leaves some of that to what is called out.
    let left = (room.x - if room.x > 90 { 37 } else { 4 }) as f32;
    let way = 0.03 * height;
    let best = |radius: f32| {
        let y = horizon(size.1) as f32 - ABOVE_WATER * radius - way;
        [(left - 1.75 * radius).max(hole::MARGIN * radius), y]
    };
    let place = |radius: f32| hole::beside(radius, false, best, |row| room.left_edge(row));
    // If there is little room, it is smaller all the time, but it still comes nearer.
    let nearest = place(largest_hole(size.1).min(left / 2.6));
    let highest = nearest.and_then(|hole| place(hole.radius as f32 * growth(level)));
    highest.map_or_else(
        || sunset(GameMode::Endless, size),
        |highest| Sun {
            y: highest.y + (way * (1.0 - rise)).round() as i32,
            ..highest
        },
    )
}

/// When words are where the sun would be, only its light can still be seen.
pub fn sunset(mode: GameMode, size: (i32, i32)) -> Sun {
    sun(mode, size, SUNSET)
}

/// How a game stands, as far as its landscape tells.
#[derive(Clone, Copy)]
pub struct Standing {
    mode: GameMode,
    level: u32,
    lines: u32,
    score: u32,
    /// How high the sun is, from 0 to 1.
    height: f32,
    ending: Option<Ending>,
    is_paused: bool,
}

impl Standing {
    pub fn of(game: &Game, state: &SoloState) -> Self {
        let ending = match state {
            SoloState::Over { ending, .. } => Some(*ending),
            _ => None,
        };
        Self {
            mode: game.mode,
            level: game.level,
            lines: game.lines,
            score: game.score,
            height: sun_height(game, ending),
            ending,
            is_paused: matches!(state, SoloState::Paused(_)),
        }
    }

    pub fn landscape(&self, size: (i32, i32)) -> Landscape {
        let Self { mode, ending, .. } = *self;
        // A match against a bot has a pause, and stays where it is.
        if mode.is_match() {
            return duel::palace(self.level, size);
        }
        let sun = match mode {
            GameMode::Endless => black_hole(self.level, size, (self.lines % 10) as f32 / 10.0),
            _ => sun(mode, size, self.height),
        };
        let room = Room::new(size, mode);
        let mut landscape = Landscape {
            dimmed: DIMMED[usize::from(room.has_high_numbers())],
            haze: HAZE,
            is_eclipsed: self.is_paused,
            // They would stand still in the air.
            petals: 0,
            ..Landscape::new(mode, self.level, sun, size)
        };
        match mode {
            GameMode::Endless => {
                let is_record = ending == Some(Ending::Record);
                landscape.dimmed = DIMMED_SPACE * if is_record { 0.75 } else { 1.0 };
                let space = &mut landscape.space;
                space.lines = self.lines as usize;
                space.ford = room.x + 13 * room.block;
                space.hidden = Some(room.front());
                [space.heat, space.flame] = match ending {
                    Some(Ending::Lost) => EMBERS,
                    Some(Ending::Record) => BLAZE,
                    _ => GLOW,
                };
            }
            GameMode::Classic => {
                landscape.dimmed = DIMMED_WINTER;
                let words = room.sides_of_console();
                // Then the moon is behind them.
                let is_free = words[0].0.0.min(words[1].0.0) > sun.x + sun.radius;
                landscape.haze = if is_free { 0.0 } else { VEIL };
                let winter = &mut landscape.winter;
                winter.rocket.build(self.score);
                winter.lights = match ending {
                    Some(Ending::Lost) => 0.45,
                    Some(Ending::Record) => 1.3,
                    _ => 1.0,
                };
                // It is never behind the board or the next piece.
                let [.., name, next, _] = words;
                let edge = |row| {
                    let is_beside = (name.0.1..next.0.1 + next.1.1).contains(&row);
                    Some(if is_beside {
                        next.0.0 + next.1.0.max(name.1.0)
                    } else {
                        room.x + room.width()
                    })
                };
                let window = (size.0, landscape.horizon);
                winter.cathedral = Site::beside(window, opposite(&sun, size.0), edge);
                winter.give_way(window.1, &words);
            }
            // There are more blossoms with every line, but they never fill the sky.
            GameMode::Zen => landscape.bloom = (0.3 + 0.007 * self.lines as f32).min(1.0),
            _ => {}
        }
        landscape
    }
}

/// From 0 to 1.
fn sun_height(game: &Game, ending: Option<Ending>) -> f32 {
    let Progress { level, goal } = Progress::of(game);
    match ending {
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
    let room = Room::new(brush.size(), game.mode);
    brush.add_water(room.floor());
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
    let room = Room::new(brush.size(), game.mode);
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

    fn landscape(game: &Game, state: &SoloState, size: (i32, i32)) -> Landscape {
        Standing::of(game, state).landscape(size)
    }

    /// It rises along with the lines, but it is the clock of Ultra.
    #[test]
    fn the_sun_shows_how_far_the_player_is() {
        // Rows are counted from the top.
        let height = |game: &Game, state| -landscape(game, &state, (100, 68)).sun.y;
        let menu = Panel::new("").item((), "Menu");
        for mode in [GameMode::Marathon, GameMode::Sprint] {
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

    /// It never gets there. Only a new level may bring it to another place: everything would change its
    /// colour with it.
    #[test]
    fn a_black_hole_comes_nearer_and_nearer() {
        let menu = Panel::new("").item((), "Menu");
        let over = |ending| SoloState::Over {
            ending,
            menu: menu.at(()),
        };
        let mut game = Game::new(GameMode::Endless, &Settings::default());
        for size in [(251, 126), (125, 126), (125, 62), (84, 126), (80, 48)] {
            let mut radii = Vec::new();
            for level in 1..=21 {
                let mut at = |lines, state| {
                    (game.level, game.lines) = (level, 10 * (level - 1) + lines);
                    landscape(&game, &state, size)
                };
                let [start, end] = [0, 9].map(|lines| at(lines, PLAYING));
                assert!(start.is_like(&end), "level {level} in {size:?}");
                assert!(start.sun.y > end.sun.y, "level {level} in {size:?}");
                assert!(start.space.lines < end.space.lines);
                // Its light goes out, but it stays where it is.
                let [lost, record] = [Ending::Lost, Ending::Record].map(|it| at(9, over(it)));
                assert_eq!((lost.sun, record.sun), (end.sun, end.sun));
                let lights = [lost, end, record].map(|it| [it.space.heat, it.space.flame]);
                assert!(lights.is_sorted_by(|a, b| a[0] < b[0] && a[1] < b[1]));
                radii.push(start.sun.radius);
            }
            assert!(radii.is_sorted(), "{radii:?} in {size:?}");
            assert!(radii[0] < radii[19], "{radii:?} in {size:?}");
            assert_eq!(radii[19], radii[20]);
        }
    }

    /// It is the brightest of all lights in a clear night, and there are a lot of numbers on the left.
    #[test]
    fn the_moon_goes_out_of_the_way_of_numbers() {
        let mut game = Game::new(GameMode::Classic, &Settings::default());
        for size in [(251, 126), (190, 96), (160, 100), (125, 62), (100, 68)] {
            let [lines, counts, ..] = Room::new(size, game.mode).sides_of_console();
            for count in 0..10 {
                game.lines = count;
                let Landscape { sun, haze, .. } = landscape(&game, &PLAYING, size);
                assert!(sun.x + sun.radius < lines.0.0.min(counts.0.0), "{size:?}");
                assert_eq!(haze, 0.0);
            }
        }
        // Where it cannot, there are clouds in front of it.
        assert_eq!(landscape(&game, &PLAYING, (84, 126)).haze, VEIL);
    }

    #[test]
    fn northern_lights_show_how_a_game_has_ended() {
        let menu = Panel::new("").item((), "Menu");
        let game = Game::new(GameMode::Classic, &Settings::default());
        let lights = |state| landscape(&game, &state, (251, 126)).winter.lights;
        let [lost, record] = [Ending::Lost, Ending::Record].map(|ending| {
            let menu = menu.at(());
            lights(SoloState::Over { ending, menu })
        });
        assert!(lost < lights(PLAYING) && lights(PLAYING) < record);
    }

    #[test]
    fn walls_glow_if_there_is_something_to_lose() {
        let size = (100, 34);
        let room = Room::new((100, 68), GameMode::Marathon);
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
