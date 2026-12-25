//! The main page is a poster for every mode.

use super::Act;
use super::brush::Brush;
use super::look::Look;
use super::motion::Phase;
use super::scenery::{Landscape, Sun, glare, horizon};
use super::{solo, title};
use crate::game::GameMode;
use crate::render::pages::main_menu::Room;
use crate::render::pages::scale_for;
use crate::render::surface::Surface;

/// Pixels that each letter of the title is above its place while it falls.
const FALL: [i32; 3] = [20, 12, 6];
/// Until all of them have arrived.
const FALL_STEPS: i32 = 15;

/// The place of a mode. Its name stands on the horizon, and everything else on the ground. The sun is
/// on the left as during a game, so there are no words in front of it.
pub fn landscape(mode: GameMode, level: u32, size: (i32, i32)) -> Landscape {
    let height = match mode {
        GameMode::Marathon => 0.34,
        GameMode::Sprint => 0.2,
        GameMode::Ultra => 0.12,
        GameMode::Endless => 0.47,
        GameMode::Zen | GameMode::Versus => 0.42,
    };
    let (width, rows) = size;
    // The edge of a planet is lower on both sides.
    let lift = if mode == GameMode::Endless { 10 } else { 4 };
    let room = Room::new((width, 2 * rows));
    let horizon = horizon(2 * rows).min(room.about - lift);
    let Sun { x, radius, .. } = solo::sun(size, 0.0);
    let x = x.min(room.margin - glare(radius, horizon));
    Landscape {
        horizon,
        ..Landscape::new(
            mode,
            Look::of(mode, level),
            Sun::new(x, horizon, radius, height),
            size,
        )
    }
}

/// Paints the title.
pub fn draw_behind(brush: &mut Brush, act: &Phase<Act>) {
    let (width, height) = brush.size();
    let size = scale_for((width, height));
    // When the game starts, the letters fall into place.
    let is_first = act.before.is_none();
    let falling = is_first.then(|| brush.clock.step(brush.age, FALL_STEPS));
    let falling = falling.flatten();
    let lifted = |letter: usize| {
        let step = falling.map_or(FALL.len() as i32, |step| step - 2 * letter as i32);
        usize::try_from(step).map_or(height, |step| FALL.get(step).copied().unwrap_or(0))
    };
    let room = Room::new((width, height));
    let x = (width - title::width(size)) / 2;
    title::draw(brush.picture, (x, room.title), size, brush.look.ink, lifted);
}
