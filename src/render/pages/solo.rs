//! A game for one player.
//!
//! The number that counts is above the board. What comes next is on the right. On the left is the piece
//! on hold, below that whatever has just happened, and at the bottom the other numbers. After the game,
//! its result takes the place of the next pieces, and the board stays as it is.

use super::menu::{self, Column, Grid, Note, write_row};
use super::{block_for, draw_keys, first_or_last, font_for, keys_row};
use crate::game::{BOARD_WIDTH, Game, GameMode, LAST_SECONDS, Progress, Queue, VISIBLE_HEIGHT};
use crate::render::board::{Field, blocks_of, columns_of, time_to_fade, time_to_flash};
use crate::render::letters::Font;
use crate::render::news::{self, News};
use crate::render::panel::{Line, Menu};
use crate::render::surface::{Align, Board, Ink, Surface};
use crate::render::{Ending, SoloState, text};

/// Where everything is in a window of a certain size, in pixels.
pub struct Room {
    size: (i32, i32),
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
    /// For everything else.
    font: Font,
    /// Whether there is not even enough room for names and numbers on the left.
    is_narrow: bool,
}

impl Room {
    /// For a window with these columns and rows of pixels.
    pub fn new((width, height): (i32, i32)) -> Self {
        let size = (width, height);
        let (font, block) = (font_for(size), block_for(size));
        let gap = if font == Font::Plain { 3 } else { 5 };
        let board = BOARD_WIDTH as i32 * block;
        // What comes next has to be in the window, even if nothing else is.
        let last = width - board - gap - 4 * piece_block(block);
        let x = ((width - board) / 2).min(last);
        let is_narrow = x - gap < 16;
        let fonts = if is_narrow {
            &Font::ALL[2..]
        } else {
            &Font::ALL
        };
        let (number, y) = place_above(height, block, fonts, font);
        Self {
            size,
            block,
            x,
            y,
            sides: [x - gap, x + board + gap],
            number,
            font,
            is_narrow,
        }
    }

    pub fn width(&self) -> i32 {
        self.block * BOARD_WIDTH as i32
    }

    /// The row of pixels below the board.
    pub fn floor(&self) -> i32 {
        self.y + self.block * VISIBLE_HEIGHT as i32
    }

    /// What the keys can be written in.
    pub fn font_below(&self) -> Font {
        font_below(self.font, self.floor(), self.size.1)
    }

    /// Where something is called out if there is no room beside the board. Where the window ends, there
    /// is only one line for that and for the keys.
    fn line_below(&self) -> i32 {
        (self.floor() + 4).min(keys_row(Font::Plain, self.size.1))
    }

    /// Whether something can be called out while there is something to read about the keys.
    fn has_room_for_both(&self) -> bool {
        !self.is_narrow || self.line_below() + 4 <= keys_row(Font::Plain, self.size.1)
    }

    /// Where something is called out if there is room: on the left of the board, between the piece on
    /// hold and the numbers.
    fn stage(&self) -> Stage {
        let end = self.sides[0];
        let (top, numbers, widths) = match self.font {
            Font::Plain => (13 * self.block / 2 * 2, 6, [24, 24]),
            _ => (49, 22, [48, end]),
        };
        let hold = self.font.height() + self.block + 2 * piece_block(self.block);
        Stage {
            place: (2 * end, self.y + top),
            align: Align::Right,
            // With some air at the edge of the window.
            limits: widths.map(|width: i32| width.min(end - 2)),
            height: top - hold,
            bottom: self.floor() - numbers,
            font: self.font,
        }
    }
}

/// From one piece to the next that is not on a board, if blocks have so many pixels there.
pub const fn piece_distance(block: i32) -> i32 {
    3 * block
}

/// How many pixels the blocks of a piece have that is not on a board.
pub fn piece_block(block: i32) -> i32 {
    block.min(3)
}

/// Finds the place for a board in a window of this height, and the one for a number above it. If
/// possible, there is a free row of blocks between them, where pieces come in, and the keys below the
/// board can be written in the font `keys`.
pub fn place_above(height: i32, block: i32, fonts: &[Font], keys: Font) -> ((i32, Font), i32) {
    // Below the board are its floor and the keys.
    let board = block * VISIBLE_HEIGHT as i32;
    let free = height - board - 3;
    let fonts = fonts.iter().copied();
    let fonts = fonts.filter(|&font| font != Font::Large || height > 102 && block > 3);
    // Beside large blocks, a number in the font of the terminal would be worse than no such row.
    let with_row = fonts.clone();
    let with_row = with_row.filter(|&font| font != Font::Plain || block < 4);
    let with_row = with_row.flat_map(|font| (block..block + 4).rev().map(move |gap| (font, gap)));
    let without = fonts.flat_map(|font| {
        let least = font.margin();
        (least..block.max(least)).rev().map(move |gap| (font, gap))
    });
    let place = |(font, gap): (Font, i32)| {
        let needed = font.height() + gap;
        // Letters of our own do not touch the edge of the window.
        let least = i32::from(font != Font::Plain);
        let above = ((free - needed) / 4).max(least);
        // Boards begin with a whole row.
        let above = above + (above + needed) % 2;
        (above + needed <= free).then_some(((above, font), above + needed))
    };
    // A smaller number is better than smaller keys.
    let has_keys = |&(_, y): &(_, i32)| font_below(keys, y + board, height) == keys;
    let with_keys = with_row.clone().filter_map(place).find(has_keys);
    let found = with_keys.or_else(|| with_row.chain(without).find_map(place));
    found.unwrap_or(((0, Font::Plain), 2))
}

