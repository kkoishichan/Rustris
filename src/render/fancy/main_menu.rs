//! The main page is a poster for every mode.

use super::Act;
use super::brush::Brush;
use super::motion::Phase;
use super::scenery::{Landscape, Place, Site, Sun, glare, hidden_light, horizon, opposite};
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
    // How high the sun is, and how many rings of its halo are too bright for the name of the mode.
    let (height, rings) = match mode {
        // That stands in front of dark trees.
        GameMode::Marathon => (0.34, 0),
        GameMode::Sprint => (0.2, 2),
        GameMode::Ultra => (0.12, 3),
        GameMode::Challenge => (0.6, 2),
        GameMode::Classic | GameMode::Zen | GameMode::Versus => (0.42, 2),
        GameMode::Endless => return space(about, size),
    };
    let room = Room::new(size);
    let horizon = horizon(size.1).min(room.about - 4);
    let Sun { x, radius, .. } = solo::sun(mode, size, 0.0);
    // The slopes that face it are bright as well.
    let x = x.min(room.margin - 6 - glare(radius, horizon, 2));
    // The widest name pushes it out of a narrow window. It can be closer to a shorter one if there is
    // room for a quarter of it then.
    let end = room.margin_of(mode, size.0) - glare(radius, horizon, rings);
    let has_room = 2 * end >= -radius;
    let x = if has_room { x.max(end.min(0)) } else { x };
    let mut sun = Sun::new(x, horizon, radius, height);
    if mode == GameMode::Challenge {
        make_room_for_palace(&mut sun, horizon, size);
    }
    let mut landscape = Landscape {
        horizon,
        title: Some(place_of_title(size)),
        ..Landscape::new(mode, level, sun, size)
    };
    if mode == GameMode::Classic {
        // Everything is in the middle, so it ends as far from the right edge as it begins from the left
        // one.
        let words = left_edges(about, size);
        let edge = |row: i32| Some(size.0 - (*words.get(row as usize)?)?);
        let best = opposite(&sun, size.0);
        landscape.winter.cathedral = Site::beside((size.0, horizon), best, edge);
    }
    landscape
}

pub fn place_of_title(size: (i32, i32)) -> Place {
    let scale = scale_for(size);
    let [width, height] = [title::width(scale), title::height(scale)];
    let left = (size.0 - width) / 2;
    ((left, Room::new(size).title), (width, height))
}

/// The first column of the title or of other words in each row of pixels.
fn left_edges(about: &MainMenu, size: (i32, i32)) -> Vec<Option<i32>> {
    let room = Room::new(size);
    let ((left, top), (_, height)) = place_of_title(size);
    let edge = |row| {
        if (top..top + height).contains(&row) {
            Some(left)
        } else {
            room.left_edge(about, size, row)
        }
    };
    (0..size.1).map(edge).collect()
}

/// The hole is on the left as well, close to the water, and nothing of it is behind words. The horizon
/// is where there is enough room for that, below what there is to say about the mode, which would hide
/// most of the river. Items that are side by side would do so as well, so then it is above them if the
/// hole finds a place that way.
fn space(about: &MainMenu, size: (i32, i32)) -> Landscape {
    /// Pixels between the hole and the words.
    const GAP: i32 = 3;
    /// How low the horizon can be, as a part of the height.
    const LOWEST: f32 = 0.86;
    /// How many pixels smaller the radius of the hole may be if one more column of it is inside of the
    /// window then, if it is a pixel closer to the water, and if no words hide how the light of the
    /// river gets onto its disc.
    const CUT: f32 = 0.33;
    const HIGHER: f32 = 0.35;
    const HIDDEN: f32 = 10.0;
    let (width, height) = size;
    let room = Room::new(size);
    let words = left_edges(about, size);
    let edge = |row: i32| Some((*words.get(row as usize)?)? - GAP);
    let largest = solo::largest_hole(height) * solo::growth(about.level);
    let largest = largest.min(0.1 * width as f32);
    // It is above the row `floor`, as close to that as words allow.
    let hole_above = |floor: i32| {
        let margin = (0..floor).filter_map(edge).min().unwrap_or(width / 3);
        let best = |radius: f32| {
            let [left, right] = hole::REACH.map(|reach| reach * radius);
            let x = (margin as f32 - right).max(left);
            [x, floor as f32 - solo::ABOVE_WATER * radius]
        };
        hole::beside(largest, true, best, edge)
    };
    let usual = horizon(height);
    let ford = (width + room.width_of_items()) / 2;
    let below = (room.about..room.items).find(|row| edge(*row).is_none());
    let below = below.unwrap_or(room.items);
    let is_hidden = |(x, y)| y < below && edge(y).is_some_and(|edge| edge <= x);
    // As long as all of the river's light can be seen.
    let worth = |horizon: i32, hole: &Sun| {
        let radius = hole.radius as f32;
        // Nobody misses the tip of the disc.
        let cut = (2.5 * radius - hole.x as f32).max(0.0);
        // A little less water does not matter, but a lot does.
        let lower = (horizon - usual).max(0) as f32;
        let loss = 0.7 * lower * lower / height as f32;
        let lowest = horizon as f32 - solo::ABOVE_WATER * radius;
        let higher = (lowest.round() - hole.y as f32).max(0.0);
        radius - loss - CUT * cut - HIGHER * higher
    };
    let end = if room.columns() > 1 {
        room.items
    } else {
        (LOWEST * height as f32) as i32
    };
    // There may be more room for it above those words than beside them.
    let above = hole_above(room.about);
    let places = (below..end).flat_map(|horizon| {
        let holes = [hole_above(horizon), above].into_iter().flatten();
        holes.map(move |hole| (horizon, hole))
    });
    // The first one of the best.
    let mut best: Option<(f32, (i32, Sun))> = None;
    for (horizon, hole) in places {
        let worth = worth(horizon, &hole);
        let is_better = |worth: f32| best.is_none_or(|(most, _)| worth > most);
        // How much of the light is hidden takes longest to find out.
        if is_better(worth) {
            let hidden = hidden_light(size, horizon, &hole, ford, is_hidden);
            let worth = worth - HIDDEN * hidden;
            if is_better(worth) {
                best = Some((worth, (horizon, hole)));
            }
        }
    }
    let nowhere = || (usual, solo::sunset(about.mode.mode, size));
    let (horizon, hole) = best.map_or_else(nowhere, |(_, place)| place);
    let mut landscape = Landscape {
        horizon,
        title: Some(place_of_title(size)),
        ..Landscape::new(about.mode.mode, about.level, hole, size)
    };
    landscape.space.ford = ford;
    landscape
}

