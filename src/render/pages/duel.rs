//! A match. One half of the page is the mirror image of the other one: the player is on the left and
//! the opponent on the right. What is on hold is on the outer sides of their boards, what comes next on
//! the inner ones, and whatever has just happened is between them. In a narrow window, there is only
//! the player, as in a game for one.

use std::ops::Range;

use super::menu::{self, Column, Grid, Note};
use super::solo::{
    self, Numbers, Shelf, Stage, below_number, font_below, keep_board, kept, place_above,
};
use super::{draw_keys, first_or_last, font_for, write_keys};
use crate::game::{BOARD_WIDTH, Game, VISIBLE_HEIGHT};
use crate::render::duel::{Duel, Side};
use crate::render::letters::Font;
use crate::render::news::{self, News};
use crate::render::panel::Menu;
use crate::render::surface::{Align, Board, Ink, Surface};
use crate::render::{DuelState, text};

/// The least that there has to be between the boards, and the most with which this still looks like one
/// page, with letters of our own and without them.
const LEAST_MIDDLE: i32 = 19;
const MOST_MIDDLE: [i32; 2] = [99, 63];

/// Where everything is in a window of a certain size, in pixels.
pub struct Room {
    size: (i32, i32),
    /// How many pixels a block has in every direction.
    pub block: i32,
    /// The left edges of the boards, and their upper edge.
    pub boards: [i32; 2],
    pub y: i32,
    /// What is on hold: on the left it ends before the first of these columns, on the right it begins
    /// with the second one, and that is how much room there is for it.
    holds: [i32; 2],
    hold: i32,
    /// The next pieces of the player begin with the first of these columns, and those of the opponent
    /// end before the second one.
    queues: [i32; 2],
    /// How large blocks would be on boards that all these pieces belong to.
    shelf: i32,
    /// The left edges of the bars that show garbage, and how wide they are.
    bars: [i32; 2],
    bar: i32,
    /// Everything between the bars.
    inside: Range<i32>,
    /// What the next pieces leave free of that.
    pub middle: Range<i32>,
    /// Whether that is too narrow for words, so they have to be below these pieces.
    pub is_low: bool,
    /// Where the numbers above the middle are, and how large they can be.
    number: (i32, Font),
    /// For everything else.
    font: Font,
}

impl Room {
    /// For a window with these columns and rows of pixels.
    pub fn new((width, height): (i32, i32)) -> Self {
        let size = (width, height);
        let font = font_for(size);
        let is_large = font != Font::Plain;
        let largest = if width < 118 {
            2
        } else if width < 190 {
            3
        } else {
            4
        };
        let block = super::block_for(size).min(largest);
        let board = block * BOARD_WIDTH as i32;
        // Where there is little room, what is beside a board is smaller than what is on it.
        let shelf = if width < 150 { 2 } else { block };
        let queue = 4 * solo::piece_block(shelf);
        let hold = if is_large {
            queue.max(font.width("HOLD"))
        } else {
            queue
        };
        // With a wall on each side of a board.
        let free = width - 2 * (hold + board + 2);
        let (gap, bar) = match width {
            _ if !is_large => {
                // First of all, there has to be some room between the boards.
                let wanted = if block > 2 { 38 } else { LEAST_MIDDLE };
                (((free - wanted) / 2).clamp(0, 3), 1)
            }
            _ if width < 190 => (2, 2),
            _ if width < 214 => (3, 2),
            _ => (5, 2),
        };
        // Letters of our own do not touch the edges of the window.
        let margin = if is_large { 4 } else { 0 };
        let most = MOST_MIDDLE[usize::from(!is_large)];
        let between = (free - 2 * gap - margin).clamp(LEAST_MIDDLE, most);
        // Both halves are equally wide if there is room for all of them.
        let is_odd = between > LEAST_MIDDLE && (width - between) % 2 != 0;
        let between = between - i32::from(is_odd);
        let side = hold + gap + 1 + board + 1;
        let left = ((width - between) / 2 - side).max(0);
        let (from, to) = (left + side, left + side + between);

        // Bars do not touch anything if there is enough room.
        let (space, distance) = match (is_large, block) {
            (false, _) => ([0, 0], 1),
            (_, ..4) => ([1, 2], 3),
            _ => ([1, 3], 3),
        };
        let bars = [from + space[0], to - space[0] - bar];
        let inside = bars[0] + bar + space[1]..bars[1] - space[1];
        let is_low = {
            let free = inside.end - inside.start - 2 * (queue + distance);
            free < Font::Small.width("TETRIS")
        };
        // Without letters of our own, they touch the bars if there is no other way.
        let is_tight = inside.end - inside.start < 2 * queue + 4;
        let queues = if is_large || is_tight {
            [inside.start, inside.end]
        } else {
            [inside.start + 1, inside.end - 1]
        };
        let middle = if is_low {
            inside.clone()
        } else {
            queues[0] + queue + distance..queues[1] - queue - distance
        };
        let (number, y) = place_above(height, block, &Font::ALL, font);
        Self {
            size,
            block,
            boards: [from - 1 - board, to + 1],
            y,
            holds: [left + hold, to + 1 + board + 1 + gap],
            hold,
            queues,
            shelf,
            bars,
            bar,
            inside,
            middle,
            is_low,
            number,
            font,
        }
    }

