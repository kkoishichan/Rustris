use std::time::Duration;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::*;
use crate::game::tests::clear_first_line;
use crate::game::{
    Action, BoardSnapshot, Game, GameMode, GarbageAttack, Phase, Queue, Setting, Settings,
};
use crate::storage::{RANKED_MODES, ScoreRecord};

/// Columns and rows of windows that make a difference to one of the styles, or that are just strange.
const SIZES: [(usize, usize); 8] = [
    (1, 1),
    (40, 23),
    (79, 24),
    (80, 24),
    (100, 34),
    (150, 46),
    (170, 50),
    (400, 9),
];

pub fn playing(game: &Game) -> Screen<'_> {
    let is_waiting = false;
    let keys = "";
    Screen::Solo(game, SoloState::Playing { is_waiting, keys })
}

pub const IN_A_MATCH: DuelState = DuelState::Playing { keys: "" };

/// A match that has just begun.
pub fn duel<'a>(game: &'a Game, opponent: &'a BoardSnapshot) -> Duel<'a> {
    Duel {
        game,
        opponent: Some(opponent),
        wins: [0, 0],
    }
}

/// A game some time after a line has been cleared, so that nothing is called out any more.
pub fn quiet_game(mode: GameMode) -> Game {
    let mut game = Game::new(mode, &Settings::default());
    let mut now = clear_first_line(&mut game);
    // Until the next piece is there, with its landing spot.
    while game.phase != Phase::Falling {
        now += Duration::from_millis(100);
        game.update(now);
    }
    game
}

/// Shows every kind of screen for all modes, with everything that can happen to be there. In Marathon,
/// the level goes up to `max_level`.
pub fn show_all(max_level: u32, mut show: impl FnMut(&Screen)) {
    let records: Vec<ScoreRecord> = (1..=10)
        .map(|place| ScoreRecord {
            score: 1_200_000 / place,
            lines: 300 / place,
            level: 30 / place,
            time: Some(u64::from(place) * 33_000),
            date: String::new(),
        })
        .collect();
    let menu = Panel::toned("GAME OVER", Tone::Alert)
        .highlight("NEW RECORD! #3")
        .muted("Unranked settings")
        .alert("Could not save it")
        .item(0, "Retry")
        .beside(1, "Menu")
        .choice(2, "BGM", Value::switch(true))
        .menu_keys("R Retry   Esc Menu");
    let settings = Settings::default();
    for mode in GameMode::ALL {
        let levels = match mode {
            GameMode::Marathon => 1..=max_level,
            _ => 1..=1,
        };
        let start = Panel::new("MAIN MENU")
            .item(0, text::mode(mode))
            .item(1, "Records")
            .beside(2, "Settings");
        let mut page = Panel::new("SETTINGS").hint(["Rules are fixed", "during a game"]);
        for (id, &setting) in Setting::for_mode(mode).iter().enumerate() {
            let (name, value) = text::setting(setting, &settings);
            page = page.choice(id, name, value);
        }
        for level in levels.clone() {
            for cursor in 0..=2 {
                let about = MainMenu {
                    mode,
                    level,
                    objective: "Clear 150 lines",
                    best: "Best 312,480",
                    alert: "Could not save",
                };
                show(&Screen::Main(about, start.at(cursor)));
            }
            show(&Screen::Settings(mode, level, page.at(1)));
        }
        let mut game = quiet_game(mode);
        if mode == GameMode::Versus {
            game.receive_attack(GarbageAttack {
                lines: 3,
                hole_column: 4,
            });
            let opponent = game.snapshot();
            let new = Duel {
                game: &game,
                opponent: None,
                wins: [0, 12],
            };
            for count in [None, Some(3), Some(10)] {
                show(&Screen::Duel(&new, DuelState::Countdown(count)));
            }
            let duel = duel(&game, &opponent);
            show(&Screen::Duel(&duel, IN_A_MATCH));
            show(&Screen::Duel(&duel, DuelState::Menu(menu.at(2))));
            for won in [true, false] {
                let menu = menu.at(1);
                show(&Screen::Duel(&duel, DuelState::Over { won, menu }));
            }
        } else {
            for level in levels {
                (game.level, game.lines) = (level, 10 * level - 9);
                show(&playing(&game));
                let state = SoloState::Playing {
                    is_waiting: true,
                    keys: "Esc Pause",
                };
                show(&Screen::Solo(&game, state));
                show(&Screen::Solo(&game, SoloState::Paused(menu.at(0))));
                for rank in [None, Some(0), Some(9)] {
                    let menu = menu.at(0);
                    show(&Screen::Solo(&game, SoloState::Over { rank, menu }));
                }
            }
        }
    }
    for mode in RANKED_MODES {
        for count in [0, 1, records.len()] {
            show(&Screen::Records(mode, &records[..count]));
        }
    }
    let versus = Panel::new("VERSUS")
        .item(0, "Host")
        .beside(1, "Join")
        .text("Go to a host")
        .item(2, "Back");
    for cursor in 0..=2 {
        show(&Screen::Versus(versus.at(cursor)));
    }
    let join = Panel::new("JOIN GAME")
        .input(0, "IP of the host", "192.168.100.200", 15)
        .input(1, "Port", "21711", 5)
        .alert("Invalid IP")
        .pair("Port", "21711")
        .item(2, "Confirm");
    for cursor in 0..=2 {
        show(&Screen::Panel(join.at(cursor)));
    }
    for error in ["", "Connection lost"] {
        let (ip, port) = ("192.168.100.200", 21711);
        show(&Screen::Lobby(Lobby { ip, port, error }));
    }
    show(&Screen::Controls(
        &[("← →", "Move"), ("Space", "Drop")],
        "Rustris",
    ));
}

