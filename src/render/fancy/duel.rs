//! A match. Two towers and the bridge between them make a gate, and what happens, happens in the gate.

use std::time::Duration;

use super::color::Rgb;
use super::letters::Word;
use super::look::{ALERT, Look, PAPER};
use super::motion::{Clock, Phase, wave};
use super::picture::length;
use super::scenery::{self, Landscape, Sun};
use super::stage::Stage;
use super::tower::{self, Brush, FIELD_HEIGHT, FIELD_WIDTH, FLASH_STEPS, PIECE_WIDTH};
use super::{Act, main_menu};
use crate::game::{BOARD_WIDTH, GameMode, KIND_COUNT, PIECE_STATES, Queue};
use crate::render::board::{Cell, Field, time_to_flash};
use crate::render::duel::{Side, spacing};
use crate::render::panel::Content;
use crate::render::{Duel, DuelState, Lobby, text};

/// How much light the landscape loses during a match, and how much when it is over.
const DIMMED: [f32; 2] = [0.2, 0.08];
/// Rows of the bridge at scale 1, with what both players share.
const BRIDGE_HEIGHT: i32 = 10;
/// How long a line of garbage is on its way, and how many steps later the next one follows.
const FLIGHT_STEPS: i32 = 7;
const FLIGHT_DISTANCE: i32 = 2;
/// How many windows of the city are lit on the side of the winner.
const PARTY: usize = 60;

/// Where everything is in a window of a certain size. The player is on the left, the opponent on the
/// right.
struct Gate {
    scale: i32,
    left: i32,
    width: i32,
    row: i32,
    /// The row below the boards.
    floor: i32,
    /// Columns for the pieces that are next.
    shaft: i32,
    shafts: [i32; 2],
    fields: [i32; 2],
    /// Garbage on its way.
    bars: [i32; 2],
    /// What is between the bars.
    middle: i32,
    shared: i32,
}

impl Gate {
    fn new((width, rows): (i32, i32)) -> Self {
        let scale = if width >= 158 && rows >= 46 { 2 } else { 1 };
        let (gap, shared) = spacing((width / scale) as usize);
        let shaft = (PIECE_WIDTH + gap as i32) * scale;
        let shared = shared as i32 * scale;
        // A board has a wall on both sides.
        let side = shaft + (FIELD_WIDTH + 3) * scale;
        let whole = 2 * side + shared;
        let left = (width - whole) / 2;
        let above = (rows - FIELD_HEIGHT * scale - 1) as f32 * 0.5;
        let row = (above.round() as i32).max(1);
        Self {
            scale,
            left,
            width: whole,
            row,
            floor: row + FIELD_HEIGHT * scale,
            shaft,
            shafts: [left, left + whole - shaft],
            fields: [
                left + shaft + scale,
                left + whole - shaft - (FIELD_WIDTH + 1) * scale,
            ],
            bars: [left + side - scale, left + side + shared],
            middle: left + side,
            shared,
        }
    }

    fn mirror(&self, brush: &mut Brush, clock: &mut Clock) {
        let size = (self.width, FIELD_HEIGHT * self.scale);
        brush.mirror((self.left, self.floor), size, wave(clock.drift()));
    }

    /// The first row below the bridge.
    fn stage(&self) -> i32 {
        self.row + (BRIDGE_HEIGHT + 1) * self.scale
    }

    /// How large the names above the boards can be, if there is room for large letters.
    fn name_size(&self) -> Option<i32> {
        let mut sizes = (1..=self.scale).rev();
        sizes.find(|size| self.row > 3 * size)
    }

    fn sun(&self, state: &DuelState, rows: i32) -> Sun {
        let middle = self.middle + self.shared / 2;
        let radius = 9 * self.scale;
        match state {
            // It counts down in the gate.
            DuelState::Countdown(_) => Sun {
                x: middle,
                y: 2 * self.stage() + radius,
                radius,
            },
            // During the match it has set.
            DuelState::Playing { .. } | DuelState::Menu(_) => Sun {
                x: middle,
                y: scenery::horizon(2 * rows) + 12 * self.scale,
                radius,
            },
            // Then it rises behind the winner.
            DuelState::Over { won, .. } => Sun {
                x: self.fields[usize::from(!won)] + FIELD_WIDTH / 2 * self.scale,
                y: 2 * (self.row + 6 * self.scale),
                radius: 11 * self.scale,
            },
        }
    }
}

