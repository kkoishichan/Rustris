use std::collections::HashSet;

use crossterm::style::Color;

use super::color::Rgb;
use super::look::{GHOST_DENSITY, piece_color};
use super::scenery::Sun;
use super::*;
use crate::game::tests::after;
use crate::game::{
    Action, BOARD_WIDTH, BoardSnapshot, ClearAction, Game, KIND_COUNT, Piece, Settings, Spin,
    VISIBLE_HEIGHT,
};
use crate::render::board::{Cell, Field};
use crate::render::letters::{Font, quarters};
use crate::render::pages::tests::{Area, Sketch, Thing};
use crate::render::surface::Ink;
use crate::render::tests::{IN_A_MATCH, duel, in_play, playing, quiet_game, resting, show_all};
use crate::render::{Ending, MainMenu, Panel, Tone, text};

/// A window for every size of blocks and letters.
const SIZES: [(usize, usize); 4] = [(80, 24), (120, 40), (160, 50), (200, 60)];
/// Long enough for everything to come to rest.
const REST: Duration = Duration::from_secs(9);

/// The main page at a mode about which there is nothing to say.
pub fn home(mode: GameMode) -> MainMenu<'static> {
    MainMenu {
        mode: resting(mode),
        level: 1,
        objective: "",
        best: "",
        alert: "",
    }
}

/// What a screen looks like when it has been there for some time.
pub fn draw_at_rest(screen: &Screen, size: (usize, usize)) -> Frame {
    let mut style = Fancy {
        act: Some(Phase::new(Act::of(screen), Duration::ZERO)),
        ..Fancy::default()
    };
    let mut frame = Frame::new(size);
    style.draw(&mut frame, screen, REST);
    frame
}

fn rgb(color: Color) -> Rgb {
    match color {
        Color::Rgb { r, g, b } => Rgb([r, g, b]),
        _ => panic!("{color:?} depends on the terminal"),
    }
}

/// The colour of a quarter of a cell. Columns and rows are counted in quarters.
fn color_at(frame: &mut Frame, (x, y): (i32, i32)) -> Option<Rgb> {
    let cell = frame.cell_at(x.div_euclid(2), y.div_euclid(2))?;
    let parts = (0..16).find(|&parts| quarters(parts) == cell.symbol);
    let quarter = 2 * y.rem_euclid(2) + x.rem_euclid(2);
    let is_filled = parts.unwrap_or(0) >> quarter & 1 == 1;
    Some(rgb(if is_filled {
        cell.color
    } else {
        cell.background
    }))
}

/// How well a letter can be made out: the contrast that at least half of its outline has.
fn outline_contrast(frame: &mut Frame, strokes: &[(i32, i32, usize)]) -> f32 {
    let mut dots = HashSet::new();
    for &(x, row, parts) in strokes {
        let filled = (0..4).filter(|quarter| parts >> quarter & 1 == 1);
        dots.extend(filled.map(|quarter| (2 * x + quarter % 2, 2 * row + quarter / 2)));
    }
    let mut contrasts = Vec::new();
    for &(x, y) in &dots {
        for place in [(x, y + 1), (x + 1, y), (x, y - 1), (x - 1, y)] {
            if dots.contains(&place) {
                continue;
            }
            let colors = [(x, y), place].map(|place| color_at(frame, place));
            if let [Some(inside), Some(outside)] = colors {
                contrasts.push(inside.contrast(outside));
            }
        }
    }
    contrasts.sort_by(f32::total_cmp);
    contrasts[contrasts.len() / 2]
}

/// How well each letter of a text can be read.
fn contrasts_of(frame: &mut Frame, text: &str, font: Font, area: &Area) -> Vec<f32> {
    let (mut left, y) = (area.x.start, area.y.start);
    let mut contrasts = Vec::new();
    for letter in text.chars() {
        let place = (left, y);
        left += font.half_columns_of(letter) + font.gap();
        if letter == ' ' {
            continue;
        }
        contrasts.push(if font == Font::Plain {
            let cell = frame.cell_at(place.0 / 2, y / 2).unwrap();
            assert_eq!(cell.symbol, letter, "{text}");
            rgb(cell.color).contrast(rgb(cell.background))
        } else {
            outline_contrast(frame, &font.strokes(place, &letter.to_string()))
        });
    }
    contrasts
}

/// The landscape goes on behind everything, but no words may get lost in it.
fn lost_words(screen: &Screen, size: (usize, usize)) -> Vec<String> {
    lost_words_in(&mut draw_at_rest(screen, size), screen, size)
}

