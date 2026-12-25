//! A game for one player.
//!
//! The number that counts is above the board. What comes next is on the right. On the left is the piece
//! on hold, and below that whatever has just happened. The other numbers are at the bottom there, or
//! where there is little room, on both sides of the one above the board. After the game, its result
//! takes the place of the next pieces, and the board stays as it is.
//!
//! By the rules of the console, there is no hold. It has all pieces counted there instead, so whatever
//! happens can be read below the next one.

use super::menu::{self, Column, Grid, Note, headlines, wrap, write_row};
use super::{first_or_last, last_line, write_keys_below, write_menu_keys};
use crate::game::{BOARD_WIDTH, COUNTING_ORDER, VISIBLE_HEIGHT};
use crate::game::{Game, GameMode, LAST_SECONDS, Progress, Queue};
use crate::render::board::{Field, lengths_of, time_to_fade, time_to_flash};
use crate::render::letters::Font;
use crate::render::news::{self, News};
use crate::render::panel::Menu;
use crate::render::surface::{Align, Board, Ink, Surface};
use crate::render::{Ending, SoloState, text};

/// From a board to what is beside it, in the font of the terminal and in letters of our own.
const GAP: [i32; 2] = [3, 5];

/// Where the numbers are that matter less than the one above the board.
#[derive(Clone, Copy, PartialEq)]
enum Others {
    /// On the left of the board, down at its floor.
    Low,
    /// On both sides of the one above the board.
    High,
    /// The same, but the names are above the values.
    Stacked,
    /// In one line with the one above the board. There is no room for anything on the left.
    Narrow,
}

/// Where everything is in a window of a certain size, in pixels.
pub struct Room {
    size: (i32, i32),
    mode: GameMode,
    /// How many pixels a block has in every direction.
    pub block: i32,
    /// The upper left corner of the board.
    pub x: i32,
    pub y: i32,
    /// What is on the left of the board ends before the first one of these columns, and what is on its
    /// right begins with the second one.
    sides: [i32; 2],
    /// Where the number above the board is, and how large that can be.
    number: (i32, Font),
    others: Others,
    /// For everything else.
    font: Font,
}

impl Room {
    /// For a window with these columns and rows of pixels.
    pub fn new(size: (i32, i32), mode: GameMode) -> Self {
        // Large blocks are what matters most.
        let ways = [
            (4, Self::usual(mode)),
            (4, Others::Stacked),
            (3, Self::usual(mode)),
            (3, Others::Stacked),
            (2, Others::High),
            (2, Others::Stacked),
        ];
        let mut ways = ways.into_iter();
        let room = ways.find_map(|(block, others)| Self::with_letters(size, mode, block, others));
        room.unwrap_or_else(|| Self::plain(size, mode))
    }

    /// Where the numbers beside the board are if there is enough room.
    fn usual(mode: GameMode) -> Others {
        match mode {
            // The pieces that are counted there take all of it.
            GameMode::Classic => Others::High,
            _ => Others::Low,
        }
    }

    /// With letters of our own, if there is enough room.
    fn with_letters(size: (i32, i32), mode: GameMode, block: i32, others: Others) -> Option<Self> {
        let font = Font::Small;
        let top = match others {
            Others::Stacked => font.pitch() + font.height(),
            _ => font.height(),
        };
        // Beside smaller blocks, a larger number would be too much.
        let large = (Font::Large, top.max(Font::Large.height()));
        let tops = [large, (font, top)];
        let tops = &tops[usize::from(block < 4)..];
        let (number, y) = place_above(size.1, block, tops, font)?;
        let room = Self::around((size, mode), block, (number, y), others, font);
        let least = match others {
            Others::Stacked => font.width("312480"),
            _ => width_of_number("Lines", "149/150", font),
        };
        // With some air at the edge of the window.
        (room.sides[0] > least).then_some(room)
    }

    /// In the font of the terminal.
    fn plain(size: (i32, i32), mode: GameMode) -> Self {
        let (block, font) = (2, Font::Plain);
        let fonts = [(Font::Small, Font::Small.height()), (font, font.height())];
        let place = |tops| place_above(size.1, block, tops, font);
        let place = |tops| place(tops).unwrap_or(((0, font), 2));
        let around = |place, others| Self::around((size, mode), block, place, others, font);
        let room = around(place(&fonts), Self::usual(mode));
        if room.sides[0] < 16 {
            return around(place(&fonts[1..]), Others::Narrow);
        }
        room
    }