pub fn landscape(duel: &Duel, state: &DuelState, size: (i32, i32)) -> Landscape {
    let look = Look::of(GameMode::Versus, 1);
    let sun = Gate::new(size).sun(state, size.1);
    let mut landscape = Landscape::new(GameMode::Versus, look, sun, size.0);
    landscape.stars = 0;
    landscape.dimmed = DIMMED[0];
    let lines = [
        duel.game.lines,
        duel.opponent.map_or(0, |board| board.lines),
    ];
    // Every line lights a window.
    landscape.windows = lines.map(|lines| lines as usize);
    if let DuelState::Over { won, .. } = state {
        landscape.dimmed = DIMMED[1];
        landscape.windows = if *won { [PARTY, 0] } else { [0, PARTY] };
    }
    landscape
}

pub fn draw(
    brush: &mut Brush,
    duel: &Duel,
    state: &DuelState,
    act: &Phase<Act>,
    clock: &mut Clock,
) {
    let size = (brush.picture.width, brush.picture.height);
    let gate = Gate::new(size);
    brush.scale = gate.scale;
    let goes_on = !matches!(state, DuelState::Over { .. });
    let sides = duel.sides(goes_on);
    if let DuelState::Countdown(count) = state {
        draw_count(brush, &gate, *count, act, clock);
    } else {
        // Darker, because there are going to be words in front of it.
        let place = (gate.bars[0], gate.stage() - gate.scale);
        let area = (
            gate.bars[1] - gate.bars[0] + gate.scale,
            gate.floor - place.1,
        );
        brush.picture.shade(place, area, brush.look.ink, 0.82);
    }
    // Attacks of the player are on their way for a moment, and so are those of the opponent.
    let sent = duel
        .game
        .last_action()
        .map(|(action, age)| (action.sent, age));
    let received = duel.game.last_attack().map(|(lines, age)| (*lines, age));
    let attacks = [sent, received].map(|attack| {
        let (lines, age) = attack.filter(|_| goes_on)?;
        let lines = lines.min(FIELD_HEIGHT as u32) as i32;
        let steps = FLIGHT_STEPS + FLIGHT_DISTANCE * lines;
        Some((lines, clock.step(age, steps)?))
    });
    let coming = attacks[1].map_or(0, |(lines, step)| {
        lines - ((step - FLIGHT_STEPS) / FLIGHT_DISTANCE + 1).clamp(0, lines)
    });
    for (i, side) in sides.iter().enumerate() {
        let is_loser = matches!(state, DuelState::Over { won, .. } if *won == (i == 1));
        let stone_rows = if is_loser { clock.stone_rows(act) } else { 0 };
        let garbage = side.pending_garbage.min(FIELD_HEIGHT as u32) as i32;
        let garbage = if i == 0 {
            (garbage - coming).max(0)
        } else {
            garbage
        };
        let danger = if goes_on && tower::is_in_danger(&side.field) {
            clock.pulse()
        } else {
            0.0
        };
        draw_side(brush, &gate, i, side, stone_rows, garbage, danger);
    }
    if goes_on {
        if let Some(time) = time_to_flash(duel.game, FLASH_STEPS) {
            clock.refresh_after(time);
        }
        if let Some((drop, age)) = duel.game.last_drop() {
            brush.trail(
                (gate.fields[0], gate.row),
                &sides[0].field,
                drop,
                age,
                clock,
            );
        }
    }
    draw_bridge(brush, &gate, &sides, duel.game.settings.hold_enabled);
    gate.mirror(brush, clock);
    for (is_own, attack) in [true, false].into_iter().zip(attacks) {
        if let Some((lines, step)) = attack {
            draw_attack(brush, &gate, lines, step, is_own);
        }
    }
    let is_quiet = matches!(state, DuelState::Playing { .. } | DuelState::Menu(_));
    let [own, opponent] = duel.wins;
    let score = format!("{own}:{opponent}");
    let names = match (is_quiet, gate.name_size()) {
        (false, _) => PAPER,
        (true, Some(_)) => brush.look.quiet(),
        // Small letters need more light.
        (true, None) => brush.look.faint(),
    };
    for (name, x, width, color) in [
        ("YOU", gate.fields[0], FIELD_WIDTH * gate.scale, names),
        (score.as_str(), gate.middle, gate.shared, PAPER),
        ("OPPONENT", gate.fields[1], FIELD_WIDTH * gate.scale, names),
    ] {
        draw_name(brush, &gate, (x, width), name, color);
    }
    let mut stage = Stage {
        x: gate.middle,
        width: gate.shared,
        is_centered: true,
        rows: gate.stage()..gate.floor,
    };
    match state {
        DuelState::Countdown(_) => {}
        DuelState::Playing { .. } => {
            stage.rows.start += gate.scale - 1;
            stage.news(brush, duel.game, false, clock);
        }
        DuelState::Menu(menu) => {
            let area = (gate.shared, stage.rows.len() as i32);
            brush.menu((gate.middle, stage.rows.start), area, *menu, 0.5);
        }
        DuelState::Over { menu, .. } => {
            let Content {
                title, tone, lines, ..
            } = menu.content;
            let color = brush.tone(*tone);
            let below = lines.iter().filter(|line| !line.is_blank()).count();
            stage.shout(brush, title, &[color], usize::MAX, below as i32);
            let area = (gate.shared, stage.rows.len() as i32);
            brush.menu((gate.middle, stage.rows.start), area, *menu, 1.0);
        }
    }
}

