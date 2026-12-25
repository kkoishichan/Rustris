use std::time::Duration;

use super::palette::ACCENT;
use super::*;
use crate::game::tests::clear_first_line;
use crate::game::{BUFFER_HEIGHT, BoardSnapshot, GarbageAttack, Phase, Queue, Settings};
use crate::render::tests::{IN_A_MATCH, duel, playing, quiet_game};
use crate::render::{Duel, DuelState, MainMenu, SoloState, Tone};

/// The box starts below the title.
const TOP: usize = 7;

/// A window with this many columns that is just high enough for everything.
fn draw_in(width: usize, screen: &Screen) -> Frame {
    let mut frame = Frame::new((width, 30));
    draw(&mut frame, screen);
    frame
}

/// The text of a screen, without the space on its left.
fn text_of(screen: &Screen) -> Vec<String> {
    let frame = draw_in(100, screen);
    // A window that is too low can do without the title.
    assert_eq!(frame.min_size.1, 30 - TOP);
    let lines = frame.text();
    let indent = |line: &String| line.find(|c| c != ' ');
    let left = lines[TOP..].iter().filter_map(indent).min().unwrap_or(0);
    lines
        .iter()
        .map(|line| line.chars().skip(left).collect())
        .collect()
}

/// Checks that the walls of the box line up. Returns what is inside each of its columns.
fn columns(lines: &[String]) -> Vec<Vec<String>> {
    let walls = |row: usize, corners: [char; 3]| {
        let line = lines[row].chars().enumerate();
        let walls = line.filter(|(_, c)| corners.contains(c));
        walls.map(|(column, _)| column).collect::<Vec<_>>()
    };
    let bottom = TOP + 21;
    let walls_at = walls(TOP, ['╔', '╦', '╗']);
    assert_eq!(walls(bottom, ['╚', '╩', '╝']), walls_at);
    let inside = |walls: &[usize]| {
        let between = |row: &String| {
            let cells: Vec<_> = row
                .chars()
                .skip(walls[0])
                .take(walls[1] - walls[0] + 1)
                .collect();
            match cells[..] {
                ['║', ref inside @ .., '║'] => inside.iter().collect(),
                _ => panic!("a wall is out of line: {row:?}"),
            }
        };
        lines[TOP + 1..bottom].iter().map(between).collect()
    };
    walls_at.windows(2).map(inside).collect()
}

fn shows(lines: &[String], text: &str) -> bool {
    lines.iter().any(|line| line.contains(text))
}

/// What the cursor is on.
fn selected(screen: &Screen) -> String {
    let frame = draw_in(100, screen);
    let cells = frame.rows().flatten();
    let marked = cells.filter(|cell| cell.background == ACCENT);
    marked.map(|cell| cell.symbol).collect()
}

#[test]
fn whatever_a_panel_contains_the_box_stays_intact() {
    let long = "ein sehr langer Text, länger als die Box";
    let panel = Panel::new("TITLE")
        .text(long)
        .highlight("odd")
        .pair("NAME", "VALUE")
        .pair("SCORE", &u32::MAX.to_string())
        .pair(long, long)
        .item(0, long)
        .item(1, "short")
        .beside(2, long)
        .input(3, "IP", "255.255.255.255", 15)
        .input(4, long, long, 15)
        .keys("Esc Back");
    for cursor in 0..5 {
        let lines = text_of(&Screen::Panel(panel.at(cursor)));
        assert!(lines[TOP].contains("══ TITLE ══"));
        assert!(lines.last().unwrap().contains("Esc Back"));
        assert_eq!(columns(&lines).len(), 1);
    }
}

#[test]
fn the_cursor_is_as_wide_as_its_place() {
    let panel = Panel::new("")
        .item(1, "Settings")
        .item(2, "Yes")
        .beside(3, "No")
        .input(4, "Port", "21711", 9);
    for (cursor, expected) in [
        (1, "      Settings      "),
        (2, "   Yes    "),
        (3, "    No    "),
        (4, "     21711█         "),
    ] {
        assert_eq!(selected(&Screen::Panel(panel.at(cursor))), expected);
    }
}