/// Leaves out what is above a board at `y` unless there is a free row of blocks below the number.
pub fn below_number(mut field: Field, y: i32, block: i32, number: (i32, Font)) -> Field {
    if y - block < number.0 + number.1.height() {
        field.entry = Field::EMPTY.entry;
    }
    field
}

/// What the keys can be written in below a board that ends there. Nothing else is larger than `font`.
pub fn font_below(font: Font, floor: i32, height: i32) -> Font {
    if floor + 3 <= keys_row(font, height) {
        font
    } else {
        Font::Plain
    }
}

pub fn draw(u: &mut dyn Surface, game: &Game, state: &SoloState, keys: &str) {
    let room = Room::new(u.size());
    match state {
        SoloState::Playing { is_waiting, .. } => {
            // New points are counted one by one, unless the clock stands still. Then that would never
            // end.
            let missing = match game.last_action() {
                Some((action, age)) if !is_waiting => {
                    action.points as f32 * (1.0 - u.progress(age))
                }
                _ => 0.0,
            };
            let score = game.score.saturating_sub(missing as u32);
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
                draw_keys(u, keys, room.font_below());
            }
            None => menu::draw(u, *menu, [Some(summary(game)), None]),
        },
    }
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
    match start {
        Some(ready) if goes_on && room.is_narrow => {
            call_out_below(u, room, &[(ready.lines.join(" "), Ink::Normal)]);
            if !room.has_room_for_both() {
                keys = "";
            }
        }
        Some(ready) if goes_on => room.stage().draw_headline(u, &ready, Ink::Normal),
        Some(_) => {}
        None if room.is_narrow => {
            if keys.is_empty() || room.has_room_for_both() {
                draw_news_below(u, room, game);
            }
        }
        None => room.stage().draw(u, game),
    }
    draw_keys(u, keys, room.font_below());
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
}

impl Shelf {
    /// How many pieces there can be if something else is below them.
    pub const FEW: usize = 4;

    pub fn draw(self, u: &mut dyn Surface, name: &str, kinds: &[usize], is_usable: bool) {
        let (x, mut y) = self.place;
        u.write_beside((2 * x, y), self.align, name, self.font, Ink::Muted);
        y += self.head();
        let block = piece_block(self.block);
        for &kind in kinds {
            let width = block * blocks_of(kind).map_or(0, |blocks| columns_of(&blocks)) as i32;
            // All gaps should look alike, so what has only one row is between the two rows of the
            // others.
            let is_flat =
                blocks_of(kind).is_some_and(|blocks| blocks.iter().all(|[down, _]| *down == 0));
            let lower = if is_flat { (block + 1) / 2 } else { 0 };
            u.piece(
                (self.align.start(x, width), y + lower),
                block,
                kind,
                is_usable,
            );
            y += piece_distance(self.block);
        }
    }

