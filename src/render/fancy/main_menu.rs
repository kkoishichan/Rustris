//! The main page is a poster for every mode.

use super::Act;
use super::brush::Brush;
use super::look::Look;
use super::motion::Phase;
use super::scenery::{Landscape, Sun};
use super::title;
use crate::game::GameMode;
use crate::render::pages::main_menu::Room;
use crate::render::pages::scale_for;
use crate::render::surface::Surface;

/// Pixels that each letter of the title is above its place while it falls.
const FALL: [i32; 3] = [20, 12, 6];
/// Until all of them have arrived.
const FALL_STEPS: i32 = 15;

/// The place of a mode with the sun in the middle.
pub fn landscape(mode: GameMode, level: u32, (width, rows): (i32, i32)) -> Landscape {
    let height = match mode {
        GameMode::Marathon => 0.34,
        GameMode::Sprint => 0.2,
        GameMode::Ultra => 0.12,
        GameMode::Endless => 0.47,
        GameMode::Zen | GameMode::Versus => 0.42,
    };
    let radius = (0.325 * rows as f32).round() as i32;
    let sun = Sun::new(width / 2, rows, radius, height);
    Landscape::new(mode, Look::of(mode, level), sun, width)
}

/// Paints the title, and makes the ground dark enough for what there is to choose.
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
    let y = match height {
        ..56 => 2,
        56..80 => 6,
        _ => 8,
    };
    let x = (width - title::width(size)) / 2;
    title::draw(brush.picture, (x, y), size, brush.look.ink, lifted);

    let top = Room::new((width, height)).modes - 6;
    for (i, y) in (top..height).step_by(2).enumerate() {
        let part = 0.2 * (i + 1) as f32;
        let ink = brush.look.ink;
        brush.picture.shade((0, y), (width, 2), ink, part.min(0.6));
    }
}