#[test]
fn labels_and_inputs_line_up() {
    let panel = Panel::new("")
        .input(1, "Label", "1.2.3.4", 9)
        .text("between")
        .input(2, "Port", "17", 5);
    let rows = &columns(&text_of(&Screen::Panel(panel.at(1))))[0];
    let column = |text: &str| rows.iter().find_map(|row| row.find(text)).unwrap();
    for text in ["Label", "1.2.3.4", "Port", "17"] {
        assert_eq!(column(text), 5, "{text}");
    }
}

#[test]
fn every_mode_shows_the_numbers_that_matter() {
    let line = |done| format!("{}{}", "━".repeat(done), "─".repeat(18 - done));
    for (mode, expected) in [
        (
            GameMode::Marathon,
            format!("SCORE 214|LEVEL 1|LINES 1 / 150|{}||", line(0)),
        ),
        (
            GameMode::Endless,
            "SCORE 214|LEVEL 1|LINES 1|||".to_string(),
        ),
        (
            GameMode::Sprint,
            format!("TIME  0:01.20|LEVEL 1|LINES 1 / 40|{}||", line(0)),
        ),
        (
            GameMode::Ultra,
            format!("SCORE 214|LEVEL 1|LINES 1|TIME  1:58.80|{}|", line(0)),
        ),
        (GameMode::Zen, "SCORE 214|LINES 1||||".to_string()),
    ] {
        let mut game = Game::new(mode, &Settings::default());
        clear_first_line(&mut game);
        let lines = text_of(&playing(&game));
        let side = lines[TOP + 6..TOP + 14].iter().map(|line| {
            let (_, side) = line.rsplit_once('║').unwrap();
            side.trim()
        });
        let expected = format!("{expected}|Single|+100");
        assert_eq!(side.collect::<Vec<_>>().join("|"), expected);
    }
}

#[test]
fn lines_show_how_far_a_game_has_come() {
    let mut game = quiet_game(GameMode::Marathon);
    (game.lines, game.level) = (75, 8);
    let frame = draw_in(100, &playing(&game));
    let marked = |symbol| {
        let cells = frame.rows().flatten();
        cells
            .filter(|cell| cell.symbol == symbol && cell.color == ACCENT)
            .count()
    };
    // Half of the ten lines for a level, and half of the 150 for the game.
    assert_eq!((marked('═'), marked('━')), (10, 9));
}

#[test]
fn a_menu_only_takes_the_place_below_the_numbers() {
    let mut game = Game::new(GameMode::Versus, &Settings::default());
    let mut now = clear_first_line(&mut game);
    while game.phase != Phase::Falling {
        now += Duration::from_millis(100);
        game.update(now);
    }
    let snapshot = game.snapshot();
    let duel = duel(&game, &snapshot);
    let menu = Panel::new("").item(1, "Yes").item(2, "No").keys("Esc No");
    let with = Screen::Duel(&duel, DuelState::Menu(menu.at(2)));
    assert_eq!(selected(&with).trim(), "No");
    let with = text_of(&with);
    let without = text_of(&Screen::Duel(&duel, IN_A_MATCH));
    assert_eq!(with[..TOP + 12], without[..TOP + 12]);
    let (with_columns, without_columns) = (columns(&with), columns(&without));
    for board in [0, 2] {
        assert_eq!(with_columns[board], without_columns[board]);
    }
    assert!(shows(&with_columns[1], "Yes"));
    assert!(with.last().unwrap().contains("Esc No"));
    let width = without_columns[1][0].chars().count();
    assert!(without_columns[1].contains(&format!("{:^width$}", "Single")));
    assert!(!shows(&with_columns[1], "Single"));
}

