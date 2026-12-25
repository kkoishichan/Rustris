use crossterm::style::Color;

use super::color::Rgb;
use super::*;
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
    for (max_level, size) in [(15, (80, 24)), (1, (160, 50))] {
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

#[test]
fn a_new_place_spreads_from_the_sun() {
    let size = (100, 34);
    let menu = Panel::new("").item(0, "Marathon").item(1, "Records");
    let mut style = Fancy::default();
    // The colour of the sky at the upper edge, from the middle to the right.
    let mut sky = |mode, now| {
        let about = MainMenu {
            mode,
            level: 1,
            objective: "",
            best: "",
            alert: "",
        };
        let mut frame = Frame::new(size);
        style.draw(&mut frame, &Screen::Main(about, menu.at(0)), now);
        let row = frame.rows().next().unwrap();
        row[size.0 / 2..]
            .iter()
            .map(|cell| cell.background)
            .collect::<Vec<_>>()
    };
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