    pub fn board_width(&self) -> i32 {
        self.block * BOARD_WIDTH as i32
    }

    /// The row of pixels below the boards.
    pub fn floor(&self) -> i32 {
        self.y + self.block * VISIBLE_HEIGHT as i32
    }

    /// Whether the window is wide enough for both boards.
    fn has_opponent(&self) -> bool {
        self.boards[1] + self.board_width() < self.size.0
    }

    /// Whether all that is on the outer side of this board is in the window.
    fn has_hold(&self, side: usize) -> bool {
        side == 0 || self.holds[1] + self.hold <= self.size.0
    }

    /// The column that everything there is aligned to, and how. Without a free column between that and
    /// the walls, it is in the middle of its place.
    fn outer(&self, side: usize) -> (i32, Align) {
        let x = self.holds[side];
        match (self.boards[0] - 1 == self.holds[0], side) {
            (true, 0) => (x - self.hold / 2, Align::Center),
            (true, _) => (x + self.hold / 2, Align::Center),
            (false, 0) => (x, Align::Right),
            (false, _) => (x, Align::Left),
        }
    }

    /// The next pieces of a player.
    fn queue(&self, side: usize) -> Shelf {
        Shelf {
            place: (self.queues[side], self.y),
            align: [Align::Left, Align::Right][side],
            block: self.shelf,
            font: self.font,
        }
    }

    /// The pixel in the middle of everything, or of what is free below the next pieces.
    pub fn center(&self) -> (i32, i32) {
        let top = if self.is_low {
            self.queue(0).end_of(Shelf::FEW)
        } else {
            self.y
        };
        let x = (self.inside.start + self.inside.end) / 2;
        (x, (top + self.floor()) / 2)
    }

    /// Where it is called out what the player has done.
    fn stage(&self) -> Stage {
        let start = if self.is_low {
            self.queue(0).end_of(Shelf::FEW) + 2
        } else {
            self.y
        };
        let whole = self.floor() - start;
        let height = match self.font {
            // One or two lines in small letters of our own.
            Font::Plain if whole < 20 => 8,
            Font::Plain if self.is_low => 16,
            Font::Plain => 6 * self.block / 2 * 2 + 10,
            _ if self.block > 3 => 48,
            _ => 36,
        };
        let width = self.middle.end - self.middle.start;
        let most = if self.font == Font::Plain { 24 } else { 48 };
        Stage {
            place: (self.inside.start + self.inside.end, start + height),
            align: Align::Center,
            limits: [width.min(most), width],
            height,
            bottom: self.floor(),
            font: self.font,
        }
    }
}

