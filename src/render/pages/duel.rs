//! A match. One half of the page is the mirror image of the other one: the player is on the left and
//! the opponent on the right. What is on hold is on the outer sides of their boards, what comes next on
//! the inner ones, and whatever has just happened is between them, or where there is little room, below
//! that or below the boards. In a narrow window, there is only the player, as in a game for one.

use std::ops::Range;

use super::menu::{self, Note, Plan, headlines};
use super::solo::{
    self, Numbers, Shelf, Stage, below_number, keep_board, kept, place_above, within,
};
use super::{Place, first_or_last};
use crate::game::{BOARD_WIDTH, Game, GameMode, MAX_NEXT_COUNT, Queue, VISIBLE_HEIGHT};
use crate::render::duel::{Duel, Side};
use crate::render::letters::Font;
use crate::render::news::{self, News};
use crate::render::panel::Menu;
use crate::render::surface::{Align, Board, Ink, Surface};
use crate::render::{DuelState, text};

/// The least that there has to be between the boards.
const LEAST_MIDDLE: i32 = 19;

/// Where words are that do not belong to one of the players.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Words {
    /// Between the next pieces of both players.
    Between,
    /// Below these pieces.
    BelowPieces,
    BelowBoards,
}

/// How large everything is.
#[derive(Clone, Copy)]
struct Shape {
    /// What everything is written in that is not important enough for larger letters.
    font: Font,
    /// How many pixels a block has in every direction, and how many it would have on boards that all
    /// other pieces belong to. Where there is little room, these are smaller.
    block: i32,
    shelf: i32,
    /// Whether there is room for words beside the boards. Otherwise, the pieces there speak for
    /// themselves.
    is_named: bool,
    words: Words,
    /// The columns between the edge of the window and what is on hold, and from there to the wall.
    margin: i32,
    gap: i32,
    /// The columns between the wall and the bar that shows garbage, how wide that is, and the columns
    /// between the bar and what is inside.
    bar: [i32; 3],
    /// From the next pieces to what is between them.
    distance: i32,
    /// The most columns between the boards with which this still looks like one page.
    most: i32,
    /// The rows of pixels that should be free below the boards.
    below: i32,
}

impl Shape {
    /// The ways to use a window with these columns and rows of pixels, the best one first.
    fn all((width, height): (i32, i32)) -> impl Iterator<Item = Self> {
        let large = Self {
            font: Font::Small,
            block: 4,
            shelf: 4,
            is_named: true,
            words: Words::Between,
            margin: 2,
            gap: if width < 214 { 3 } else { 5 },
            bar: [1, 2, 3],
            distance: 3,
            most: 99,
            below: 0,
        };
        let medium = Self {
            block: 3,
            shelf: 3,
            gap: 2,
            bar: [1, 2, 2],
            ..large
        };
        let small = Self {
            block: 2,
            shelf: 2,
            margin: 1,
            gap: 1,
            bar: if width < 123 { [0, 1, 1] } else { [1, 1, 1] },
            distance: 2,
            most: 63,
            ..large
        };
        // The boards of a narrow window are close to each other, and there is room for words below
        // them.
        let low = Self {
            words: Words::BelowBoards,
            most: 27,
            below: 24,
            ..small
        };
        let high = Self {
            block: 3,
            below: 38,
            ..low
        };
        let narrow = Self {
            is_named: false,
            margin: 0,
            gap: if width < 82 { 0 } else { 1 },
            bar: [0, 1, if width < 84 { 0 } else { 1 }],
            below: 36,
            ..low
        };
        let ways = [
            (190, 94, large),
            (160, 76, medium),
            (123, 112, high),
            (120, 58, small),
            (104, 76, low),
            (80, 90, narrow),
        ];
        let ways = ways.into_iter();
        let ways = ways.filter(move |(columns, rows, _)| width >= *columns && height >= *rows);
        ways.map(|(_, _, shape)| shape)
    }

    /// In the font of the terminal.
    fn plain(width: i32) -> Self {
        let shape = Self {
            font: Font::Plain,
            block: 2,
            shelf: 2,
            is_named: true,
            words: Words::Between,
            margin: 0,
            gap: 0,
            bar: [0, 1, 0],
            distance: 1,
            most: 63,
            below: 0,
        };
        // First of all, there has to be some room between the boards.
        let gap = (width - 2 * shape.side() - LEAST_MIDDLE) / 2;
        Self {
            gap: gap.clamp(0, 3),
            ..shape
        }
    }

