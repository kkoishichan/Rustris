//! The main menu is a poster for every mode, and so is the way to a match.

use super::Act;
use super::letters::{self, Word};
use super::look::{ALERT, Look, PAPER};
use super::motion::{Clock, Phase};
use super::scenery::{Landscape, Sun};
use super::tower::Brush;
use crate::game::GameMode;
use crate::render::panel::{Line, Menu};
use crate::render::{MainMenu, text};

/// Rows that each letter of the title is above its place while it falls.
const FALL: [i32; 3] = [10, 6, 3];
/// The same for the names of the modes, sideways.
const SLIDE: [i32; 3] = [14, 5, 2];

fn sun_radius(rows: i32) -> i32 {
    (0.325 * rows as f32).round() as i32
}

/// The place of a mode with the sun in the middle.
pub fn poster(mode: GameMode, level: u32, (width, rows): (i32, i32)) -> Landscape {
    let height = match mode {
        GameMode::Marathon => 0.34,
        GameMode::Sprint => 0.2,
        GameMode::Ultra => 0.12,
        GameMode::Endless => 0.47,
        GameMode::Zen => 0.42,
        GameMode::Versus => 0.42,
    };
    let sun = Sun::new(width / 2, rows, sun_radius(rows), height);
    Landscape::new(mode, Look::of(mode, level), sun, width)
}

pub fn draw(brush: &mut Brush, about: &MainMenu, menu: Menu, act: &Phase<Act>, clock: &mut Clock) {
    let (width, rows) = (brush.picture.width, brush.picture.height);
    let size = brush.scale;
    // When the game starts, the letters of the title fall into place.
    let falling = act
        .before
        .is_none()
        .then(|| clock.step(act.age(clock.now), 15))
        .flatten();
    let lifted = |letter: usize| {
        let step = falling.map_or(FALL.len() as i32, |step| step - 2 * letter as i32);
        usize::try_from(step).map_or(rows, |step| FALL.get(step).copied().unwrap_or(0))
    };
    let row = match rows {
        ..28 => 1,
        28..40 => 3,
        _ => 4,
    };
    let left = (width - letters::title_width(size)) / 2;
    letters::draw_title(brush.picture, (left, row), size, brush.look.ink, lifted);

    let slide = match act.before {
        Some(Act::Menu(before)) => slide(&GameMode::ALL, before, about.mode, act, clock),
        _ => 0,
    };
    // Words need something dark behind them.
    for (i, row) in (strip_row(rows, size)..rows).enumerate() {
        let part = 0.15 * (i as f32 + 1.0);
        brush
            .picture
            .shade((0, row), (width, 1), brush.look.ink, part.min(0.6));
    }
    let is_selected = menu.selected(0).is_some();
    let row = brush.strip(&GameMode::ALL, about.mode, is_selected, slide);
    let line = [about.objective, about.best].join("     ");
    brush
        .picture
        .write_centered((0, row + 1), width, line.trim_end(), PAPER);
    if let Some(Line::Items(labels)) = menu.content.lines.get(1) {
        brush.items_centered((0, row + 3), width, labels, menu.selected(1));
    }
    brush
        .picture
        .write_centered((0, row + 4), width, about.alert, ALERT);
}

/// How far the names of the modes are from their places. They come from the side that the player has
/// turned to.
pub fn slide(
    modes: &[GameMode],
    before: GameMode,
    mode: GameMode,
    act: &Phase<Act>,
    clock: &mut Clock,
) -> i32 {
    let Some(step) = clock.step(act.age(clock.now), SLIDE.len() as i32) else {
        return 0;
    };
    let at = modes.iter().position(|other| *other == mode).unwrap_or(0);
    let is_back = modes[(at + 1) % modes.len()] == before;
    if is_back {
        -SLIDE[step as usize]
    } else {
        SLIDE[step as usize]
    }
}

/// Large words on both sides of the sun, each on a plate.
struct Signs {
    size: i32,
    row: i32,
    lefts: [i32; 2],
    width: i32,
}

impl Signs {
    fn new((width, rows): (i32, i32)) -> Self {
        let plate = |size: i32| 16 * size + 1;
        let beside = |size: i32| width / 2 - sun_radius(rows) - 1 - plate(size);
        let size = if rows >= 30 && beside(2) > 0 { 2 } else { 1 };
        let left = beside(size).max(1);
        Self {
            size,
            // In high windows, there is only room above the sun.
            row: if beside(size) > 0 {
                (rows / 2 - 7).max(6)
            } else {
                6
            },
            lefts: [left, width - left - plate(size)],
            width: plate(size),
        }
    }
}

