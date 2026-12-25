//! A game for one player. The landscape is the scoreboard, and the board is a tower in front of it.

use std::time::Duration;

use super::color::Rgb;
use super::look::{BLOSSOM, Look, PAPER, RAINBOW, piece_color};
use super::motion::{Clock, Phase, wave};
use super::picture::Picture;
use super::scenery::{Landscape, Ring, Sun};
use super::stage::Stage;
use super::tower::{self, Brush, FADE_STEPS, FIELD_HEIGHT, FIELD_WIDTH, FLASH_STEPS};
use super::{Act, scale_for};
use crate::game::{BOARD_WIDTH, EMPTY, Game, GameMode, Progress, Queue};
use crate::render::board::{Field, time_to_fade, time_to_flash};
use crate::render::noise::{noise, pick};
use crate::render::panel::{Line, Menu, Tone};
use crate::render::{SoloState, text};
use crate::storage::MAX_RECORDS;

/// How many rows the numbers are below the top of the board, at scale 1.
const NUMBERS: i32 = 6;
/// How much light the landscape loses, so that the tower stands out from it.
const DIMMED: f32 = 0.3;
/// When the tower rises at the beginning of a game, and how long that takes.
const RISE_START: i32 = 5;
const RISE_STEPS: i32 = 8;
/// How long the points for the last lines are being counted.
const COUNT_STEPS: i32 = 10;
/// How long a ring of light can be seen, and when the next one follows.
const RING_STEPS: i32 = 16;
const RING_DISTANCE: i32 = 3;
const SPLASH_STEPS: i32 = 7;
/// How long the petals of an old stack are in the air.
const FLIGHT_STEPS: i32 = 40;
const CONFETTI: usize = 70;

/// Where everything is in a window of a certain size. The board is in the middle.
struct Room {
    scale: i32,
    /// The upper left corner of the board.
    x: i32,
    row: i32,
    /// The row below the board.
    floor: i32,
    /// Where the numbers and the stage are.
    side: i32,
    width: i32,
    rows: i32,
}

impl Room {
    fn new((width, rows): (i32, i32)) -> Self {
        let scale = scale_for((width, rows));
        let x = (width - FIELD_WIDTH * scale) / 2;
        let above = (rows - FIELD_HEIGHT * scale - 1) as f32 * 0.45;
        let row = (above.round() as i32).max(1);
        Self {
            scale,
            x,
            row,
            floor: row + FIELD_HEIGHT * scale,
            side: x + (FIELD_WIDTH + 1) * scale + 3,
            width,
            rows,
        }
    }

    /// The left edge of the tower.
    fn left(&self) -> i32 {
        self.x - 11 * self.scale
    }

    /// From this pixel on, there is nothing but words and numbers.
    fn calm(&self) -> (i32, i32) {
        (self.side - 2, 2 * (self.row + NUMBERS * self.scale) - 2)
    }

    /// Rows on the right of the tower, starting so many rows below the top of the board.
    fn stage(&self, down: i32, height: i32) -> Stage {
        let top = self.row + down;
        Stage {
            x: self.side,
            width: self.width - self.side,
            is_centered: false,
            rows: top..(top + height).min(self.rows - 1),
        }
    }
}

pub fn landscape(game: &Game, state: &SoloState, (width, rows): (i32, i32)) -> Landscape {
    let radius = (0.24 * rows as f32).round() as i32;
    let room = Room::new((width, rows));
    let x = (room.left() - 1) / 2;
    let sun = Sun::new(x, rows, radius, sun_height(game, state));
    let look = Look::of(game.mode, game.level);
    let mut landscape = Landscape::new(game.mode, look, sun, width);
    // There are more of them with every line.
    match game.mode {
        GameMode::Endless => landscape.stars = 10 + game.lines as usize,
        GameMode::Zen => landscape.bloom = (0.3 + 0.007 * game.lines as f32).min(1.0),
        _ => {}
    }
    Landscape {
        dimmed: DIMMED,
        is_eclipsed: matches!(state, SoloState::Paused(_)),
        calm: Some(room.calm()),
        ..landscape
    }
}