/// Goes above a board, or whatever is in this area.
fn draw_name(brush: &mut Brush, gate: &Gate, (x, width): (i32, i32), name: &str, color: Rgb) {
    let colors = [color];
    if let Some(size) = gate.name_size() {
        let word = Word::new(name, &colors, size);
        let y = (2 * gate.row - 1 - word.height()) / 2;
        if word.width() <= width {
            word.write_centered(brush.picture, (x, y), width);
        } else {
            // Long names stay in the window.
            let end = brush.picture.width - word.width() - 1;
            word.write(
                brush.picture,
                ((x + (width - word.width()) / 2).min(end), y),
            );
        }
    } else {
        let left = x + (width - length(name)) / 2;
        brush.picture.write_bold(left, 0, name, color);
    }
}

/// The sun counts down in the gate, and every second it sends out a ring.
fn draw_count(
    brush: &mut Brush,
    gate: &Gate,
    count: Option<u8>,
    act: &Phase<Act>,
    clock: &mut Clock,
) {
    let sun = gate.sun(&DuelState::Countdown(count), brush.picture.height);
    let look = brush.look.dimmed(DIMMED[0]);
    let sky = look.glow.mix(look.night, 0.55);
    let ring = clock.step(act.age(clock.now), 8);
    // There is nothing but sky behind the gate.
    for y in 2 * (gate.stage() - gate.scale)..2 * gate.floor {
        for x in gate.bars[0]..gate.bars[1] + gate.scale {
            let distance = sun.reach(x, y) - sun.radius as f32;
            let is_on = |ring| (0.0..2.0).contains(&(distance - 2.0 * ring as f32));
            let color = match distance {
                ..0.0 => look.sun,
                ..3.0 => look.glow.mix(look.sun, 0.3),
                _ if ring.is_some_and(is_on) => look.glow.mix(look.sun, 0.15),
                _ => sky,
            };
            brush.picture.dot(x, y, color);
        }
    }
    let text = count.map_or("...".to_string(), |count| count.to_string());
    let colors = [look.ink];
    // The host decides where to start.
    let sizes = [2 * gate.scale, gate.scale];
    let mut words = sizes
        .map(|size| Word::new(&text, &colors, size))
        .into_iter();
    if let Some(word) = words.find(|word| word.width() <= gate.shared - 2) {
        let place = (gate.middle, sun.y - word.height() / 2);
        word.write_centered(brush.picture, place, gate.shared);
    }
}

/// One of the towers. The garbage on its way grows on the wall that faces the opponent.
fn draw_side(
    brush: &mut Brush,
    gate: &Gate,
    side: usize,
    content: &Side,
    stone_rows: i32,
    garbage: i32,
    danger: f32,
) {
    let (scale, look) = (gate.scale, brush.look);
    let (x, shaft, bar) = (gate.fields[side], gate.shafts[side], gate.bars[side]);
    let next = &content.queue.next;
    brush.shaft((shaft, gate.row), gate.shaft, next, side == 1);
    brush.field((x, gate.row), &content.field, stone_rows);
    for x in [x - scale, x + FIELD_WIDTH * scale] {
        brush.wall((x, gate.row), danger);
    }
    brush
        .picture
        .fill((bar, gate.row), (scale, FIELD_HEIGHT * scale), look.ink);
    for line in 1..=garbage {
        let row = gate.floor - line * scale;
        brush.picture.fill((bar, row), (scale, scale), ALERT);
        // So one can count them.
        let color = ALERT.mix(look.ink, 0.4);
        brush
            .picture
            .paint((bar, 2 * (row + scale) - 1), (scale, 1), color);
    }
    let left = shaft.min(x - scale);
    brush.floor((left, gate.floor), gate.shaft + (FIELD_WIDTH + 2) * scale);
    let rows = gate.floor + 1 - gate.row;
    if side == 0 {
        brush.edge((shaft - 1, gate.row), rows, false, look.wall());
    } else {
        brush.edge((shaft + gate.shaft, gate.row), rows, true, look.wall());
    }
}