    /// With the board in the middle. `(number, y)` is where the number above it is, and where it
    /// begins.
    fn around(
        (size, mode): ((i32, i32), GameMode),
        block: i32,
        (number, y): ((i32, Font), i32),
        others: Others,
        font: Font,
    ) -> Self {
        let gap = GAP[usize::from(font != Font::Plain)];
        let board = BOARD_WIDTH as i32 * block;
        // What comes next has to be in the window, even if nothing else is.
        let last = size.0 - board - gap - 4 * piece_block(block);
        let x = ((size.0 - board) / 2).min(last);
        Self {
            size,
            mode,
            block,
            x,
            y,
            sides: [x - gap, x + board + gap],
            number,
            others,
            font,
        }
    }

    pub fn width(&self) -> i32 {
        self.block * BOARD_WIDTH as i32
    }

    /// The row of pixels below the board.
    pub fn floor(&self) -> i32 {
        self.y + self.block * VISIBLE_HEIGHT as i32
    }

    /// The place of the board with its walls and its floor, and of the pieces that come next.
    pub fn front(&self) -> ((i32, i32), (i32, i32)) {
        let start = self.x - 1;
        let end = self.sides[1] + 4 * piece_block(self.block);
        ((start, self.y), (end - start, self.floor() + 1 - self.y))
    }

    fn is_narrow(&self) -> bool {
        self.others == Others::Narrow
    }

    /// Whether all numbers are above the board or beside that, which is where the sky is.
    pub fn has_high_numbers(&self) -> bool {
        self.others != Others::Low
    }

    /// The first column of what is on the left of the board all the time and in the sky, in a row of
    /// pixels: the numbers beside the one above the board, and the piece on hold with its name.
    pub fn left_edge(&self, y: i32) -> Option<i32> {
        let (font, hold) = (self.font, self.hold());
        let width = if (self.y..self.y + font.height()).contains(&y) {
            font.width("Hold")
        } else if (self.y..hold.end_of(1)).contains(&y) {
            4 * piece_block(self.block)
        } else if self.has_high_numbers() && (self.number.0..self.y).contains(&y) {
            font.width("Lines 149")
        } else {
            return None;
        };
        Some(self.sides[0] - width)
    }

    /// What is on both sides of the board all the time by the rules of the console, and in the end what
    /// is called out there: corners and sizes.
    pub fn sides_of_console(&self) -> [((i32, i32), (i32, i32)); 5] {
        let (font, next, stage) = (self.font, self.next(), self.stage());
        let [left, right] = self.sides;
        let block = piece_block(self.block);
        let number = match self.others {
            Others::Stacked => font.width("Lines"),
            _ => font.width("Lines 149"),
        };
        let counts = 4 * COUNTED_BLOCK + space(font) + font.width("49");
        [
            (
                (left - number, self.number.0),
                (number, self.y - self.number.0),
            ),
            ((left - counts, self.y), (counts, self.floor() - self.y)),
            ((right, self.y), (font.width("Next"), font.height())),
            ((right, self.y + next.head()), (4 * block, 2 * block)),
            (
                (right, stage.place.1),
                (font.width("Double +300"), font.height()),
            ),
        ]
    }

    /// Where something is called out if there is no room beside the board. Where the window ends, there
    /// is only one line for that and for the keys.
    fn line_below(&self) -> i32 {
        (self.floor() + 4).min(last_line(Font::Plain, self.size.1))
    }

    /// Whether something can be called out while there is something to read about the keys.
    fn has_room_for_both(&self) -> bool {
        !self.is_narrow() || self.line_below() + 4 <= last_line(Font::Plain, self.size.1)
    }

    /// From one of the numbers at the floor to the next one.
    fn number_pitch(&self) -> i32 {
        match (self.font, self.block) {
            (Font::Plain, _) => 2,
            (_, ..4) => 8,
            _ => 10,
        }
    }

    fn hold(&self) -> Shelf {
        Shelf {
            place: (self.sides[0], self.y),
            align: Align::Right,
            block: self.block,
            font: self.font,
            mode: self.mode,
        }
    }

    fn next(&self) -> Shelf {
        Shelf {
            place: (self.sides[1], self.y),
            align: Align::Left,
            ..self.hold()
        }
    }

    /// Where something is called out if there is room: beside the board, below the only piece there.
    fn stage(&self) -> Stage {
        let [left, right] = self.sides;
        let (piece, free) = match self.mode {
            GameMode::Classic => (self.next(), self.size.0 - right),
            _ => (self.hold(), left),
        };
        let numbers = match self.others {
            Others::Low => 2 * self.number_pitch() + 2,
            _ => 0,
        };
        // With some air at the edge of the window.
        let limits = match self.font {
            Font::Plain => [24, 24],
            _ => [48, free],
        };
        let limits = limits.map(|width: i32| width.min(free - 2));
        // Two lines, if possible in large letters.
        let height = match self.font {
            Font::Plain => 17,
            _ if self.block > 3 && limits[0] > Font::Large.width("DOUBLE") => 30,
            _ if limits[0] > Font::Large.width("TETRIS") => 18,
            _ => 16,
        };
        Stage {
            place: (2 * piece.place.0, piece.end_of(1) + 1 + height),
            align: piece.align,
            limits,
            height,
            bottom: self.floor() - numbers,
            font: self.font,
        }
    }
}