#[test]
fn a_result_leaves_all_boards_in_sight() {
    let result = Panel::toned("GAME OVER", Tone::Alert)
        .item(1, "Again")
        .beside(2, "Menu")
        .keys("Esc Menu");
    let settings = Settings {
        ghost: false,
        ..Settings::default()
    };
    let mut game = Game::new(GameMode::Versus, &settings);
    let snapshot = game.snapshot();
    let solo = text_of(&playing(&game));
    let versus = text_of(&Screen::Duel(&duel(&game, &snapshot), IN_A_MATCH));
    // Only a piece that is still in play has a landing spot.
    game.settings.ghost = true;
    let (rank, won, menu) = (None, false, result.at(2));
    let duel = duel(&game, &snapshot);
    let results = [
        Screen::Solo(&game, SoloState::Over { rank, menu }),
        Screen::Duel(&duel, DuelState::Over { won, menu }),
    ];
    let texts = results.each_ref().map(text_of);
    assert_eq!(columns(&texts[0]), columns(&solo));
    for board in [0, 2] {
        assert_eq!(columns(&texts[1])[board], columns(&versus)[board]);
    }
    for (screen, lines) in results.iter().zip(&texts) {
        // In a window of this width, the news are in large letters.
        assert!(!shows(lines, "GAME OVER"));
        assert!(!shows(lines, "RUSTRIS"));
        assert!(draw_in(60, screen).text().concat().contains("GAME OVER"));
        assert_eq!(selected(screen).trim(), "Menu");
        assert!(shows(lines, "Again"));
        assert!(shows(lines, "SCORE"));
        assert!(lines.last().unwrap().contains("Esc Menu"));
    }
}

/// Until the player presses a key, there has to be a reason why nothing moves.
#[test]
fn every_window_tells_that_a_game_waits() {
    let game = Game::new(GameMode::Marathon, &Settings::default());
    let state = |is_waiting| SoloState::Playing {
        is_waiting,
        keys: "",
    };
    for (size, is_large) in [((34, 23), false), ((80, 24), false), ((80, 30), true)] {
        let says = |is_waiting| {
            let mut frame = Frame::new(size);
            draw(&mut frame, &Screen::Solo(&game, state(is_waiting)));
            let text = frame.text().concat();
            (text.contains("READY"), text.contains("█████╗ "))
        };
        assert_eq!(says(true), (!is_large, is_large));
        assert!(!says(false).0);
    }
}

#[test]
fn news_are_shortened_if_that_makes_sense() {
    let words = |lines: &[&str], width: usize| {
        let news = News {
            lines: lines.iter().map(|line| line.to_string()).collect(),
            age: Duration::ZERO,
            lasts: None,
        };
        let headline = layout::Headline::news(&news);
        headline.words(width / 2, width).cloned()
    };
    let spin = ["T-SPIN", "DOUBLE"];
    assert_eq!(words(&spin, 100).as_deref(), Some("T-SPIN DOUBLE"));
    assert_eq!(words(&spin, 80).as_deref(), Some("T-SPIN"));
    assert_eq!(words(&spin, 34), None);
    assert_eq!(words(&["ALL", "CLEAR"], 40), None);
}

#[test]
fn records_have_room_for_every_result() {
    let record = |score, lines, level| ScoreRecord {
        score,
        lines,
        level,
        time: Some(6_000_000),
        date: String::new(),
    };
    let records = [record(123_456_789, 9999, 15), record(1_204_500, 412, 5)];
    let shown = |mode| columns(&text_of(&Screen::Records(mode, &records)))[0].concat();
    let scores = shown(GameMode::Endless);
    assert!(scores.contains(" 1 123456789 9999 15"));
    assert!(scores.contains(" 2 1,204,500  412  5"));
    assert!(shown(GameMode::Sprint).contains(" 2 100:00.00  412  5"));
}

/// Nothing gets drawn outside of the place for it.
#[test]
fn an_opponent_with_too_many_pieces_shows_only_some_of_them() {
    let game = Game::new(GameMode::Versus, &Settings::default());
    let mut opponent = game.snapshot();
    let expected = text_of(&Screen::Duel(&duel(&game, &opponent), IN_A_MATCH));
    opponent.queue.next.extend([1; 20]);
    let lines = text_of(&Screen::Duel(&duel(&game, &opponent), IN_A_MATCH));
    assert_eq!(lines, expected);
}