pub fn draw(u: &mut dyn Surface, duel: &Duel, state: &DuelState, keys: &str) {
    let room = Room::new(u.size());
    // What there is to read about the keys can be a question to the player.
    let is_leaving = matches!(state, DuelState::Countdown { is_leaving, .. } if *is_leaving);
    let (hints, question) = if is_leaving { ("", keys) } else { (keys, "") };
    let font = if room.has_opponent() {
        draw_both(u, &room, duel, state);
        let font = font_below(room.font, room.floor(), room.size.1);
        draw_keys(u, hints, font);
        font
    } else {
        draw_alone(u, duel, state, hints);
        Font::Plain
    };
    write_keys(u, question, font, Ink::Alert);
}

fn draw_both(u: &mut dyn Surface, room: &Room, duel: &Duel, state: &DuelState) {
    let goes_on = !matches!(state, DuelState::Over { .. });
    let sides = duel.sides(goes_on);
    keep_board(u, duel.game);
    let word = kept(u, start(duel.game, state));
    for (i, side) in sides.iter().enumerate() {
        let is_loser = matches!(state, DuelState::Over { won, .. } if *won == (i == 1));
        let board = Board {
            field: &below_number(side.field.clone(), room.y, room.block, room.number),
            block: room.block,
            word: word.as_ref().map(|news| news.lines[0].as_str()),
            progress: None,
            is_in_danger: goes_on && side.field.is_in_danger(),
            is_lost: is_loser,
            drop: duel.game.last_drop().filter(|_| goes_on && i == 0),
        };
        u.board((room.boards[i], room.y), &board);
        let corner = (room.bars[i], room.floor());
        u.garbage(corner, (room.bar, room.block), side.pending_garbage);
        if goes_on {
            draw_pieces(u, room, duel, state, i, side);
        }
    }
    draw_names(u, room, duel, state);
    match state {
        DuelState::Countdown { count, .. } if room.is_low => {
            u.write_count(room.center(), &shown(*count));
        }
        DuelState::Countdown { count, .. } => u.countdown(room.center(), &shown(*count)),
        DuelState::Playing { .. } => room.stage().draw(u, duel.game),
        DuelState::Menu(menu) => draw_menu(u, room, *menu),
        DuelState::Over { menu, .. } => draw_verdict(u, room, *menu),
    }
    if matches!(state, DuelState::Playing { .. } | DuelState::Menu(_)) {
        draw_lines(u, room, &sides);
    }
}

/// Only the player, or only the menu.
fn draw_alone(u: &mut dyn Surface, duel: &Duel, state: &DuelState, keys: &str) {
    let (room, game) = (solo::Room::new(u.size()), duel.game);
    let wins = text::wins(duel.wins);
    if let DuelState::Menu(menu) | DuelState::Over { menu, .. } = state {
        menu::draw(u, *menu, [Some(Note::line(&wins)), None]);
        return;
    }
    let lines = text::grouped(game.lines);
    let numbers = Numbers {
        main: (wins, Ink::Normal),
        is_time: false,
        others: vec![("Lines", lines)],
    };
    solo::draw_game(u, &room, game, &numbers, start(game, state), keys);
    let corner = (room.x + room.width() + 1, room.floor());
    u.garbage(corner, (1, room.block), game.pending_garbage());
    if let DuelState::Countdown { count, .. } = state {
        let middle = room.x + room.width() / 2;
        u.countdown((middle, (room.y + room.floor()) / 2), &shown(*count));
    }
}

/// What there is to read on the boards when a match begins.
fn start(game: &Game, state: &DuelState) -> Option<News> {
    match state {
        DuelState::Playing { .. } | DuelState::Menu(_) => news::start(game, false),
        _ => None,
    }
}

fn shown(count: Option<u8>) -> String {
    count.map_or("...".to_string(), |count| count.to_string())
}

/// What a player has on hold and what comes next.
fn draw_pieces(
    u: &mut dyn Surface,
    room: &Room,
    duel: &Duel,
    state: &DuelState,
    i: usize,
    side: &Side,
) {
    let settings = &duel.game.settings;
    let next = room.queue(i);
    if settings.hold_enabled && room.has_hold(i) {
        let (x, align) = room.outer(i);
        let hold = Shelf {
            place: (x, room.y),
            align,
            ..next
        };
        hold.draw_hold(u, &side.queue);
    }
    // The menu takes their place.
    if settings.next_count > 0 && !matches!(state, DuelState::Menu(_)) {
        let most = if room.is_low { Shelf::FEW } else { usize::MAX };
        next.draw_next(u, &side.queue, most);
    }
}