/// The same about both players, each on the side of their board.
fn draw_bridge(brush: &mut Brush, gate: &Gate, sides: &[Side; 2], has_hold: bool) {
    let (scale, look, x, row) = (gate.scale, brush.look, gate.middle, gate.row);
    let height = BRIDGE_HEIGHT * scale;
    brush
        .picture
        .fill((x, row), (gate.shared, height), look.ink);
    for y in [2 * row - 1, 2 * (row + height)] {
        brush
            .picture
            .paint((x - scale, y), (gate.shared + 2 * scale, 1), look.wall());
    }
    let place = PIECE_WIDTH * scale;
    let places = [x, x + gate.shared - place];
    if has_hold {
        brush
            .picture
            .write_centered((x, row), gate.shared, "Hold", look.faint());
        for (side, x) in sides.iter().zip(places) {
            brush.hold((x, row + 2 * scale), &side.queue);
        }
    }
    let scores = sides.each_ref().map(|side| side.score);
    let lines = sides.each_ref().map(|side| side.lines);
    for (caption, down, numbers) in [("Score", 5, scores), ("Lines", 8, lines)] {
        let row = row + down * scale;
        brush
            .picture
            .write_centered((x, row), gate.shared, caption, look.faint());
        for (number, x) in numbers.into_iter().zip(places) {
            let number = text::grouped_within(place as usize, number);
            let left = x + (place - length(&number)) / 2;
            brush.picture.write_bold(left, row + scale, &number, PAPER);
        }
    }
}

/// Every line of garbage is a red block that runs along the floor of the gate.
fn draw_attack(brush: &mut Brush, gate: &Gate, lines: i32, step: i32, is_own: bool) {
    let scale = gate.scale;
    let [from, to] = [gate.bars[0] + scale, gate.bars[1] - 2 * scale];
    for i in 0..lines {
        let step = step - FLIGHT_DISTANCE * i;
        if !(0..FLIGHT_STEPS).contains(&step) {
            continue;
        }
        for tail in (0..4).rev() {
            let way = (to - from) * step / FLIGHT_STEPS - 2 * scale * tail;
            if way >= 0 {
                let x = if is_own { from + way } else { to - way };
                let color = ALERT.mix(brush.look.ink, 0.28 * tail as f32);
                brush
                    .picture
                    .fill((x, gate.floor - scale), (2 * scale, scale), color);
            }
        }
    }
}

/// Behind the lobby, the sun is between the towers.
pub fn lobby_landscape(size: (i32, i32)) -> Landscape {
    let gate = Gate::new(size);
    let poster = main_menu::poster(GameMode::Versus, 1, size);
    let sun = Sun::new(
        gate.middle + gate.shared / 2,
        size.1,
        poster.sun.radius,
        0.5,
    );
    Landscape {
        sun,
        dimmed: 0.12,
        ..poster
    }
}