    fn board(self) -> i32 {
        self.block * BOARD_WIDTH as i32
    }

    /// How many columns the next pieces take.
    fn queue(self) -> i32 {
        4 * solo::piece_block(self.shelf)
    }

    /// The same for what is on hold. In letters of our own, the word there is wider than a small piece.
    fn hold(self) -> i32 {
        if self.font == Font::Plain || !self.is_named {
            self.queue()
        } else {
            self.queue().max(14)
        }
    }

    /// From what is on hold to the inner wall of the board.
    fn side(self) -> i32 {
        self.hold() + self.gap + 1 + self.board() + 1
    }
}

/// The corner and the size of something.
type Area = ((i32, i32), (i32, i32));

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
    /// What the next pieces leave free of that, unless all words are somewhere else.
    pub middle: Range<i32>,
    is_named: bool,
    pub words: Words,
    /// Where the numbers above the middle are, and how large they can be.
    number: (i32, Font),
    /// For everything else.
    font: Font,
}

impl Room {
    /// For a window with these columns and rows of pixels.
    pub fn new(size: (i32, i32)) -> Self {
        let mut rooms = Shape::all(size).filter_map(|shape| Self::with(size, shape));
        let room = rooms.next();
        room.unwrap_or_else(|| {
            let plain = Shape::plain(size.0);
            // Boards that are too high are cut off at the bottom.
            let is_cut_off = |height| Self::with((size.0, height), plain);
            let room = (size.1..).find_map(is_cut_off);
            room.map_or_else(|| unreachable!(), |room| Self { size, ..room })
        })
    }

    /// Returns `None` if the window is not high enough.
    fn with(size: (i32, i32), shape: Shape) -> Option<Self> {
        let (width, height) = size;
        let Shape {
            font, block, shelf, ..
        } = shape;
        let (board, side, queue) = (shape.board(), shape.side(), shape.queue());
        let between = width - 2 * (shape.margin + side);
        let between = between.clamp(LEAST_MIDDLE, shape.most);
        // Both halves are equally wide if there is room for all of them.
        let is_odd = between > LEAST_MIDDLE && (width - between) % 2 != 0;
        let between = between - i32::from(is_odd);
        let left = ((width - between) / 2 - side).max(0);
        let (from, to) = (left + side, left + side + between);

        let [before, bar, behind] = shape.bar;
        let bars = [from + before, to - before - bar];
        let inside = bars[0] + bar + behind..bars[1] - behind;
        let free = inside.end - inside.start;
        // Without letters of our own, the next pieces touch the bars if there is no other way.
        let queues = if font == Font::Plain && free >= 2 * queue + 4 {
            [inside.start + 1, inside.end - 1]
        } else {
            [inside.start, inside.end]
        };
        let distance = shape.distance;
        let words = match font {
            Font::Plain if free - 2 * (queue + distance) < 18 => Words::BelowPieces,
            _ => shape.words,
        };
        let middle = if words == Words::Between {
            queues[0] + queue + distance..queues[1] - queue - distance
        } else {
            inside.clone()
        };
        let fonts = Font::ALL.into_iter().filter(|other| match font {
            Font::Plain => *other != Font::Large,
            // Beside smaller blocks, larger numbers would be too much.
            _ => *other == Font::Small || (*other == Font::Large && block > 3),
        });
        let tops: Vec<(Font, i32)> = fonts.map(|font| (font, font.height())).collect();
        let (number, y) = place_above(height - shape.below, block, &tops)?;
        Some(Self {
            size,
            block,
            boards: [from - 1 - board, to + 1],
            y,
            holds: [left + shape.hold(), to + 1 + board + 1 + shape.gap],
            hold: shape.hold(),
            queues,
            shelf,
            bars,
            bar,
            inside,
            middle,
            is_named: shape.is_named,
            words,
            number,
            font,
        })
    }

    pub fn board_width(&self) -> i32 {
        self.block * BOARD_WIDTH as i32
    }

    /// The row of pixels below the boards.
    pub fn floor(&self) -> i32 {
        self.y + self.block * VISIBLE_HEIGHT as i32
    }

    /// The column in the middle.
    fn axis(&self) -> i32 {
        (self.inside.start + self.inside.end) / 2
    }

    /// The columns from the right wall of one board to the left wall of the other one.
    fn between_boards(&self) -> i32 {
        self.boards[1] - self.boards[0] - self.board_width()
    }