/// From one piece to the next that is not on a board, if blocks have so many pixels there.
pub const fn piece_distance(block: i32) -> i32 {
    3 * block
}

/// Pieces that are only counted are smaller than the next one, which matters more.
const COUNTED_BLOCK: i32 = 2;

/// How many pixels the blocks of a piece have that is not on a board.
pub fn piece_block(block: i32) -> i32 {
    block.min(3)
}

/// Finds the place for a board in a window of this height, and the one for a number above it. What that
/// can be written in comes with how high everything is that is above the board, the best one first. If
/// possible, there is a free row of blocks below it, where pieces come in, and the keys below the board
/// can be written in the font `keys`. A quarter of what is free is above all that.
pub fn place_above(
    height: i32,
    block: i32,
    tops: &[(Font, i32)],
    keys: Font,
) -> Option<((i32, Font), i32)> {
    // Below the board are its floor and the keys.
    let board = block * VISIBLE_HEIGHT as i32;
    let free = height - board - 3;
    let tops = tops.iter().copied();
    let with_row = tops.clone();
    let with_row = with_row.flat_map(|top| (block..block + 4).rev().map(move |gap| (top, gap)));
    let without = tops.flat_map(|top| {
        let least = top.0.margin();
        (least..block.max(least)).rev().map(move |gap| (top, gap))
    });
    let place = |((font, top), gap): ((Font, i32), i32)| {
        let needed = top + gap;
        // Letters of our own do not touch the edge of the window.
        let least = i32::from(font != Font::Plain);
        let above = ((free - needed) / 4).max(least);
        // Boards begin with a whole row.
        let above = above + (above + needed) % 2;
        let y = above + needed;
        // The number should not touch the pieces that come in.
        let above = above - i32::from(gap == block && above > least);
        let number = (above + top - font.height(), font);
        (y <= free).then_some((number, y))
    };
    // A smaller number is better than smaller keys.
    let has_keys = |&(_, y): &(_, i32)| y + board + 3 <= last_line(keys, height);
    let with_keys = with_row.clone().filter_map(place).find(has_keys);
    with_keys.or_else(|| with_row.chain(without).find_map(place))
}

/// Leaves out what is above a board at `y` unless there is a free row of blocks below the number.
pub fn below_number(mut field: Field, y: i32, block: i32, number: (i32, Font)) -> Field {
    if y - block < number.0 + number.1.height() {
        field.entry = Field::EMPTY.entry;
    }
    field
}

pub fn draw(u: &mut dyn Surface, game: &Game, state: &SoloState, keys: &str) {
    let room = Room::new(u.size(), game.mode);
    match state {
        SoloState::Playing { is_waiting, .. } => {
            let score = shown_points(u, game, *is_waiting);
            let start = news::start(game, *is_waiting);
            draw_game(u, &room, game, &Numbers::of(game, score), start, keys);
        }
        // Nobody can think about the next move while the game stands still.
        SoloState::Paused(menu) => menu::draw(u, *menu, [Some(summary(game)), None]),
        SoloState::Over { ending, menu } => match Verdict::new(&room, *menu) {
            Some(verdict) => {
                draw_last_board(u, &room, game, *ending == Ending::Lost);
                verdict.draw(u);
                draw_numbers(u, &room, &Numbers::of(game, game.score));
                draw_counts(u, &room, game);
                write_menu_keys(u, room.floor(), keys, room.font);
            }
            None => menu::draw(u, *menu, [Some(summary(game)), None]),
        },
    }
}

/// New points are counted one by one, unless the clock stands still. Then that would never end.
pub fn shown_points(u: &mut dyn Surface, game: &Game, is_still: bool) -> u32 {
    let missing = match game.last_action() {
        Some((action, age)) if !is_still => action.points as f32 * (1.0 - u.progress(age)),
        _ => 0.0,
    };
    game.score.saturating_sub(missing as u32)
}