/// One tower stands, and the place of the other one is free. There is what others need to know.
pub fn draw_lobby(brush: &mut Brush, lobby: &Lobby, clock: &mut Clock) {
    /// One piece after the other falls through the tower.
    const FALL_TIME: Duration = Duration::from_millis(120);
    let gate = Gate::new((brush.picture.width, brush.picture.height));
    brush.scale = gate.scale;
    let tick = clock.tick(FALL_TIME);
    let kind = (tick / FIELD_HEIGHT * 3) as usize % KIND_COUNT;
    let mut field = Field::EMPTY;
    let (row, column) = (tick % FIELD_HEIGHT, BOARD_WIDTH as i32 / 2 - 1);
    for [down, right] in PIECE_STATES[kind][0] {
        if let Some(cell) = field.cell_mut((row + down, column + right)) {
            *cell = Cell::Falling(kind);
        }
    }
    let side = Side {
        field,
        queue: Queue::default(),
        score: 0,
        lines: 0,
        pending_garbage: 0,
    };
    draw_side(brush, &gate, 0, &side, 0, 0, 0.0);
    let x = gate.bars[1] + gate.scale;
    let width = gate.left + gate.width - x;
    let rows = gate.floor - gate.row;
    let look = brush.look;
    brush
        .picture
        .shade((x, gate.row), (width, rows), look.ink, 0.55);
    for row in (gate.row..gate.floor).step_by(2) {
        brush.edge((x - 1, row), 1, false, look.quiet());
        brush.edge((x + width, row), 1, true, look.quiet());
    }
    brush
        .picture
        .paint((x - 1, 2 * gate.floor), (width + 2, 1), look.wall());
    gate.mirror(brush, clock);
    draw_name(
        brush,
        &gate,
        (gate.fields[0], FIELD_WIDTH * gate.scale),
        "YOU",
        PAPER,
    );
    // Nobody is there yet.
    draw_name(brush, &gate, (x, width), "OPPONENT", look.faint());
    let mut row = gate.row + rows / 4;
    let left = x + (width - length(lobby.error)) / 2;
    brush.warning((left, row + 2), lobby.error);
    let mut write = |text: &str, color: Rgb, distance: i32| {
        brush.picture.write_centered((x, row), width, text, color);
        row += distance;
    };
    write(text::WAITING, PAPER, 4);
    write(&format!("IP {}", lobby.ip), look.sun, 1);
    write(&format!("Port {}", lobby.port), look.sun, 3);
    for line in text::FIREWALL_HINT {
        write(line, look.faint(), 1);
    }
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;
    use crate::game::{Game, GarbageAttack, Settings};
    use crate::render::fancy::tests::draw_at_rest;
    use crate::render::tests::duel;
    use crate::render::{Panel, Screen};

    #[test]
    fn both_sides_have_the_same_place() {
        for rows in [24, 34, 46, 70] {
            for width in 80..=240 {
                let gate = Gate::new((width, rows));
                let mirrored = |x, size| 2 * gate.left + gate.width - x - size;
                for ([left, right], size) in [
                    (gate.shafts, gate.shaft),
                    (gate.fields, FIELD_WIDTH * gate.scale),
                    (gate.bars, gate.scale),
                    ([gate.middle; 2], gate.shared),
                ] {
                    assert_eq!(right, mirrored(left, size), "{width} columns");
                }
                assert!(gate.left >= 0 && gate.left + gate.width <= width);
                assert!(gate.row > 0 && gate.floor < rows);
            }
        }
    }

    /// Both players are in the same situation, with pieces that look the same from both sides.
    #[test]
    fn a_match_is_its_own_mirror_image() {
        let mut game = Game::new(GameMode::Versus, &Settings::default());
        (game.current.kind, game.next_queue) = (1, [0, 1, 2, 0, 1, 2].into());
        (game.score, game.lines, game.hold) = (12_321, 7, Some(1));
        game.receive_attack(GarbageAttack {
            lines: 3,
            hole_column: 0,
        });
        let opponent = game.snapshot();
        let menu = Panel::new("").item((), "Menu");
        let state = DuelState::Menu(menu.at(()));
        let duel = duel(&game, &opponent);
        let screen = Screen::Duel(&duel, state);
        // The columns of both boards take turns in the same way, not the other way around.
        let [dark, light] = Look::of(GameMode::Versus, 1).wells().map(Color::from);
        let unshaded = |color| if color == light { dark } else { color };
        for size in [(80, 24), (81, 24), (83, 24), (85, 34), (100, 34)] {
            let frame = draw_at_rest(&screen, size);
            let gate = Gate::new((size.0 as i32, size.1 as i32));
            let columns = gate.left as usize..(gate.left + gate.width) as usize;
            // Without the ground, where there is a menu.
            let rows = frame.rows().take((gate.stage() - gate.scale) as usize);
            for cells in rows.skip(gate.row as usize) {
                let cells = &cells[columns.clone()];
                for (left, right) in cells.iter().zip(cells.iter().rev()) {
                    // Words cannot be mirrored.
                    let mut cells = [left, right].into_iter();
                    if cells.any(|cell| cell.symbol.is_alphanumeric()) {
                        continue;
                    }
                    for [left, right] in [
                        [left.color, right.color],
                        [left.background, right.background],
                    ] {
                        assert_eq!(unshaded(left), unshaded(right), "{size:?}");
                    }
                }
            }
        }
    }
}