#[test]
fn a_pause_hides_all_pieces() {
    let game = quiet_game(GameMode::Marathon);
    let menu = Panel::new("PAUSED").item((), "Resume");
    let screen = Screen::Solo(&game, SoloState::Paused(menu.at(())));
    let lines = text_of(&screen);
    assert!(!lines[TOP..].concat().contains("██"));
    assert!(shows(&lines, "SCORE 214"));
    assert!(shows(&lines, " MARATHON "));
    // Without the large letters, the box has to say it.
    assert!(draw_in(40, &screen).text().concat().contains(" PAUSED "));
}

/// Both players are in the same situation, with pieces that look the same from both sides.
#[test]
fn a_match_is_its_own_mirror_image() {
    let mut game = Game::new(GameMode::Versus, &Settings::default());
    (game.current.kind, game.next_queue) = (1, [0, 1, 2, 0, 1, 2].into());
    (game.score, game.lines) = (12_321, 7);
    game.receive_attack(GarbageAttack {
        lines: 3,
        hole_column: 0,
    });
    let menu = Panel::new("").text("SOS").text("12:21");
    // With more room, there is more space between the parts. It takes 79 columns at least.
    for (hold, window_width, width) in [
        (0, 79, 79),
        (1, 80, 79),
        (2, 81, 81),
        (0, 84, 83),
        (1, 85, 85),
        (2, 100, 85),
    ] {
        game.hold = Some(hold);
        let opponent = game.snapshot();
        let duel = Duel {
            game: &game,
            opponent: Some(&opponent),
            wins: [3, 3],
        };
        let frame = draw_in(
            window_width,
            &Screen::Duel(&duel, DuelState::Menu(menu.at(()))),
        );
        let left = window_width / 2 - width / 2;
        // Without the names of the players. Words cannot be mirrored, but their places can.
        for line in &frame.text()[TOP + 1..TOP + 21] {
            let shape = line.replace(|c: char| c.is_alphanumeric() || c == ',', "x");
            let shape: String = shape.chars().skip(left).collect();
            let shape = format!("{shape:<width$}");
            assert_eq!(shape, shape.chars().rev().collect::<String>());
        }
    }
}

/// Whoever plays in a window of the usual size sees everything but the title.
#[test]
fn a_match_fits_into_80_columns_and_24_rows() {
    let game = Game::new(GameMode::Versus, &Settings::default());
    let snapshot = game.snapshot();
    let shown = |width: usize| {
        let mut frame = Frame::new((width, 24));
        draw(
            &mut frame,
            &Screen::Duel(&duel(&game, &snapshot), IN_A_MATCH),
        );
        // A smaller one has to show at least the player's own board, as in a solo game.
        assert!(frame.min_size.0 <= 34 && frame.min_size.1 <= 24);
        frame.text().concat()
    };
    for width in 80..=100 {
        let count = |text: &str| shown(width).matches(text).count();
        assert_eq!(["NEXT", "HOLD", "╔", "╗"].map(count), [2, 2, 1, 1]);
    }
    assert!(!shown(60).contains('╗'));
}

