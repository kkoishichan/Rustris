use std::time::Duration;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::*;
use crate::game::tests::clear_first_line;
use crate::game::{
    Action, BoardSnapshot, Game, GameMode, GarbageAttack, Phase, Queue, Setting, Settings,
};
use crate::storage::{RANKED_MODES, SUMMARIES, ScoreRecord, Statistics};

/// Columns and rows of windows that make a difference to one of the styles, or that are just strange.
const SIZES: [(usize, usize); 9] = [
    (1, 1),
    (40, 23),
    (79, 24),
    (80, 24),
    (100, 34),
    (120, 40),
    (150, 46),
    (170, 50),
    (400, 9),
];

pub fn playing(game: &Game) -> Screen<'_> {
    let is_waiting = false;
    Screen::Solo(game, SoloState::Playing { is_waiting })
}

/// A mode that has been there for some time.
pub const fn resting(mode: GameMode) -> ModeSlide {
    ModeSlide {
        mode,
        arrival: None,
    }
}

pub const IN_A_MATCH: DuelState = DuelState::Playing { is_waiting: false };

pub const fn counting(count: Option<u8>) -> DuelState<'static> {
    let is_leaving = false;
    DuelState::Countdown { count, is_leaving }
}

/// A match that has just begun. Only people play more than one of them.
pub fn duel<'a>(game: &'a Game, opponent: &'a BoardSnapshot) -> Duel<'a> {
    Duel {
        game,
        opponent: Some(opponent),
        wins: (game.mode == GameMode::Versus).then_some([0, 0]),
    }
}

/// What there is to see of somebody who plays, with or without an opponent.
pub fn in_play<'a>(duel: &'a Duel, is_waiting: bool) -> Screen<'a> {
    if duel.game.mode.is_match() {
        Screen::Duel(duel, DuelState::Playing { is_waiting })
    } else {
        Screen::Solo(duel.game, SoloState::Playing { is_waiting })
    }
}

