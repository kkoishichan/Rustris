//! What is on every page and where, whatever it looks like.

use std::ops::Range;
use std::time::Duration;

use super::*;
use crate::game::tests::{after, clear_first_line};
use crate::game::{
    BoardSnapshot, COUNTING_ORDER, ClearAction, Game, GameMode, GarbageAttack, KIND_T, Piece,
    Settings, Spin,
};
use crate::render::board::{Cell, lengths_of};
use crate::render::news;
use crate::render::surface::Board;
use crate::render::tests::{
    IN_A_MATCH, after_play, duel, in_play, playing, quiet_game, resting, show_all,
};
use crate::render::{
    Duel, DuelState, Ending, MainMenu, Panel, SoloState, Tone, Value, items_side_by_side, text,
};
use crate::storage::ScoreRecord;

/// Something on a page.
#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    Text(String, Font, Ink),
    Pane,
    Meter(f32),
    Bar(Ink),
    Share,
    Board {
        word: Option<String>,
        progress: Option<f32>,
        is_lost: bool,
    },
    Piece {
        kind: usize,
        is_usable: bool,
    },
    Garbage,
}

/// The place that it takes: halves of a column, and rows of pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub x: Range<i32>,
    pub y: Range<i32>,
}

impl Area {
    fn new((x, y): (i32, i32), (width, height): (i32, i32)) -> Self {
        Self {
            x: 2 * x..2 * (x + width),
            y: y..y + height,
        }
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.x.start < other.x.end
            && other.x.start < self.x.end
            && self.y.start < other.y.end
            && other.y.start < self.y.end
    }

    fn contains(&self, other: &Self) -> bool {
        self.x.start <= other.x.start
            && other.x.end <= self.x.end
            && self.y.start <= other.y.start
            && other.y.end <= self.y.end
    }
}

/// Only remembers what has been drawn on it.
pub struct Sketch {
    size: (i32, i32),
    pub things: Vec<(Thing, Area)>,
}

impl Sketch {
    /// Nothing in a window with so many columns and rows.
    fn new((width, rows): (usize, usize)) -> Self {
        Self {
            size: (width as i32, 2 * rows as i32),
            things: Vec::new(),
        }
    }

    /// A screen in such a window.
    pub fn of(screen: &Screen, size: (usize, usize)) -> Self {
        let mut sketch = Self::new(size);
        draw(&mut sketch, screen);
        sketch
    }

    /// Everything that can be read, line by line from the top to the bottom.
    pub fn texts(&self) -> Vec<(&str, &Area)> {
        let texts = self.things.iter().filter_map(|(thing, area)| match thing {
            Thing::Text(text, ..) => Some((text.trim(), area)),
            _ => None,
        });
        let mut texts: Vec<_> = texts.collect();
        texts.sort_by_key(|(_, area)| (area.y.end, area.x.start));
        texts
    }

    pub fn shows(&self, text: &str) -> bool {
        self.texts().iter().any(|(other, _)| *other == text)
    }

    /// Where a text is that can only be read once.
    pub fn place_of(&self, text: &str) -> &Area {
        let mut texts = self.texts();
        texts.retain(|(other, _)| *other == text);
        assert_eq!(texts.len(), 1, "{text}");
        texts[0].1
    }

    /// What is on the right of a text in the same line.
    pub fn value_of(&self, name: &str) -> Option<&str> {
        let place = self.place_of(name);
        let is_beside = |area: &Area| area.y == place.y && area.x.start >= place.x.end;
        let mut texts = self.texts().into_iter();
        texts
            .find(|(_, area)| is_beside(area))
            .map(|(text, _)| text)
    }

    /// The number that belongs to a word beside a board. It is on the right of it, or else below it.
    fn number_of(&self, name: &str) -> Option<&str> {
        let place = self.place_of(name);
        let numbers = self.things.iter().filter_map(|(thing, area)| match thing {
            Thing::Text(text, _, Ink::Normal) => Some((text.trim(), area)),
            _ => None,
        });
        let beside = numbers.clone().filter(|(_, area)| {
            area.y == place.y && (0..12).contains(&(area.x.start - place.x.end))
        });
        let below = numbers.filter(|(_, area)| {
            let distance = area.y.start - place.y.end;
            (0..4).contains(&distance) && area.x.start < place.x.end && place.x.start < area.x.end
        });
        beside.chain(below).map(|(text, _)| text).next()
    }

    /// The texts that are marked as the place of the cursor.
    pub fn selected(&self) -> Vec<&str> {
        let is_pane = |(thing, _): &&(Thing, Area)| *thing == Thing::Pane;
        let panes: Vec<&Area> = self
            .things
            .iter()
            .filter(is_pane)
            .map(|(_, area)| area)
            .collect();
        let is_marked = |area: &Area| panes.iter().any(|pane| pane.contains(area));
        let texts = self.texts().into_iter();
        texts
            .filter(|(_, area)| is_marked(area))
            .map(|(text, _)| text)
            .collect()
    }

    /// The texts that stand out.
    pub fn highlighted(&self) -> Vec<&str> {
        let texts = self.things.iter().filter_map(|(thing, _)| match thing {
            Thing::Text(text, _, Ink::Accent) => Some(text.trim()),
            _ => None,
        });
        texts.collect()
    }

    /// Everything but texts and panes.
    fn figures(&self) -> Vec<&(Thing, Area)> {
        let is_figure =
            |(thing, _): &&(Thing, Area)| !matches!(thing, Thing::Text(..) | Thing::Pane);
        self.things.iter().filter(is_figure).collect()
    }

    /// The word on the board of the player, and how far the floor is filled.
    fn board(&self) -> (Option<&str>, Option<f32>) {
        let board = self.things.iter().find_map(|(thing, _)| match thing {
            Thing::Board { word, progress, .. } => Some((word.as_deref(), *progress)),
            _ => None,
        });
        board.expect("there is no board")
    }