/// Everything there is to see while somebody plays. `start` is what is called out before that, or when
/// it begins.
pub fn draw_game(
    u: &mut dyn Surface,
    room: &Room,
    game: &Game,
    numbers: &Numbers,
    start: Option<News>,
    mut keys: &str,
) {
    keep_board(u, game);
    let start = kept(u, start);
    // After a pause, there are pieces on the board. They would be in front of the word, and the player
    // has to see them.
    let is_waiting = start.as_ref().is_some_and(|news| news.lasts.is_none());
    let goes_on = is_waiting && !game.elapsed().is_zero();
    draw_board(u, room, game, start.as_ref().filter(|_| !goes_on));
    draw_queues(u, room, game);
    draw_numbers(u, room, numbers);
    draw_counts(u, room, game);
    match start {
        Some(ready) if goes_on && room.is_narrow() => {
            call_out_below(u, room, &[(ready.lines.join(" "), Ink::Normal)]);
            if !room.has_room_for_both() {
                keys = "";
            }
        }
        Some(ready) if goes_on => room.stage().draw_headline(u, &ready, Ink::Normal),
        Some(_) => {}
        None if room.is_narrow() => {
            if keys.is_empty() || room.has_room_for_both() {
                draw_news_below(u, room, game);
            }
        }
        None => room.stage().draw(u, game),
    }
    write_keys_below(u, room.floor(), keys, room.font, Ink::Quiet);
}

/// `word` is what there is to read on the board before the game begins.
fn draw_board(u: &mut dyn Surface, room: &Room, game: &Game, word: Option<&News>) {
    let field = below_number(Field::of_player(game), room.y, room.block, room.number);
    let board = Board {
        field: &field,
        block: room.block,
        word: word.map(|news| news.lines[0].as_str()),
        progress: Progress::of(game).goal,
        is_in_danger: game.mode.can_be_lost() && field.is_in_danger(),
        is_lost: false,
        drop: game.last_drop(),
    };
    u.board((room.x, room.y), &board);
}

/// The board after a game. Nothing is going to land or to be cleared any more.
fn draw_last_board(u: &mut dyn Surface, room: &Room, game: &Game, is_lost: bool) {
    let field = Field::new(&game.snapshot());
    let board = Board {
        field: &below_number(field, room.y, room.block, room.number),
        block: room.block,
        word: None,
        progress: Progress::of(game).goal,
        is_in_danger: false,
        is_lost,
        drop: None,
    };
    u.board((room.x, room.y), &board);
}

/// Asks for the next frame when something on the board is going to look different.
pub fn keep_board(u: &mut dyn Surface, game: &Game) {
    let [flash, fade] = u.steps();
    let times = [time_to_flash(game, flash), time_to_fade(game, fade)];
    for time in times.into_iter().flatten() {
        u.refresh_after(time);
    }
}

/// Asks for the next frame when these news are gone.
pub fn kept(u: &mut dyn Surface, news: Option<News>) -> Option<News> {
    if let Some(lasts) = news.as_ref().and_then(|news| news.lasts) {
        u.refresh_after(lasts);
    }
    news
}

/// A place for pieces, one below the other, with a word above them that says what they are.
#[derive(Clone, Copy)]
pub struct Shelf {
    /// A column, and a row of pixels.
    pub place: (i32, i32),
    /// Which part of the word and of each piece is there.
    pub align: Align,
    /// How large blocks are on the board that the pieces belong to.
    pub block: i32,
    pub font: Font,
    /// It says which way round pieces come in.
    pub mode: GameMode,
}

impl Shelf {
    /// How many pieces there can be if something else is below them.
    pub const FEW: usize = 4;

    pub fn draw(self, u: &mut dyn Surface, name: &str, kinds: &[usize], is_usable: bool) {
        let (x, mut y) = self.place;
        u.write_beside((2 * x, y), self.align, name, self.font, Ink::Muted);
        y += self.head();
        let block = piece_block(self.block);
        let size = (4 * block, 2 * block);
        for &kind in kinds {
            u.reserve((self.align.start(x, size.0), y), size);
            let piece = self.mode.new_piece(kind);
            // All gaps should look alike, so what has only one row is between the two rows of the
            // others.
            let [columns, rows] = lengths_of(&piece);
            let lower = if rows == 1 { (block + 1) / 2 } else { 0 };
            let place = (self.align.start(x, block * columns), y + lower);
            u.piece(place, block, &piece, is_usable);
            y += piece_distance(self.block);
        }
    }

    /// From the word to the first piece.
    fn head(self) -> i32 {
        // Six pieces are as high as a board if they are a little closer to the word there.
        let is_tight = self.font != Font::Plain && self.block < 3;
        self.font.height() + if is_tight { 1 } else { self.block }
    }