/// The same if other screens have been there before.
fn lost_words_in(frame: &mut Frame, screen: &Screen, size: (usize, usize)) -> Vec<String> {
    let mut flaws = Vec::new();
    for (thing, area) in Sketch::of(screen, size).things {
        let Thing::Text(text, font, ink) = thing else {
            continue;
        };
        let contrasts = contrasts_of(frame, &text, font, &area);
        let mean = contrasts.iter().sum::<f32>() / contrasts.len() as f32;
        let least = match ink {
            Ink::Normal | Ink::Accent => 3.0,
            Ink::Muted | Ink::Quiet | Ink::Alert => 2.4,
        };
        let lowest = contrasts.iter().copied().fold(f32::MAX, f32::min);
        if mean <= least || lowest <= 2.2 {
            let place = landscape(screen, (size.0 as i32, 2 * size.1 as i32), None, None).place;
            flaws.push(format!(
                "{text}: {mean:.2}, at worst {lowest:.2} in {size:?}, {place:?}"
            ));
        }
    }
    flaws
}

#[test]
fn everything_can_be_read_at_every_hour() {
    let hours: Vec<u32> = (1..=15).collect();
    // What is in front of the sun, or of a mountain, depends on the window.
    let sizes = [(84, 63), (116, 63), (125, 31), (125, 63)];
    let sizes = SIZES.into_iter().chain(sizes);
    lost_in(sizes, |size| {
        // The colours do not, so the first and the last hour will do for others.
        let levels = if size == SIZES[0] {
            &hours[..]
        } else {
            &[1, 15]
        };
        let mut flaws = Vec::new();
        show_all(levels, |screen| flaws.extend(lost_words(screen, size)));
        flaws
    });
}

/// Beside other words, red ones would be in front of a mountain, or of the image of a cathedral.
#[test]
fn what_has_gone_wrong_can_be_read_at_every_place() {
    let menu = Panel::new("").item((), "Marathon");
    lost_in([(125, 31), (125, 63), (148, 57), (160, 45)], |size| {
        let mut flaws = Vec::new();
        for mode in GameMode::ALL {
            let about = MainMenu {
                objective: &text::objective(mode, &Settings::default()),
                best: "Best 1,312,480",
                alert: "Settings not saved",
                ..home(mode)
            };
            flaws.extend(lost_words(&Screen::Main(about, menu.at(())), size));
        }
        flaws
    });
}

/// During a break, everything stays where it is, no matter what the player looks up. There is much more
/// to read in front of it than during the game.
#[test]
fn pages_can_be_read_where_a_game_has_been_paused() {
    let menu = Panel::new("PAUSED").item((), "Resume");
    lost_in(SIZES.into_iter().chain([(125, 31), (125, 63)]), |size| {
        let mut flaws = Vec::new();
        show_all(&[1], |page| {
            let modes = GameMode::ALL.into_iter().filter(|mode| match page {
                Screen::Settings(there, ..) => there == mode && *mode != GameMode::Versus,
                Screen::Controls(..) => *mode != GameMode::Versus,
                _ => false,
            });
            for (mode, level) in modes.flat_map(|mode| [1, 10, 20].map(|level| (mode, level))) {
                let mut game = quiet_game(mode);
                (game.level, game.lines) = (level, 11 * level - 5);
                let pause = Screen::Solo(&game, SoloState::Paused(menu.at(())));
                let mut style = Fancy::default();
                style.draw(&mut Frame::new(size), &pause, Duration::ZERO);
                let mut frame = Frame::new(size);
                style.draw(&mut frame, page, REST);
                let landscape = style.backdrop.unwrap().landscape;
                assert!(landscape.before.is_none(), "{mode:?} in {size:?}");
                flaws.extend(lost_words_in(&mut frame, page, size));
            }
        });
        flaws
    });
}

/// But the main page does not leave its sun behind words, and a game that has been left is not there
/// any more.
#[test]
fn only_a_game_keeps_its_place() {
    let menu = Panel::new("").item((), "");
    let game = quiet_game(GameMode::Endless);
    for size in SIZES.into_iter().chain([(240, 48)]) {
        for mode in GameMode::ALL {
            let mut style = Fancy::default();
            let mut frame = Frame::new(size);
            let main = Screen::Main(home(mode), menu.at(()));
            for screen in [&playing(&game), &main] {
                style.draw(&mut frame, screen, Duration::ZERO);
            }
            let page = Screen::Settings(mode, 1, menu.at(()));
            style.draw(&mut frame, &page, REST);
            let expected = landscape(&page, (size.0 as i32, 2 * size.1 as i32), None, None);
            let there = style.backdrop.unwrap().landscape.current;
            assert!(there == expected, "{mode:?} in {size:?}");
        }
    }
}