    /// The word on every board, that of the player first.
    fn words(&self) -> Vec<Option<&str>> {
        let words = self.things.iter().filter_map(|(thing, _)| match thing {
            Thing::Board { word, .. } => Some(word.as_deref()),
            _ => None,
        });
        words.collect()
    }
}

impl Surface for Sketch {
    fn size(&self) -> (i32, i32) {
        self.size
    }

    fn quarters(&mut self, _x: i32, _row: i32, _parts: usize, _ink: Ink) {}

    fn print(&mut self, _x: i32, _row: i32, _text: &str, _ink: Ink) {}

    fn garbage(&mut self, (x, floor): (i32, i32), (width, block): (i32, i32), lines: u32) {
        let height = block * lines as i32;
        if lines > 0 {
            let area = Area::new((x, floor - height), (width, height));
            self.things.push((Thing::Garbage, area));
        }
    }

    fn write_at(&mut self, (left, y): (i32, i32), text: &str, font: Font, ink: Ink) {
        // The font of the terminal has whole rows only.
        let y = if font == Font::Plain { y / 2 * 2 } else { y };
        let area = Area {
            x: left..left + font.half_columns(text),
            y: y..y + font.height(),
        };
        if !text.trim().is_empty() {
            let text = Thing::Text(text.to_string(), font, ink);
            self.things.push((text, area));
        }
    }

    fn pane(&mut self, corner: (i32, i32), size: (i32, i32), _ink: Ink) {
        self.things.push((Thing::Pane, Area::new(corner, size)));
    }

    fn meter(&mut self, place: (i32, i32), width: i32, part: f32, font: Font) {
        let area = Area::new(place, (width, font.height()));
        self.things.push((Thing::Meter(part), area));
    }

    fn bar(&mut self, corner: (i32, i32), size: (i32, i32), ink: Ink) {
        self.things.push((Thing::Bar(ink), Area::new(corner, size)));
    }

    fn share(&mut self, corner: (i32, i32), (width, _): (i32, i32), font: Font) {
        let area = Area::new(corner, (width, font.height()));
        self.things.push((Thing::Share, area));
    }

    fn board(&mut self, (x, y): (i32, i32), board: &Board) {
        let (width, height) = (10 * board.block, 20 * board.block);
        let thing = Thing::Board {
            word: board.word.map(str::to_string),
            progress: board.progress,
            is_lost: board.is_lost,
        };
        // With its walls and its floor, and a piece that comes in from above.
        let has_entry = board.field.entry.iter().any(|cell| *cell != Cell::Empty);
        let above = if has_entry { board.block } else { 0 };
        let area = Area::new((x - 1, y - above), (width + 2, above + height + 1));
        self.things.push((thing, area));
    }

    fn piece(&mut self, place: (i32, i32), block: i32, piece: &Piece, is_usable: bool) {
        let [width, height] = lengths_of(piece).map(|length| block * length);
        let area = Area::new(place, (width, height));
        let kind = piece.kind;
        self.things.push((Thing::Piece { kind, is_usable }, area));
    }

    /// It can be in front of anything, for a moment.
    fn countdown(&mut self, _place: (i32, i32), _count: &str) {}

    fn steps(&self) -> [f32; 2] {
        [3.0; 2]
    }

    fn refresh_after(&mut self, _time: Duration) {}

    fn progress(&mut self, age: Duration) -> f32 {
        if age < Duration::from_millis(400) {
            0.5
        } else {
            1.0
        }
    }
}

/// Finds everything on a page that is in the wrong place.
fn flaws(screen: &Screen, size: (usize, usize)) -> Vec<String> {
    let sketch = Sketch::of(screen, size);
    let window = Area::new((0, 0), sketch.size);
    let mut flaws = Vec::new();
    let things = &sketch.things;
    for (i, (thing, area)) in things.iter().enumerate() {
        if !window.contains(area) {
            flaws.push(format!("{thing:?} is cut off at {area:?}"));
        }
        if *thing == Thing::Pane && area.y.start % 2 != 0 {
            flaws.push(format!("a pane is between two rows at {area:?}"));
        }
        for (other, place) in &things[..i] {
            let is_on_a_pane = *other == Thing::Pane && place.contains(area);
            // They end wherever they have to.
            let is_on_a_share = *other == Thing::Share;
            if area.overlaps(place) && !is_on_a_pane && !is_on_a_share {
                flaws.push(format!(
                    "{thing:?} and {other:?} meet at {area:?} and {place:?}"
                ));
            }
        }
    }
    flaws
}

/// Windows that make a difference, and some others.
const WIDTHS: [usize; 29] = [
    34, 40, 48, 52, 59, 60, 66, 70, 79, 80, 84, 92, 93, 100, 103, 104, 113, 119, 120, 123, 125,
    149, 150, 159, 160, 189, 190, 214, 251,
];
const HEIGHTS: [usize; 20] = [
    23, 24, 27, 28, 29, 31, 34, 36, 38, 40, 44, 45, 46, 47, 48, 50, 54, 56, 60, 63,
];

/// Checks that nothing on a page overlaps or gets cut off, however large the window is.
pub fn assert_tidy(screen: &Screen) {
    let sizes = (0..).zip(WIDTHS).flat_map(|(i, width)| {
        // A few heights for every width, and others for the next one.
        let heights = HEIGHTS.into_iter().skip(i % 3).step_by(3);
        heights.map(move |height| (width, height))
    });
    let mut all = Vec::new();
    for size in sizes {
        all.extend(
            flaws(screen, size)
                .into_iter()
                .map(|flaw| format!("{size:?} {flaw}")),
        );
    }
    assert!(all.is_empty(), "{} flaws\n{}", all.len(), all.join("\n"));
}

