use std::time::Duration;

use crossterm::style::Color;

use super::palette::{ALERT, MUTED, PANE, TEXT, piece_color};
use super::*;
use crate::game::{
    Action, BUFFER_HEIGHT, BoardSnapshot, Game, GameMode, GarbageAttack, Queue, Settings,
};
use crate::render::board::Field;
use crate::render::pages::solo::Room;
use crate::render::tests::{duel, playing, show_all};
use crate::render::{Duel, DuelState, Ending, MainMenu, ModeSlide, Panel, SoloState, Tone};

fn drawn(screen: &Screen, size: (usize, usize)) -> Frame {
    let mut frame = Frame::new(size);
    Plain::default().draw(&mut frame, screen);
    frame
}

/// The colours of everything that looks like this.
fn colors_of(frame: &Frame, symbol: char) -> Vec<Color> {
    let cells = frame.rows().flatten().filter(|cell| cell.symbol == symbol);
    let mut colors: Vec<Color> = Vec::new();
    for cell in cells {
        if !colors.contains(&cell.color) {
            colors.push(cell.color);
        }
    }
    colors
}

#[rustfmt::skip]
const MATCH: &str = "
                 You                  2 : 1              Opponent
                                                   ██
  Hold  ▕                    ▏ Next          Next ▕██                  ▏  Hold
        ▕        ██          ▏                    ▕                  ██▏
 ██     ▕      ██████        ▏ ▄▄▄▄▄▄▄▄        ██ ▕                    ▏▄▄▄▄▄▄▄▄
 ██████ ▕                    ▏ ▀▀▀▀▀▀▀▀    ██████ ▕                    ▏▀▀▀▀▀▀▀▀
        ▕                    ▏                    ▕                    ▏
        ▕                    ▏ ████      ▄▄▄▄▄▄▄▄ ▕                    ▏
        ▕                    ▏ ████      ▀▀▀▀▀▀▀▀ ▕                    ▏
        ▕                    ▏                    ▕                    ▏
        ▕                    ▏   ██        ██     ▕                    ▏
        ▕                    ▏ ██████      ██████ ▕                    ▏
        ▕                    ▏                    ▕                    ▏
        ▕                    ▏   ████             ▕                    ▏
        ▕                    ▏ ████               ▕                    ▏
        ▕                    ▏                    ▕                    ▏
        ▕                    ▏                    ▕                    ▏
        ▕                    ▏                    ▕                    ▏
        ▕                    ▏                    ▕▒▒                  ▏
        ▕                    ▏▇                   ▕▒▒                  ▏
 Lines  ▕        ▒▒          ▏▇                   ▕                  ▒▒▏ Lines
   5    ▕      ▒▒▒▒▒▒        ▏▇                  ▇▕████  ██████████████▏   17
         ▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔                      ▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔
";

/// One screen in full: whatever moves or disappears by accident shows up here.
#[test]
fn a_match_looks_like_this() {
    let mut game = Game::new(GameMode::Versus, &Settings::default());
    game.update(Duration::from_secs(1));
    (game.current.kind, game.current.row) = (2, BUFFER_HEIGHT as i32 + 2);
    game.next_queue = (0..6).collect();
    game.hold = Some(6);
    (game.score, game.lines) = (1234, 5);
    game.receive_attack(GarbageAttack {
        lines: 3,
        hole_column: 0,
    });
    let opponent = BoardSnapshot {
        board: [vec![0; 190], vec![8, 8, 0, 8, 1, 2, 3, 4, 5, 6]].concat(),
        current_cells: vec![(0, 0), (-1, 0), (1, 9)],
        current_kind: 0,
        lines: 17,
        pending_garbage: 1,
        queue: Queue {
            next: vec![5, 0, 6],
            hold: Some(0),
            hold_used: true,
        },
    };
    let duel = Duel {
        game: &game,
        opponent: Some(&opponent),
        wins: Some([2, 1]),
    };
    let is_waiting = false;
    let screen = Screen::Duel(&duel, DuelState::Playing { is_waiting });
    let expected: Vec<_> = MATCH.strip_prefix('\n').unwrap().lines().collect();
    let shown = drawn(&screen, (80, 24)).text();
    // Below the boards, there is nothing.
    assert_eq!(shown[..expected.len()], expected);
    assert!(shown[expected.len()..].iter().all(String::is_empty));
}

/// Even the smallest board has room for letters of our own, but not for the count as well.
#[test]
fn a_question_on_a_board_is_large() {
    let game = Game::new(GameMode::Versus, &Settings::default());
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    let [shown, without_count] = [Some(3), None].map(|count| {
        let is_leaving = true;
        let state = DuelState::Countdown { count, is_leaving };
        drawn(&Screen::Duel(&duel, state), (34, 23)).text()
    });
    assert!(!shown.concat().contains("LEAVE?"), "{shown:?}");
    assert_eq!(shown, without_count);
}