/// They are never the same for long, and every level has its own.
#[test]
fn everything_can_be_read_in_front_of_northern_lights() {
    let menu = Panel::toned("GAME OVER", Tone::Alert)
        .text("10th place")
        .muted("Was 1,312,480")
        .blank()
        .item(true, "Retry")
        .item(false, "Menu");
    let start = Panel::new("").item((), "Classic");
    lost_in(
        [(84, 63), (125, 63), (200, 60), (320, 90), (426, 120)],
        |size| {
            let mut flaws = Vec::new();
            for (level, minutes) in (0..10).flat_map(|level| (0..4).map(move |time| (level, time)))
            {
                let mut game = quiet_game(GameMode::Classic);
                (game.level, game.lines) = (level, 10 * level);
                let menu = menu.at(true);
                let ending = Ending::Record;
                let about = MainMenu {
                    level,
                    objective: "Like on an old console",
                    best: "Best 1,312,480",
                    ..home(GameMode::Classic)
                };
                for screen in [
                    Screen::Main(about, start.at(())),
                    playing(&game),
                    Screen::Solo(&game, SoloState::Paused(menu)),
                    Screen::Solo(&game, SoloState::Over { ending, menu }),
                ] {
                    let mut style = Fancy {
                        act: Some(Phase::new(Act::of(&screen), Duration::ZERO)),
                        drift: Duration::from_secs(97 * minutes),
                        ..Fancy::default()
                    };
                    let mut frame = Frame::new(size);
                    style.draw(&mut frame, &screen, REST);
                    flaws.extend(lost_words_in(&mut frame, &screen, size));
                }
            }
            flaws
        },
    );
}

/// Finds what cannot be read in windows of these sizes, all at the same time.
fn lost_in(
    sizes: impl IntoIterator<Item = (usize, usize)>,
    check: impl Fn((usize, usize)) -> Vec<String> + Sync,
) {
    let flaws = std::thread::scope(|scope| {
        let check = &check;
        let checks = sizes
            .into_iter()
            .map(|size| scope.spawn(move || check(size)));
        let checks: Vec<_> = checks.collect();
        let flaws = checks.into_iter().flat_map(|check| check.join().unwrap());
        flaws.collect::<Vec<String>>()
    });
    assert!(flaws.is_empty(), "{}", flaws.join("\n"));
}

/// The home page of Endless and a game, both at this level.
fn show_space(level: u32, mut show: impl FnMut(&Screen)) {
    let about = MainMenu {
        level,
        objective: "As long as you can",
        best: "Best 1,312,480",
        alert: "Settings not saved",
        ..home(GameMode::Endless)
    };
    let menu = Panel::new("").item((), "Endless");
    show(&Screen::Main(about, menu.at(())));
    let mut game = quiet_game(GameMode::Endless);
    (game.level, game.lines) = (level, 10 * level - 5);
    show(&playing(&game));
}

/// Its gas gets as bright as words.
#[test]
fn everything_can_be_read_near_a_black_hole() {
    lost_in(SIZES, |size| {
        let mut flaws = Vec::new();
        for level in 1..=20 {
            show_space(level, |screen| flaws.extend(lost_words(screen, size)));
        }
        flaws
    });
}

/// There, a record makes its gas white, but in a small window, the words are in front of it.
#[test]
fn a_record_can_be_read_near_a_black_hole() {
    let menu = Panel::toned("NEW RECORD!", Tone::Highlight)
        .muted("Was 1,312,480")
        .blank()
        .item(true, "Retry")
        .item(false, "Menu");
    for level in [10, 16, 20] {
        let mut game = quiet_game(GameMode::Endless);
        (game.level, game.lines) = (level, 10 * level - 5);
        let (ending, menu) = (Ending::Record, menu.at(true));
        let screen = Screen::Solo(&game, SoloState::Over { ending, menu });
        for size in [(80, 32), (88, 39), (98, 34), (104, 40), (125, 31)] {
            let flaws = lost_words(&screen, size);
            assert!(flaws.is_empty(), "{}", flaws.join("\n"));
        }
    }
}

/// Light gives way to words before they are written, so it has to be known where that is going to
/// happen.
#[test]
fn words_are_where_they_are_expected() {
    for size in SIZES {
        let window = (size.0 as i32, 2 * size.1 as i32);
        show_all(&[1], |screen| {
            let expected = Outline::of(screen, window).places;
            for (thing, Area { x, y }) in Sketch::of(screen, size).things {
                let Thing::Text(text, ..) = thing else {
                    continue;
                };
                let is_there = expected.iter().any(|&((left, top), (width, height))| {
                    let (columns, rows) = (2 * left..2 * (left + width), top..top + height);
                    let is_inside = |edge| columns.contains(&edge);
                    is_inside(x.start) && is_inside(x.end - 1) && rows == y
                });
                assert!(is_there, "{text} in {size:?}");
            }
        });
    }
}