/// The players, and how many matches they have won.
fn draw_names(u: &mut dyn Surface, room: &Room, duel: &Duel, state: &DuelState) {
    let (y, font) = room.number;
    let name_y = y + font.height() - room.font.height();
    for (i, name) in ["You", "Opponent"].into_iter().enumerate() {
        let has_won = matches!(state, DuelState::Over { won, .. } if *won == (i == 0));
        let ink = if has_won { Ink::Accent } else { Ink::Muted };
        let place = (room.boards[i], name_y);
        u.write_centered(place, room.board_width(), name, room.font, ink);
    }
    let gap = if font == Font::Plain { 1 } else { 5 };
    let left = room.center().0 - font.width(":") / 2;
    let [own, opponent] = duel.wins.map(|wins| wins.to_string());
    u.write((left, y), ":", font, Ink::Muted);
    u.write_right((left - gap, y), &own, font, Ink::Normal);
    let right = left + font.width(":") + gap;
    u.write((right, y), &opponent, font, Ink::Normal);
}

/// How many lines both players have cleared.
fn draw_lines(u: &mut dyn Surface, room: &Room, sides: &[Side; 2]) {
    let font = room.font;
    let pitch = font.pitch();
    let y = room.floor() - pitch - font.height();
    for (i, side) in sides.iter().enumerate() {
        if room.has_hold(i) {
            let (x, align) = room.outer(i);
            let (number, number_font) = within(room.hold, side.lines, font);
            u.write_beside((2 * x, y), align, "Lines", font, Ink::Muted);
            u.write_beside((2 * x, y + pitch), align, &number, number_font, Ink::Normal);
        }
    }
}

/// A number that takes no more than so many columns, and what it is written in. It does without commas
/// before it gets smaller.
fn within(columns: i32, number: u32, font: Font) -> (String, Font) {
    let texts = [text::grouped(number), number.to_string()];
    for font in [font, Font::Plain] {
        for text in &texts {
            if font.width(text) <= columns {
                return (text.clone(), font);
            }
        }
    }
    // An opponent can claim anything.
    let [_, digits] = texts;
    let first = digits.chars().take(columns.max(0) as usize);
    (first.collect(), Font::Plain)
}

/// The match goes on, so both boards have to stay in sight.
fn draw_menu(u: &mut dyn Surface, room: &Room, menu: Menu) {
    let (width, height) = (room.inside.end - room.inside.start, room.floor() - room.y);
    let columns = Grid::all(room.font).map(|grid| {
        let width = width - 2 * grid.padding();
        Column::whole(menu, grid, width.min(60))
    });
    if let Some(column) = first_or_last(columns, |column| column.height() <= height) {
        let x = room.inside.start + (width - column.width) / 2;
        let y = room.y + (height - column.height()) / 4 * 2;
        column.draw(u, (x, y));
    }
}

/// What everybody wants to know is a bit above the middle.
fn draw_verdict(u: &mut dyn Surface, room: &Room, menu: Menu) {
    let (width, content) = (room.inside.end - room.inside.start, menu.content);
    // Two lines are better than smaller letters.
    let (font, title) = match Font::fitting(&Font::ALL, &content.title, width) {
        Font::Plain => (Font::Small, content.title.split(' ').collect()),
        font => (font, vec![&*content.title]),
    };
    let mut y = room.y + (room.floor() - room.y) * 3 / 10;
    for line in title {
        let place = (room.inside.start, y);
        u.write_centered(place, width, line, font, Ink::from(content.tone));
        y += font.height() + 2;
    }
    let distance = match (room.font, room.block) {
        (Font::Plain, _) => 0,
        (_, ..4) => 2,
        _ => 4,
    };
    let Some(grid) = Grid::all(room.font).nth(1) else {
        return;
    };
    let column = Column::whole(menu, grid, width - 2 * grid.padding());
    column.draw(u, (room.inside.start + grid.padding(), y + distance));
}