/// Large and small letters, and a window for each of them.
const FONTS: [(Font, (usize, usize)); 2] = [(Font::Plain, (80, 30)), (Font::Small, (251, 63))];

#[test]
fn every_page_is_tidy() {
    show_all(&[1], assert_tidy);
}

/// Even if a lot happens at the same time.
#[test]
fn whatever_is_called_out_can_be_read() {
    for (lines, spin) in [
        (3, Spin::None),
        (4, Spin::None),
        (0, Spin::Mini),
        (2, Spin::Mini),
        (0, Spin::Full),
        (3, Spin::Full),
    ] {
        for (mode, all_clear) in GameMode::ALL
            .into_iter()
            .flat_map(|mode| [(mode, false), (mode, true)])
        {
            let action = ClearAction {
                lines,
                spin,
                back_to_back: true,
                combo: 12,
                all_clear,
                points: 123_456,
                sent: if mode.is_match() { 12 } else { 0 },
            };
            let mut game = after(mode, action);
            game.hold = Some(0);
            game.update(Duration::from_millis(800));
            let opponent = game.snapshot();
            let duel = duel(&game, &opponent);
            let screen = in_play(&duel, false);
            assert_tidy(&screen);
            for size in [(80, 24), (100, 34), (120, 30), (160, 50), (200, 60)] {
                let sketch = Sketch::of(&screen, size);
                let texts = sketch
                    .texts()
                    .into_iter()
                    .map(|(text, _)| text.to_uppercase());
                let shown = texts.collect::<Vec<_>>().join(" ");
                // What the player has seen anyway may be missing.
                for news in [news::headline(&game), news::details(&game, 3)] {
                    let lines = news.map_or(Vec::new(), |news| news.lines);
                    let mut words = lines.iter().flat_map(|line| line.split(' '));
                    let is_there = words.all(|word| shown.contains(&word.to_uppercase()));
                    assert!(is_there, "{lines:?} is missing in {size:?}: {shown}");
                }
            }
        }
    }
}

/// It goes with nothing else on the screen.
#[test]
fn a_new_opponent_is_called_out() {
    let mut game = quiet_game(GameMode::Challenge);
    game.beat_opponent();
    let now = game.elapsed() + Duration::from_millis(800);
    game.update(now);
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    for size in [
        (34, 23),
        (70, 30),
        (80, 24),
        (100, 34),
        (160, 50),
        (251, 63),
    ] {
        let sketch = Sketch::of(&in_play(&duel, false), size);
        // Beside a board, there may only be room for one word in a line.
        let is_there = sketch.shows("LEVEL 2") || sketch.shows("LEVEL");
        assert!(is_there, "in {size:?}");
    }
}

#[test]
fn the_font_of_the_terminal_is_only_for_small_windows() {
    show_all(&[1], |screen| {
        let sizes = [
            (251, 63),
            (251, 31),
            (200, 50),
            (160, 50),
            (125, 63),
            (125, 40),
            (84, 63),
        ];
        // Pages without boards have more room for words.
        let small = (!matches!(screen, Screen::Duel(..))).then_some((125, 31));
        for size in sizes.into_iter().chain(small) {
            for (thing, _) in Sketch::of(screen, size).things {
                let Thing::Text(text, Font::Plain, _) = thing else {
                    continue;
                };
                panic!("{text} in {size:?}");
            }
        }
    });
}

#[test]
fn only_what_the_cursor_is_on_is_marked() {
    let menu = Panel::new("TITLE")
        .item(0, "Alone")
        .item(1, "First")
        .item(2, "Second")
        .choice(3, "Choice", Value::switch(true), false)
        .input(4, "Label", "17", "65535")
        .item(5, "Last");
    for (cursor, expected) in [
        (0, &["Alone"][..]),
        (1, &["First"]),
        (2, &["Second"]),
        (3, &["Choice", "On"]),
        (4, &["Label", "17_"]),
        (5, &["Last"]),
    ] {
        for (_, size) in FONTS {
            let sketch = Sketch::of(&Screen::Panel(menu.at(cursor)), size);
            assert_eq!(sketch.selected(), expected, "in {size:?}");
        }
    }
}

#[test]
fn names_and_values_line_up() {
    let menu = Panel::new("TITLE")
        .pair("IP", "1.2.3.4")
        .input(0, "Label", "17", "65535")
        .text("between")
        .pair("Port", "21711")
        .item(1, "Back");
    for (font, size) in FONTS {
        let sketch = Sketch::of(&Screen::Panel(menu.at(0)), size);
        let ends = ["IP", "Label", "Port"].map(|name| sketch.place_of(name).x.end);
        let starts = ["1.2.3.4", "17_", "21711"].map(|value| sketch.place_of(value).x.start);
        assert_eq!(ends, [ends[0]; 3], "{font:?}");
        assert_eq!(starts, [starts[0]; 3], "{font:?}");
        assert!(ends[0] < starts[0]);
    }
}

#[test]
fn titles_are_in_the_middle() {
    show_all(&[1], |screen| {
        let title = match screen {
            Screen::Panel(menu)
            | Screen::Settings(_, _, menu)
            | Screen::Records(_, _, menu)
            | Screen::Controls(menu, _)
            | Screen::Lobby(_, menu)
            | Screen::Solo(_, SoloState::Paused(menu)) => &menu.content.title,
            _ => return,
        };
        let sizes = [24, 48].map(|rows| WIDTHS.map(|width| (width, rows)));
        for size in sizes.into_iter().flatten() {
            let sketch = Sketch::of(screen, size);
            if !sketch.shows(title) {
                // Somebody has to say that a game is paused. Other titles make room for larger letters,
                // but not so that something else touches the edge of the window.
                let mut things = sketch.things.iter();
                let is_better = things.all(|(thing, area)| {
                    !matches!(thing, Thing::Text(_, Font::Plain, _)) && area.y.start >= 2
                });
                let is_paused = matches!(screen, Screen::Solo(..));
                assert!(is_better && !is_paused, "{title} in {size:?}");
                continue;
            }
            let Range { start, end } = sketch.place_of(title).x;
            assert!(
                (start + end - 2 * size.0 as i32).abs() <= 2,
                "{title} in {size:?}"
            );
        }
    });
}