    /// Without room for a word above the pieces.
    pub fn without_name(self) -> Self {
        let (x, y) = self.place;
        Self {
            place: (x, y - self.head() + 1),
            ..self
        }
    }

    /// Where so many pieces end.
    pub fn end_of(self, count: usize) -> i32 {
        self.place.1 + self.head() + piece_distance(self.block) * count as i32 - self.block
    }

    pub fn draw_next(self, u: &mut dyn Surface, queue: &Queue, most: usize) {
        self.draw(u, "Next", &queue.next[..most.min(queue.next.len())], true);
    }

    pub fn draw_hold(self, u: &mut dyn Surface, queue: &Queue) {
        self.draw(u, "Hold", queue.hold.as_slice(), !queue.hold_used);
    }
}

/// What comes next, and what has been set aside.
fn draw_queues(u: &mut dyn Surface, room: &Room, game: &Game) {
    let (queue, settings) = (game.queue(), &game.settings);
    let (hold, next) = (room.hold(), room.next());
    let has_room = room.sides[0] >= 4 * piece_block(room.block);
    let is_below = settings.hold_enabled && !has_room;
    if settings.next_count > 0 {
        let most = if is_below { Shelf::FEW } else { usize::MAX };
        next.draw_next(u, &queue, most);
    }
    if settings.hold_enabled {
        let hold = if is_below {
            let y = next.end_of(Shelf::FEW) + room.block;
            Shelf {
                place: (room.sides[1], y),
                ..next
            }
        } else {
            hold
        };
        hold.draw_hold(u, &queue);
    }
}

/// How many pieces of each kind have come in, spread over the height of the board. The console keeps
/// count of that as well.
fn draw_counts(u: &mut dyn Surface, room: &Room, game: &Game) {
    const BLOCK: i32 = COUNTED_BLOCK;
    if game.mode != GameMode::Classic || room.is_narrow() {
        return;
    }
    let (font, start) = (room.font, room.sides[0] - 4 * BLOCK);
    // Seven lines in letters of our own are higher than a small board. Bars are not.
    let has_bars = font != Font::Plain && room.block < 3;
    let height = if has_bars {
        2 * BLOCK
    } else {
        font.height().max(2 * BLOCK)
    };
    let free = room.floor() - room.y - height;
    let gaps = COUNTING_ORDER.len() as i32 - 1;
    let pitch = free / gaps;
    let first = room.y + (free - gaps * pitch) / 2;
    let counts = COUNTING_ORDER.map(|kind| game.dealt(kind));
    // What is counted ends here. If that gets too long, all bars become shorter.
    let end = start - space(font);
    let longest = counts.into_iter().max().unwrap_or(0) as f32;
    let scale = ((end - 2) as f32 / longest).min(1.0);
    let rows = (first..).step_by(pitch as usize);
    for ((y, kind), count) in rows.zip(COUNTING_ORDER).zip(counts) {
        let piece = game.mode.new_piece(kind);
        let [columns, rows] = lengths_of(&piece);
        let place = (
            start + BLOCK * (4 - columns) / 2,
            y + (height - BLOCK * rows + 1) / 2,
        );
        u.piece(place, BLOCK, &piece, true);
        if has_bars {
            let length = (count as f32 * scale).ceil() as i32;
            u.bar((end - length, y + 1), (length, 2), Ink::Muted);
        } else {
            let y = y + height - font.height();
            u.write_right((end, y), &count.to_string(), font, Ink::Muted);
        }
    }
}

/// From a name to the value behind it.
fn space(font: Font) -> i32 {
    if font == Font::Plain { 1 } else { 3 }
}

/// How many columns both take in one line.
fn width_of_number(name: &str, value: &str, font: Font) -> i32 {
    font.width(name) + space(font) + font.width(value)
}