/// Neither the title nor a board may hide it.
#[test]
fn a_black_hole_can_be_seen_in_every_window() {
    for (width, height) in SIZES {
        for level in [1, 10, 20] {
            show_space(level, |screen| {
                let landscape = landscape(screen, (width as i32, 2 * height as i32), None, None);
                let mut frame = draw_at_rest(screen, (width, height));
                let Sun { x, y, radius } = landscape.sun;
                let mut count = |reach: i32, is_wanted: &dyn Fn(Rgb) -> bool| {
                    let rows = y - reach..y + reach;
                    let places = rows.flat_map(|y| (x - reach..x + reach).map(move |x| (2 * x, y)));
                    let colors = places.filter_map(|place| color_at(&mut frame, place));
                    colors.filter(|color| is_wanted(*color)).count()
                };
                let ink = landscape.look.ink;
                let black = ink.mix(Rgb::BLACK, 0.5).mix(ink, landscape.dimmed);
                let shadow = count(radius, &|color| color == black);
                let light = count(2 * radius, &|color| color.light() > 0.35);
                // Nearly half of what it would be without gas in front of it.
                let least = 1.4 * radius.pow(2) as f32;
                let place = format!("at level {level} in {width} x {height}");
                assert!(shadow as f32 > least, "{shadow} pixels {place}");
                assert!(light as f32 > least, "{light} pixels of light {place}");
            });
        }
    }
}

/// There is nothing that more could be said about.
fn great_action() -> ClearAction {
    ClearAction {
        lines: 2,
        spin: Spin::Full,
        back_to_back: true,
        combo: 3,
        all_clear: false,
        points: 1200,
        sent: 0,
    }
}

/// The moon rises right behind all that there is to read between the boards.
#[test]
fn matches_with_bots_can_be_read_at_every_level() {
    let verdict = Panel::toned("GAME OVER", Tone::Alert)
        .text("10th place")
        .muted("Best 1,312,480")
        .blank()
        .item(0, "Retry")
        .item(1, "Menu");
    let action = ClearAction {
        sent: 4,
        ..great_action()
    };
    for level in 1..=duel::MOON_STEPS {
        let mut game = after(GameMode::Challenge, action.clone());
        game.level = level;
        game.update(Duration::from_secs(1));
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        for size in [SIZES[0], SIZES[2]] {
            let (won, menu) = (Some(false), verdict.at(0));
            for state in [IN_A_MATCH, DuelState::Over { won, menu }] {
                let flaws = lost_words(&Screen::Duel(&duel, state), size);
                assert!(flaws.is_empty(), "level {level}: {}", flaws.join("\n"));
            }
        }
    }
}

/// Which pixels of stars and lights can be seen, and how many there are behind everything.
fn lights(screen: &Screen, size: (usize, usize)) -> (Vec<(i32, i32)>, usize) {
    let window = (size.0 as i32, 2 * size.1 as i32);
    let lit = landscape(screen, window, None, None);
    let dark = Landscape {
        stars: 0,
        windows: [0; 2],
        lights: 0,
        ..lit.clone()
    };
    let [lit, dark] = [lit, dark].map(|landscape| {
        let painting = landscape.at_rest(window);
        let mut picture = painting.picture.clone();
        painting.light_stars(&mut picture, &[], &[]);
        picture
    });
    let pixels = (0..window.1).flat_map(|y| (0..window.0).map(move |x| (x, y)));
    let is_light = |(x, y): &(i32, i32)| lit.color_at(*x, *y) != dark.color_at(*x, *y);
    let mut lights: Vec<_> = pixels.filter(is_light).collect();
    let count = lights.len();
    let mut frame = draw_at_rest(screen, size);
    lights.retain(|&(x, y)| color_at(&mut frame, (2 * x, y)) == lit.color_at(x, y));
    (lights, count)
}

/// Pieces come close to them, but each of them stands for a bot that has been beaten.
#[test]
fn lights_of_the_palace_can_be_seen_during_a_match() {
    let settings = Settings {
        level: 20,
        ..Settings::default()
    };
    for seed in 0..5 {
        let mut game = Game::seeded(GameMode::Challenge, &settings, seed);
        // Until nothing is called out any more.
        game.update(Duration::from_secs(5));
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        for (size, least) in [((100, 34), 0.6), ((160, 50), 0.8), ((251, 63), 1.0)] {
            let (seen, count) = lights(&Screen::Duel(&duel, IN_A_MATCH), size);
            let part = seen.len() as f32 / count as f32;
            assert!(part >= least, "{part} in {size:?}");
        }
    }
}

/// Every line of a match lights a window, and so does every bot that has been beaten. There is not
/// room for all of them beside the boards, but the first ones can be seen.
#[test]
fn the_first_lights_of_a_match_can_be_seen() {
    // How many of their pixels can be seen above the water.
    let seen = |mode, count, size: (usize, usize)| {
        let mut game = Game::seeded(mode, &Settings::default(), 0);
        // Until nothing is called out any more.
        game.update(Duration::from_secs(5));
        (game.level, game.lines) = (count + 1, count);
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let (seen, _) = lights(&Screen::Duel(&duel, IN_A_MATCH), size);
        let horizon = scenery::horizon(2 * size.1 as i32);
        seen.into_iter().filter(|(_, y)| *y < horizon).count()
    };
    let large = [(100, 34), (120, 40), (160, 50), (251, 63)];
    // In these, the palace is behind glass, so its lights are darker.
    let narrow = [(84, 63), (125, 63)];
    let versus = large.into_iter().chain(narrow);
    let versus = versus.map(|size| (GameMode::Versus, 5, size));
    let challenge = large.map(|size| (GameMode::Challenge, 8, size));
    for (mode, count, size) in versus.chain(challenge) {
        let [none, one, all] = [0, 1, count].map(|count| seen(mode, count, size));
        let expected = none + count as usize * (one - none);
        assert!(one > none && all == expected, "{mode:?} in {size:?}: {all}");
    }
}