/// The ways to a match.
pub fn draw_versus(brush: &mut Brush, menu: Menu) {
    let (width, rows) = (brush.picture.width, brush.picture.height);
    let signs = Signs::new((width, rows));
    let bottom = rows - 9;
    let paper = [PAPER];
    let title = Word::new(&menu.content.title, &paper, 1);
    title.write_centered(brush.picture, (0, 2 * bottom), width);
    for (i, line) in menu.content.lines.iter().enumerate() {
        match line {
            Line::Items(labels) if labels.len() > 1 => {
                let (size, row) = (signs.size, signs.row);
                for ((item, label), x) in labels.iter().enumerate().zip(signs.lefts) {
                    let is_selected = menu.selected(i) == Some(item);
                    if is_selected {
                        brush.plate((x, row), (signs.width, 3 * size), brush.look.sun);
                    }
                    let colors = [if is_selected { brush.look.ink } else { PAPER }];
                    let word = label.to_uppercase();
                    Word::new(&word, &colors, size).write_centered(
                        brush.picture,
                        (x, 2 * row),
                        signs.width,
                    );
                }
            }
            Line::Items(labels) => {
                brush.items_centered((0, bottom + 6), width, labels, menu.selected(i));
            }
            Line::Text(text, _) => {
                brush
                    .picture
                    .write_centered((0, bottom + 4), width, text, PAPER);
            }
            _ => {}
        }
    }
}

impl Brush<'_> {
    /// The names of the modes in a row, like the stops of a journey. It runs out of the window on both
    /// sides. The one in the middle stands on the cursor if it is selected. Returns the row below.
    pub fn strip(
        &mut self,
        modes: &[GameMode],
        mode: GameMode,
        is_selected: bool,
        slide: i32,
    ) -> i32 {
        let (width, size) = (self.picture.width, self.scale);
        let row = strip_row(self.picture.height, size);
        let Look { sun, ink, .. } = self.look;
        let quiet = [self.look.quiet()];
        let gap = 6 * size;
        let current = Word::new(text::mode(mode), &[PAPER], size);
        let plate = current.width() + 4 * size;
        let left = (width - plate) / 2;
        let at = modes.iter().position(|other| *other == mode).unwrap_or(0);
        let (mut before, mut after) = (left - gap, left + plate + gap);
        for step in 1..=2 {
            let name =
                |step: usize| Word::new(text::mode(modes[(at + step) % modes.len()]), &quiet, size);
            let word = name(modes.len() - step);
            before -= word.width();
            word.write(self.picture, (before + slide, 2 * row));
            before -= gap;
            let word = name(step);
            word.write(self.picture, (after + slide, 2 * row));
            after += word.width() + gap;
        }
        let mut colors = [PAPER];
        if is_selected {
            self.plate((left, row), (plate, 3 * size), sun);
            let half = (gap + 2 * size) / 2;
            for (arrow, x) in [("<", left - half), (">", left + plate + half - 2 * size)] {
                Word::new(arrow, &[sun], size).write(self.picture, (x, 2 * row));
            }
            colors = [ink];
        }
        let current = Word {
            colors: &colors,
            ..current
        };
        current.write_centered(self.picture, (left, 2 * row), plate);
        row + 3 * size
    }
}

/// The first row of the names of the modes.
pub fn strip_row(rows: i32, size: i32) -> i32 {
    rows - if size > 1 { 16 } else { 9 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_neither_leave_the_window_nor_cover_the_sun() {
        for (width, rows) in (80..=240).flat_map(|width| (24..=130).map(move |rows| (width, rows)))
        {
            let signs = Signs::new((width, rows));
            let [left, right] = signs.lefts;
            assert!(left > 0 && right + signs.width < width, "{width}x{rows}");
            let Sun { x, y, radius } = poster(GameMode::Versus, 1, (width, rows)).sun;
            let is_beside = left + signs.width <= x - radius && x + radius <= right;
            let is_above = 2 * (signs.row + 3 * signs.size) <= y - radius;
            let is_free = left + signs.width < right;
            assert!(is_free && (is_beside || is_above), "{width}x{rows}");
        }
    }
}