/// Whoever waits in vain cannot see why nobody comes.
#[test]
fn the_lobby_always_says_what_may_be_wrong() {
    show_all(&[1], |screen| {
        let Screen::Lobby(lobby, _) = screen else {
            return;
        };
        let hint = text::FIREWALL_HINT.join(" ");
        let expected = if lobby.error.is_empty() {
            &hint
        } else {
            lobby.error
        };
        for width in WIDTHS {
            for rows in HEIGHTS {
                let sketch = Sketch::of(screen, (width, rows));
                let texts: Vec<&str> = sketch.texts().iter().map(|(text, _)| *text).collect();
                assert!(texts.join(" ").contains(expected), "in {width} x {rows}");
            }
        }
    });
}

/// They also want to leave some day. But that is no reason for smaller letters.
#[test]
fn the_lobby_shows_the_way_back_if_there_is_room() {
    show_all(&[1], |screen| {
        if !matches!(screen, Screen::Lobby(..)) {
            return;
        }
        for (size, font, has_way_back) in [
            ((34, 23), Font::Plain, true),
            ((80, 24), Font::Small, false),
            ((100, 30), Font::Small, false),
            ((120, 28), Font::Small, false),
            ((120, 36), Font::Small, false),
            ((125, 31), Font::Small, true),
            ((251, 63), Font::Small, true),
        ] {
            let sketch = Sketch::of(screen, size);
            let mut things = sketch.things.iter();
            let waits = |(thing, _): &(Thing, Area)| matches!(thing, Thing::Text(text, other, _) if text == text::WAITING && *other == font);
            assert!(things.any(waits), "in {size:?}");
            assert_eq!(sketch.shows("Back"), has_way_back, "in {size:?}");
            // The cursor cannot go to what is not there.
            let can_choose = lobby::has_way_back(size, "192.168.100.200");
            assert_eq!(can_choose, has_way_back, "in {size:?}");
        }
    });
}

/// Players who want to meet have to know whether they have the same version, and those who look for a
/// key in vain that there is none.
#[test]
fn there_is_always_room_for_what_matters_most_about_the_keys() {
    show_all(&[1], |screen| {
        let Screen::Controls(_, notes) = screen else {
            return;
        };
        let note = notes[0].join(" ");
        for width in WIDTHS {
            for rows in [23, 27, 31, 34, 48, 63] {
                let sketch = Sketch::of(screen, (width, rows));
                let texts: Vec<&str> = sketch.texts().iter().map(|(text, _)| *text).collect();
                assert!(texts.join(" ").contains(&note), "in {width} x {rows}");
            }
        }
    });
}

#[test]
fn every_mode_shows_the_numbers_that_matter() {
    for (mode, number, others) in [
        (
            GameMode::Marathon,
            "214",
            &[("Level", "1"), ("Lines", "1/150")][..],
        ),
        (GameMode::Endless, "214", &[("Level", "1"), ("Lines", "1")]),
        (GameMode::Sprint, "0:01.60", &[("Lines", "1/40")]),
        (
            GameMode::Ultra,
            "1:58.40",
            &[("Score", "214"), ("Lines", "1")],
        ),
        (GameMode::Zen, "214", &[("Lines", "1")]),
        (GameMode::Classic, "40", &[("Lines", "1"), ("Level", "0")]),
    ] {
        let game = quiet_game(mode);
        for size in [(80, 24), (100, 34), (120, 30), (125, 63), (251, 63)] {
            let sketch = Sketch::of(&playing(&game), size);
            for (name, value) in others {
                assert_eq!(sketch.number_of(name), Some(*value), "{mode:?} in {size:?}");
            }
            let is_board = |(thing, _): &&(Thing, Area)| matches!(thing, Thing::Board { .. });
            let (_, board) = sketch.things.iter().find(is_board).unwrap();
            // The digits of a clock have a place each.
            let mut above = sketch.texts();
            above.retain(|(_, area)| {
                let middle = (area.x.start + area.x.end) / 2;
                board.x.contains(&middle) && area.y.start < board.y.start
            });
            above.sort_by_key(|(_, area)| area.x.start);
            let above: String = above.iter().map(|(text, _)| *text).collect();
            let small = number.replace('.', "");
            assert!(
                [number, &small].contains(&above.as_str()),
                "{above} in {size:?}"
            );
        }
        // In a narrow window, all of it is in one line.
        let sketch = Sketch::of(&playing(&game), (34, 23));
        let line = others.iter().map(|(name, value)| format!("{name} {value}"));
        let line = line.collect::<Vec<_>>().join("  ");
        assert!(sketch.shows(number) && sketch.shows(&line), "{mode:?}");
    }
}