/// There has to be room for the palace on both sides of its moon. The first letter of the title is just
/// as red, so the moon goes down until it is not behind that.
fn make_room_for_palace(moon: &mut Sun, horizon: i32, size: (i32, i32)) {
    let ((left, top), (_, height)) = place_of_title(size);
    moon.x = moon.x.max(horizon.min(size.0) / 2);
    if moon.x + moon.radius >= left {
        moon.y = moon.y.max(top + height + moon.radius);
    }
}

/// Paints the title.
pub fn draw_behind(brush: &mut Brush, act: &Phase<Act>) {
    let size = brush.size();
    // When the game starts, the letters fall into place.
    let is_first = act.before.is_none();
    let falling = is_first.then(|| brush.clock.step(brush.age, FALL_STEPS));
    let falling = falling.flatten();
    let lifted = |letter: usize| {
        let step = falling.map_or(FALL.len() as i32, |step| step - 2 * letter as i32);
        usize::try_from(step).map_or(size.1, |step| FALL.get(step).copied().unwrap_or(0))
    };
    let ((corner, _), scale) = (place_of_title(size), scale_for(size));
    title::draw(brush.picture, corner, scale, brush.look.ink, lifted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::fancy::outline::Outline;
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

    /// Both are red.
    #[test]
    fn the_moon_is_never_behind_the_title() {
        for size in SIZES {
            let landscape = landscape(&home(GameMode::Challenge), size);
            let picture = landscape.at_rest(size).picture;
            let ((left, top), (_, height)) = place_of_title(size);
            for y in top..top + height {
                let mut colors = (left..size.0).map(|x| picture.color_at(x, y));
                let is_free = colors.all(|color| color != Some(landscape.look.sun));
                assert!(is_free, "{y} in {size:?}");
            }
        }
    }

    /// All the light comes from there. Ultra has so much of it that its name needs more room.
    #[test]
    fn the_sun_can_be_seen_beside_shorter_names() {
        let modes = GameMode::ALL.into_iter();
        let modes: Vec<_> = modes.filter(|mode| *mode != GameMode::Ultra).collect();
        for size in SIZES.into_iter().chain([(120, 80), (125, 62), (140, 160)]) {
            for mode in &modes {
                let Sun { x, radius, .. } = landscape(&home(*mode), size).sun;
                assert!(2 * x >= -radius, "{mode:?} in {size:?}: {x}");
            }
        }
    }

    /// Its light is as bright as words are.
    #[test]
    fn the_hole_is_never_behind_words() {
        let alerts = ["", "Settings not saved"];
        let cases = alerts.map(|alert| [1, 10, 20].map(|level| (level, alert)));
        let cases = cases.into_iter().flatten();
        for (size, (level, alert)) in cases.flat_map(|case| SIZES.map(|size| (size, case))) {
            let about = MainMenu {
                level,
                objective: "As long as you can",
                best: "Best 1,312,480",
                alert,
                ..home(GameMode::Endless)
            };
            let landscape = landscape(&about, size);
            let menu = Panel::new("").item((), "Endless");
            let mut words = Outline::of(&Screen::Main(about, menu.at(())), size).places;
            words.push(place_of_title(size));
            for ((left, top), (width, height)) in words {
                let rows = top..(top + height).min(landscape.horizon);
                let mut places = rows.flat_map(|y| (left..left + width).map(move |x| (x, y)));
                let is_free = places.all(|place| hole::part_at(&landscape.sun, place).is_none());
                assert!(is_free, "{:?} at level {level} in {size:?}", landscape.sun);
            }
            assert!(
                landscape.sun.radius >= size.1.min(size.0) / 20,
                "{:?} {size:?}",
                landscape.sun
            );
        }
    }

    /// Where it gets onto the disc, and along the horizon.
    #[test]
    fn the_river_is_never_lost_behind_words() {
        let low = [(100, 62), (120, 80), (125, 62), (160, 80), (200, 72)];
        // There is a lot of room above the words, but that is far away from the water.
        let high = [(149, 172), (158, 190), (182, 204), (209, 206), (213, 240)];
        for size in SIZES.into_iter().chain(low).chain(high) {
            let about = MainMenu {
                objective: "As long as you can",
                best: "Best 1,312,480",
                ..home(GameMode::Endless)
            };
            let Landscape {
                horizon,
                sun,
                space,
                ..
            } = landscape(&about, size);
            let words = left_edges(&about, size);
            let is_hidden = |(x, y): (i32, i32)| words[y as usize].is_some_and(|edge| edge <= x);
            if Room::new(size).columns() > 1 {
                assert_eq!(words[horizon as usize], None, "{size:?}");
            } else {
                let hidden = hidden_light(size, horizon, &sun, space.ford, is_hidden);
                assert!(hidden < 0.5, "{hidden} in {size:?}");
                assert!(horizon - sun.y < 3 * sun.radius, "{size:?}");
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
