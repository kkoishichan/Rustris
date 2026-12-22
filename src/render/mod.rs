//! Turns the state of the game into [`Frame`](crate::terminal::Frame)s. Nothing in here does I/O.

mod duel;
mod layout;
mod palette;
mod panel;
mod playfield;
mod solo;
pub mod text;

pub use duel::Duel;
pub use panel::Panel;
pub use solo::{playfield, playfield_with_result};

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    use super::*;
    use crate::game::tests::clear_first_line;
    use crate::game::{
        Action, BUFFER_HEIGHT, BoardSnapshot, Game, GameMode, GarbageAttack, Phase, Queue, Settings,
    };
    use crate::terminal::Frame;

    /// The text of a frame without control sequences.
    fn plain(frame: &Frame) -> Vec<String> {
        let strip = |line: &str| {
            let mut text = String::new();
            let mut rest = line;
            while let Some((before, after)) = rest.split_once("\x1b[") {
                text.push_str(before);
                rest = after
                    .split_once(['m', 'K'])
                    .expect("nothing else is used")
                    .1;
            }
            text + rest
        };
        frame.lines().map(strip).collect()
    }

    fn draw(paint: impl FnOnce(&mut Frame)) -> Vec<String> {
        let mut frame = Frame::default();
        paint(&mut frame);
        // A terminal that is too low can do without the title.
        assert_eq!(frame.header, TOP);
        let lines = plain(&frame);
        for line in &lines {
            assert!(line.trim_end().chars().count() <= frame.width, "{line:?}");
        }
        lines
    }

    /// The box starts below the title.
    const TOP: usize = 7;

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

    /// What is inside a box with a single column.
    fn inside_box(lines: &[String]) -> Vec<String> {
        let mut columns = columns(lines);
        assert_eq!(columns.len(), 1);
        columns.remove(0)
    }

    /// A match that has just begun.
    fn duel<'a>(game: &'a Game, opponent: &'a BoardSnapshot) -> Duel<'a> {
        Duel {
            game,
            opponent: Some(opponent),
            wins: [0, 0],
        }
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
            .input(2, "IP", "255.255.255.255", 15)
            .input(3, long, long, 15)
            .keys("Esc Back");
        for cursor in 0..4 {
            let lines = draw(|frame| panel.draw(frame, cursor));
            assert!(lines[TOP].contains("══ TITLE ══"));
            assert!(lines.last().unwrap().contains("Esc Back"));
            inside_box(&lines);
        }
    }

    #[test]
    fn what_can_be_selected_lines_up() {
        let panel = Panel::new("")
            .input('a', "Label", "1.2.3.4", 9)
            .text("between")
            .item('b', "Settings")
            .item('c', "Menu");
        let rows = inside_box(&draw(|frame| panel.draw(frame, 'c')));
        let column = |text: &str| rows.iter().find_map(|row| row.find(text)).unwrap();
        for text in ["Label", "1.2.3.4", "Settings", "Menu"] {
            assert_eq!(column(text), 5, "{text}");
        }
        assert_eq!(column("> Menu"), 3);
    }

    #[test]
    fn the_cursor_visits_items_in_order_and_wraps_around() {
        let panel = Panel::new("")
            .text("not an item")
            .item(1, "one")
            .blank()
            .input(2, "label", "two", 5)
            .item(3, "three");
        assert_eq!([1, 2, 3].map(|cursor| panel.below(cursor)), [2, 3, 1]);
        assert_eq!([1, 2, 3].map(|cursor| panel.above(cursor)), [3, 1, 2]);
        assert_eq!(Panel::<()>::new("").below(()), ());
        assert_eq!(
            [1, 2, 3].map(|cursor| panel.is_input(cursor)),
            [false, true, false]
        );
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
        for mode in [
            GameMode::Ultra,
            GameMode::Sprint,
            GameMode::Marathon,
            GameMode::Versus,
        ] {
            for next_count in [0, 6] {
                let settings = Settings {
                    next_count,
                    level_cap: None,
                    ..Settings::default()
                };
                let mut game = Game::seeded(mode, &settings, rng.r#gen());
                let mut now = Duration::ZERO;
                while game.next_deadline().is_some() {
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
                    let snapshot = game.snapshot();
                    let lines = draw(|frame| {
                        if mode == GameMode::Versus {
                            duel(&game, &snapshot).draw(frame, "");
                        } else {
                            playfield(frame, &game, "");
                        }
                    });
                    assert_eq!(lines.len(), 30);
                    let expected = if mode == GameMode::Versus { 3 } else { 1 };
                    assert_eq!(columns(&lines).len(), expected);
                }
            }
        }
    }

    #[test]
    fn the_wheel_of_the_mouse_works_in_menus_only() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let snapshot = game.snapshot();
        let duel = duel(&game, &snapshot);
        let menu = Panel::new("").item((), "Back");
        let mut frame = Frame::default();
        for _ in 0..2 {
            duel.draw(&mut frame, "");
            assert!(frame.captures_mouse);
            frame.clear();
            duel.draw_with_menu(&mut frame, &menu, ());
            assert!(!frame.captures_mouse);
            playfield(&mut frame, &game, "");
            assert!(frame.captures_mouse);
            frame.clear();
            menu.draw(&mut frame, ());
            assert!(!frame.captures_mouse);
        }
    }

    #[test]
    fn every_mode_shows_the_numbers_that_matter() {
        for (mode, expected) in [
            (GameMode::Marathon, "SCORE 214|LINES 1 / 150|LEVEL 1||"),
            (GameMode::Endless, "SCORE 214|LINES 1|LEVEL 1||"),
            (GameMode::Sprint, "TIME  0:01.20|LINES 1 / 40|LEVEL 1||"),
            (GameMode::Ultra, "TIME  1:58.80|SCORE 214|LINES 1|LEVEL 1|"),
        ] {
            let mut game = Game::new(mode, &Settings::default());
            clear_first_line(&mut game);
            let lines = draw(|frame| playfield(frame, &game, ""));
            let side = lines[TOP + 6..TOP + 13].iter().map(|line| {
                let (_, side) = line.rsplit_once('║').unwrap();
                side.trim()
            });
            let expected = format!("{expected}|Single|+100");
            assert_eq!(side.collect::<Vec<_>>().join("|"), expected);
        }
    }

    #[test]
    fn a_menu_only_takes_the_place_below_the_numbers() {
        let mut game = Game::new(GameMode::Versus, &Settings::default());
        let mut now = clear_first_line(&mut game);
        // Until the next piece is there, with its landing spot.
        while game.phase != Phase::Falling {
            now += Duration::from_millis(100);
            game.update(now);
        }
        let snapshot = game.snapshot();
        let duel = duel(&game, &snapshot);
        let menu = Panel::new("").item(1, "Yes").item(2, "No").keys("Esc No");
        let without = draw(|frame| duel.draw(frame, ""));
        let with = draw(|frame| duel.draw_with_menu(frame, &menu, 2));
        assert_eq!(with[..TOP + 12], without[..TOP + 12]);
        let (with_columns, without_columns) = (columns(&with), columns(&without));
        for board in [0, 2] {
            assert_eq!(with_columns[board], without_columns[board]);
        }
        let shows = |lines: &[String], text: &str| lines.iter().any(|line| line.contains(text));
        assert!(shows(&with_columns[1], "> No"));
        assert!(with.last().unwrap().contains("Esc No"));
        let width = without_columns[1][0].chars().count();
        assert!(without_columns[1].contains(&format!("{:^width$}", "Single")));
        assert!(!shows(&with_columns[1], "Single"));
    }

    #[test]
    fn a_result_leaves_all_boards_in_sight() {
        let result = Panel::new("")
            .highlight("DONE")
            .item(1, "Again")
            .item(2, "Menu")
            .keys("Esc Menu");
        let settings = Settings {
            ghost: false,
            ..Settings::default()
        };
        let mut game = Game::new(GameMode::Versus, &settings);
        let snapshot = game.snapshot();
        let solo = draw(|frame| playfield(frame, &game, ""));
        let versus = draw(|frame| duel(&game, &snapshot).draw(frame, ""));
        // Only a piece that is still in play has a landing spot.
        game.settings.ghost = true;
        let solo_result = draw(|frame| playfield_with_result(frame, &game, &result, 2));
        let versus_result =
            draw(|frame| duel(&game, &snapshot).draw_with_result(frame, &result, 2));
        assert_eq!(columns(&solo_result), columns(&solo));
        for board in [0, 2] {
            assert_eq!(columns(&versus_result)[board], columns(&versus)[board]);
        }
        for lines in [&solo_result, &versus_result] {
            assert!(lines.iter().any(|row| row.contains("DONE")));
            assert!(lines.iter().any(|row| row.contains("> Menu")));
            assert!(lines.last().unwrap().contains("Esc Menu"));
        }
        // After a solo game it takes the place of the numbers. In a match, both sides can still be
        // compared.
        let has_numbers = |lines: &[String]| lines.iter().any(|row| row.contains("SCORE"));
        let screens = [&solo, &solo_result, &versus, &versus_result];
        assert_eq!(
            screens.map(|lines| has_numbers(lines)),
            [true, false, true, true]
        );
    }

    #[test]
    fn a_strange_opponent_cannot_break_the_screen() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let queue = Queue {
            next: vec![usize::MAX; 99],
            hold: Some(7),
            hold_used: false,
        };
        let snapshot = BoardSnapshot {
            board: vec![255; 7],
            current_cells: vec![(i32::MIN, i32::MAX), (-1, 3), (25, 4), (3, 12)],
            current_kind: usize::MAX,
            score: u32::MAX,
            lines: u32::MAX,
            pending_garbage: u32::MAX,
            queue: Some(queue),
        };
        columns(&draw(|frame| duel(&game, &snapshot).draw(frame, "")));
    }

    /// Both players are in the same situation, with pieces that look the same from both sides.
    #[test]
    fn a_match_is_its_own_mirror_image() {
        let mut game = Game::new(GameMode::Versus, &Settings::default());
        game.settings.ghost = false;
        (game.current.kind, game.next_queue) = (1, [0, 1, 2, 0, 1, 2].into());
        (game.score, game.lines) = (12_321, 7);
        game.receive_attack(GarbageAttack {
            lines: 3,
            hole_column: 0,
        });
        let menu = Panel::new("").text("SOS").text("12:21");
        // With more room, there is more space between the parts. It takes 79 columns at least, also
        // where the size of the window is not known.
        for (hold, max_width, width) in [
            (0, 0, 79),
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
            let mut frame = Frame::default();
            frame.max_width = max_width;
            duel.draw_with_menu(&mut frame, &menu, ());
            let lines = plain(&frame);
            // Without the names of the players. Words cannot be mirrored, but their places can.
            for line in &lines[TOP + 1..TOP + 21] {
                let shape = line.replace(char::is_alphanumeric, "x");
                let shape = format!("{shape:<0$}", frame.width);
                assert_eq!(shape, shape.chars().rev().collect::<String>());
            }
            assert_eq!(frame.center, frame.width / 2);
            assert_eq!(frame.width, width, "{max_width} columns");
        }
    }

    #[test]
    fn unknown_pieces_have_their_places_as_well() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let count = |opponent, text: &str| {
            let duel = Duel {
                game: &game,
                opponent,
                wins: [0, 0],
            };
            let lines = draw(|frame| duel.draw(frame, ""));
            lines
                .iter()
                .map(|line| line.matches(text).count())
                .sum::<usize>()
        };
        let new = game.snapshot();
        // What releases up to 0.7.0 send.
        let old = BoardSnapshot {
            queue: None,
            ..new.clone()
        };
        // At the start of the countdown, it is still open which of them it is.
        for (opponent, question_marks) in [(None, 0), (Some(&new), 0), (Some(&old), 7)] {
            assert_eq!(count(opponent, "NEXT"), 2);
            assert_eq!(count(opponent, "HOLD"), 2);
            assert_eq!(count(opponent, "?"), question_marks);
        }
    }

    /// Whoever plays in a window of the usual size sees everything but the title.
    #[test]
    fn a_match_fits_into_80_columns_and_24_rows() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let snapshot = game.snapshot();
        for max_width in 80..=100 {
            let mut frame = Frame::default();
            frame.max_width = max_width;
            duel(&game, &snapshot).draw(&mut frame, "");
            assert!(frame.width <= max_width);
            // A narrower one has to show at least the player's own board, as in a solo game.
            assert!(frame.min_width <= 34);
            assert!(frame.line_count() - frame.header <= 24);
        }
    }

    #[test]
    fn menus_have_their_box_where_a_solo_game_has_the_board() {
        let game = Game::new(GameMode::Marathon, &Settings::default());
        let menu = Panel::new("PAUSED").item((), "Resume");
        let place = |paint: &dyn Fn(&mut Frame)| {
            let mut frame = Frame::default();
            paint(&mut frame);
            let indent = plain(&frame)[TOP].find('╔');
            (indent, frame.center, frame.width, frame.min_width)
        };
        assert_eq!(
            place(&|frame| menu.draw(frame, ())),
            place(&|frame| playfield(frame, &game, ""))
        );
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
        for lines in [
            draw(|frame| playfield(frame, &game, "")),
            draw(|frame| duel(&game, &snapshot).draw(frame, "")),
        ] {
            let shows = |text: &str| lines.iter().any(|line| line.contains(text));
            assert_eq!(["NEXT", "HOLD", "SCORE"].map(shows), [false, false, true]);
        }
    }

    #[test]
    fn the_title_is_above_the_middle_of_the_box() {
        let mut frame = Frame::default();
        Panel::new("MAIN MENU").draw(&mut frame, ());
        let line = &plain(&frame)[0];
        let indent = line.chars().take_while(|&c| c == ' ').count();
        let end = line.trim_end().chars().count();
        assert_eq!(indent + end, 2 * frame.center + 1);
    }

    const MATCH: &str = "
          ╔═══════ YOU ════════╦═══════ 2 : 1 ═══════╦═════ OPPONENT ═════╗
  NEXT    ║                    ║   HOLD       HOLD   ║██                  ║    NEXT
          ║        ██          ║                     ║                  ██║
