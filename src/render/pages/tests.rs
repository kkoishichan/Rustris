//! What is on every page and where, whatever it looks like.

use std::ops::Range;
use std::time::Duration;

use super::*;
use crate::game::tests::{after, clear_first_line};
use crate::game::{BoardSnapshot, ClearAction, Game, GameMode, GarbageAttack, Settings, Spin};
use crate::render::board::{Cell, blocks_of, columns_of};
use crate::render::news;
use crate::render::surface::Board;
use crate::render::tests::{IN_A_MATCH, duel, playing, quiet_game, show_all};
use crate::render::{Duel, Ending, MainMenu, Panel, Tone, Value, text};
use crate::storage::ScoreRecord;

/// Something on a page.
#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    Text(String, Font, Ink),
    Pane,
    Meter(f32),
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
    /// A screen in a window with so many columns and rows.
    pub fn of(screen: &Screen, (width, rows): (usize, usize)) -> Self {
        let mut sketch = Self {
            size: (width as i32, 2 * rows as i32),
            things: Vec::new(),
        };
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

    fn piece(&mut self, place: (i32, i32), block: i32, kind: usize, is_usable: bool) {
        let Some(blocks) = blocks_of(kind) else {
            return;
        };
        let rows = blocks.map(|[row, _]| row as i32 + 1);
        let rows = rows.into_iter().max().unwrap_or(0);
        let area = Area::new(place, (block * columns_of(&blocks) as i32, block * rows));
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
            if area.overlaps(place) && !is_on_a_pane {
                flaws.push(format!(
                    "{thing:?} and {other:?} meet at {area:?} and {place:?}"
                ));
            }
        }
    }
    flaws
}

/// Windows that make a difference, and some others.
const WIDTHS: [usize; 15] = [
    34, 40, 48, 52, 59, 60, 70, 79, 80, 100, 149, 150, 189, 190, 251,
];
const HEIGHTS: [usize; 12] = [23, 24, 27, 30, 36, 45, 46, 47, 48, 50, 54, 63];

/// Checks that nothing on a page overlaps or gets cut off, however large the window is.
pub fn assert_tidy(screen: &Screen) {
    let sizes = WIDTHS
        .into_iter()
        .flat_map(|width| HEIGHTS.map(|height| (width, height)));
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

const WAITING: SoloState = SoloState::Playing {
    is_waiting: true,
    keys: "",
};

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
                sent: if mode == GameMode::Versus { 12 } else { 0 },
            };
            let mut game = after(mode, action);
            game.hold = Some(0);
            game.update(Duration::from_millis(800));
            let opponent = game.snapshot();
            let duel = duel(&game, &opponent);
            let screen = match mode {
                GameMode::Versus => Screen::Duel(&duel, IN_A_MATCH),
                _ => playing(&game),
            };
            assert_tidy(&screen);
            for size in [(80, 24), (100, 34), (120, 30), (160, 50), (200, 60)] {
                let sketch = Sketch::of(&screen, size);
                let texts = sketch
                    .texts()
                    .into_iter()
                    .map(|(text, _)| text.to_uppercase());
                let shown = texts.collect::<Vec<_>>().join(" ");
                // What the player has seen anyway may be missing.
                for news in [news::headline(&game), news::details(&game, 2)] {
                    let lines = news.map_or(Vec::new(), |news| news.lines);
                    let mut words = lines.iter().flat_map(|line| line.split(' '));
                    let is_there = words.all(|word| shown.contains(&word.to_uppercase()));
                    assert!(is_there, "{lines:?} is missing in {size:?}: {shown}");
                }
            }
        }
    }
}

#[test]
fn letters_depend_on_the_window_and_not_on_the_page() {
    show_all(&[1], |screen| {
        let fonts = |size| {
            let things = Sketch::of(screen, size).things.into_iter();
            let fonts = things.filter_map(|(thing, _)| match thing {
                Thing::Text(_, font, _) => Some(font),
                _ => None,
            });
            fonts.collect::<Vec<Font>>()
        };
        // In the smallest window with letters of our own, a line can be too long for them.
        assert!(!fonts((251, 63)).contains(&Font::Plain));
        assert!(fonts((160, 48)).contains(&Font::Small));
        // During a solo game, they come along with large blocks.
        if !matches!(screen, Screen::Solo(..)) {
            for size in [(159, 63), (160, 47), (80, 24)] {
                assert!(fonts(size).contains(&Font::Plain), "{size:?}");
            }
        }
    });
}