    /// The most columns that numbers in the middle can take beside this name. They are above the boards,
    /// so they do not have to stay between these.
    fn width_beside(&self, name: &str) -> i32 {
        let between = self.between_boards();
        let name = self.font.width(name) + gap_beside(self.font);
        let more = self.size.0 - self.axis() - between / 2 - name;
        between + 2 * more.max(0)
    }

    /// Where something is written that ends with the same row as the numbers.
    fn above_boards(&self, font: Font) -> i32 {
        let (y, largest) = self.number;
        y + largest.height() - font.height()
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

    /// The pieces that a player has on hold, or those that come next.
    fn shelf(&self, (x, align): (i32, Align)) -> Shelf {
        let shelf = Shelf {
            place: (x, self.y),
            align,
            block: self.shelf,
            font: self.font,
            mode: GameMode::Versus,
        };
        if self.is_named {
            shelf
        } else {
            shelf.without_name()
        }
    }

    /// The next pieces of a player.
    fn queue(&self, side: usize) -> Shelf {
        self.shelf((self.queues[side], [Align::Left, Align::Right][side]))
    }

    /// Whether the next pieces are narrower than the word for them. Then it is in the middle and
    /// belongs to those of both players.
    fn has_one_name(&self) -> bool {
        self.font != Font::Plain && self.shelf < 3
    }

    /// The rows of pixels that are free for words.
    pub fn free(&self) -> Range<i32> {
        match self.words {
            Words::Between if self.has_one_name() => self.y + self.font.pitch()..self.floor(),
            Words::Between => self.y..self.floor(),
            Words::BelowPieces => self.queue(0).end_of(Shelf::FEW)..self.floor(),
            Words::BelowBoards => {
                // The numbers of both players are there as well if they have no other place.
                let numbers = if self.is_named {
                    0
                } else {
                    self.font.pitch() + 2
                };
                self.floor() + 3 + numbers..self.size.1 - 3
            }
        }
    }

    /// The pixel in the middle of what is free before a match.
    pub fn center(&self) -> (i32, i32) {
        let free = match self.words {
            Words::Between => self.y..self.floor(),
            _ => self.free(),
        };
        (self.axis(), (free.start + free.end) / 2)
    }

    /// What is there all the time during a match: words, and then the boards with their walls and the
    /// pieces beside them.
    pub fn front(&self) -> [Vec<Area>; 2] {
        let (mut words, mut pieces) = (Vec::new(), Vec::new());
        let (y, floor, board) = (self.y, self.floor(), self.board_width());
        let (high, wide) = (self.font.height(), 4 * solo::piece_block(self.shelf));
        let most = match self.words {
            Words::BelowPieces => Shelf::FEW,
            _ => MAX_NEXT_COUNT as usize,
        };
        for (side, left) in self.boards.into_iter().enumerate() {
            pieces.push(((left - 1, y), (board + 2, floor + 1 - y)));
            let (x, align) = self.outer(side);
            for (shelf, count) in [(self.shelf((x, align)), 1), (self.queue(side), most)] {
                let place = (shelf.align.start(shelf.place.0, wide), y);
                pieces.push((place, (wide, shelf.end_of(count) - y)));
            }
            if self.is_named {
                let (x, lines) = (align.start(x, self.hold), self.font.pitch() + high);
                words.push(((x, y), (self.hold, high)));
                words.push(((x, floor - lines), (self.hold, lines)));
            } else {
                let width = self.font.width("Lines 99");
                words.push(((left + (board - width) / 2, floor + 3), (width, high)));
            }
        }
        [words, pieces]
    }

    /// Where it is called out what the player has done.
    fn stage(&self) -> Stage {
        let free = self.free();
        let whole = free.end - free.start;
        let (start, height) = match (self.font, self.words) {
            // One or two lines in small letters of our own.
            (Font::Plain, Words::BelowPieces) if whole < 22 => (free.start + 2, 8),
            (Font::Plain, Words::BelowPieces) => (free.start + 2, 16),
            (Font::Plain, _) => (free.start, 6 * self.block / 2 * 2 + 10),
            // One line in large letters, if there is another one below it.
            (_, Words::BelowBoards) if whole < 22 => (free.start, 8),
            (_, Words::BelowBoards) => (free.start, 16),
            _ => (free.start, whole / 2),
        };
        let (width, most) = match (self.font, self.words) {
            (_, Words::BelowBoards) => (self.size.0 - 4, self.size.0),
            (Font::Plain, _) => (self.middle.end - self.middle.start, 24),
            _ => (self.middle.end - self.middle.start, 48),
        };
        Stage {
            place: (self.inside.start + self.inside.end, start + height),
            align: Align::Center,
            limits: [width.min(most), width],
            height,
            bottom: free.end,
            font: self.font,
        }
    }

    /// The places that a menu can have while both boards stay in sight, the best one first.
    fn places(&self) -> Vec<(Font, Place)> {
        let (x, start) = match self.words {
            Words::BelowBoards => (3..self.size.0 - 3, self.free().start),
            _ => (self.inside.clone(), self.y),
        };
        let bottom = self.size.1;
        let ends = [self.floor(), bottom - 4, bottom - 1];
        let places = ends.into_iter().filter(|end| *end > start).map(|end| {
            let place = Place {
                x: x.clone(),
                y: start..end,
            };
            (self.font, place)
        });
        let between = Place {
            x: self.inside.clone(),
            y: self.y..self.floor(),
        };
        places.chain([(Font::Plain, between)]).collect()
    }
}

pub fn draw(u: &mut dyn Surface, duel: &Duel, state: &DuelState) {
    let room = Room::new(u.size());
    if room.has_opponent() {
        draw_both(u, &room, duel, state);
    } else {
        draw_alone(u, duel, state);
    }
}

fn draw_both(u: &mut dyn Surface, room: &Room, duel: &Duel, state: &DuelState) {
    let goes_on = !matches!(state, DuelState::Over { .. });
    // Only the player is asked something.
    let is_asked = matches!(state, DuelState::Countdown { .. });
    let sides = duel.sides(goes_on);
    keep_board(u, duel.game);
    let mut word = kept(u, start(duel.game, state));
    let ready = word.take_if(|word| word.is_for_a_return(duel.game));
    for (i, side) in sides.iter().enumerate() {
        let is_loser = matches!(state, DuelState::Over { won, .. } if *won == Some(i == 1));
        let word = word.as_ref().filter(|_| i == 0 || !is_asked);
        let board = Board {
            field: &below_number(side.field.clone(), room.y, room.block, room.number),
            block: room.block,
            word: word.map(|news| news.lines[0].as_str()),
            progress: None,
            is_in_danger: goes_on && side.field.is_in_danger(),
            is_lost: is_loser,
            drop: duel.game.last_drop().filter(|_| goes_on && i == 0),
        };
        u.board((room.boards[i], room.y), &board);
        let corner = (room.bars[i], room.floor());
        u.garbage(corner, (room.bar, room.block), side.pending_garbage);
    }
    if goes_on {
        draw_pieces(u, room, duel, state, &sides);
    }
    draw_names(u, room, duel, state);
    if matches!(state, DuelState::Playing { .. } | DuelState::Menu(_)) {
        draw_lines(u, room, &sides);
    }
    match state {
        DuelState::Countdown { count, .. } if room.words == Words::Between => {
            u.countdown(room.center(), &shown(*count));
        }
        DuelState::Countdown { count, .. } => u.write_count(room.center(), &shown(*count)),
        DuelState::Playing { .. } => match ready {
            Some(ready) => room.stage().draw_headline(u, &ready, Ink::Normal),
            None => room.stage().draw(u, duel.game),
        },
        // The match goes on, so both boards have to stay in sight.
        DuelState::Menu(menu) => draw_menu(u, room, *menu, false),
        DuelState::Over { menu, .. } => draw_menu(u, room, *menu, true),
    }
}

/// Only the player, or only the menu.
fn draw_alone(u: &mut dyn Surface, duel: &Duel, state: &DuelState) {
    let game = duel.game;
    let room = solo::Room::new(u.size(), game.mode);
    let wins = duel.wins.map(text::wins);
    if let DuelState::Menu(menu) | DuelState::Over { menu, .. } = state {
        let note = wins.map_or_else(|| solo::summary(game), |wins| Note::of(&[&[&wins]]));
        menu::draw(u, *menu, [Some(note), None]);
        return;
    }
    let numbers = match wins {
        Some(wins) => Numbers {
            main: (wins, Ink::Normal),
            is_time: false,
            others: vec![("Lines", text::grouped(game.lines))],
        },
        None => Numbers::of(game, current_points(u, game, state)),
    };
    solo::draw_game(u, &room, game, &numbers, start(game, state));
    let corner = (room.x + room.width() + 1, room.floor());
    u.garbage(corner, (1, room.block), game.pending_garbage());
    // There is only one place for this and for a question.
    if let DuelState::Countdown {
        count,
        is_leaving: false,
    } = state
    {
        let middle = room.x + room.width() / 2;
        u.countdown((middle, (room.y + room.floor()) / 2), &shown(*count));
    }
}

/// What there is to read on the boards when a match begins, or before that if the player wants to
/// leave. Whoever means it presses the same key again.
fn start(game: &Game, state: &DuelState) -> Option<News> {
    match state {
        DuelState::Countdown { is_leaving, .. } => is_leaving.then(|| News::waiting("LEAVE?")),
        DuelState::Playing { is_waiting } => news::start(game, *is_waiting),
        DuelState::Menu(_) => news::start(game, false),
        DuelState::Over { .. } => None,
    }
}

/// How many points can be seen already.
fn current_points(u: &mut dyn Surface, game: &Game, state: &DuelState) -> u32 {
    let is_running = matches!(state, DuelState::Playing { is_waiting: false });
    solo::shown_points(u, game, !is_running)
}

fn shown(count: Option<u8>) -> String {
    count.map_or("...".to_string(), |count| count.to_string())
}

/// What the players have on hold and what comes next.
fn draw_pieces(
    u: &mut dyn Surface,
    room: &Room,
    duel: &Duel,
    state: &DuelState,
    sides: &[Side; 2],
) {
    let settings = &duel.game.settings;
    // A menu takes their place, unless it is somewhere else.
    let is_covered = matches!(state, DuelState::Menu(_)) && room.words != Words::BelowBoards;
    let has_next = settings.next_count > 0 && !is_covered;
    // Before a match, there is something else in the middle.
    let is_free = !matches!(state, DuelState::Countdown { .. }) || room.words == Words::BelowBoards;
    let most = match room.words {
        Words::BelowPieces => Shelf::FEW,
        _ => usize::MAX,
    };
    for (i, side) in sides.iter().enumerate() {
        let Queue { hold, next, .. } = &side.queue;
        if settings.hold_enabled && room.has_hold(i) {
            let name = if room.is_named { "Hold" } else { "" };
            let is_usable = !side.queue.hold_used;
            let shelf = room.shelf(room.outer(i));
            shelf.draw(u, name, hold.as_slice(), is_usable);
        }
        if has_next {
            let name = if room.has_one_name() { "" } else { "Next" };
            room.queue(i)
                .draw(u, name, &next[..most.min(next.len())], true);
        }
    }
    if has_next && room.has_one_name() && room.is_named && is_free {
        let width = room.inside.end - room.inside.start;
        let place = (room.inside.start, room.y);
        u.write_centered(place, width, "Next", room.font, Ink::Muted);
    }
}

/// The players, and what there is to win. The opponent of a match that is about points is as good as
/// the level says.
fn draw_names(u: &mut dyn Surface, room: &Room, duel: &Duel, state: &DuelState) {
    let (opponent, half) = match duel.wins {
        Some(wins) => ("Opponent".to_string(), draw_wins(u, room, wins)),
        None => {
            let points = current_points(u, duel.game, state);
            let level = format!("Level {}", duel.game.level);
            (level, draw_points(u, room, points))
        }
    };
    let y = room.above_boards(room.font);
    let distance = half + gap_beside(room.font);
    for (i, name) in ["You", &opponent].into_iter().enumerate() {
        let has_won = matches!(state, DuelState::Over { won, .. } if *won == Some(i == 0));
        let ink = if has_won { Ink::Accent } else { Ink::Muted };
        let width = room.font.width(name);
        let centered = 2 * room.boards[i] + room.board_width() - width;
        // Long ones are closer to the outer edge of the window.
        let left = match i {
            0 => centered.min(2 * (room.axis() - distance - width)).max(0),
            _ => centered
                .max(2 * (room.axis() + distance))
                .min(2 * (room.size.0 - width)),
        };
        u.write_at((left, y), name, room.font, ink);
    }
}

/// The columns between two words in one line.
fn gap_beside(font: Font) -> i32 {
    match font {
        Font::Plain => 1,
        Font::Small => 3,
        Font::Large => 5,
    }
}

/// How many matches both players have won. Returns how many columns that takes on each side of the
/// middle.
fn draw_wins(u: &mut dyn Surface, room: &Room, wins: [u32; 2]) -> i32 {
    let wins = wins.map(|wins| wins.to_string());
    let half = |font: Font| {
        let widths = wins.iter().map(|wins| font.width(wins));
        font.width(":") / 2 + 1 + gap_beside(font) + widths.max().unwrap_or(0)
    };
    let (_, largest) = room.number;
    let fonts = largest.and_smaller().iter().copied();
    // There can be any number of matches.
    let most = room.width_beside("Opponent");
    let Some(font) = first_or_last(fonts, |font| 2 * half(*font) <= most) else {
        return 0;
    };
    let (y, gap) = (room.above_boards(font), gap_beside(font));
    let left = room.axis() - font.width(":") / 2;
    let [own, opponent] = &wins;
    u.write((left, y), ":", font, Ink::Muted);
    u.write_right((left - gap, y), own, font, Ink::Normal);
    let right = left + font.width(":") + gap;
    u.write((right, y), opponent, font, Ink::Normal);
    half(font)
}

/// The points of the player. Returns the same.
fn draw_points(u: &mut dyn Surface, room: &Room, points: u32) -> i32 {
    let texts = [text::grouped(points), points.to_string()];
    let texts = texts.each_ref().map(String::as_str);
    let (width, (_, largest)) = (room.width_beside("Level 20") - 2, room.number);
    let (points, font) = within(width, &texts, largest);
    let place = (room.axis() - width / 2, room.above_boards(font));
    u.write_centered(place, width, points, font, Ink::Normal);
    font.width(points) / 2 + 1
}

/// How many lines both players have cleared.
fn draw_lines(u: &mut dyn Surface, room: &Room, sides: &[Side; 2]) {
    let font = room.font;
    let pitch = font.pitch();
    let y = room.floor() - pitch - font.height();
    for (i, side) in sides.iter().enumerate() {
        if !room.is_named {
            // An opponent can claim anything, but there is only so much room.
            let lines = side.lines.min(9_999).to_string();
            // The numbers are next to each other.
            let mut texts = [("Lines", Ink::Muted), (&lines, Ink::Normal)];
            if i == 1 {
                texts.reverse();
            }
            let widths = texts.map(|(text, _)| font.half_columns(text));
            let gap = 2 * 4;
            let spare = 2 * room.board_width() - widths[0] - gap - widths[1];
            let left = 2 * room.boards[i] + spare / 2;
            for ((text, ink), left) in texts.into_iter().zip([left, left + widths[0] + gap]) {
                u.write_at((left, room.floor() + 3), text, font, ink);
            }
        } else if room.has_hold(i) {
            let (x, align) = room.outer(i);
            let texts = [text::grouped(side.lines), side.lines.to_string()];
            let texts = texts.each_ref().map(String::as_str);
            let (number, number_font) = within(room.hold, &texts, font);
            u.write_beside((2 * x, y), align, "Lines", font, Ink::Muted);
            u.write_beside((2 * x, y + pitch), align, number, number_font, Ink::Normal);
        }
    }
}

/// Draws a menu so that both boards stay in sight, and its title if somebody should read that.
fn draw_menu(u: &mut dyn Surface, room: &Room, menu: Menu, has_title: bool) {
    let content = menu.content;
    let (mut titles, mut places) = (Vec::new(), Vec::new());
    for (font, place) in room.places() {
        if !has_title {
            titles.push((font, Vec::new(), 0));
            places.push((font, place));
            continue;
        }
        let fonts = match font {
            Font::Plain => &Font::ALL[1..],
            _ => &Font::ALL[..2],
        };
        for (title_font, lines) in headlines(&content.title, fonts) {
            let is_narrow = lines
                .iter()
                .all(|line| title_font.width(line) <= place.x.end - place.x.start);
            let distances: &[i32] = if font == Font::Plain { &[0] } else { &[4, 0] };
            for distance in distances.iter().filter(|_| is_narrow) {
                let height = lines.len() as i32 * (title_font.height() + 2) + distance;
                let below = Place {
                    y: place.y.start + height..place.y.end,
                    ..place.clone()
                };
                titles.push((title_font, lines.clone(), height));
                places.push((font, below));
            }
        }
    }
    let is_low = room.words == Words::BelowBoards;
    let Some((way, plan)) = Plan::find(menu, content.lines.len(), &places, is_low) else {
        return;
    };
    let (font, lines, height) = &titles[way];
    let rows = plan.rows();
    let x = (room.inside.start, room.inside.end - room.inside.start);
    for (y, line) in (rows.start - height..)
        .step_by(font.height() as usize + 2)
        .zip(lines)
    {
        u.write_centered((x.0, y), x.1, line, *font, Ink::from(content.tone));
    }
    plan.draw(u);
}