/// From 0 to 1.
fn sun_height(game: &Game, state: &SoloState) -> f32 {
    let Progress { level, goal } = Progress::of(game);
    match state {
        SoloState::Over { rank: Some(_), .. } => 1.0,
        SoloState::Over { menu, .. } if menu.content.tone == Tone::Alert => 0.0,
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

pub fn draw(
    brush: &mut Brush,
    game: &Game,
    state: &SoloState,
    act: &Phase<Act>,
    clock: &mut Clock,
) {
    let room = Room::new((brush.picture.width, brush.picture.height));
    if matches!(state, SoloState::Over { rank: Some(_), .. }) {
        draw_confetti(brush.picture, room.calm(), clock);
    }
    if let (Some((stack, age)), SoloState::Playing { .. }) = (game.last_stack(), state) {
        if let Some(step) = clock.step(age, FLIGHT_STEPS) {
            draw_petals(brush, &room, stack, step);
        }
    }
    // The tower rises out of the water, but the game does not wait for it.
    let is_new = matches!((act.before, act.current), (Some(Act::Menu(_)), Act::Solo));
    let rising = is_new.then(|| clock.step(act.age(clock.now), RISE_START + RISE_STEPS));
    let left = rising
        .flatten()
        .map_or(0, |step| RISE_START + RISE_STEPS - step);
    let height = (FIELD_HEIGHT + 2) * room.scale;
    let depth = height * left.min(RISE_STEPS) / RISE_STEPS;
    let behind = (depth > 0).then(|| brush.picture.clone());
    draw_tower(brush, &room, game, state, act, clock);
    if let Some(behind) = &behind {
        brush.picture.sink(behind, depth, room.floor + 1);
    }
    if matches!(
        game.mode,
        GameMode::Marathon | GameMode::Ultra | GameMode::Zen
    ) {
        let size = (32 * room.scale, height - depth);
        brush.mirror((room.left(), room.floor), size, wave(clock.drift()));
    }
    if behind.is_some() {
        return;
    }
    // Before the game goes on, and after the end, nothing changes that is not known yet.
    let goes_on = matches!(
        state,
        SoloState::Playing {
            is_waiting: false,
            ..
        }
    );
    draw_numbers(brush, &room, game, goes_on, clock);

    let mut stage = room.stage((NUMBERS + 7) * room.scale, room.rows);
    match state {
        SoloState::Playing { is_waiting, .. } => stage.news(brush, game, *is_waiting, clock),
        SoloState::Paused(menu) => {
            stage.shout(brush, &menu.content.title, &[PAPER], usize::MAX, 0);
        }
        SoloState::Over { rank, menu } => {
            draw_result(brush, &mut stage, *rank, *menu);
        }
    }
}

/// How the game has ended, and how it goes on.
fn draw_result(brush: &mut Brush, stage: &mut Stage, rank: Option<usize>, menu: Menu) {
    let content = menu.content;
    let mut lines: Vec<(&str, Rgb)> = Vec::new();
    for line in &content.lines {
        match line {
            // The large words tell about a record.
            Line::Text(text, tone) if *tone != Tone::Highlight && !text.is_empty() => {
                lines.push((text, brush.tone(*tone)));
            }
            _ => {}
        }
    }
    let color = [brush.tone(content.tone)];
    let (mut words, mut colors) = (content.title.as_str(), &color[..]);
    let place = rank.map(|rank| format!("Number {} of {MAX_RECORDS}", rank + 1));
    if let Some(place) = &place {
        lines.insert(0, (place, PAPER));
        let verdict = words;
        (words, colors) = ("NEW RECORD", &RAINBOW[..]);
        // Large words matter more.
        if stage.has_room(words, brush.scale, lines.len() as i32 + 2) {
            lines.insert(0, (verdict, PAPER));
        }
    }
    stage.shout(brush, words, colors, usize::MAX, lines.len() as i32 + 1);
    let has_room = stage.rows.len() > lines.len() + 1;
    for &(text, color) in &lines {
        stage.line(brush, text, color, false);
    }
    if has_room && !lines.is_empty() {
        stage.rows.start += 1;
    }
    for (i, line) in content.lines.iter().enumerate() {
        if let Line::Items(labels) = line {
            let place = (stage.x, stage.rows.start);
            brush.items(place, 1, labels, menu.selected(i));
        }
    }
}

/// The board, what is next on its left and the piece on hold on its right.
fn draw_tower(
    brush: &mut Brush,
    room: &Room,
    game: &Game,
    state: &SoloState,
    act: &Phase<Act>,
    clock: &mut Clock,
) {
    let (look, scale) = (brush.look, room.scale);
    let place = (room.x, room.row);
    let (field, queue) = match state {
        SoloState::Playing { .. } => (Field::of_player(game), game.queue()),
        // All pieces are out of sight.
        SoloState::Paused(_) => (Field::EMPTY, Queue::default()),
        // Nothing is going to land any more.
        SoloState::Over { .. } => (Field::new(&game.snapshot()), game.queue()),
    };
    // A stack that has reached the top turns to stone, unless there is something to celebrate.
    let stone_rows = match state {
        SoloState::Over { rank: None, menu } if menu.content.tone == Tone::Alert => {
            clock.stone_rows(act)
        }
        _ => 0,
    };
    brush.shaft((room.left(), room.row), 10 * scale, &queue.next, false);
    brush.field(place, &field, stone_rows);
    let mut danger = 0.0;
    if matches!(state, SoloState::Playing { .. }) {
        if game.mode.can_be_lost() && tower::is_in_danger(&field) {
            danger = clock.pulse();
        }
        let (flash, fade) = (
            time_to_flash(game, FLASH_STEPS),
            time_to_fade(game, FADE_STEPS),
        );
        for time in flash.into_iter().chain(fade) {
            clock.refresh_after(time);
        }
        if let Some((drop, age)) = game.last_drop() {
            brush.trail(place, &field, drop, age, clock);
            if let Some(step) = clock.step(age, SPLASH_STEPS) {
                draw_splash(brush, room, step, drop.piece.kind);
            }
        }
    }
    if let SoloState::Paused(menu) = state {
        let size = (FIELD_WIDTH * scale, FIELD_HEIGHT * scale);
        brush.menu(place, size, *menu, 0.5);
    }
    let right = room.x + FIELD_WIDTH * scale;
    for x in [room.x - scale, right] {
        brush.wall((x, room.row), danger);
    }
    if game.settings.hold_enabled {
        let (x, width) = (right + scale, 10 * scale);
        brush
            .picture
            .fill((x, room.row), (width, 4 * scale), look.ink);
        brush
            .picture
            .paint((x, 2 * (room.row + 4 * scale)), (width, 1), look.wall());
        if !matches!(state, SoloState::Paused(_)) {
            brush
                .picture
                .write_centered((x, room.row), width, "Hold", look.faint());
        }
        brush.hold((x + scale, room.row + scale + 1), &queue);
    }
    brush.floor((room.left(), room.floor), 32 * scale);
    if let Some(goal) = Progress::of(game).goal {
        // The floor of the board fills up on the way to the goal.
        let done = (goal * (FIELD_WIDTH * scale) as f32).round() as i32;
        brush
            .picture
            .paint((room.x, 2 * room.floor), (done, 1), look.sun);
    }
    let rows = room.floor + 1 - room.row;
    brush.edge((room.left() - 1, room.row), rows, false, look.rim());
}

/// A hard drop makes light run over the ground, away from the tower.
fn draw_splash(brush: &mut Brush, room: &Room, step: i32, kind: usize) {
    let light = piece_color(kind).mix(PAPER, 0.4);
    let color = brush.look.ink.mix(light, 0.9 - 0.12 * step as f32);
    let left = room.left() - 5 - 5 * step;
    let right = room.x + (FIELD_WIDTH + 1) * room.scale + 1 + 5 * step;
    for x in (left..left + 4).chain(right..right + 4) {
        brush.picture.dot(x, 2 * room.floor + 1, color);
    }
}

/// What has been a stack leaves the tower as petals, which the wind takes away to the left.
fn draw_petals(brush: &mut Brush, room: &Room, stack: &[[u8; BOARD_WIDTH]], step: i32) {
    let blocks = stack.iter().flatten().enumerate();
    for (i, &id) in blocks.filter(|(_, id)| **id != EMPTY) {
        let [down, right] =
            [i / BOARD_WIDTH, i % BOARD_WIDTH].map(|n| (n as i32 * room.scale) as f32);
        // The upper ones start first.
        let start = 9.0 * down / (FIELD_HEIGHT * room.scale) as f32 + 6.0 * noise(62, i);
        let time = step as f32 - start;
        let life = 14.0 + 11.0 * noise(63, i);
        if !(0.0..life).contains(&time) {
            continue;
        }
        let speed = (1.1 + 0.9 * noise(64, i)) * room.scale as f32;
        let x = room.x as f32 + 2.0 * right - speed * time - 0.05 * time * time;
        let sway = 1.6 * (0.35 * time + 6.0 * noise(65, i)).sin();
        let y = 2.0 * (room.row as f32 + down) + (0.25 * time + sway) * room.scale as f32;
        let color = piece_color(usize::from(id) - 1).mix(BLOSSOM, (0.4 + 0.1 * time).min(1.0));
        brush.picture.blend(
            x as i32,
            y as i32,
            color,
            (2.0 * (1.0 - time / life)).min(1.0),
        );
    }
}

/// One of the numbers is large, the others are part of short sentences. New points are counted one by
/// one, but only while the game `goes_on`. Otherwise the clock stands still.
fn draw_numbers(brush: &mut Brush, room: &Room, game: &Game, goes_on: bool, clock: &mut Clock) {
    let last = game.last_action().filter(|_| goes_on);
    let missing = last.map_or(0.0, |(action, age)| {
        action.points as f32 * (1.0 - clock.progress(age, COUNT_STEPS))
    });
    let score = game.score.saturating_sub(missing as u32);
    let time = text::time(game.time_remaining().unwrap_or(game.elapsed()));
    let lines = match game.goal() {
        Some(goal) => format!("{} of {goal} lines", game.lines),
        None => text::count(game.lines, "line"),
    };
    let (large, small) = match game.mode {
        GameMode::Sprint => (time, vec![lines]),
        GameMode::Ultra => (time, vec![text::count(score, "point"), lines]),
        // There is only one level.
        GameMode::Zen => (text::grouped(score), vec![lines]),
        _ => (
            text::grouped(score),
            vec![format!("Level {}", game.level), lines],
        ),
    };
    let mut stage = room.stage(NUMBERS * room.scale, 3 * room.scale);
    stage.shout(brush, &large, &[PAPER], usize::MAX, 0);
    let mut stage = room.stage((NUMBERS + 3) * room.scale + 1, 2);
    for line in &small {
        stage.line(brush, line, PAPER, false);
    }
}

/// Slow snow of small blocks in all colours, except where there are words and numbers.
fn draw_confetti(picture: &mut Picture, (left, top): (i32, i32), clock: &mut Clock) {
    let tick = clock.tick(Duration::from_millis(80));
    let height = 2 * (picture.height - 1);
    for i in 0..CONFETTI {
        let x = pick(91, i, picture.width as usize) as i32;
        let start = pick(92, i, height as usize) as i32;
        let speed = 1 + pick(93, i, 2) as i32;
        let y = (start + tick * speed / 2) % height;
        if x < left || y < top {
            picture.dot(x, y, RAINBOW[i % RAINBOW.len()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Action, Settings};
    use crate::render::Panel;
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
        let height = |game: &Game, state| -landscape(game, &state, (100, 34)).sun.y;
        let menu = Panel::new("").item((), "Menu");
        for mode in [GameMode::Marathon, GameMode::Endless, GameMode::Sprint] {
            let mut game = Game::new(mode, &Settings::default());
            let start = height(&game, PLAYING);
            game.lines = 9;
            let later = height(&game, PLAYING);
            assert!(start < later, "{mode:?}");
            let over = |rank| SoloState::Over {
                rank,
                menu: menu.at(()),
            };
            assert_eq!(height(&game, over(None)), later, "{mode:?}");
            assert!(height(&game, over(Some(3))) > later, "{mode:?}");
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
        let Room { x, row, .. } = Room::new((100, 34));
        let wall = |game: &Game| -> Vec<_> {
            let frame = draw_at_rest(&playing(game), size);
            let rows = frame.rows().skip(row as usize).take(5);
            rows.map(|cells| cells[x as usize - 1].background).collect()
        };
        for mode in [GameMode::Marathon, GameMode::Zen] {
            let mut game = Game::new(mode, &Settings::default());
            let low = wall(&game);
            let mut now = Duration::ZERO;
            while !tower::is_in_danger(&Field::of_player(&game)) {
                now += Duration::from_millis(50);
                game.update(now);
                game.press(Action::HardDrop, now);
            }
            assert_eq!(wall(&game) != low, mode.can_be_lost(), "{mode:?}");
        }
    }

    #[test]
    fn every_line_makes_the_tree_blossom() {
        let size = (100, 34);
        let mut game = Game::new(GameMode::Zen, &Settings::default());
        let blossoms = [0, 30, 60, 100].map(|lines| {
            game.lines = lines;
            let picture = landscape(&game, &PLAYING, size).paint(size, 0, &[]);
            let pixels = (0..2 * size.1).flat_map(|y| (0..size.0).map(move |x| (x, y)));
            let colors = pixels.filter_map(|(x, y)| picture.color_at(x, y));
            colors.filter(|color| *color == BLOSSOM).count()
        });
        assert!(blossoms[0] > 0, "{blossoms:?}");
        assert!(blossoms.is_sorted_by(|a, b| a < b), "{blossoms:?}");
    }
}