/// Where the board is so small that seven lines of letters are higher, bars are as long as the numbers.
#[test]
fn the_console_counts_all_pieces() {
    let mut game = quiet_game(GameMode::Classic);
    game.current.kind = KIND_T;
    // What has come in is a T, an O and two I.
    let expected = [1, 0, 0, 1, 0, 0, 2];
    for (size, has_bars) in [
        ((80, 24), false),
        ((84, 63), false),
        ((100, 34), true),
        ((125, 31), true),
        ((125, 63), false),
        ((251, 63), false),
    ] {
        let sketch = Sketch::of(&playing(&game), size);
        let things = sketch.things.iter();
        let mut counted: Vec<_> = things
            .filter(|(thing, area)| {
                matches!(thing, Thing::Piece { .. }) && area.x.end < size.0 as i32
            })
            .collect();
        counted.sort_by_key(|(_, area)| area.y.start);
        let kinds = counted.iter().map(|(thing, _)| match thing {
            Thing::Piece { kind, .. } => *kind,
            _ => unreachable!(),
        });
        assert_eq!(kinds.collect::<Vec<_>>(), COUNTING_ORDER, "in {size:?}");
        for ((_, piece), expected) in counted.iter().zip(expected) {
            let is_beside = |(_, area): &&(Thing, Area)| {
                let middle = (piece.y.start + piece.y.end) / 2;
                area.x.end < piece.x.start && area.y.contains(&middle)
            };
            let mut beside = sketch.things.iter().filter(is_beside);
            let count = beside.find_map(|(thing, area)| match thing {
                Thing::Bar(_) if has_bars => Some((area.x.end - area.x.start) / 2),
                Thing::Text(text, ..) if !has_bars => text.parse().ok(),
                _ => None,
            });
            assert_eq!(count, Some(expected), "in {size:?}");
        }
    }
    // In a narrow window, there is only room for what comes next.
    let sketch = Sketch::of(&playing(&game), (34, 23));
    let is_piece = |(thing, _): &&(Thing, Area)| matches!(thing, Thing::Piece { .. });
    assert_eq!(sketch.things.iter().filter(is_piece).count(), 1);
}

/// There is only one, and the opponent is as good as the level says.
#[test]
fn a_match_against_a_bot_is_about_points() {
    let mut game = quiet_game(GameMode::Challenge);
    (game.score, game.level, game.lines) = (1_312_480, 20, 240);
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    let menu = Panel::new("GAME OVER").item((), "Retry");
    let screens = [
        in_play(&duel, false),
        after_play(&duel, Ending::Lost, menu.at(())),
    ];
    for screen in &screens {
        for size in [(80, 24), (100, 34), (120, 40), (160, 50), (251, 63)] {
            let sketch = Sketch::of(screen, size);
            let [player, points, opponent] =
                ["You", "1,312,480", "Level 20"].map(|text| sketch.place_of(text));
            // Half a row is nothing in the font of the terminal.
            assert_eq!(player.y, opponent.y, "{size:?}");
            assert!((player.y.end - points.y.end).abs() <= 1, "{size:?}");
            let middle = points.x.start + points.x.end;
            assert!((middle - 2 * size.0 as i32).abs() <= 2, "{size:?}");
        }
    }
    // Where there is no room for the opponent, the numbers are those of a game for one.
    let [playing, over] = &screens;
    for (screen, size, texts) in [
        (playing, (34, 23), &["1,312,480", "Level 20  Lines 240"][..]),
        (
            playing,
            (70, 30),
            &["1,312,480", "Level", "20", "Lines", "240"],
        ),
        (over, (34, 23), &["1,312,480", "Level 20   240 lines"]),
    ] {
        let sketch = Sketch::of(screen, size);
        for text in texts {
            assert!(sketch.shows(text), "{text} in {size:?}");
        }
    }
}

#[test]
fn the_floor_shows_how_far_a_game_has_come() {
    for (mode, expected) in [
        (GameMode::Marathon, Some(0.5)),
        (GameMode::Endless, None),
        (GameMode::Zen, None),
    ] {
        let mut game = quiet_game(mode);
        game.lines = 75;
        let sketch = Sketch::of(&playing(&game), (100, 34));
        assert_eq!(sketch.board().1, expected, "{mode:?}");
    }
}

/// Until the player presses a key, there has to be a reason why nothing moves. After a pause, it is not
/// behind the pieces.
#[test]
fn every_window_tells_that_a_game_waits() {
    for mode in [GameMode::Marathon, GameMode::Challenge] {
        let new = Game::new(mode, &Settings::default());
        for (game, is_new) in [(new, true), (quiet_game(mode), false)] {
            let opponent = game.snapshot();
            let duel = duel(&game, &opponent);
            for size in [(34, 23), (80, 24), (100, 50), (251, 63)] {
                let words = |is_waiting| {
                    let sketch = Sketch::of(&in_play(&duel, is_waiting), size);
                    let words = sketch.words();
                    assert!(words.iter().all(|word| *word == words[0]), "{words:?}");
                    let word = words[0].map(str::to_string);
                    (word, sketch.shows("READY"))
                };
                let ready = is_new.then(|| "READY".to_string());
                assert_eq!(words(true), (ready, !is_new), "{mode:?} in {size:?}");
                let go = is_new.then(|| "GO!".to_string());
                assert_eq!(words(false), (go, false), "{mode:?} in {size:?}");
            }
        }
    }
}

/// Esc before a match does not mean that the player wants to leave, so there is a question first. The
/// opponent has nothing to do with it.
#[test]
fn only_the_player_is_asked_before_a_match() {
    let game = Game::new(GameMode::Versus, &Settings::default());
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    for size in [(34, 23), (80, 24), (100, 50), (251, 63)] {
        for is_leaving in [false, true] {
            let count = Some(3);
            let state = DuelState::Countdown { count, is_leaving };
            let sketch = Sketch::of(&Screen::Duel(&duel, state), size);
            let words = sketch.words();
            assert_eq!(words[0], is_leaving.then_some("LEAVE?"), "{size:?}");
            assert!(words[1..].iter().all(Option::is_none), "{size:?}");
        }
    }
}

/// While somebody plays, new points are counted one by one. That must not be the last word.
#[test]
fn a_game_that_has_ended_shows_all_points() {
    for mode in [GameMode::Marathon, GameMode::Challenge] {
        let mut game = Game::new(mode, &Settings::default());
        clear_first_line(&mut game);
        assert_eq!(
            (game.score, game.last_action().unwrap().1),
            (214, Duration::ZERO)
        );
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let result = Panel::toned("GAME OVER", Tone::Alert).item((), "Retry");
        for (screen, expected) in [
            (after_play(&duel, Ending::Lost, result.at(())), "214"),
            (in_play(&duel, true), "214"),
            (in_play(&duel, false), "164"),
        ] {
            let sketch = Sketch::of(&screen, (251, 63));
            assert!(sketch.shows(expected), "{expected} in {mode:?}");
        }
    }
}

