//! Turns the state of the game into [`Frame`](crate::terminal::Frame)s. Nothing in here does I/O.

mod layout;
mod palette;
mod panel;
mod playfield;
pub mod text;

pub use panel::Panel;
pub use playfield::{playfield, playfield_with_menu, playfield_with_result};

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    use super::*;
    use crate::game::tests::clear_first_line;
    use crate::game::{
        Action, BUFFER_HEIGHT, BoardSnapshot, Game, GameMode, GarbageAttack, Settings,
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

    /// Checks that the walls of all boxes line up. Returns what is inside each of them.
    fn boxes(lines: &[String]) -> Vec<Vec<String>> {
        let columns = |row: usize, corner: char| {
            let corners = lines[row].chars().enumerate().filter(|(_, c)| *c == corner);
            corners.map(|(column, _)| column).collect::<Vec<_>>()
        };
        let bottom = TOP + 21;
        let (lefts, rights) = (columns(TOP, '╔'), columns(TOP, '╗'));
        assert_eq!(columns(bottom, '╚'), lefts);
        assert_eq!(columns(bottom, '╝'), rights);
        let inside = |(&left, &right): (&usize, &usize)| {
            let between = |row: &String| {
                let cells: Vec<_> = row.chars().skip(left).take(right - left + 1).collect();
                match cells[..] {
                    ['║', ref inside @ .., '║'] => inside.iter().collect(),
                    _ => panic!("a wall is out of line: {row:?}"),
                }
            };
            lines[TOP + 1..bottom].iter().map(between).collect()
        };
        lefts.iter().zip(&rights).map(inside).collect()
    }

    /// What is inside the only box.
    fn inside_box(lines: &[String]) -> Vec<String> {
        let mut boxes = boxes(lines);
        assert_eq!(boxes.len(), 1);
        boxes.remove(0)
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
                    let opponent = (mode == GameMode::Versus).then_some(&snapshot);
                    let lines = draw(|frame| playfield(frame, &game, opponent, ""));
                    assert_eq!(lines.len(), 30);
                    let expected = if mode == GameMode::Versus { 2 } else { 1 };
                    assert_eq!(boxes(&lines).len(), expected);
                }
            }
        }
    }

    #[test]
    fn the_wheel_of_the_mouse_works_in_menus_only() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let menu = Panel::new("").item((), "Back");
        let mut frame = Frame::default();
        for _ in 0..2 {
            playfield(&mut frame, &game, None, "");
            assert!(frame.captures_mouse);
            frame.clear();
            playfield_with_menu(&mut frame, &game, None, &menu, ());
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
            let lines = draw(|frame| playfield(frame, &game, None, ""));
            let side = lines[TOP + 6..TOP + 13].iter().map(|line| {
                let (_, side) = line.rsplit_once('║').unwrap();
                side.trim()
            });
            let expected = format!("{expected}|Single|+100");
            assert_eq!(side.collect::<Vec<_>>().join("|"), expected);
        }
    }

    #[test]
    fn a_menu_leaves_both_boards_in_sight() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let menu = Panel::new("").item(1, "Yes").item(2, "No").keys("Esc No");
        let snapshot = game.snapshot();
        let opponent = Some(&snapshot);
        let without = draw(|frame| playfield(frame, &game, opponent, ""));
        let with = draw(|frame| playfield_with_menu(frame, &game, opponent, &menu, 2));
        assert_eq!(boxes(&with), boxes(&without));
        assert!(with.iter().any(|row| row.contains("> No")));
        assert!(with.last().unwrap().contains("Esc No"));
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
        for mode in [GameMode::Endless, GameMode::Versus] {
            let mut game = Game::new(mode, &settings);
            let snapshot = game.snapshot();
            let opponent = (mode == GameMode::Versus).then_some(&snapshot);
            let during = draw(|frame| playfield(frame, &game, opponent, ""));
            let after = draw(|frame| playfield_with_result(frame, &game, opponent, &result, 2));
            assert_eq!(boxes(&after), boxes(&during));
            // Only a piece that is still in play has a landing spot.
            game.settings.ghost = true;
            let after = draw(|frame| playfield_with_result(frame, &game, opponent, &result, 2));
            assert_eq!(boxes(&after), boxes(&during));
            assert!(after.iter().any(|row| row.contains("DONE")));
            assert!(after.iter().any(|row| row.contains("> Menu")));
            assert!(after.last().unwrap().contains("Esc Menu"));
            // It takes the place of the numbers.
            assert!(during.iter().any(|row| row.contains("SCORE")));
            assert!(!after.iter().any(|row| row.contains("SCORE")));
        }
    }

    #[test]
    fn a_strange_opponent_cannot_break_the_screen() {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let mut snapshot = game.snapshot();
        snapshot.board = vec![255; 7];
        snapshot.current_cells = vec![(i32::MIN, i32::MAX), (-1, 3), (25, 4), (3, 12)];
        snapshot.current_kind = usize::MAX;
        snapshot.score = u32::MAX;
        snapshot.lines = u32::MAX;
        boxes(&draw(|frame| playfield(frame, &game, Some(&snapshot), "")));
    }

    const MATCH: &str = "
            ╔═══════ YOU ════════╦═╗                    ╔═════ OPPONENT ═════╗
  NEXT      ║                    ║ ║  HOLD              ║██                  ║
            ║        ██          ║ ║                    ║                  ██║
  ████████  ║      ██████        ║ ║  ██                ║                    ║
            ║                    ║ ║  ██████            ║                    ║
            ║                    ║ ║                    ║                    ║
    ████    ║                    ║ ║  SCORE 1234        ║                    ║
    ████    ║                    ║ ║  LINES 5           ║                    ║
            ║                    ║ ║  LEVEL 1           ║                    ║
    ██      ║                    ║ ║                    ║                    ║
  ██████    ║                    ║ ║                    ║                    ║
            ║                    ║ ║                    ║                    ║
    ████    ║                    ║ ║                    ║                    ║
  ████      ║                    ║ ║                    ║                    ║
            ║                    ║ ║                    ║                    ║
  ████      ║                    ║ ║                    ║                    ║
    ████    ║                    ║ ║                    ║                    ║
            ║                    ║ ║                    ║                    ║
      ██    ║                    ║█║  OPPONENT          ║                    ║
  ██████    ║        ░░          ║█║  SCORE 999         ║                    ║
            ║      ░░░░░░        ║█║  LINES 7           ║████  ██████████████║
            ╚════════════════════╩═╝                    ╚════════════════════╝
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
            score: 999,
            lines: 7,
            pending_garbage: 0,
        };
        let keys = "←→↓ Move  ↑ Turn  Space Drop  C Hold  Esc Options";
        let lines = draw(|frame| playfield(frame, &game, Some(&opponent), keys));
        let screen: Vec<_> = lines[TOP..].iter().map(|line| line.trim_end()).collect();
        assert_eq!(
            screen,
            MATCH.trim_start_matches('\n').lines().collect::<Vec<_>>()
        );
    }
}