/// There, they would look like points.
#[test]
fn no_light_is_close_to_a_word() {
    let check = |screen: &Screen| {
        for size in [(100, 34), (125, 63), (160, 50), (251, 63)] {
            let (lights, _) = lights(screen, size);
            for (thing, Area { x, y }) in Sketch::of(screen, size).things {
                let Thing::Text(text, ..) = thing else {
                    continue;
                };
                // Not every letter reaches the edges of a text.
                let (columns, rows) = (x.start / 2 - 6..x.end / 2 + 6, y.start - 2..y.end + 2);
                let is_close = |(x, y): &(i32, i32)| columns.contains(x) && rows.contains(y);
                assert!(!lights.iter().any(is_close), "{text} in {size:?}");
            }
        }
    };
    let tetris = ClearAction {
        lines: 4,
        spin: Spin::None,
        ..great_action()
    };
    for action in [tetris, great_action()] {
        let mut game = after(GameMode::Challenge, action);
        game.level = 20;
        // Until all letters are there.
        game.update(Duration::from_secs(1));
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        check(&Screen::Duel(&duel, IN_A_MATCH));
    }
    // The city can be seen in the water as well.
    let menu = Panel::new("YOU LOSE").item(0, "Rematch").item(1, "Menu");
    let about = MainMenu {
        objective: "1 on 1 over LAN",
        ..home(GameMode::Versus)
    };
    check(&Screen::Main(about, menu.at(0)));
    let game = quiet_game(GameMode::Versus);
    let opponent = game.snapshot();
    let (won, menu) = (Some(false), menu.at(0));
    let duel = duel(&game, &opponent);
    check(&Screen::Duel(&duel, DuelState::Over { won, menu }));
}

/// While somebody plays, nothing moves that does not matter. Lights would blink if they went out for
/// some pieces and not for others.
#[test]
fn no_light_comes_and_goes_with_the_pieces() {
    for (mode, size) in [
        (GameMode::Endless, (125, 63)),
        (GameMode::Endless, (160, 50)),
        (GameMode::Versus, (160, 50)),
        (GameMode::Versus, (251, 63)),
    ] {
        let mut game = Game::seeded(mode, &Settings::default(), 0);
        game.lines = 150;
        let mut seen = Vec::new();
        for (kind, seconds) in (0..KIND_COUNT).zip(0..) {
            // One on hold, those that come next, and one that falls from the upper edge of the board.
            game.hold = Some(kind);
            game.next_queue.iter_mut().for_each(|next| *next = kind);
            game.update(Duration::from_secs(seconds));
            let opponent = game.snapshot();
            let duel = duel(&game, &opponent);
            seen.push(lights(&in_play(&duel, false), size).0);
        }
        seen.dedup();
        assert_eq!(seen.len(), 1, "{mode:?} in {size:?}: {seen:?}");
    }
}

/// Not even the piece that is coming in above it.
#[test]
fn nothing_can_be_seen_of_a_board_before_it_rises() {
    for size in SIZES {
        let first_frame = |kind| {
            let mut game = Game::seeded(GameMode::Sprint, &Settings::default(), 0);
            game.current = Piece::new(kind);
            let mut style = Fancy {
                act: Some(Phase::new(Act::Main, Duration::ZERO)),
                ..Fancy::default()
            };
            let mut frame = Frame::new(size);
            style.draw(&mut frame, &playing(&game), REST);
            frame.rows().flatten().copied().collect::<Vec<_>>()
        };
        let other = first_frame(0);
        for kind in 1..KIND_COUNT {
            assert!(first_frame(kind) == other, "{kind} in {size:?}");
        }
    }
}

/// There are words in front of it on the pages that can be opened then.
#[test]
fn the_sun_is_eclipsed_as_long_as_a_game_is_paused() {
    let game = quiet_game(GameMode::Marathon);
    let menu = Panel::new("").item((), "Resume");
    let mut style = Fancy::default();
    for (screen, is_eclipsed) in [
        (playing(&game), false),
        (Screen::Solo(&game, SoloState::Paused(menu.at(()))), true),
        (Screen::Settings(game.mode, game.level, menu.at(())), true),
        (Screen::Controls(menu.at(()), &[]), true),
        (playing(&game), false),
    ] {
        style.draw(&mut Frame::new((100, 34)), &screen, REST);
        let backdrop = style.backdrop.as_ref().unwrap();
        assert_eq!(backdrop.landscape.current.is_eclipsed, is_eclipsed);
    }
}