/// Nobody can think about the next move while the game stands still.
#[test]
fn a_pause_hides_all_pieces() {
    for mode in [GameMode::Marathon, GameMode::Challenge] {
        let game = quiet_game(mode);
        let menu = Panel::new("PAUSED").item((), "Resume");
        let screen = Screen::Solo(&game, SoloState::Paused(menu.at(())));
        for (_, size) in FONTS {
            let sketch = Sketch::of(&screen, size);
            assert!(sketch.figures().is_empty());
            for text in ["PAUSED", "Resume", "214"] {
                assert!(sketch.shows(text), "{text} in {size:?} of {mode:?}");
            }
        }
    }
}

/// A tiny number behind a name in letters of our own would look like a mistake.
#[test]
fn names_and_values_are_written_alike() {
    for (mode, name, values) in [
        (GameMode::Marathon, "Lines", ["149/150", "149"]),
        (GameMode::Ultra, "Score", ["112,360", "112360"]),
    ] {
        let mut game = quiet_game(mode);
        (game.lines, game.score) = (149, 112_360);
        for width in 80..=260 {
            for height in [24, 34, 40, 47, 51, 63] {
                let sketch = Sketch::of(&playing(&game), (width, height));
                let font_of = |wanted: &str| {
                    let mut things = sketch.things.iter().map(|(thing, _)| thing);
                    things.find_map(|thing| match thing {
                        Thing::Text(text, font, _) if text == wanted => Some(*font),
                        _ => None,
                    })
                };
                let font = values.into_iter().find_map(font_of);
                assert!(
                    font.is_some() && font == font_of(name),
                    "{name} in {width}x{height}"
                );
            }
        }
    }
}

/// The ends of commas are below their line, where the pane of the next one can begin.
#[test]
fn no_pane_is_in_front_of_a_comma() {
    let menu = Panel::toned("GAME OVER", Tone::Alert)
        .text("10th place")
        .muted("Best 1,312,480")
        .blank()
        .item(true, "Retry")
        .item(false, "Menu");
    for mode in [GameMode::Marathon, GameMode::Challenge] {
        let game = quiet_game(mode);
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let screen = after_play(&duel, Ending::Lost, menu.at(true));
        for size in [(125, 31), (125, 63), (251, 63)] {
            let sketch = Sketch::of(&screen, size);
            let mut things = sketch.things.iter().map(|(thing, _)| thing);
            things.find(|thing| **thing == Thing::Pane).unwrap();
            let is_best = |thing: &Thing| matches!(thing, Thing::Text(text, ..) if text.ends_with("1,312,480"));
            assert!(things.any(is_best), "{mode:?} in {size:?}");
        }
    }
}

#[test]
fn boards_stay_where_they_are() {
    let result = Panel::toned("YOU LOSE", Tone::Alert)
        .blank()
        .item(1, "Again")
        .item(2, "Menu");
    let mut game = quiet_game(GameMode::Versus);
    game.receive_attack(GarbageAttack {
        lines: 3,
        hole_column: 4,
    });
    let snapshot = game.snapshot();
    let duel = duel(&game, &snapshot);
    let menu = result.at(2);
    let is_board = |thing: &Thing| matches!(thing, Thing::Board { .. } | Thing::Garbage);
    let boards = |screen: &Screen, size| {
        let sketch = Sketch::of(screen, size);
        let places = sketch.things.iter().filter(|(thing, _)| is_board(thing));
        places.map(|(_, area)| area.clone()).collect::<Vec<_>>()
    };
    for size in [(80, 24), (100, 34), (160, 50), (251, 63)] {
        let expected = boards(&Screen::Duel(&duel, IN_A_MATCH), size);
        for state in [DuelState::Menu(menu), DuelState::Over { won: None, menu }] {
            let screen = Screen::Duel(&duel, state);
            assert_eq!(boards(&screen, size), expected, "{size:?}");
            assert_eq!(Sketch::of(&screen, size).selected(), ["Menu"]);
        }
        let ending = Ending::Lost;
        let screen = Screen::Solo(&game, SoloState::Over { ending, menu });
        assert_eq!(
            boards(&screen, size),
            boards(&playing(&game), size),
            "{size:?}"
        );
        assert_eq!(Sketch::of(&screen, size).selected(), ["Menu"]);
    }
    // In a narrow window, a page takes the place of the board.
    for state in [DuelState::Menu(menu), DuelState::Over { won: None, menu }] {
        let sketch = Sketch::of(&Screen::Duel(&duel, state), (40, 24));
        assert!(sketch.figures().is_empty());
        for text in ["YOU LOSE", "Again", "Menu", "0 : 0"] {
            assert!(sketch.shows(text), "{text}");
        }
    }
}

/// Two players can meet again and again.
#[test]
fn many_wins_are_written_like_a_few() {
    let game = quiet_game(GameMode::Versus);
    let opponent = game.snapshot();
    for size in [
        (95, 50),
        (100, 31),
        (125, 31),
        (125, 63),
        (160, 50),
        (251, 63),
    ] {
        let font_of = |wins: u32| {
            let duel = Duel {
                wins: Some([wins, 0]),
                ..duel(&game, &opponent)
            };
            let sketch = Sketch::of(&in_play(&duel, false), size);
            let mut fonts = sketch.things.iter().filter_map(|(thing, _)| match thing {
                Thing::Text(text, font, _) if *text == wins.to_string() => Some(*font),
                _ => None,
            });
            fonts.next()
        };
        assert_eq!(font_of(1234), font_of(1), "in {size:?}");
        assert!(font_of(1).is_some_and(|font| font != Font::Plain));
    }
}