/// How well it goes.
pub struct Numbers {
    /// What counts, and how it is written.
    pub main: (String, Ink),
    /// Whether that is a time.
    pub is_time: bool,
    /// Everything else with its name.
    pub others: Vec<(&'static str, String)>,
}

impl Numbers {
    /// With as many points as can be seen already.
    pub fn of(game: &Game, score: u32) -> Self {
        let left = game.time_remaining();
        let is_last = left.is_some_and(|left| left.as_secs() < LAST_SECONDS);
        // Then the clock has nothing to say any more.
        let is_over = left.is_some_and(|left| left.is_zero());
        let score = text::grouped(score);
        let time = text::time(left.unwrap_or(game.elapsed()));
        let lines = match game.goal() {
            Some(goal) => format!("{}/{goal}", game.lines),
            None => text::grouped(game.lines),
        };
        let lines = ("Lines", lines);
        let (main, others) = match game.mode {
            GameMode::Sprint => (time, vec![lines]),
            GameMode::Ultra if is_over => (score, vec![lines]),
            GameMode::Ultra => (time, vec![("Score", score), lines]),
            // There is only one level.
            GameMode::Zen => (score, vec![lines]),
            GameMode::Classic => (score, vec![lines, ("Level", game.level.to_string())]),
            _ => (score, vec![("Level", game.level.to_string()), lines]),
        };
        let is_time = game.mode.is_race() && !is_over;
        let ink = if is_time && is_last {
            Ink::Alert
        } else {
            Ink::Normal
        };
        Self {
            main: (main, ink),
            is_time,
            others,
        }
    }
}

/// All of it in one or two lines.
pub fn summary(game: &Game) -> Note {
    let Numbers { main, others, .. } = Numbers::of(game, game.score);
    let others = others.into_iter().map(|(name, value)| match name {
        "Lines" if game.goal().is_none() => text::count(game.lines, "line"),
        "Lines" => format!("{value} lines"),
        name => format!("{name} {value}"),
    });
    Note::of_numbers(main.0, &others.collect::<Vec<_>>())
}

fn draw_numbers(u: &mut dyn Surface, room: &Room, numbers: &Numbers) {
    let (y, largest) = room.number;
    let (main, ink) = &numbers.main;
    let others = numbers.others.iter();
    if room.is_narrow() {
        // All in one line, which is the only place that there is.
        let others: Vec<String> = others
            .map(|(name, value)| format!("{name} {value}"))
            .collect();
        let row = [(main.clone(), *ink), (others.join("  "), Ink::Muted)];
        if !write_row(u, y, &row, Font::Plain, [2, 0]) {
            write_row(u, y, &row[..1], Font::Plain, [2, 0]);
        }
        return;
    }
    let (font, pitch) = (room.font, room.number_pitch());
    let [left, right] = room.sides;
    // If there is something on both sides, it must not come too close to that. For large letters, that
    // goes out of the way as far as it can.
    let limit = match room.others {
        Others::Low => room.size.0,
        _ => right - left - 8,
    };
    let spare = match (room.others, largest) {
        (Others::High, Font::Large) => {
            let widths = numbers.others.iter();
            let widths = widths.map(|(name, value)| width_of_number(name, value, font));
            2 * (left - 2 - widths.max().unwrap_or(0)).max(0)
        }
        _ => 0,
    };
    // Commas go before it gets smaller.
    let short = main.replace(',', "");
    let ways = [largest, font].into_iter();
    let mut ways = ways.flat_map(|font| [main, &short].map(|text| (font, text)));
    let way = ways.find(|(font, text)| font.width(text) <= limit + spare);
    let (main_font, main) = way.unwrap_or((font, &short));
    let more = ((main_font.width(main) - limit + 1) / 2).max(0);
    let [left, right] = [left - more, right + more];
    let bottom = y + largest.height();
    let y = bottom - main_font.height();
    if numbers.is_time {
        draw_clock(u, (room.x + room.width() / 2, y), main, main_font, *ink);
    } else {
        u.write_centered((room.x, y), room.width(), main, main_font, *ink);
    }

    let count = numbers.others.len() as i32;
    for (i, (name, value)) in (0..).zip(others) {
        let (x, align) = match room.others {
            Others::Low => (left, Align::Right),
            _ if i == 0 => (left, Align::Right),
            _ => (right, Align::Left),
        };
        let y = match room.others {
            Others::Low => room.floor() - font.height() - pitch * (count - 1 - i),
            _ => bottom - font.height(),
        };
        if room.others == Others::Stacked {
            // How far it is to the goal can also be seen on the floor.
            let done = value.split('/').next().unwrap_or(value);
            let texts = [value, done, &value.replace(',', "")];
            let (value, value_font) = within(left - 1, &texts, font);
            u.write_beside((2 * x, y - font.pitch()), align, name, font, Ink::Muted);
            u.write_beside((2 * x, y), align, value, value_font, Ink::Normal);
            continue;
        }
        // The name is directly before the value.
        let named = font.width(name) + space(font);
        let free = match align {
            Align::Right => x,
            _ => room.size.0 - x,
        };
        let short = value.replace(',', "");
        let (value, value_font) = within(free - 1 - named, &[value, &short], font);
        let start = align.start(x, named + value_font.width(value));
        u.write((start, y), name, font, Ink::Muted);
        u.write((start + named, y), value, value_font, Ink::Normal);
    }
}

/// The first of some texts that takes no more than so many columns, and what it is written in. All of
/// them come before smaller letters.
pub fn within<'a>(columns: i32, texts: &[&'a str], font: Font) -> (&'a str, Font) {
    let fonts = Font::ALL.into_iter();
    let fonts = fonts.filter(|other| other.height() <= font.height());
    let mut ways = fonts.flat_map(|font| texts.iter().map(move |text| (*text, font)));
    let first = ways.find(|(text, font)| font.width(text) <= columns);
    // An opponent can claim anything.
    first.unwrap_or(("", Font::Plain))
}

