//! The main page is a poster for every mode.

use super::Act;
use super::brush::Brush;
use super::motion::Phase;
use super::scenery::{Landscape, Sun, glare, horizon};
use super::{hole, solo, title};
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
        GameMode::Endless => 0.0,
        GameMode::Challenge => 0.6,
        GameMode::Zen | GameMode::Versus => 0.42,
    };
    let (width, rows) = size;
    // The edge of a planet is lower on both sides.
    let lift = if mode == GameMode::Endless { 10 } else { 4 };
    let room = Room::new((width, 2 * rows));
    let horizon = horizon(2 * rows).min(room.about - lift);
    let Sun { x, radius, .. } = solo::sun(size, 0.0);
    let x = x.min(room.margin - glare(radius, horizon));
    let mut sun = Sun::new(x, horizon, radius, height);
    match mode {
        GameMode::Endless => sun = black_hole(level, &room, horizon, size),
        GameMode::Challenge => make_room_for_palace(&mut sun, horizon, size),
        _ => {}
    }
    Landscape {
        horizon,
        ..Landscape::new(mode, level, sun, size)
    }
}

/// It is between the title and the name of the mode if there is enough room, and else beside the name.
/// Everybody should see the arch above it, even if the rest is behind the planet then.
fn black_hole(level: u32, room: &Room, horizon: i32, (width, rows): (i32, i32)) -> Sun {
    let mut hole = solo::black_hole(level, (width, rows), 0.0);
    let reach = hole::reach(hole.radius);
    // The shadow of the title may fall on it.
    let scale = scale_for((width, 2 * rows));
    let highest = room.title + title::height(scale) - scale + reach;
    let lowest = room.mode - reach;
    if highest > lowest {
        hole.x = hole.x.min(room.margin_of(GameMode::Endless, width) - reach);
    }
    hole.y = lowest.max(highest).min(horizon);
    hole
}

/// There has to be room for the palace on both sides of its moon. The first letter of the title is just
/// as red, so the moon goes down until it is not behind that.
fn make_room_for_palace(moon: &mut Sun, horizon: i32, (width, rows): (i32, i32)) {
    let size = (width, 2 * rows);
    let scale = scale_for(size);
    moon.x = moon.x.max(horizon.min(width) / 2);
    if moon.x + moon.radius >= (width - title::width(scale)) / 2 {
        let below = Room::new(size).title + title::height(scale);
        moon.y = moon.y.max(below + moon.radius);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Both are red.
    #[test]
    fn the_moon_is_never_behind_the_title() {
        for size in [
            (80, 24),
            (100, 34),
            (125, 63),
            (160, 50),
            (200, 60),
            (251, 63),
        ] {
            let landscape = landscape(GameMode::Challenge, 1, size);
            let picture = landscape.paint(size, 0, &[]).picture;
            let whole = (size.0, 2 * size.1);
            let (scale, top) = (scale_for(whole), Room::new(whole).title);
            let left = (size.0 - title::width(scale)) / 2;
            for y in top..top + title::height(scale) {
                let mut colors = (left..size.0).map(|x| picture.color_at(x, y));
                let is_free = colors.all(|color| color != Some(landscape.look.sun));
                assert!(is_free, "{y} in {size:?}");
            }
        }
    }
}