/// Not even the sun gets in the way of what is called out.
#[test]
fn news_can_be_read_in_front_of_the_sun() {
    let check = |mode, level, lines| {
        let mut game = after(mode, great_action());
        (game.level, game.lines) = (level, lines);
        game.update(Duration::from_secs(1));
        for size in [SIZES[0], SIZES[2]] {
            let screen = playing(&game);
            let mut frame = draw_at_rest(&screen, size);
            for (thing, area) in Sketch::of(&screen, size).things {
                let Thing::Text(text, font, Ink::Normal | Ink::Accent) = thing else {
                    continue;
                };
                for contrast in contrasts_of(&mut frame, &text, font, &area) {
                    assert!(contrast > 2.2, "{text}: {contrast} after {lines} lines");
                }
            }
        }
    };
    for level in 1..=15 {
        for lines in [1, 4, 7, 9] {
            check(GameMode::Marathon, level, 10 * (level - 1) + lines);
        }
    }
    for lines in (0..40).step_by(4) {
        check(GameMode::Sprint, 1, lines);
    }
    for lines in (0..200).step_by(4) {
        check(GameMode::Endless, lines / 10 + 1, lines);
    }
}

/// Nobody should have to search for a piece, or for the place where it is going to land.
#[test]
fn pieces_stand_out_from_the_glass() {
    let check = |mode, level, size: (usize, usize)| {
        let mut game = quiet_game(mode);
        game.level = level;
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let screen = in_play(&duel, false);
        let whole = (size.0 as i32, 2 * size.1 as i32);
        let (x, y, scale) = if mode.is_match() {
            let room = pages::duel::Room::new(whole);
            (room.boards[0], room.y, room.block)
        } else {
            let room = pages::solo::Room::new(whole, mode);
            (room.x, room.y, room.block)
        };
        let mut frame = draw_at_rest(&screen, size);
        for (row, cells) in (0..)
            .map(|line| (y + scale * line + 1) / 2)
            .zip(Field::of_player(&game).rows)
        {
            for (column, cell) in (x..).step_by(scale as usize).zip(cells) {
                if cell != Cell::Empty {
                    continue;
                }
                let glass = rgb(frame.cell_at(column, row).unwrap().background);
                for piece in (0..KIND_COUNT).map(piece_color) {
                    let ghost = glass.mix(piece, GHOST_DENSITY);
                    let place = format!("{mode:?} {level} in {size:?}");
                    assert!(
                        piece.contrast(glass) > 3.0,
                        "{piece:?} on {glass:?}, {place}"
                    );
                    assert!(
                        ghost.contrast(glass) > 1.65,
                        "{piece:?} on {glass:?}, {place}"
                    );
                    assert!(
                        piece.contrast(ghost) > 1.65,
                        "{piece:?} on {glass:?}, {place}"
                    );
                }
            }
        }
    };
    for mode in GameMode::ALL {
        let levels = match mode {
            GameMode::Marathon => 15,
            GameMode::Endless => 20,
            GameMode::Challenge => duel::MOON_STEPS,
            _ => 1,
        };
        for level in 1..=levels {
            for size in SIZES {
                check(mode, level, size);
            }
        }
    }
}

/// Where there is water, the boards and what is on them can be seen once more.
#[test]
fn boards_are_mirrored_by_the_water() {
    const SIZE: (usize, usize) = (120, 40);
    const PIXELS: (i32, i32) = (120, 80);
    // What is below a board that begins there.
    let below = |screen: &Screen, (left, floor): (i32, i32), width: i32| {
        let mut frame = draw_at_rest(screen, SIZE);
        let places =
            (floor + 1..PIXELS.1).flat_map(|y| (2 * left..2 * (left + width)).map(move |x| (x, y)));
        let colors = places.map(|place| color_at(&mut frame, place));
        colors.collect::<Vec<_>>()
    };
    for mode in [
        GameMode::Marathon,
        GameMode::Sprint,
        GameMode::Ultra,
        GameMode::Endless,
        GameMode::Zen,
    ] {
        let room = pages::solo::Room::new(PIXELS, mode);
        let mut game = Game::new(mode, &Settings::default());
        let below = |game: &Game| below(&playing(game), (room.x, room.floor()), 10 * room.block);
        let empty = below(&game);
        for _ in 0..4 {
            game.press(Action::HardDrop, Duration::ZERO);
        }
        assert_ne!(below(&game), empty, "{mode:?}");
    }
    let room = pages::duel::Room::new(PIXELS);
    for mode in [GameMode::Challenge, GameMode::Versus] {
        let game = Game::new(mode, &Settings::default());
        let mut opponent = game.snapshot();
        let below = |opponent: &BoardSnapshot| {
            let floor = room.y + room.block * VISIBLE_HEIGHT as i32;
            let duel = duel(&game, opponent);
            let screen = Screen::Duel(&duel, IN_A_MATCH);
            below(&screen, (room.boards[1], floor), 10 * room.block)
        };
        let empty = below(&opponent);
        let last = opponent.board.len() - BOARD_WIDTH;
        opponent.board[last..].fill(1);
        assert_ne!(below(&opponent), empty, "{mode:?}");
    }
}