/// A time whose digits stay where they are while it is running. The hundredths matter less.
fn draw_clock(u: &mut dyn Surface, (middle, y): (i32, i32), time: &str, font: Font, ink: Ink) {
    let (seconds, hundredths) = time.split_at(time.find('.').unwrap_or(time.len()));
    let small = if font == Font::Large {
        Font::Small
    } else {
        font
    };
    let parts = [(seconds, font, ink), (hundredths, small, Ink::Muted)];
    let letters = parts.iter().flat_map(|&(text, font, ink)| {
        let letters = text.chars();
        letters.map(move |letter| (letter, font, ink))
    });
    // Without the distance to the next one.
    let place_of = |font: Font, letter: char| {
        font.half_columns_of(if letter.is_ascii_digit() { '0' } else { letter })
    };
    let widths = letters
        .clone()
        .map(|(letter, font, _)| place_of(font, letter) + font.gap());
    let mut left = 2 * middle - (widths.sum::<i32>() - small.gap()) / 2;
    for (letter, letter_font, ink) in letters {
        let place = place_of(letter_font, letter);
        let margin = place - letter_font.half_columns_of(letter);
        // All of them stand on the same line.
        let y = y + font.height() - letter_font.height();
        u.write_at((left + margin, y), &letter.to_string(), letter_font, ink);
        left += place + letter_font.gap();
    }
}

/// Where a game calls out what has just happened. Everything has a fixed place, so nothing jumps
/// around.
pub struct Stage {
    /// Large words end above this place, and small ones begin there. It is counted in halves of a
    /// column and in rows of pixels.
    pub place: (i32, i32),
    /// Which part of all of them is there.
    pub align: Align,
    /// How many columns the large ones can take, and the small ones.
    pub limits: [i32; 2],
    /// How much room there is for the large ones.
    pub height: i32,
    /// Where the small ones have to end.
    pub bottom: i32,
    pub font: Font,
}

impl Stage {
    pub fn draw(&self, u: &mut dyn Surface, game: &Game) {
        if let Some(news) = kept(u, news::headline(game)) {
            self.draw_headline(u, &news, Ink::Accent);
        }
        self.draw_details(u, game);
    }

    /// Large words that are being spelled out.
    pub fn draw_headline(&self, u: &mut dyn Surface, news: &News, ink: Ink) {
        let (place, y) = self.place;
        let words = news.lines.join(" ");
        // Large ones are further away from what is below them.
        let height = |lines: usize, font: Font| {
            lines as i32 * font.pitch() + if font == Font::Large { 2 } else { 0 }
        };
        let ways = headlines(&words, &Font::ALL);
        let way = first_or_last(ways, |(font, lines)| {
            let is_narrow = lines.iter().all(|line| font.width(line) <= self.limits[0]);
            is_narrow && height(lines.len(), *font) <= self.height
        });
        let Some((font, lines)) = way else {
            return;
        };
        let mut letters = u.letters(news.age);
        let rows = (y - height(lines.len(), font)..).step_by(font.pitch() as usize);
        for (y, line) in rows.zip(lines) {
            let left = self.align.start(place, font.half_columns(line));
            let shown: String = line.chars().take(letters).collect();
            letters -= shown.chars().count();
            u.write_at((left, y), &shown, font, ink);
        }
    }

    /// Everything else about it. If there is too much to say, something is left out before that takes
    /// smaller letters.
    fn draw_details(&self, u: &mut dyn Surface, game: &Game) {
        let ((place, y), limit) = (self.place, self.limits[1]);
        // Nothing should be broken in two, if that is possible.
        let fonts = [(self.font, false), (self.font, true), (Font::Plain, true)];
        let ways = fonts
            .into_iter()
            .flat_map(|way| (0..4).map(move |left_out| (way, left_out)));
        let ways = ways.filter_map(|((font, can_break), left_out)| {
            let parts = kept(u, news::details(game, left_out))?.lines;
            let is_narrow = parts.iter().all(|part| font.width(part) <= limit);
            Some((font, wrap(&parts, font, limit), is_narrow || can_break))
        });
        let way = first_or_last(ways, |(font, lines, is_whole)| {
            let height = font.pitch() * lines.len() as i32 - font.margin();
            let is_narrow = lines.iter().all(|line| font.width(line) <= limit);
            *is_whole && is_narrow && y + height <= self.bottom
        });
        let Some((font, lines, _)) = way else {
            return;
        };
        for (y, line) in (y..self.bottom).step_by(font.pitch() as usize).zip(lines) {
            u.write_beside((place, y), self.align, &line, font, Ink::Normal);
        }
    }
}