/// Themes can have any background, and it has to stay in sight.
#[test]
fn only_the_cursor_has_a_background() {
    let mut game = Game::new(GameMode::Marathon, &Settings::default());
    let backgrounds = |frame: &Frame| {
        let cells = frame.rows().flatten();
        cells.filter(|cell| cell.background != Color::Reset).count()
    };
    game.update(Duration::from_secs(1));
    assert_eq!(backgrounds(&drawn(&playing(&game), (80, 24))), 0);
    let menu = Panel::new("PAUSED").item(0, "Resume").item(1, "Menu");
    let frame = drawn(
        &Screen::Solo(&game, SoloState::Paused(menu.at(1))),
        (80, 24),
    );
    let cells = frame.rows().flatten();
    let marked = cells.filter(|cell| cell.background == PANE).count();
    assert!(marked > "Menu".len());
    assert_eq!(backgrounds(&frame), marked);
}

/// Backgrounds are dark, and so is the text of a light theme.
#[test]
fn text_in_front_of_a_background_does_not_depend_on_the_theme() {
    show_all(&[1], |screen| {
        for size in [(80, 24), (125, 63)] {
            let frame = drawn(screen, size);
            let written = frame.rows().flatten().filter(|cell| cell.symbol != ' ');
            let mut in_front = written.filter(|cell| cell.background != Color::Reset);
            assert!(in_front.all(|cell| cell.color != TEXT), "in {size:?}");
        }
    });
}

/// Whoever presses → sees the next mode come from the right while the last one leaves on the left.
#[test]
fn modes_slide_against_the_key() {
    let menu = Panel::new("").item((), "Play");
    let draw = |arrival| {
        let slide = ModeSlide {
            mode: GameMode::Sprint,
            arrival,
        };
        let about = MainMenu {
            mode: slide,
            level: 1,
            objective: "",
            best: "",
            alert: "",
        };
        let frame = drawn(&Screen::Main(about, menu.at(())), (34, 23));
        let row = frame.rows().nth(9).unwrap();
        let row: String = row.iter().map(|cell| cell.symbol).collect();
        (row, frame.lasts)
    };
    let soon = Some(Duration::from_millis(30));
    for (is_next, age, row) in [
        (true, 0, "           ◄ hon    S ►           "),
        (true, 30, "           ◄    Sprin ►           "),
        (true, 60, "           ◄   Sprint ►           "),
        // The one that was here before comes from the other side.
        (false, 0, "           ◄ nt   Ult ►           "),
        (false, 30, "           ◄ print    ►           "),
    ] {
        let frame = draw(Some((is_next, Duration::from_millis(age))));
        assert_eq!(frame, (row.into(), soon), "{is_next} {age}");
    }
    // Then nothing moves any more.
    let at_rest = ("           ◄  Sprint  ►           ".into(), None);
    assert_eq!(draw(Some((true, Duration::from_millis(120)))), at_rest);
    assert_eq!(draw(None), at_rest);
}

/// A player who looks at nothing else should notice both.
#[test]
fn walls_tell_danger_and_stones_defeat() {
    let mut game = Game::new(GameMode::Marathon, &Settings::default());
    let walls = |game: &Game, wall| colors_of(&drawn(&playing(game), (80, 24)), wall);
    assert_eq!(walls(&game, '▏'), [MUTED]);
    let mut now = Duration::ZERO;
    while !Field::of_player(&game).is_in_danger() {
        now += Duration::from_millis(50);
        game.update(now);
        game.press(Action::HardDrop, now);
    }
    assert_eq!(walls(&game, '▌'), [ALERT]);
    let page = Panel::toned("GAME OVER", Tone::Alert).item((), "Menu");
    let over = SoloState::Over {
        ending: Ending::Lost,
        menu: page.at(()),
    };
    let frame = drawn(&Screen::Solo(&game, over), (80, 24));
    let blocks = colors_of(&frame, '█');
    let pieces: Vec<Color> = (0..7).map(piece_color).collect();
    assert!(!blocks.is_empty() && blocks.iter().all(|color| !pieces.contains(color)));
}

#[test]
fn the_way_to_the_goal_is_marked_on_the_floor() {
    let mut game = Game::new(GameMode::Marathon, &Settings::default());
    for (lines, expected) in [(0, 0), (75, 10), (149, 20)] {
        game.lines = lines;
        let frame = drawn(&playing(&game), (80, 24));
        // Flat pieces beside the board can have such edges as well.
        let floor = Room::new((80, 48), GameMode::Marathon).floor() / 2;
        let floor = frame.rows().nth(floor as usize).unwrap();
        let done = floor.iter().filter(|cell| cell.symbol == '▀');
        assert_eq!(done.count(), expected, "{lines}");
    }
}