/// Both players are in the same situation, with pieces that look the same from both sides.
#[test]
fn a_match_is_its_own_mirror_image() {
    let mut game = quiet_game(GameMode::Versus);
    (game.current.kind, game.next_queue) = (1, [0, 1, 2, 0, 1, 2].into());
    (game.score, game.lines, game.hold) = (12_321, 7, Some(2));
    game.receive_attack(GarbageAttack {
        lines: 3,
        hole_column: 0,
    });
    let opponent = game.snapshot();
    let duel = Duel {
        game: &game,
        opponent: Some(&opponent),
        wins: Some([3, 3]),
    };
    for (width, height) in WIDTHS
        .into_iter()
        .flat_map(|width| [24, 34, 50, 63].map(|h| (width, h)))
    {
        if width < 79 {
            continue;
        }
        let sketch = Sketch::of(&Screen::Duel(&duel, IN_A_MATCH), (width, height));
        // Places that are the same from the other side. In a window with an even number of columns,
        // nothing can be exactly in the middle.
        let things = sketch.things.iter().filter(|(thing, _)| {
            !matches!(thing, Thing::Text(text, ..) if ["You", "Opponent"].contains(&text.as_str()))
        });
        let things: Vec<_> = things.collect();
        for (thing, area) in &things {
            let whole = 2 * width as i32;
            let mirrored = whole - area.x.end..whole - area.x.start;
            let is_there = things.iter().any(|(_, other)| {
                let distance = (other.x.start - mirrored.start).abs();
                other.y == area.y && other.x.len() == mirrored.len() && distance <= 2
            });
            assert!(is_there, "{thing:?} at {area:?} in {width}x{height}");
        }
    }
}

/// Both can be red.
#[test]
fn garbage_does_not_touch_the_next_pieces() {
    let mut game = quiet_game(GameMode::Versus);
    game.receive_attack(GarbageAttack {
        lines: 20,
        hole_column: 0,
    });
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    for width in WIDTHS.into_iter().filter(|width| *width >= 84) {
        let sketch = Sketch::of(&in_play(&duel, false), (width, 63));
        let things = sketch.things.iter();
        let (bars, others): (Vec<_>, Vec<_>) =
            things.partition(|(thing, _)| *thing == Thing::Garbage);
        assert_eq!(bars.len(), 2);
        for (_, Area { x, y }) in bars {
            // A column is free on both sides.
            let place = Area {
                x: x.start - 2..x.end + 2,
                y: y.clone(),
            };
            let is_piece = |thing: &Thing| matches!(thing, Thing::Piece { .. });
            let mut pieces = others.iter().filter(|(thing, _)| is_piece(thing));
            assert!(pieces.all(|(_, area)| !area.overlaps(&place)), "in {width}");
        }
    }
}

#[test]
fn what_is_switched_off_has_no_caption() {
    let settings = Settings {
        next_count: 0,
        hold_enabled: false,
        ..Settings::default()
    };
    let game = Game::new(GameMode::Versus, &settings);
    let snapshot = game.snapshot();
    let duel = duel(&game, &snapshot);
    for screen in [playing(&game), Screen::Duel(&duel, IN_A_MATCH)] {
        for size in [(34, 23), (80, 24), (251, 63)] {
            let sketch = Sketch::of(&screen, size);
            assert!(!sketch.shows("Next") && !sketch.shows("Hold"), "{size:?}");
        }
    }
}

/// Nothing gets drawn outside of the place for it.
#[test]
fn an_opponent_with_too_many_pieces_shows_only_some_of_them() {
    let game = Game::new(GameMode::Versus, &Settings::default());
    let mut opponent = game.snapshot();
    let count = |opponent: &BoardSnapshot| {
        let sketch = Sketch::of(&Screen::Duel(&duel(&game, opponent), IN_A_MATCH), (100, 34));
        sketch.figures().len()
    };
    let expected = count(&opponent);
    opponent.queue.next.extend([1; 20]);
    assert_eq!(count(&opponent), expected);
}

#[test]
fn records_have_room_for_every_result() {
    let record = ScoreRecord {
        score: 123_456_789,
        lines: 9999,
        level: 15,
        time: Some(6_000_000),
        date: String::new(),
    };
    let records = vec![record; 10];
    let menu = Panel::new("RECORDS");
    let page = |mode| Screen::Records(resting(mode), &records, menu.at(()));
    assert_tidy(&page(GameMode::Endless));
    assert_tidy(&page(GameMode::Sprint));
    // The commas are the first thing to go.
    for (size, expected) in [
        ((34, 23), "123456789"),
        ((80, 24), "123,456,789"),
        ((125, 31), "123,456,789"),
        ((170, 50), "123,456,789"),
        ((251, 63), "123,456,789"),
    ] {
        let scores = Sketch::of(&page(GameMode::Endless), size);
        let results = scores
            .texts()
            .into_iter()
            .filter(|(text, _)| *text == expected);
        assert_eq!(results.count(), 10, "{size:?}");
        let times = Sketch::of(&page(GameMode::Sprint), size);
        assert!(times.shows("100:00.00"), "{size:?}");
    }
}

const MAIN_MENU: [&str; 6] = ["Ultra", "Records", "Stats", "Settings", "Help", "Quit"];

fn main_menu() -> Panel<usize> {
    let items = MAIN_MENU.into_iter().enumerate();
    items.fold(Panel::new(""), |menu, (i, item)| menu.item(i, item))
}

fn main_page(alert: &str) -> MainMenu<'_> {
    MainMenu {
        mode: resting(GameMode::Ultra),
        level: 1,
        objective: "Most points in 2:00",
        best: "Unranked settings",
        alert,
    }
}

