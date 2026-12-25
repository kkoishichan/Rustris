use std::collections::HashSet;

use crossterm::style::Color;

use super::color::Rgb;
use super::look::{GHOST_DENSITY, piece_color};
use super::*;
use crate::game::tests::after;
use crate::game::{
    Action, BOARD_WIDTH, BoardSnapshot, ClearAction, Game, KIND_COUNT, Settings, Spin,
    VISIBLE_HEIGHT,
};
use crate::render::board::{Cell, Field};
use crate::render::letters::{Font, quarters};
use crate::render::pages::tests::{Area, Sketch, Thing};
use crate::render::surface::Ink;
use crate::render::tests::{IN_A_MATCH, duel, playing, quiet_game, resting, show_all};
use crate::render::{MainMenu, Panel};

/// A window for every size of blocks and letters.
const SIZES: [(usize, usize); 4] = [(80, 24), (120, 40), (160, 50), (200, 60)];
/// Long enough for everything to come to rest.
const REST: Duration = Duration::from_secs(9);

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
#[test]
fn everything_can_be_read_at_every_hour() {
    let check = |size: (usize, usize), levels: &[u32]| {
        let mut flaws = Vec::new();
        show_all(levels, |screen| {
            let mut frame = draw_at_rest(screen, size);
            for (thing, area) in Sketch::of(screen, size).things {
                let Thing::Text(text, font, ink) = thing else {
                    continue;
                };
                let contrasts = contrasts_of(&mut frame, &text, font, &area);
                let mean = contrasts.iter().sum::<f32>() / contrasts.len() as f32;
                let least = match ink {
                    Ink::Normal | Ink::Accent => 3.0,
                    Ink::Muted | Ink::Quiet | Ink::Alert => 2.4,
                };
                let lowest = contrasts.iter().copied().fold(f32::MAX, f32::min);
                if mean <= least || lowest <= 2.2 {
                    flaws.push(format!(
                        "{text}: {mean:.2}, at worst {lowest:.2} in {size:?}"
                    ));
                }
            }
        });
        flaws
    };
    let hours: Vec<u32> = (1..=15).collect();
    // What is in front of the sun depends on the window.
    let sizes = SIZES.into_iter().chain([(84, 63), (125, 31), (125, 63)]);
    let flaws = std::thread::scope(|scope| {
        let checks = sizes.map(|size| {
            // The colours do not, so the first and the last hour will do for others.
            let levels = if size == SIZES[0] {
                &hours[..]
            } else {
                &[1, 15]
            };
            scope.spawn(move || check(size, levels))
        });
        let checks: Vec<_> = checks.collect();
        let flaws = checks.into_iter().flat_map(|check| check.join().unwrap());
        flaws.collect::<Vec<String>>()
    });
    assert!(flaws.is_empty(), "{}", flaws.join("\n"));
}

/// Not even the sun gets in the way of what is called out.
#[test]
fn news_can_be_read_in_front_of_the_sun() {
    let action = ClearAction {
        lines: 2,
        spin: Spin::Full,
        back_to_back: true,
        combo: 3,
        all_clear: false,
        points: 1200,
        sent: 0,
    };
    let check = |mode, level, lines| {
        let mut game = after(mode, action.clone());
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
}

/// Nobody should have to search for a piece, or for the place where it is going to land.
#[test]
fn pieces_stand_out_from_the_glass() {
    let check = |mode, level, size: (usize, usize)| {
        let mut game = quiet_game(mode);
        game.level = level;
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let screen = match mode {
            GameMode::Versus => Screen::Duel(&duel, IN_A_MATCH),
            _ => playing(&game),
        };
        let whole = (size.0 as i32, 2 * size.1 as i32);
        let (x, y, scale) = if mode == GameMode::Versus {
            let room = pages::duel::Room::new(whole);
            (room.boards[0], room.y, room.block)
        } else {
            let room = pages::solo::Room::new(whole);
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
        let levels = if mode == GameMode::Marathon { 15 } else { 1 };
        for level in 1..=levels {
            for size in SIZES {
                check(mode, level, size);
            }
        }
    }
}

/// It would only distract, and slow terminals have enough to do.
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
    let room = pages::solo::Room::new(PIXELS);
    for mode in [
        GameMode::Marathon,
        GameMode::Sprint,
        GameMode::Ultra,
        GameMode::Endless,
        GameMode::Zen,
    ] {
        let mut game = Game::new(mode, &Settings::default());
        let below = |game: &Game| below(&playing(game), (room.x, room.floor()), 10 * room.block);
        let empty = below(&game);
        for _ in 0..4 {
            game.press(Action::HardDrop, Duration::ZERO);
        }
        let has_water = !matches!(mode, GameMode::Sprint | GameMode::Endless);
        assert_eq!(below(&game) != empty, has_water, "{mode:?}");
    }
    let game = Game::new(GameMode::Versus, &Settings::default());
    let mut opponent = game.snapshot();
    let room = pages::duel::Room::new(PIXELS);
    let below = |opponent: &BoardSnapshot| {
        let floor = room.y + room.block * VISIBLE_HEIGHT as i32;
        let duel = duel(&game, opponent);
        let screen = Screen::Duel(&duel, IN_A_MATCH);
        below(&screen, (room.boards[1], floor), 10 * room.block)
    };
    let empty = below(&opponent);
    let last = opponent.board.len() - BOARD_WIDTH;
    opponent.board[last..].fill(1);
    assert_ne!(below(&opponent), empty);
}

#[test]
fn nothing_moves_around_a_player_who_does_nothing() {
    for mode in GameMode::ALL {
        let mut game = quiet_game(mode);
        game.update(Duration::from_secs(5));
        let opponent = game.snapshot();
        let duel = duel(&game, &opponent);
        let screen = match mode {
            GameMode::Versus => Screen::Duel(&duel, IN_A_MATCH),
            _ => playing(&game),
        };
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

/// The colours of the main menu in the first row and in the last one, from the sun to the right.
fn edges(style: &mut Fancy, mode: GameMode, now: Duration) -> [Vec<Color>; 2] {
    let about = MainMenu {
        mode: resting(mode),
        level: 1,
        objective: "",
        best: "",
        alert: "",
    };
    let menu = Panel::new("").item((), "");
    let mut frame = Frame::new((100, 34));
    style.draw(&mut frame, &Screen::Main(about, menu.at(())), now);
    let rows: Vec<_> = frame.rows().collect();
    [rows[0], rows[33]].map(|row| row[20..].iter().map(|cell| cell.background).collect())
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
        let mode = [GameMode::Sprint, GameMode::Ultra][press % 2];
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