/// Everything that is called out in one line below the board, as much of it as there is room for.
fn draw_news_below(u: &mut dyn Surface, room: &Room, game: &Game) {
    let headline = kept(u, news::headline(game));
    let headline = headline.map_or(String::new(), |news| news.lines.join(" "));
    let _ = (0..4).any(|left_out| {
        let details = kept(u, news::details(game, left_out));
        let details = details.map_or(String::new(), |news| news.lines.join("  "));
        let parts = [(headline.clone(), Ink::Accent), (details, Ink::Normal)];
        call_out_below(u, room, &parts)
    });
}

fn call_out_below(u: &mut dyn Surface, room: &Room, parts: &[(String, Ink)]) -> bool {
    write_row(u, room.line_below(), parts, Font::Plain, [2, 0])
}

/// How a game has ended and what to do next, beside the board.
struct Verdict<'a> {
    place: (i32, i32),
    /// The title in one or two lines.
    title: Vec<&'a str>,
    title_font: Font,
    /// What is free below it.
    below: i32,
    ink: Ink,
    lines: Column<'a>,
}

impl<'a> Verdict<'a> {
    /// Returns `None` if there is not enough room.
    fn new(room: &Room, menu: Menu<'a>) -> Option<Self> {
        // Some air is left at the edge of the window, and better a bit more of it, even if the title
        // needs two lines for that.
        let air: &[i32] = match room.font {
            Font::Plain => &[1],
            _ => &[3, 1],
        };
        let mut ways = air.iter();
        ways.find_map(|air| Self::before(room.size.0 - air, room, menu))
    }

    /// The same, but nothing gets as far as this column.
    fn before(end: i32, room: &Room, menu: Menu<'a>) -> Option<Self> {
        let free = end - room.sides[1];
        let is_large = room.block > 3 && free - 6 >= Font::Large.width("RECORD!");
        // It is a bit further away from the board than anything else, if there is enough room for that.
        let (fonts, distance) = match room.font {
            Font::Plain => (&Font::ALL[1..], 2),
            _ if is_large => (&Font::ALL[..2], (free - 50).clamp(2, 9)),
            _ => (&Font::ALL[1..2], (free - 50).clamp(2, 9)),
        };
        let below: &[i32] = match room.font {
            Font::Plain => &[0],
            _ => &[6, 2, 0],
        };
        let titles = headlines(&menu.content.title, fonts);
        let grids = || Grid::all(room.font).flat_map(Grid::distances);
        let ways = titles.flat_map(|title| {
            let ways = below
                .iter()
                .flat_map(|below| grids().map(|grid| (*below, grid)));
            ways.map(move |(below, grid)| (title.clone(), below, grid))
        });
        let ways = ways.map(|((title_font, title), below, grid)| {
            let width = title.iter().map(|line| title_font.width(line)).max();
            let width = width.unwrap_or(0);
            // A wide title comes closer to the board.
            let distance = (free - width).clamp(2, distance);
            let width = width.max(40).min(free - distance - grid.padding);
            Self {
                place: (room.sides[1] + distance, room.y),
                title,
                title_font,
                below,
                ink: Ink::from(menu.content.tone),
                lines: Column::beside(menu, grid, width),
            }
        });
        let mut ways = ways.filter(|way| way.fits((end, room.floor())));
        ways.next()
    }

    /// Whether everything is on the left of this column, and above this row of pixels.
    fn fits(&self, (right, below): (i32, i32)) -> bool {
        let (x, y) = self.place;
        let mut titles = self.title.iter();
        titles.all(|line| x + self.title_font.width(line) <= right)
            && self.lines.widths()[0] <= self.lines.width
            && y + self.title_height() + self.lines.height() <= below
    }

    /// With what is free below it.
    fn title_height(&self) -> i32 {
        self.title.len() as i32 * (self.title_font.height() + 2) + self.below
    }

    fn draw(&self, u: &mut dyn Surface) {
        let (x, y) = self.place;
        let rows = (y..).step_by(self.title_font.height() as usize + 2);
        for (y, line) in rows.zip(&self.title) {
            u.write((x, y), line, self.title_font, self.ink);
        }
        self.lines.draw(u, (x, y + self.title_height()));
    }
}