/// It would only distract, and slow terminals have enough to do.
#[test]
fn nothing_moves_around_a_player_who_does_nothing() {
    for mode in GameMode::ALL {
        let mut game = quiet_game(mode);
        game.update(Duration::from_secs(5));
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let screen = in_play(&duel, false);
        for size in SIZES {
            let mut style = Fancy::default();
            let mut draw = |now| {
                let mut frame = Frame::new(size);
                style.draw(&mut frame, &screen, now);
                let cells: Vec<_> = frame.rows().flatten().copied().collect();
                (cells, frame.lasts)
            };
            draw(Duration::ZERO);
            let (before, lasts) = draw(REST);
            assert_eq!(lasts, None, "{mode:?}");
            assert!(before == draw(2 * REST).0, "{mode:?} in {size:?}");
        }
    }
}

/// No matter how long clouds have been drifting before it. They would stay where they are.
#[test]
fn every_game_has_the_same_sky() {
    let modes = GameMode::ALL.into_iter().filter(|mode| match mode {
        // Something else goes on in the sky, and there are no clouds.
        GameMode::Endless | GameMode::Classic => false,
        _ => true,
    });
    for (mode, size) in modes.flat_map(|mode| SIZES.map(|size| (mode, size))) {
        let game = quiet_game(mode);
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let menu = Panel::new("").item((), "");
        let page = Screen::Main(home(mode), menu.at(()));
        let skies = [1, 100, 300].map(|seconds| {
            let mut style = Fancy::default();
            let start = Duration::from_secs(seconds);
            let screens = [
                (&page, Duration::ZERO),
                (&page, start),
                (&in_play(&duel, false), start),
                (&in_play(&duel, false), start + REST),
            ];
            for (screen, now) in screens {
                style.draw(&mut Frame::new(size), screen, now);
            }
            let ((landscape, ..), painting) = style.backdrop.unwrap().painted.unwrap();
            let sky = ((0, 0), (size.0 as i32, landscape.horizon));
            painting.picture.colors_in(sky).collect::<Vec<_>>()
        });
        for sky in &skies[1..] {
            let pairs = skies[0].iter().zip(sky);
            let changed = pairs.filter(|(early, late)| early != late).count();
            // The smoke of a cabin is not much. A cloud would be.
            assert!(changed < 50, "{changed} pixels in {mode:?} in {size:?}");
        }
    }
}

/// Whoever plays well would see lights go out again and again.
#[test]
fn a_landscape_does_not_give_way_to_news() {
    for mode in GameMode::ALL {
        let mut game = after(mode, great_action());
        let opponent = game.snapshot();
        let [with_news, without] = [1, 10].map(|seconds| {
            game.update(Duration::from_secs(seconds));
            let duel = duel(&game, &opponent);
            landscape(&in_play(&duel, false), (160, 100), None, None).words
        });
        assert_eq!(with_news, without, "{mode:?}");
    }
}

/// The colours of the main menu in the first row and in the last one, from the sun to the right.
fn edges(style: &mut Fancy, mode: GameMode, now: Duration) -> [Vec<Color>; 2] {
    let menu = Panel::new("").item((), "");
    let mut frame = Frame::new((100, 34));
    style.draw(&mut frame, &Screen::Main(home(mode), menu.at(())), now);
    let rows: Vec<_> = frame.rows().collect();
    [rows[0], rows[33]].map(|row| row[20..].iter().map(|cell| cell.background).collect())
}

/// The page that is there during a pause does not know anything about an opponent.
#[test]
fn a_match_against_a_bot_pauses_where_it_takes_place() {
    let game = quiet_game(GameMode::Challenge);
    let mut opponent = game.snapshot();
    opponent.lines = 7;
    let duel = duel(&game, &opponent);
    let menu = Panel::new("PAUSED").item((), "Resume");
    let pause = Screen::Solo(&game, SoloState::Paused(menu.at(())));
    for (width, height) in SIZES {
        let place = |screen| Landscape {
            words: Vec::new(),
            numbers: Vec::new(),
            ..landscape(screen, (width as i32, 2 * height as i32), None, None)
        };
        assert!(place(&pause) == place(&in_play(&duel, false)));
    }
}