/// Draws a screen in every style and in windows of all sizes. Returns the frames.
fn draw_all(screen: &Screen) -> Vec<Frame> {
    let mut frames = Vec::new();
    for style in [Style::Classic, Style::Fancy] {
        let mut painter = Painter::new(style);
        for size in SIZES {
            let mut frame = Frame::new(size);
            painter.draw(&mut frame, screen, Duration::ZERO);
            frames.push(frame);
        }
    }
    frames
}

#[test]
fn every_screen_can_be_drawn_in_every_window() {
    show_all(1, |screen| {
        // The wheel of the mouse must not move a piece, but it is fine in menus.
        let is_playing = matches!(
            screen,
            Screen::Solo(_, SoloState::Playing { .. }) | Screen::Duel(_, DuelState::Playing { .. })
        );
        for frame in draw_all(screen) {
            assert_eq!(frame.captures_mouse, is_playing);
            // The window can get too small as long as the frame is shown.
            assert!(frame.min_size.0 >= 30 && frame.min_size.1 == classic::MIN_SIZE.1);
            // Terminals do not agree about how wide emoji and many other characters are.
            for cell in frame.rows().flatten() {
                let is_known = matches!(cell.symbol, ' '..='~' | '←'..='↓' | '─'..='▟');
                assert!(is_known, "{:?}", cell.symbol);
            }
        }
    });
}

#[test]
fn small_windows_do_without_a_landscape() {
    let game = quiet_game(GameMode::Marathon);
    let draw = |style, size| {
        let mut frame = Frame::new(size);
        Painter::new(style).draw(&mut frame, &playing(&game), Duration::ZERO);
        let cells: Vec<_> = frame.rows().flatten().copied().collect();
        (cells, frame.min_size)
    };
    let (width, height) = fancy::MIN_SIZE;
    for (size, is_same) in [
        ((width - 1, height), true),
        ((width, height - 1), true),
        ((width, height), false),
    ] {
        let [classic, fancy] = [Style::Classic, Style::Fancy].map(|style| draw(style, size));
        assert_eq!(classic == fancy, is_same, "{size:?}");
    }
}

#[test]
fn every_state_of_a_game_can_be_drawn() {
    const ACTIONS: [Action; 5] = [
        Action::Left,
        Action::Right,
        Action::HardDrop,
        Action::RotateCw,
        Action::Hold,
    ];
    let mut rng = StdRng::seed_from_u64(20);
    let mut painters = [Style::Classic, Style::Fancy].map(Painter::new);
    let mut turn = 0;
    for mode in GameMode::ALL {
        for next_count in [0, 6] {
            let settings = Settings {
                next_count,
                level_cap: None,
                ..Settings::default()
            };
            let mut game = Game::seeded(mode, &settings, rng.r#gen());
            let mut now = Duration::ZERO;
            // Until the game is over. One of the modes would go on forever.
            while game.next_deadline().is_some() && now < Duration::from_secs(30) {
                let action = ACTIONS[rng.gen_range(0..ACTIONS.len())];
                game.press(action, now);
                game.release(action, now);
                now += Duration::from_millis(50);
                game.update(now);
                if mode == GameMode::Versus && rng.gen_bool(0.05) {
                    game.receive_attack(GarbageAttack {
                        lines: 3,
                        hole_column: 4,
                    });
                }
                let opponent = game.snapshot();
                let duel = duel(&game, &opponent);
                let screen = match mode {
                    GameMode::Versus => Screen::Duel(&duel, IN_A_MATCH),
                    _ => playing(&game),
                };
                // The window gets another size from time to time.
                let size = SIZES[turn / 20 % SIZES.len()];
                turn += 1;
                for painter in &mut painters {
                    painter.draw(&mut Frame::new(size), &screen, now);
                }
            }
        }
    }
}

#[test]
fn a_strange_opponent_cannot_break_the_screen() {
    let game = Game::new(GameMode::Versus, &Settings::default());
    let queue = Queue {
        next: vec![usize::MAX; 99],
        hold: Some(7),
        hold_used: false,
    };
    let mut opponent = BoardSnapshot {
        board: vec![255; 7],
        current_cells: vec![(i32::MIN, i32::MAX), (-1, 3), (25, 4), (3, 12)],
        current_kind: usize::MAX,
        score: u32::MAX,
        lines: u32::MAX,
        pending_garbage: u32::MAX,
        queue,
    };
    let draw = |opponent: &BoardSnapshot| {
        let duel = Duel {
            wins: [u32::MAX, 0],
            ..duel(&game, opponent)
        };
        draw_all(&Screen::Duel(&duel, IN_A_MATCH));
        draw_all(&Screen::Duel(&duel, DuelState::Countdown(Some(255))));
    };
    draw(&opponent);
    // These have room to fall.
    for row in [i32::MIN, 0, i32::MAX] {
        opponent.current_cells = vec![(row, 4)];
        draw(&opponent);
    }
}