#[test]
fn only_what_the_cursor_is_on_is_marked() {
    let menu = Panel::new("TITLE")
        .item(0, "Alone")
        .item(1, "Left")
        .beside(2, "Right")
        .choice(3, "Choice", Value::switch(true), false)
        .input(4, "Label", "17", 5)
        .item(5, "Last");
    for (cursor, expected) in [
        (0, &["Alone"][..]),
        (1, &["Left"]),
        (2, &["Right"]),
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
        .input(0, "Label", "17", 5)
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
        for width in WIDTHS {
            let sketch = Sketch::of(screen, (width, 48));
            let Range { start, end } = sketch.place_of(title).x;
            assert!(
                (start + end - 2 * width as i32).abs() <= 2,
                "{title} in {width}"
            );
        }
    });
}

/// Those who do not know the game yet have to find out what to do.
#[test]
fn every_page_tells_the_keys() {
    show_all(&[1], |screen| {
        for size in [(34, 23), (60, 24), (80, 24), (190, 48), (251, 63)] {
            let sketch = Sketch::of(screen, size);
            let (last, _) = sketch.texts().pop().unwrap();
            let is_known = matches!(screen, Screen::Solo(game, SoloState::Playing { .. })
                if game.last_drop().is_some());
            // The first page of all shows no more than what there is to choose, if it can do that in
            // large letters.
            let is_poster = matches!(screen, Screen::Main(..)) && size.0 >= 160;
            // Where there is no room for all of them, the first ones are missing.
            if !is_known && !is_poster && !screen.keys().is_empty() {
                assert!(screen.keys().ends_with(last), "{last} in {size:?}");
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
    ] {
        let game = quiet_game(mode);
        for size in [(80, 24), (100, 34), (251, 63)] {
            let sketch = Sketch::of(&playing(&game), size);
            for (name, value) in others {
                assert_eq!(sketch.value_of(name), Some(*value), "{mode:?} in {size:?}");
            }
            // The digits of a clock have a place each.
            let texts = sketch.texts();
            let top = texts[0].1.y.end;
            let above = texts.iter().take_while(|(_, area)| area.y.end == top);
            let above: String = above.map(|(text, _)| *text).collect();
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

/// Until the player presses a key, there has to be a reason why nothing moves.
#[test]
fn every_window_tells_that_a_game_waits() {
    let game = quiet_game(GameMode::Marathon);
    for (width, height) in [(34, 23), (80, 24), (100, 50), (251, 63)] {
        let word = |screen: &Screen| {
            let sketch = Sketch::of(screen, (width, height));
            sketch.board().0.map(str::to_string)
        };
        let waiting = Screen::Solo(&game, WAITING);
        let sketch = Sketch::of(&waiting, (width, height));
        assert!(word(&waiting).as_deref() == Some("READY") || sketch.shows("READY"));
        assert_eq!(word(&playing(&game)), None);
    }
}

/// While somebody plays, new points are counted one by one. That must not be the last word.
#[test]
fn a_game_that_has_ended_shows_all_points() {
    let mut game = Game::new(GameMode::Marathon, &Settings::default());
    clear_first_line(&mut game);
    assert_eq!(
        (game.score, game.last_action().unwrap().1),
        (214, Duration::ZERO)
    );
    let result = Panel::toned("GAME OVER", Tone::Alert).item((), "Retry");
    let menu = result.at(());
    for (state, expected) in [
        (
            SoloState::Over {
                ending: Ending::Lost,
                menu,
            },
            "214",
        ),
        (WAITING, "214"),
        (
            SoloState::Playing {
                is_waiting: false,
                keys: "",
            },
            "164",
        ),
    ] {
        let sketch = Sketch::of(&Screen::Solo(&game, state), (251, 63));
        assert!(sketch.shows(expected), "{expected}");
    }
}

/// Nobody can think about the next move while the game stands still.
#[test]
fn a_pause_hides_all_pieces() {
    let game = quiet_game(GameMode::Marathon);
    let menu = Panel::new("PAUSED").item((), "Resume");
    let screen = Screen::Solo(&game, SoloState::Paused(menu.at(())));
    for (_, size) in FONTS {
        let sketch = Sketch::of(&screen, size);
        assert!(sketch.figures().is_empty());
        for text in ["PAUSED", "Resume", "214"] {
            assert!(sketch.shows(text), "{text} in {size:?}");
        }
    }
}

#[test]
fn boards_stay_where_they_are() {
    let result = Panel::toned("YOU LOSE", Tone::Alert)
        .blank()
        .item(1, "Again")
        .beside(2, "Menu");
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
        for state in [DuelState::Menu(menu), DuelState::Over { won: false, menu }] {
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
    for state in [DuelState::Menu(menu), DuelState::Over { won: false, menu }] {
        let sketch = Sketch::of(&Screen::Duel(&duel, state), (40, 24));
        assert!(sketch.figures().is_empty());
        for text in ["YOU LOSE", "Again", "Menu", "0 : 0"] {
            assert!(sketch.shows(text), "{text}");
        }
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
        wins: [3, 3],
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
    let menu = Panel::new("RECORDS").keys("Esc Back");
    let page = |mode| Screen::Records(mode, &records, menu.at(()));
    assert_tidy(&page(GameMode::Endless));
    assert_tidy(&page(GameMode::Sprint));
    // The commas are the first thing to go.
    for (size, expected) in [
        ((34, 23), "123456789"),
        ((80, 24), "123,456,789"),
        ((170, 50), "123456789"),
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

/// The other modes are there as far as there is room for them, and everything else in any case.
#[test]
fn the_main_menu_leaves_nothing_out() {
    let menu = Panel::new("")
        .item(0, "Ultra")
        .item(1, "Records")
        .beside(2, "Settings")
        .beside(3, "Help")
        .beside(4, "Quit")
        .keys("Enter Play");
    let about = || MainMenu {
        mode: GameMode::Ultra,
        level: 1,
        objective: "Most points in 2:00",
        best: "Unranked settings",
        alert: "Settings not saved",
    };
    for (size, count) in [
        ((34, 23), 1),
        ((60, 23), 6),
        ((80, 24), 6),
        ((100, 34), 6),
        ((251, 63), 6),
    ] {
        for (cursor, item) in ["Ultra", "Records", "Settings", "Help", "Quit"]
            .into_iter()
            .enumerate()
        {
            let sketch = Sketch::of(&Screen::Main(about(), menu.at(cursor)), size);
            assert_eq!(sketch.selected(), [item], "in {size:?}");
            for text in [
                "Most points in 2:00",
                "Unranked settings",
                "Settings not saved",
                "Records",
                "Settings",
                "Help",
                "Quit",
            ] {
                assert!(sketch.shows(text), "{text} in {size:?}");
            }
            let modes = GameMode::ALL.map(text::mode);
            let shown = modes.iter().filter(|mode| sketch.shows(mode));
            assert_eq!(shown.count(), count, "in {size:?}");
        }
    }
}

/// Both players look at the same boards.
#[test]
fn everybody_can_see_who_has_won() {
    let game = quiet_game(GameMode::Versus);
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    for won in [false, true] {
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
        assert_eq!(lost.collect::<Vec<_>>(), [!won, won]);
        let ink_of = |name: &str| {
            things().find_map(|thing| match thing {
                Thing::Text(text, _, ink) if text == name => Some(*ink),
                _ => None,
            })
        };
        let inks = ["You", "Opponent"].map(ink_of);
        let expected = if won {
            [Ink::Accent, Ink::Muted]
        } else {
            [Ink::Muted, Ink::Accent]
        };
        assert_eq!(inks, expected.map(Some));
    }
}

/// Larger letters are no reason to leave it out.
#[test]
fn the_last_board_stays_in_view() {
    let game = quiet_game(GameMode::Marathon);
    for line in [text::UNRANKED, "NEW RECORD! #10", "Could not save it"] {
        let page = Panel::new("GAME OVER").text(line).blank();
        let page = page.item(0, "Retry").beside(1, "Menu");
        for width in 80..=260 {
            for rows in [24, 46, 63] {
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