#[test]
fn a_new_place_spreads_from_the_sun() {
    let mut style = Fancy::default();
    let mut sky = |mode, now| edges(&mut style, mode, now)[0].clone();
    let start = Duration::from_secs(5);
    sky(GameMode::Sprint, Duration::ZERO);
    let desert = sky(GameMode::Sprint, start);
    sky(GameMode::Ultra, start);
    let between = sky(GameMode::Ultra, start + Duration::from_millis(160));
    let sea = sky(GameMode::Ultra, start + REST);
    let border = (0..between.len()).find(|&x| between[x] != sea[x]).unwrap();
    assert!((1..between.len()).contains(&border), "{border}");
    assert_eq!(between[border..], desert[border..]);
}

#[test]
fn nothing_flickers_while_a_key_is_being_held() {
    let mut style = Fancy::default();
    let colors = (0..90).map(|press| {
        let mode = GameMode::ALL[press % GameMode::ALL.len()];
        let now = press as u32 * Duration::from_millis(33);
        edges(&mut style, mode, now).map(|row| row[row.len() - 1])
    });
    let colors: Vec<_> = colors.collect();
    let changes = [0, 1].map(|row| {
        let pairs = colors.windows(2);
        pairs.filter(|pair| pair[0][row] != pair[1][row]).count()
    });
    // Within three seconds. The lower edge changes with a wave and once more when it arrives there.
    assert!(
        (1..=6).contains(&changes[0]) && changes[1] <= 12,
        "{changes:?}"
    );
}

/// Not in the one that a key has brought just before, even if the wave of that is still on its way.
#[test]
fn a_game_starts_in_its_own_place() {
    let mut style = Fancy::default();
    let start = Duration::from_secs(5);
    let turns = [GameMode::Marathon, GameMode::Sprint, GameMode::Ultra];
    for (i, mode) in (0..).zip(turns) {
        edges(&mut style, mode, start + i * Duration::from_millis(120));
    }
    let game = quiet_game(GameMode::Ultra);
    let now = start + Duration::from_millis(360);
    style.draw(&mut Frame::new((100, 34)), &playing(&game), now);
    let backdrop = style.backdrop.unwrap();
    assert_eq!(backdrop.landscape.current.place, GameMode::Ultra);
}

/// The same goes for a page that takes its place from the one before.
#[test]
fn help_is_where_the_player_has_been() {
    let mut style = Fancy::default();
    let menu = Panel::new("").item((), "");
    let start = Duration::from_secs(5);
    edges(&mut style, GameMode::Marathon, Duration::ZERO);
    edges(&mut style, GameMode::Sprint, start);
    let now = start + Duration::from_millis(100);
    // This one has to wait for the wave of the last one.
    edges(&mut style, GameMode::Ultra, now);
    let help = Screen::Controls(menu.at(()), &[]);
    style.draw(&mut Frame::new((100, 34)), &help, now);
    let backdrop = style.backdrop.unwrap();
    assert_eq!(backdrop.landscape.current.place, GameMode::Ultra);
}

/// Then it looks as if it had always had that size.
#[test]
fn a_window_can_change_its_size_during_a_break() {
    let menu = Panel::new("").item((), "");
    for mode in [GameMode::Marathon, GameMode::Endless, GameMode::Challenge] {
        let mut game = quiet_game(mode);
        (game.level, game.lines) = (12, 115);
        let pause = Screen::Solo(&game, SoloState::Paused(menu.at(())));
        let page = Screen::Settings(mode, game.level, menu.at(()));
        let [resized, usual] = [SIZES[3], SIZES[1]].map(|size| {
            let mut style = Fancy::default();
            for (screen, size) in [(&pause, size), (&page, size), (&page, SIZES[1])] {
                style.draw(&mut Frame::new(size), screen, REST);
            }
            style.backdrop.unwrap().landscape.current
        });
        assert!(resized == usual, "{mode:?}");
        assert_eq!(usual.is_eclipsed, !mode.is_match(), "{mode:?}");
    }
}

/// It has been built during the game.
#[test]
fn a_rocket_starts_when_the_game_is_over() {
    let menu = Panel::new("").item((), "");
    let mut game = quiet_game(GameMode::Classic);
    game.score = 30_000;
    let (ending, menu) = (Ending::Lost, menu.at(()));
    let over = Screen::Solo(&game, SoloState::Over { ending, menu });
    let flies = |screen| {
        let mut style = Fancy::default();
        style.draw(&mut Frame::new((200, 60)), screen, REST);
        let landscape = style.backdrop.unwrap().landscape.current;
        landscape.winter.rocket.flight.is_some()
    };
    assert_eq!([&playing(&game), &over].map(flies), [false, true]);
}

/// They rest while the player is in another window, and then they go on from there.
#[test]
fn clouds_and_waves_do_not_jump() {
    let mut style = Fancy::default();
    let mut sky = |is_alone, now| {
        style.is_alone = is_alone;
        edges(&mut style, GameMode::Marathon, Duration::from_secs(now))
    };
    sky(false, 0);
    let before = sky(false, 60);
    sky(true, 60);
    assert!(sky(false, 90) == before);
    assert!(sky(false, 150) != before);
}
