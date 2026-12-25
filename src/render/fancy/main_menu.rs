//! The main page is a poster for every mode.

use super::Act;
use super::brush::Brush;
use super::motion::Phase;
use super::scenery::{Landscape, Site, Sun, glare, horizon, opposite};
use super::{hole, solo, title};
use crate::game::GameMode;
use crate::render::MainMenu;
use crate::render::pages::main_menu::Room;
use crate::render::pages::scale_for;
use crate::render::surface::Surface;

/// Pixels that each letter of the title is above its place while it falls.
const FALL: [i32; 3] = [20, 12, 6];
/// Until all of them have arrived.
const FALL_STEPS: i32 = 15;

/// The place of a mode. Its name stands on the horizon, and everything else on the ground. The sun is
/// on the left as during a game, so there are no words in front of it.
pub fn landscape(about: &MainMenu, size: (i32, i32)) -> Landscape {
    let (mode, level) = (about.mode.mode, about.level);
    let height = match mode {
        GameMode::Marathon => 0.34,
        GameMode::Sprint => 0.2,
        GameMode::Ultra => 0.12,
        GameMode::Challenge => 0.6,
        GameMode::Classic | GameMode::Zen | GameMode::Versus => 0.42,
        GameMode::Endless => return space(about, size),
    };
    let room = Room::new(size);
    let horizon = horizon(size.1).min(room.about - 4);
    let Sun { x, radius, .. } = solo::sun(mode, size, 0.0);
    // The slopes that face it are bright as well.
    let x = x.min(room.margin - 6 - glare(radius, horizon));
    let mut sun = Sun::new(x, horizon, radius, height);
    if mode == GameMode::Challenge {
        make_room_for_palace(&mut sun, horizon, size);
    }
    let mut landscape = Landscape {
        horizon,
        ..Landscape::new(mode, level, sun, size)
    };
    if mode == GameMode::Classic {
        let scale = scale_for(size);
        let title = room.title..room.title + title::height(scale);
        // Everything is in the middle, so it ends as far from the right edge as it begins from the left
        // one.
        let edge = |row| {
            let start = if title.contains(&row) {
                (size.0 - title::width(scale)) / 2
            } else {
                room.left_edge(about, size.0, row)?
            };
            Some(size.0 - start)
        };
        let best = opposite(&sun, size.0);
        landscape.winter.cathedral = Site::beside((size.0, horizon), best, edge);
    }
    landscape
}

/// The hole is on the left of the mode as well, but it hovers above the sea.
fn space(about: &MainMenu, size: (i32, i32)) -> Landscape {
    let (width, height) = size;
    let (room, scale) = (Room::new(size), scale_for(size));
    let title = room.title..room.title + title::height(scale);
    let edge = |row| {
        if title.contains(&row) {
            Some((width - title::width(scale)) / 2)
        } else {
            room.left_edge(about, width, row)
        }
    };
    let horizon = horizon(height);
    let margin = room.margin_of(about.mode.mode, width) as f32;
    let best = |radius: f32| {
        // There is room for the arm of the disc.
        let x = (margin - 3.6 * radius).max(2.1 * radius + 2.0);
        [x, horizon as f32 - solo::ABOVE_SEA * radius]
    };
    let largest = solo::size_of_hole(about.level, height).min(0.1 * width as f32);
    let hole = hole::beside(largest, best, edge);
    let mut landscape = Landscape::new(about.mode.mode, about.level, hole, size);
    if horizon - hole.y > 4 * hole.radius {
        // All words are below it, and the light of the river passes them on their left.
        let ascent = &mut landscape.space.ascent;
        let last = (hole.y..horizon).rev().find_map(edge);
        *ascent = last.map_or(*ascent, |edge| edge.min(*ascent));
    }
    landscape
}

/// There has to be room for the palace on both sides of its moon. The first letter of the title is just
/// as red, so the moon goes down until it is not behind that.
fn make_room_for_palace(moon: &mut Sun, horizon: i32, size: (i32, i32)) {
    let scale = scale_for(size);
    moon.x = moon.x.max(horizon.min(size.0) / 2);
    if moon.x + moon.radius >= (size.0 - title::width(scale)) / 2 {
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
    use crate::render::fancy::outline::Outline;
    use crate::render::fancy::scenery::Place;
    use crate::render::fancy::tests::home;
    use crate::render::{Panel, Screen};

    const SIZES: [(i32, i32); 6] = [
        (80, 48),
        (100, 68),
        (125, 126),
        (160, 100),
        (200, 120),
        (251, 126),
    ];

    fn place_of_title(size: (i32, i32)) -> Place {
        let scale = scale_for(size);
        let [width, height] = [title::width(scale), title::height(scale)];
        let left = (size.0 - width) / 2;
        ((left, Room::new(size).title), (width, height))
    }

    /// Both are red.
    #[test]
    fn the_moon_is_never_behind_the_title() {
        for size in SIZES {
            let landscape = landscape(&home(GameMode::Challenge), size);
            let picture = landscape.paint(size, 0, &[]).picture;
            let ((left, top), (_, height)) = place_of_title(size);
            for y in top..top + height {
                let mut colors = (left..size.0).map(|x| picture.color_at(x, y));
                let is_free = colors.all(|color| color != Some(landscape.look.sun));
                assert!(is_free, "{y} in {size:?}");
            }
        }
    }

    /// So nothing of it has to get lost in the haze.
    #[test]
    fn the_cathedral_is_never_behind_words() {
        for size in SIZES {
            let about = MainMenu {
                objective: "The rules of 1989",
                best: "Best 112,480",
                ..home(GameMode::Classic)
            };
            let Landscape {
                horizon, winter, ..
            } = landscape(&about, size);
            let menu = Panel::new("").item((), "Classic");
            let mut words = Outline::of(&Screen::Main(about, menu.at(())), size).places;
            words.push(place_of_title(size));
            // What is below the horizon can only be in front of its image.
            words.retain(|((_, y), _)| *y < horizon);
            assert!(words.len() > 1, "{size:?}");
            let site = winter.cathedral;
            assert_eq!(site.behind(horizon, &words), site, "{size:?}");
        }
    }
}