/// The same after that.
pub fn after_play<'a>(duel: &'a Duel, ending: Ending, menu: Menu<'a>) -> Screen<'a> {
    if duel.game.mode.is_match() {
        let won = (ending == Ending::Lost).then_some(false);
        Screen::Duel(duel, DuelState::Over { won, menu })
    } else {
        Screen::Solo(duel.game, SoloState::Over { ending, menu })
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

/// Somebody who has played a lot in every mode.
pub fn statistics() -> Statistics {
    let results = [120_480, 98_200, 251_060].repeat(10);
    let summary = format!(
        r#"{{"games": 1234, "wins": 567, "time": 356400000, "lines": 123456, "results": {results:?},
        "tally": {{"pieces": [45678,45678,45678,45678,45678,45678,45678], "clears": [34567,12345,2345,9876],
        "mini_t_spins": [12,345,6], "t_spins": [56,1234,789,124], "all_clears": 123, "back_to_backs": 4567,
        "longest_back_to_back": 23, "longest_combo": 18, "sent": 98765}}}}"#
    );
    let modes =
        GameMode::ALL.map(|mode| format!(r#""{}": {summary}"#, text::mode(mode).to_lowercase()));
    let all = format!(
        r#"{{"since": "2026-12-24T12:00:00Z", "modes": {{{}}}}}"#,
        modes.join(",")
    );
    serde_json::from_str(&all).unwrap()
}

/// The most parts that the page about the statistics can have.
const PARTS: [usize; 4] = [0, 1, 2, 3];

/// That page, with the cursor on any of them.
pub fn statistics_page() -> Panel<usize> {
    let page = PARTS.into_iter();
    page.fold(Panel::new("STATS"), |page, part| page.item(part, ""))
}

/// Like the settings of a mode or the finer points of the rules, with everything that there can be to
/// say about an item.
fn settings_page(mode: GameMode, is_advanced: bool) -> Panel<usize> {
    let add = |mut page: Panel<usize>, settings: &[Setting]| {
        for &setting in settings {
            let (name, value) = text::setting(setting, &Settings::default());
            page = page.choice(1, name, value, true);
        }
        page.blank()
    };
    let add_look = |page: Panel<usize>| {
        page.choice(0, "Style", Value::OneOf(&["Terminal", "Fancy"], 0), false)
            .choice(1, "Music", Value::switch(false), false)
            .choice(1, "Effects", Value::switch(true), false)
            .blank()
    };
    let page = Panel::new(if is_advanced { "ADVANCED" } else { "SETTINGS" });
    let page = match mode {
        _ if is_advanced => {
            let [first, second] = [&Setting::RULES[..3], &Setting::RULES[3..]];
            add(add(add(page, first), second), Setting::HANDLING)
        }
        GameMode::Versus => {
            let page = page.hint(["All matches use", "the default rules"]);
            add(add_look(page.blank()), Setting::HANDLING)
        }
        _ => {
            let groups = Setting::for_mode(mode).into_iter();
            let groups = groups.filter(|group| !group.is_empty());
            let state = Value::OneOf(&["", "Edited"], 1);
            let page = groups.fold(add_look(page), add);
            match mode {
                GameMode::Classic => page,
                _ => page.choice(1, "Advanced", state, true),
            }
        }
    };
    page.item(1, "Reset")
        .item(2, "Back")
        .blank()
        .hint(["Hold ← → this long", "to slide a piece"])
        .muted("Default 1000ms")
}

/// Shows every kind of screen for all modes, with the longest texts that there are. Marathon looks
/// different at every one of these levels.
pub fn show_all(levels: &[u32], mut show: impl FnMut(&Screen)) {
    let records: Vec<ScoreRecord> = (1..=10)
        .map(|place| ScoreRecord {
            score: 1_200_000 / place,
            lines: 300 / place,
            level: 30 / place,
            time: Some(u64::from(place) * 33_000),
            date: String::new(),
        })
        .collect();
    let pause = Panel::new("PAUSED")
        .item(0, "Resume")
        .item(1, "Settings")
        .item(2, "Help")
        .item(3, "Retry")
        .item_or_question(4, "End game", Some(4));
    let results = [("GAME OVER", Tone::Alert), ("NEW RECORD!", Tone::Highlight)];
    let results = results.map(|(title, tone)| {
        Panel::toned(title, tone)
            .text("10th place")
            .muted("Was 1,312,480")
            .alert("Could not save it")
            .blank()
            .item(0, "Retry")
            .item(1, "Menu")
    });
    let options = Panel::new("OPTIONS")
        .muted("Game goes on")
        .blank()
        .item(0, "Resume")
        .item_or_question(1, "Forfeit", Some(1))
        .blank()
        .choice(2, "Music", Value::switch(true), false)
        .choice(3, "Effects", Value::switch(false), false);
    let verdicts = [("YOU LOSE", Tone::Alert), ("YOU WIN!", Tone::Highlight)];
    let verdicts = verdicts.map(|(title, tone)| {
        Panel::toned(title, tone)
            .status("Opponent ready!", Tone::Highlight)
            .blank()
            .item(0, "Rematch")
            .item(1, "Menu")
    });
    for mode in GameMode::ALL {
        let levels = match mode {
            GameMode::Marathon => levels,
            _ => &[1],
        };
        let start = Panel::new("MAIN MENU")
            .item(0, text::mode(mode))
            .item(1, "Records")
            .item(2, "Stats")
            .item(3, "Settings")
            .item(4, "Help")
            .item(5, "Quit");
        let page = settings_page(mode, false);
        for &level in levels {
            for cursor in 0..=5 {
                let about = MainMenu {
                    mode: resting(mode),
                    level,
                    objective: "No rush, no game over",
                    best: "Best 1,312,480",
                    alert: "Settings not saved",
                };
                show(&Screen::Main(about, start.at(cursor)));
            }
            for cursor in [0, 2] {
                show(&Screen::Settings(mode, level, page.at(cursor)));
            }
        }
        let mut game = quiet_game(mode);
        if mode == GameMode::Versus {
            game.receive_attack(GarbageAttack {
                lines: 3,
                hole_column: 4,
            });
            let opponent = game.snapshot();
            let start = Game::new(mode, &Settings::default());
            // Nothing is known of the opponent at first.
            for known in [None, Some(&start.snapshot())] {
                let new = Duel {
                    game: &start,
                    opponent: known,
                    wins: Some([0, 12]),
                };
                for (count, is_leaving) in [(None, false), (Some(3), true), (Some(10), false)] {
                    let state = DuelState::Countdown { count, is_leaving };
                    show(&Screen::Duel(&new, state));
                }
            }
            let duel = Duel {
                wins: Some([10, 12]),
                ..duel(&game, &opponent)
            };
            show(&Screen::Duel(&duel, IN_A_MATCH));
            for cursor in [0, 1, 3] {
                let menu = options.at(cursor);
                show(&Screen::Duel(&duel, DuelState::Menu(menu)));
            }
            for (won, verdict) in [false, true].map(Some).into_iter().zip(&verdicts) {
                for menu in [0, 1].map(|cursor| verdict.at(cursor)) {
                    show(&Screen::Duel(&duel, DuelState::Over { won, menu }));
                }
            }
        } else {
            for &level in levels {
                (game.level, game.lines) = (level, 10 * level - 9);
                let opponent = game.snapshot();
                let duel = duel(&game, &opponent);
                show(&in_play(&duel, false));
                show(&in_play(&duel, true));
                for menu in [0, 4].map(|cursor| pause.at(cursor)) {
                    show(&Screen::Solo(&game, SoloState::Paused(menu)));
                }
                for (ending, result) in [Ending::Lost, Ending::Record].into_iter().zip(&results) {
                    for menu in [0, 1].map(|cursor| result.at(cursor)) {
                        show(&after_play(&duel, ending, menu));
                    }
                }
            }
        }
    }
    let advanced = settings_page(GameMode::Marathon, true);
    show(&Screen::Settings(GameMode::Marathon, 1, advanced.at(1)));
    let page = Panel::new("RECORDS");
    for mode in RANKED_MODES {
        for count in [0, 1, records.len()] {
            show(&Screen::Records(
                resting(mode),
                &records[..count],
                page.at(()),
            ));
        }
    }
    let page = statistics_page();
    for statistics in [Statistics::default(), statistics()] {
        for (mode, part) in SUMMARIES
            .into_iter()
            .flat_map(|mode| PARTS.map(|part| (mode, part)))
        {
            let about = Overview {
                slide: Slide {
                    mode,
                    arrival: None,
                },
                home: GameMode::Marathon,
                statistics: &statistics,
            };
            show(&Screen::Statistics(about, page.at(part)));
        }
    }
    let versus = Panel::new("VERSUS")
        .item(0, "Host")
        .item(1, "Join")
        .item(2, "Back")
        .blank()
        .muted("Enter an address");
    let join = Panel::new("JOIN GAME")
        .input(0, "IP", "192.168.100.200", "255.255.255.255")
        .input(1, "Port", "21711", "65535")
        .blank()
        .item(2, "Confirm")
        .item(3, "Back")
        .blank()
        .alert("Invalid IP");
    let failed = Panel::new("JOIN GAME")
        .text("Cannot join")
        .blank()
        .alert("Opponent must update")
        .blank()
        .pair("IP", "192.168.100.200")
        .pair("Port", "21711")
        .blank()
        .item(0, "Retry")
        .item(1, "Back");
    for (page, last) in [(versus, 2), (join, 3), (failed, 1)] {
        for cursor in 0..=last {
            show(&Screen::Panel(page.at(cursor)));
        }
    }
    for error in ["", "Update your Rustris"] {
        let (ip, port) = ("192.168.100.200", 21711);
        let page = Panel::new("HOST GAME").item(false, "Back");
        for stays in [true, false] {
            show(&Screen::Lobby(Lobby { ip, port, error }, page.at(stays)));
        }
    }
    let notes: &[&[&str]] = &[
        &["No hard drop and", "no hold in Classic"],
        &["Rustris 0.9.0"],
    ];
    for is_classic in [false, true] {
        let help = Panel::new("HELP")
            .pair("Move", "← →")
            .pair("Turn right", "↑ / X")
            .pair("Turn left", "Z")
            .pair("Soft drop", "↓");
        let help = if is_classic {
            help.blank()
        } else {
            help.pair("Hard drop", "Space").blank().pair("Hold", "C")
        };
        let help = help
            .pair("Pause", "Esc / P")
            .pair("Retry", "R")
            .pair("Back", "Esc")
            .pair("Quit", "Ctrl+C");
        show(&Screen::Controls(
            help.at(()),
            &notes[usize::from(!is_classic)..],
        ));
    }
}

/// Draws a screen in every style and in windows of all sizes. Returns the frames.
fn draw_all(screen: &Screen) -> Vec<Frame> {
    let mut frames = Vec::new();
    for style in [Style::Terminal, Style::Fancy] {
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
    show_all(&[1], |screen| {
        // The wheel of the mouse must not move a piece, but it is fine in menus.
        let is_playing = matches!(
            screen,
            Screen::Solo(_, SoloState::Playing { .. }) | Screen::Duel(_, DuelState::Playing { .. })
        );
        for frame in draw_all(screen) {
            assert_eq!(frame.captures_mouse, is_playing);
            // The window can get too small as long as the frame is shown.
            assert_eq!(frame.min_size, plain::MIN_SIZE);
            // Terminals do not agree about how wide emoji and many other characters are.
            for cell in frame.rows().flatten() {
                let is_known = matches!(
                    cell.symbol,
                    ' '..='~' | '←'..='↓' | '─'..='▟' | '◄' | '►'
                );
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
        let [plain, fancy] = [Style::Terminal, Style::Fancy].map(|style| draw(style, size));
        assert_eq!(plain == fancy, is_same, "{size:?}");
    }
}

/// By the time it is back, something else may be going on.
#[test]
fn a_style_forgets_what_was_there_before_another_one() {
    let game = quiet_game(GameMode::Marathon);
    let menu = Panel::new("").item((), "");
    let draw = |painter: &mut Painter, style, screen: &Screen, seconds| {
        painter.style = style;
        let mut frame = Frame::new((100, 34));
        painter.draw(&mut frame, screen, Duration::from_secs(seconds));
        frame.rows().flatten().copied().collect::<Vec<_>>()
    };
    let mut painter = Painter::new(Style::Fancy);
    let pause = Screen::Solo(&game, SoloState::Paused(menu.at(())));
    let page = Screen::Settings(GameMode::Zen, 1, menu.at(()));
    draw(&mut painter, Style::Fancy, &pause, 0);
    draw(&mut painter, Style::Terminal, &page, 10);
    let back = draw(&mut painter, Style::Fancy, &page, 20);
    let fresh = draw(&mut Painter::new(Style::Fancy), Style::Fancy, &page, 20);
    assert!(back == fresh);
}

/// A window can be too small for a moment, or the player has a look at the other style.
#[test]
fn a_page_is_the_same_after_another_style() {
    const SIZE: (usize, usize) = (100, 34);
    let game = quiet_game(GameMode::Endless);
    let menu = Panel::new("").item((), "");
    let about = MainMenu {
        mode: resting(GameMode::Classic),
        level: 0,
        objective: "",
        best: "",
        alert: "",
    };
    let main = Screen::Main(about, menu.at(()));
    let pause = Screen::Solo(&game, SoloState::Paused(menu.at(())));
    let settings = Screen::Settings(game.mode, game.level, menu.at(()));
    let records = Screen::Records(resting(GameMode::Classic), &[], menu.at(()));
    let help = Screen::Controls(menu.at(()), &[]);
    for (before, page) in [
        (&pause, &settings),
        (&pause, &help),
        (&main, &records),
        (&main, &help),
    ] {
        let ways = [
            (Style::Fancy, SIZE),
            (Style::Fancy, (79, 24)),
            (Style::Terminal, SIZE),
        ];
        let [usual, small, other] = ways.map(|(style, size)| {
            let mut painter = Painter::new(Style::Fancy);
            // So the waves stand still.
            painter.is_alone = true;
            let mut frame = Frame::new(SIZE);
            let steps = [
                (before, Style::Fancy, SIZE),
                (page, Style::Fancy, SIZE),
                (page, style, size),
                (page, Style::Fancy, SIZE),
            ];
            for (i, (screen, style, size)) in (0..).zip(steps) {
                painter.style = style;
                frame = Frame::new(size);
                painter.draw(&mut frame, screen, Duration::from_secs(10 * i));
            }
            frame.rows().flatten().copied().collect::<Vec<_>>()
        });
        assert!(small == usual && other == usual);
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
    let mut painters = [Style::Terminal, Style::Fancy].map(Painter::new);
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
                if mode.is_match() && rng.gen_bool(0.05) {
                    game.receive_attack(GarbageAttack {
                        lines: 3,
                        hole_column: 4,
                    });
                }
                let opponent = game.snapshot();
                let duel = duel(&game, &opponent);
                // The window gets another size from time to time.
                let size = SIZES[turn / 20 % SIZES.len()];
                turn += 1;
                for painter in &mut painters {
                    let screen = in_play(&duel, false);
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
        lines: u32::MAX,
        pending_garbage: u32::MAX,
        queue,
    };
    let draw = |opponent: &BoardSnapshot| {
        let duel = Duel {
            wins: Some([u32::MAX, 0]),
            ..duel(&game, opponent)
        };
        assert_tidy(&Screen::Duel(&duel, IN_A_MATCH));
        draw_all(&Screen::Duel(&duel, IN_A_MATCH));
        draw_all(&Screen::Duel(&duel, counting(Some(255))));
    };
    draw(&opponent);
    // These have room to fall.
    for row in [i32::MIN, 0, i32::MAX] {
        opponent.current_cells = vec![(row, 4)];
        draw(&opponent);
    }
}

/// Whatever moves needs a next frame.
#[test]
fn news_and_landscapes_ask_for_the_next_frame() {
    let lasts = |style, screen: &Screen| {
        let mut frame = Frame::new((120, 40));
        let mut painter = Painter::new(style);
        painter.draw(&mut frame, screen, Duration::ZERO);
        frame.lasts
    };
    let mut game = Game::new(GameMode::Marathon, &Settings::default());
    clear_first_line(&mut game);
    for style in [Style::Terminal, Style::Fancy] {
        assert!(lasts(style, &playing(&game)).is_some());
    }
    let menu = Panel::new("MAIN MENU").item((), "Marathon");
    assert!(lasts(Style::Fancy, &Screen::Panel(menu.at(()))).is_some());
}

/// A page that waits for somebody else is not painted again before the time that it asks for.
#[test]
fn nothing_changes_before_the_next_frame() {
    let game = quiet_game(GameMode::Versus);
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    let menu = Panel::new("").item((), "");
    let lobby = Lobby {
        ip: "10.0.0.1",
        port: 1,
        error: "",
    };
    let pages = [
        Screen::Lobby(lobby, menu.at(())),
        after_play(&duel, Ending::Lost, menu.at(())),
    ];
    let draw = |painter: &mut Painter, screen: &Screen, now| {
        let mut frame = Frame::new((80, 24));
        painter.draw(&mut frame, screen, now);
        frame
    };
    for style in [Style::Terminal, Style::Fancy] {
        for page in &pages {
            // One of them never stops painting.
            let [mut busy, mut calm] = [(); 2].map(|()| Painter::new(style));
            for painter in [&mut busy, &mut calm] {
                draw(painter, &in_play(&duel, false), Duration::ZERO);
            }
            let mut since = Duration::ZERO;
            let mut shown = draw(&mut calm, page, since);
            for now in (0..2000).step_by(20).map(Duration::from_millis) {
                if shown.lasts.is_some_and(|time| now - since >= time) {
                    (shown, since) = (draw(&mut calm, page, now), now);
                }
                let frame = draw(&mut busy, page, now);
                assert!(shown.rows().eq(frame.rows()), "{style:?} after {now:?}");
            }
        }
    }
}

/// In every style.
#[test]
fn a_match_counts_down() {
    let game = quiet_game(GameMode::Versus);
    let opponent = game.snapshot();
    let duel = duel(&game, &opponent);
    let frames = |count| draw_all(&Screen::Duel(&duel, counting(count)));
    let (min_width, min_height) = plain::MIN_SIZE;
    for (one, other) in frames(Some(3)).iter().zip(frames(Some(2))) {
        let (width, height) = one.size();
        if width >= min_width && height >= min_height {
            assert!(!one.rows().eq(other.rows()), "{width}x{height}");
        }
    }
}