████████  ║      ██████        ║  ██        ████████ ║                    ║       ██
          ║                    ║  ██████             ║                    ║   ██████
          ║                    ║                     ║                    ║
  ████    ║                    ║        SCORE        ║                    ║  ████████
  ████    ║                    ║   1234       99999  ║                    ║
          ║                    ║                     ║                    ║
   ██     ║                    ║        LINES        ║                    ║   ██
 ██████   ║                    ║    5          17    ║                    ║   ██████
          ║                    ║                     ║                    ║
   ████   ║                    ║                     ║                    ║
 ████     ║                    ║                     ║                    ║
          ║                    ║                     ║                    ║
 ████     ║                    ║                     ║                    ║
   ████   ║                    ║                     ║                    ║
          ║                    ║                     ║                    ║
     ██   ║                    ║█                    ║                    ║
 ██████   ║        ░░          ║█                    ║                    ║
          ║      ░░░░░░        ║█                   █║████  ██████████████║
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
            queue: Some(Queue {
                next: vec![5, 0, 6],
                hold: Some(0),
                hold_used: true,
            }),
        };
        let duel = Duel {
            game: &game,
            opponent: Some(&opponent),
            wins: [2, 1],
        };
        let lines = draw(|frame| {
            frame.max_width = 100;
            duel.draw(frame, "←→↓ Move  ↑ Turn  Space Drop  C Hold  Esc Options");
        });
        let screen: Vec<_> = lines[TOP..].iter().map(|line| line.trim_end()).collect();
        assert_eq!(
            screen,
            MATCH.trim_start_matches('\n').lines().collect::<Vec<_>>()
        );
    }
}