/// What a menu calls below and beside an item is there on the page as well.
#[test]
fn arrows_lead_where_they_point_to() {
    let mut rows_of_many = 0;
    for (width, rows) in WIDTHS.into_iter().flat_map(|w| HEIGHTS.map(|h| (w, h))) {
        let menu = main_menu().side_by_side(items_side_by_side((width, rows)));
        let sketch = Sketch::of(&Screen::Main(main_page(""), menu.at(0)), (width, rows));
        let place = |item: usize| {
            let area = sketch.place_of(MAIN_MENU[item]);
            (area.x.start + area.x.end, area.y.start)
        };
        for item in 1..MAIN_MENU.len() {
            let (x, y) = place(item);
            let [above, below] = [menu.above(item), menu.below(item)];
            let is_above = above == 0 || place(above).1 < y;
            let is_below = below == 0 || place(below).1 > y;
            assert!(is_above && is_below, "{item} in {width} x {rows}");
            for is_next in [false, true] {
                let beside = menu.beside(item, is_next).unwrap_or(item);
                let (other, height) = place(beside);
                let is_beside = beside == item || (other > x) == is_next;
                assert!(is_beside && height == y, "{item} in {width} x {rows}");
                rows_of_many += usize::from(beside != item);
            }
        }
    }
    assert!(rows_of_many > 0);
}

/// There is only one mode at a time, but everything else in any window.
#[test]
fn the_main_menu_leaves_nothing_out() {
    let menu = main_menu();
    for size in [
        (34, 23),
        (60, 23),
        (80, 24),
        (84, 63),
        (100, 34),
        (125, 31),
        (251, 63),
    ] {
        // What has gone wrong matters more than everything else that there is to say.
        let alert = "Settings not saved";
        let sketch = Sketch::of(&Screen::Main(main_page(alert), menu.at(0)), size);
        for text in [alert, "Records", "Stats", "Settings", "Help", "Quit"] {
            assert!(sketch.shows(text), "{text} in {size:?}");
        }
        for (cursor, item) in MAIN_MENU.into_iter().enumerate() {
            let sketch = Sketch::of(&Screen::Main(main_page(""), menu.at(cursor)), size);
            if cursor == 0 {
                let marked = sketch.highlighted();
                assert!(
                    marked.len() == 3 && marked[2] == "Ultra",
                    "{marked:?} in {size:?}"
                );
            } else {
                assert_eq!(sketch.selected(), [item], "in {size:?}");
                assert_eq!(sketch.highlighted(), [item], "in {size:?}");
            }
            for text in [
                "Most points in 2:00",
                "Unranked settings",
                "Records",
                "Stats",
                "Settings",
                "Help",
                "Quit",
            ] {
                assert!(sketch.shows(text), "{text} in {size:?}");
            }
            let modes = GameMode::ALL.map(text::mode);
            let shown = modes.iter().filter(|mode| sketch.shows(mode));
            assert_eq!(shown.count(), 1, "in {size:?}");
        }
    }
}

/// Both players look at the same boards.
#[test]
fn everybody_can_see_who_has_won() {
    let game = quiet_game(GameMode::Versus);
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    for won in [Some(false), Some(true), None] {
        let menu = Panel::new("END").item((), "Menu");
        let screen = Screen::Duel(
            &duel,
            DuelState::Over {
                won,
                menu: menu.at(()),
            },
        );
        let sketch = Sketch::of(&screen, (120, 30));
        let things = || sketch.things.iter().map(|(thing, _)| thing);
        let lost = things().filter_map(|thing| match thing {
            Thing::Board { is_lost, .. } => Some(*is_lost),
            _ => None,
        });
        let expected = [won == Some(false), won == Some(true)];
        assert_eq!(lost.collect::<Vec<_>>(), expected);
        let ink_of = |name: &str| {
            things().find_map(|thing| match thing {
                Thing::Text(text, _, ink) if text == name => Some(*ink),
                _ => None,
            })
        };
        let inks = ["You", "Opponent"].map(ink_of);
        let expected = [Some(true), Some(false)].map(|winner| {
            let ink = if won == winner {
                Ink::Accent
            } else {
                Ink::Muted
            };
            Some(ink)
        });
        assert_eq!(inks, expected);
    }
}

/// Nor does the pane of the line that the cursor is on.
#[test]
fn no_title_touches_the_edge_of_the_window() {
    let game = quiet_game(GameMode::Marathon);
    let page = Panel::new("NEW RECORD!").item(0, "Retry").item(1, "Menu");
    for width in 125..=260 {
        for height in [31, 40, 47, 63] {
            let (ending, menu) = (Ending::Record, page.at(0));
            let screen = Screen::Solo(&game, SoloState::Over { ending, menu });
            let sketch = Sketch::of(&screen, (width, height));
            for (thing, area) in &sketch.things {
                if matches!(thing, Thing::Pane | Thing::Text(_, Font::Large, _)) {
                    let margin = 2 * width as i32 - area.x.end;
                    assert!(margin >= 6, "{thing:?} in {width}x{height}: {margin}");
                }
            }
        }
    }
}

/// Only a narrow window has no room for both the board and what there is to say about it.
#[test]
fn the_last_board_stays_in_view() {
    let game = quiet_game(GameMode::Marathon);
    for line in [text::UNRANKED, "NEW RECORD! #10", "Could not save it"] {
        let page = Panel::new("GAME OVER").text(line).blank();
        let page = page.item(0, "Retry").item(1, "Menu");
        for (rows, widths) in [(24, 80..=260), (46, 116..=260), (63, 125..=260)] {
            for width in widths {
                let state = SoloState::Over {
                    ending: Ending::Lost,
                    menu: page.at(0),
                };
                let sketch = Sketch::of(&Screen::Solo(&game, state), (width, rows));
                let is_board = |(thing, _): &(Thing, Area)| matches!(thing, Thing::Board { .. });
                assert!(
                    sketch.things.iter().any(is_board),
                    "{line} in {width}x{rows}"
                );
            }
        }
    }
}