#[test]
fn menus_have_their_box_where_a_solo_game_has_the_board() {
    let game = Game::new(GameMode::Marathon, &Settings::default());
    let menu = Panel::new("PAUSED").item((), "Resume");
    for width in [34, 50, 60, 80, 100] {
        let place = |screen: &Screen| {
            let frame = draw_in(width, screen);
            (frame.text()[TOP].find('╔'), frame.min_size)
        };
        let expected = place(&playing(&game));
        assert_eq!(place(&Screen::Panel(menu.at(()))), expected);
        let paused = SoloState::Paused(menu.at(()));
        assert_eq!(place(&Screen::Solo(&game, paused)), expected);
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
    for screen in [
        playing(&game),
        Screen::Duel(&duel(&game, &snapshot), IN_A_MATCH),
    ] {
        let lines = text_of(&screen);
        let shows = ["NEXT", "HOLD", "SCORE"].map(|text| shows(&lines, text));
        assert_eq!(shows, [false, false, true]);
    }
}

#[test]
fn the_title_is_above_the_middle_of_the_box() {
    let panel = Panel::<()>::new("SETTINGS");
    let frame = draw_in(101, &Screen::Panel(panel.at(())));
    for row in [0, TOP] {
        let line = &frame.text()[row];
        let indent = line.chars().take_while(|&c| c == ' ').count();
        // The box is one column wider than the title.
        assert_eq!(indent + line.chars().count(), 101 - usize::from(row == TOP));
    }
}

#[test]
fn the_main_menu_fits_into_every_window_that_is_large_enough_for_the_rest() {
    let menu = Panel::new("")
        .item(0, "ULTRA")
        .item(1, "Records")
        .beside(2, "Settings")
        .beside(3, "Help")
        .beside(4, "Quit")
        .keys("Enter Play");
    let about = |mode| MainMenu {
        mode,
        level: 1,
        objective: "As long as you can",
        best: "Unranked settings",
        alert: "Settings not saved",
    };
    for (width, height) in [(34, 23), (60, 23), (80, 24), (100, 34), (200, 60)] {
        for cursor in 0..5 {
            let mut frame = Frame::new((width, height));
            let screen = Screen::Main(about(GameMode::Ultra), menu.at(cursor));
            draw(&mut frame, &screen);
            assert!(frame.min_size.0 <= width && frame.min_size.1 <= height);
            let lines = frame.text();
            for text in [
                "ULTRA",
                "As long as you can",
                "Unranked settings",
                "Records",
                "Settings",
                "Help",
                "Quit",
                "Settings not saved",
                "Enter Play",
            ] {
                assert!(shows(&lines, text), "{text} in {width}x{height}");
            }
            // The other modes, as far as there is room for them.
            let others = ["SPRINT", "ENDLESS", "MARATHON", "ZEN"].map(|m| shows(&lines, m));
            let count = others.iter().filter(|is_shown| **is_shown).count();
            assert_eq!(
                count,
                if width < 80 {
                    0
                } else if width < 100 {
                    2
                } else {
                    4
                }
            );
        }
    }
}

const MATCH: &str = "
          ╔═══════ YOU ════════╦═══════ 2 : 1 ═══════╦═════ OPPONENT ═════╗
  NEXT    ║                    ║   HOLD       HOLD   ║██                  ║    NEXT
          ║        ██          ║                     ║                  ██║
████████  ║      ██████        ║  ██        ████████ ║                    ║       ██
          ║                    ║  ██████             ║                    ║   ██████
          ║                    ║                     ║                    ║
  ████    ║                    ║        SCORE        ║                    ║  ████████
  ████    ║                    ║  1,234      99,999  ║                    ║
          ║                    ║                     ║                    ║
   ██     ║                    ║        LINES        ║                    ║   ██
 ██████   ║                    ║    5          17    ║                    ║   ██████
          ║                    ║                     ║                    ║
   ████   ║                    ║                     ║                    ║
 ████     ║                    ║                     ║                    ║
          ║                    ║                     ║                    ║
 ████     ║                    ║                     ║                    ║
   ████   ║                    ║                     ║                    ║
          ║                    ║                     ║▒▒                  ║
     ██   ║                    ║█                    ║▒▒                  ║
 ██████   ║        ▒▒          ║█                    ║                  ▒▒║
          ║      ▒▒▒▒▒▒        ║█                   █║████  ██████████████║
          ╚════════════════════╩═════════════════════╩════════════════════╝
                  ←→↓ Move  ↑ Turn  Space Drop  C Hold  Esc Options";

/// One screen in full: whatever moves or disappears by accident shows up here.
#[test]
fn a_match_looks_like_this() {
    let mut game = Game::new(GameMode::Versus, &Settings::default());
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
        score: 99_999,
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
        wins: [2, 1],
    };
    let keys = "←→↓ Move  ↑ Turn  Space Drop  C Hold  Esc Options";
    let lines = text_of(&Screen::Duel(&duel, DuelState::Playing { keys }));
    let expected: Vec<_> = MATCH.trim_start_matches('\n').lines().collect();
    assert_eq!(lines[TOP..], expected);
}