    /// From the word to the first piece.
    fn head(self) -> i32 {
        self.font.height() + self.block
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
    let [left, right] = room.sides;
    let next = Shelf {
        place: (right, room.y),
        align: Align::Left,
        block: room.block,
        font: room.font,
    };
    let has_room = left >= 4 * piece_block(room.block);
    let is_below = settings.hold_enabled && !has_room;
    if settings.next_count > 0 {
        let most = if is_below { Shelf::FEW } else { usize::MAX };
        next.draw_next(u, &queue, most);
    }
    if settings.hold_enabled {
        let (place, align) = if is_below {
            let y = next.end_of(Shelf::FEW) + room.block;
            ((right, y), Align::Left)
        } else {
            ((left, room.y), Align::Right)
        };
        let hold = Shelf {
            place,
            align,
            ..next
        };
        hold.draw_hold(u, &queue);
    }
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
    fn of(game: &Game, score: u32) -> Self {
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

/// All of it in one line.
fn summary(game: &Game) -> Note {
    let Numbers { main, others, .. } = Numbers::of(game, game.score);
    let others = others.into_iter().map(|(name, value)| match name {
        "Lines" if game.goal().is_none() => text::count(game.lines, "line"),
        "Lines" => format!("{value} lines"),
        name => format!("{name} {value}"),
    });
    Note::of_numbers(main.0, others.collect())
}

fn draw_numbers(u: &mut dyn Surface, room: &Room, numbers: &Numbers) {
    let (y, font) = room.number;
    let (main, ink) = &numbers.main;
    if room.is_narrow {
        // All in one line, which is the only place that there is.
        let others = numbers.others.iter();
        let others: Vec<String> = others
            .map(|(name, value)| format!("{name} {value}"))
            .collect();
        let parts = [(main.clone(), *ink), (others.join("  "), Ink::Muted)];
        if !write_row(u, y, &parts, Font::Plain, [2, 0]) {
            write_row(u, y, &parts[..1], Font::Plain, [2, 0]);
        }
        return;
    }
    if numbers.is_time {
        draw_clock(u, (room.x + room.width() / 2, y), main, font, *ink);
    } else {
        u.write_centered((room.x, y), room.width(), main, font, *ink);
    }

    // The names are directly before the values, which end beside the board.
    let (font, end) = (room.font, room.sides[0]);
    let (pitch, gap) = if font == Font::Plain { (2, 1) } else { (10, 3) };
    let mut y = room.floor() - font.height();
    for (name, value) in numbers.others.iter().rev() {
        let start = end - font.width(value) - gap;
        u.write_right((start, y), name, font, Ink::Muted);
        u.write_right((end, y), value, font, Ink::Normal);
        y -= pitch;
    }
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
    fn draw_headline(&self, u: &mut dyn Surface, news: &News, ink: Ink) {
        let (place, y) = self.place;
        let count = news.lines.len() as i32;
        let widest = news.lines.iter().map(|line| line.as_str());
        let widest = widest.max_by_key(|line| Font::Large.half_columns(line));
        // Large ones are further away from what is below them.
        let height = |font: Font| count * font.pitch() + if font == Font::Large { 2 } else { 0 };
        let fonts = Font::ALL
            .into_iter()
            .filter(|font| height(*font) <= self.height);
        let fonts: Vec<Font> = fonts.collect();
        let font = Font::fitting(&fonts, widest.unwrap_or_default(), self.limits[0]);
        let mut letters = u.letters(news.age);
        for (y, line) in (y - height(font)..)
            .step_by(font.pitch() as usize)
            .zip(&news.lines)
        {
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
        let ways = (0..3).map(|left_out| (self.font, left_out));
        let ways = ways
            .chain([(Font::Plain, 0)])
            .filter_map(|(font, left_out)| {
                let parts = kept(u, news::details(game, left_out))?.lines;
                Some((font, wrap(&parts, font, limit)))
            });
        let way = first_or_last(ways, |(font, lines)| {
            let height = font.pitch() * lines.len() as i32;
            let is_wide_enough = lines.iter().all(|line| font.width(line) <= limit);
            y + height <= self.bottom && is_wide_enough
        });
        let Some((font, lines)) = way else {
            return;
        };
        for (y, line) in (y..self.bottom).step_by(font.pitch() as usize).zip(lines) {
            u.write_beside((place, y), self.align, &line, font, Ink::Normal);
        }
    }
}

/// Puts short parts next to each other as far as there is room for that.
fn wrap(parts: &[String], font: Font, limit: i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for part in parts {
        let longer = lines.last().map(|line| format!("{line}  {part}"));
        match (longer, lines.last_mut()) {
            (Some(longer), Some(line)) if font.width(&longer) <= limit => *line = longer,
            _ => lines.push(part.clone()),
        }
    }
    lines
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
    ink: Ink,
    lines: Column<'a>,
}

impl<'a> Verdict<'a> {
    /// Returns `None` if there is not enough room.
    fn new(room: &Room, menu: Menu<'a>) -> Option<Self> {
        let fonts = [room.font, Font::Plain].into_iter();
        fonts
            .filter_map(|font| Self::in_font(room, menu, font))
            .next()
    }

    fn in_font(room: &Room, menu: Menu<'a>, font: Font) -> Option<Self> {
        // With room for a pane, and some air at the edge of the window.
        let x = room.sides[1] + if font == Font::Plain { 2 } else { 9 };
        let width = room.size.0 - x - 2;
        let content = menu.content;
        let widths = content.lines.iter().map(|line| match line {
            Line::Text(text, _) => font.width(text),
            Line::Items(labels) => labels.iter().map(|label| font.width(label) + 6).sum(),
            _ => 0,
        });
        if widths.max().unwrap_or(0) > width {
            return None;
        }
        // Two lines are better than smaller letters.
        let (whole, words) = (vec![&*content.title], content.title.split(' ').collect());
        let titles = [whole, words];
        let large = if room.block > 3 { 0 } else { 1 };
        let titles = Font::ALL[large..].iter().flat_map(|&font| {
            let titles = titles.iter();
            titles.map(move |title| (font, title.clone()))
        });
        let (title_font, title) = first_or_last(titles, |(font, title)| {
            title.iter().all(|line| font.width(line) < width)
        })?;
        let grid = Grid::all(font).next()?;
        Some(Self {
            place: (x, room.y),
            title,
            title_font,
            ink: Ink::from(content.tone),
            lines: Column::beside(menu, grid, width),
        })
    }

    fn draw(&self, u: &mut dyn Surface) {
        let (x, mut y) = self.place;
        for line in &self.title {
            u.write((x, y), line, self.title_font, self.ink);
            y += self.title_font.height() + 2;
        }
        let below = if self.lines.is_large() { 6 } else { 0 };
        self.lines.draw(u, (x, y + below));
    }
}
