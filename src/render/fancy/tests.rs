use crossterm::style::Color;

use super::color::Rgb;
use super::*;
use crate::game::tests::clear_first_line;
use crate::game::{Game, Settings};
use crate::render::tests::{IN_A_MATCH, duel, playing, quiet_game, show_all};
use crate::render::{MainMenu, Panel};

/// A window at every size of letters.
const SIZES: [(usize, usize); 3] = [(80, 24), (100, 34), (160, 50)];
/// Long enough for everything to come to rest.
const REST: Duration = Duration::from_secs(9);

/// What a screen looks like when it has been there for some time.
pub fn draw_at_rest(screen: &Screen, size: (usize, usize)) -> Frame {
    let mut style = Fancy::default();
    let mut frame = Frame::new(size);
    for now in [Duration::ZERO, REST] {
        frame.clear(size);
        style.draw(&mut frame, screen, now);
    }
    frame
}

fn rgb(color: Color) -> Rgb {
    match color {
        Color::Rgb { r, g, b } => Rgb([r, g, b]),
        _ => panic!("{color:?} depends on the terminal"),
    }
}

#[test]
fn all_text_stands_out_from_what_is_behind_it() {
    // At every hour of the night, and once more in large letters.
    for (max_level, size) in [(15, (80, 24)), (15, (100, 50)), (1, (160, 50))] {
        show_all(max_level, |screen| {
            for cell in draw_at_rest(screen, size).rows().flatten() {
                if matches!(cell.symbol, '!'..='~' | '←'..='↓') {
                    let contrast = rgb(cell.color).contrast(rgb(cell.background));
                    assert!(contrast >= 3.0, "{:?} in {size:?}: {contrast}", cell.symbol);
                }
            }
        });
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

/// The colours of the sky above the main menu, from the middle to the right.
fn sky(style: &mut Fancy, mode: GameMode, now: Duration) -> Vec<Color> {
    let about = MainMenu {
        mode,
        level: 1,
        objective: "",
        best: "",
        alert: "",
    };
    let menu = Panel::new("").item((), "");
    let mut frame = Frame::new((100, 34));
    style.draw(&mut frame, &Screen::Main(about, menu.at(())), now);
    let row = frame.rows().next().unwrap();
    row[50..].iter().map(|cell| cell.background).collect()
}

#[test]
fn a_new_place_spreads_from_the_sun() {
    let mut style = Fancy::default();
    let mut sky = |mode, now| sky(&mut style, mode, now);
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
        sky(&mut style, mode, press as u32 * Duration::from_millis(33))[0]
    });
    let colors: Vec<Color> = colors.collect();
    let changes = colors.windows(2).filter(|pair| pair[0] != pair[1]).count();
    // Within three seconds.
    assert!((1..=6).contains(&changes), "{changes}");
}

/// New points are counted one by one, but that must not go on when the clock stands still.
#[test]
fn a_game_that_ends_right_after_a_line_shows_its_score() {
    let mut game = Game::new(GameMode::Ultra, &Settings::default());
    clear_first_line(&mut game);
    let score = format!("{} points", text::grouped(game.score));
    let shows_score = |state| {
        let frame = draw_at_rest(&Screen::Solo(&game, state), (100, 34));
        frame.text().iter().any(|row| row.contains(&score))
    };
    let menu = Panel::new("").item((), "Menu");
    let menu = menu.at(());
    let playing = |is_waiting| SoloState::Playing {
        is_waiting,
        keys: "",
    };
    assert!(!shows_score(playing(false)));
    assert!(shows_score(playing(true)));
    assert!(shows_score(SoloState::Paused(menu)));
    assert!(shows_score(SoloState::Over { rank: None, menu }));
}
