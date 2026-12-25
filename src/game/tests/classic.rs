//! The rules of the console. Numbers come from the program itself, which others have taken apart.

use super::*;
use crate::game::classic::{draw, entering, entry_delay, level, row_time, turned};
use crate::game::piece::{KIND_O, Piece};

const KIND_L: usize = 5;
const KIND_J: usize = 6;

/// So many pictures of the console take this long, a little rounded up.
fn frames(n: u32) -> u32 {
    (f64::from(n) * 1000.0 / 60.0988).ceil() as u32
}

fn start_at(level: u32) -> Run {
    let settings = Settings {
        classic_level: level,
        ..Settings::default()
    };
    let mut run = Run::new(GameMode::Classic, settings);
    run.give(KIND_T);
    run
}

fn is_locked(events: &[Event]) -> bool {
    events.iter().any(|event| matches!(event, Event::Locked(_)))
}

// ---------- pieces ----------

/// The rows and columns of the four blocks of a piece.
type Blocks = [(i32, i32); 4];

/// Every position of a piece, in the order of turning clockwise from the first one. That is how it
/// comes in, with its centre in the uppermost row and in column 5. Cells are (row, column) from there.
const POSITIONS: [(usize, &[Blocks]); KIND_COUNT] = [
    (
        KIND_T,
        &[
            [(0, -1), (0, 0), (0, 1), (1, 0)],
            [(-1, 0), (0, -1), (0, 0), (1, 0)],
            [(0, -1), (0, 0), (0, 1), (-1, 0)],
            [(-1, 0), (0, 0), (0, 1), (1, 0)],
        ],
    ),
    (
        KIND_J,
        &[
            [(0, -1), (0, 0), (0, 1), (1, 1)],
            [(-1, 0), (0, 0), (1, -1), (1, 0)],
            [(-1, -1), (0, -1), (0, 0), (0, 1)],
            [(-1, 0), (-1, 1), (0, 0), (1, 0)],
        ],
    ),
    (
        KIND_L,
        &[
            [(0, -1), (0, 0), (0, 1), (1, -1)],
            [(-1, -1), (-1, 0), (0, 0), (1, 0)],
            [(-1, 1), (0, -1), (0, 0), (0, 1)],
            [(-1, 0), (0, 0), (1, 0), (1, 1)],
        ],
    ),
    (
        KIND_Z,
        &[
            [(0, -1), (0, 0), (1, 0), (1, 1)],
            [(-1, 1), (0, 0), (0, 1), (1, 0)],
        ],
    ),
    (
        KIND_S,
        &[
            [(0, 0), (0, 1), (1, -1), (1, 0)],
            [(-1, 0), (0, 0), (0, 1), (1, 1)],
        ],
    ),
    (
        KIND_I,
        &[
            [(0, -2), (0, -1), (0, 0), (0, 1)],
            [(-2, 0), (-1, 0), (0, 0), (1, 0)],
        ],
    ),
    (KIND_O, &[[(0, -1), (0, 0), (1, -1), (1, 0)]]),
];

#[test]
fn pieces_come_in_and_turn_like_on_the_console() {
    let sorted = |mut cells: [(i32, i32); 4]| {
        cells.sort_unstable();
        cells
    };
    for (kind, positions) in POSITIONS {
        for clockwise in [true, false] {
            let mut piece = entering(kind);
            for turns in 0..=positions.len() {
                let position = if clockwise {
                    turns % positions.len()
                } else {
                    (positions.len() - turns) % positions.len()
                };
                let cells = positions[position].map(|(row, col)| (row, col + 5));
                assert_eq!(
                    sorted(piece.visible_cells()),
                    sorted(cells),
                    "{kind} after {turns} turns"
                );
                match turned(piece, clockwise) {
                    Some(next) => piece = next,
                    None => assert_eq!(kind, KIND_O),
                }
            }
        }
    }
}

#[test]
fn nothing_helps_a_piece_that_has_no_room_to_turn() {
    let mut run = start_at(0);
    run.game.board[BUFFER_HEIGHT + 1][5] = 1;
    // The T would need this cell, and it has no other way.
    run.game.current = Piece {
        rotation: 0,
        ..entering(KIND_T)
    };
    let piece = run.game.current;
    assert_eq!(run.tap(Action::RotateCw), []);
    assert_eq!(run.game.current, piece);
    // Against the wall, an upright I cannot lie down.
    let mut run = start_at(0);
    run.give(KIND_I);
    run.tap(Action::RotateCw);
    while run.tap(Action::Right) == [Event::Moved] {}
    assert_eq!(run.tap(Action::RotateCw), []);
}

/// How often each piece comes in 32 times, by the one before it. Both are in the order in which the
/// console counts them.
const CHANCES: [[u32; KIND_COUNT]; KIND_COUNT] = [
    [1, 5, 6, 5, 5, 5, 5],
    [6, 1, 5, 5, 5, 5, 5],
    [5, 6, 1, 5, 5, 5, 5],
    [5, 5, 5, 2, 5, 5, 5],
    [5, 5, 5, 5, 2, 5, 5],
    [6, 5, 5, 5, 5, 1, 5],
    [5, 5, 5, 5, 6, 5, 1],
];

#[test]
fn the_same_piece_rarely_comes_twice_in_a_row() {
    let mut rng = StdRng::seed_from_u64(5);
    let mut last = None;
    let mut counts = [[0u32; KIND_COUNT]; KIND_COUNT];
    for _ in 0..140_000 {
        let kind = draw(&mut rng, last);
        if let Some(last) = last {
            counts[last][kind] += 1;
        }
        last = Some(kind);
    }
    for (last, chances) in COUNTING_ORDER.into_iter().zip(CHANCES) {
        let total: u32 = counts[last].iter().sum();
        for (kind, chance) in COUNTING_ORDER.into_iter().zip(chances) {
            let share = f64::from(counts[last][kind]) / f64::from(total);
            let expected = f64::from(chance) / 32.0;
            assert!((share - expected).abs() < 0.01, "{last} {kind}: {share}");
        }
    }
}

#[test]
fn there_is_neither_hold_nor_hard_drop_nor_ghost() {
    let mut run = Run::new(GameMode::Classic, Settings::default());
    let (piece, next) = (run.game.current, run.game.next_queue.clone());
    for action in [Action::Hold, Action::HardDrop] {
        assert_eq!(run.tap(action), []);
    }
    assert_eq!((run.game.current, &run.game.next_queue), (piece, &next));
    let Settings {
        ghost, next_count, ..
    } = run.game.settings;
    assert_eq!((run.game.hold, ghost, next_count), (None, false, 1));
}

#[test]
fn a_piece_counts_from_when_it_comes_in() {
    let mut run = Run::new(GameMode::Classic, Settings::default());
    let kind = run.game.current.kind;
    let total = |game: &Game| (0..KIND_COUNT).map(|kind| game.dealt(kind)).sum::<u32>();
    assert_eq!((run.game.dealt(kind), total(&run.game)), (1, 1));
    run.drop();
    assert_eq!((run.game.dealt(kind), total(&run.game)), (1, 1));
    run.wait(frames(18));
    assert_eq!(total(&run.game), 2);
}

// ---------- falling and locking ----------

#[test]
fn pieces_fall_faster_with_the_level() {
    let table = [
        48, 43, 38, 33, 28, 23, 18, 13, 8, 6, 5, 5, 5, 4, 4, 4, 3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2,
        2, 1, 1,
    ];
    for (level, frames) in table.into_iter().enumerate() {
        let expected = f64::from(frames) / 60.0988;
        let actual = row_time(level as u32).as_secs_f64();
        assert!((actual - expected).abs() < 1e-6, "level {level}: {actual}");
    }
    // The same in a game.
    for level in [0, 5, 9, 19] {
        let mut run = start_at(level);
        let bottom = run.game.ghost().row;
        while run.game.current.row < bottom {
            run.wait(1);
        }
        let expected = f64::from(18 * table[level as usize]) / 60.0988;
        let actual = run.now.as_secs_f64();
        assert!((actual - expected).abs() < 0.02, "level {level}: {actual}");
    }
}

#[test]
fn a_piece_locks_as_soon_as_it_cannot_fall_any_further() {
    let mut run = start_at(0);
    while run.game.current != run.game.ghost() {
        run.wait(1);
    }
    // Moving and turning it does not give it any more time.
    let mut waited = 0;
    let mut events = Vec::new();
    while !is_locked(&events) {
        assert_eq!(run.tap(Action::Left), [Event::Moved]);
        assert_eq!(run.tap(Action::Right), [Event::Moved]);
        events = run.wait(10);
        waited += 10;
    }
    assert!((790..=810).contains(&waited), "{waited} ms");
}

#[test]
fn the_next_piece_comes_sooner_the_lower_the_last_one_has_come_to_rest() {
    let expected = [[18; 6].as_slice(), &[16; 4], &[14; 4], &[12; 4], &[10; 2]].concat();
    let delays = (0..20).map(|row| {
        let piece = entering(KIND_T).moved(row, 0);
        (entry_delay(&piece).as_secs_f64() * 60.0988).round() as u32
    });
    assert_eq!(delays.collect::<Vec<_>>(), expected);
    // The centre of an upright I is the third of its blocks.
    let upright = turned(entering(KIND_I), true).unwrap().moved(18, 0);
    assert_eq!(
        entry_delay(&upright),
        entry_delay(&entering(KIND_I)).mul_f64(10.0 / 18.0)
    );

    let mut run = start_at(0);
    run.drop();
    run.wait(frames(10) - 2);
    assert!(matches!(run.game.phase, Phase::Entry { .. }));
    run.wait(3);
    assert_eq!(run.game.phase, Phase::Falling);
}

#[test]
fn only_a_piece_that_locks_without_room_ends_the_game() {
    // There is something in the way of an O, but only in one of its columns.
    let blocked = || {
        let mut run = start_at(0);
        run.game.board[BUFFER_HEIGHT + 1][4] = 1;
        run.give(KIND_O);
        assert_eq!(run.game.phase, Phase::Falling);
        run
    };
    let mut run = blocked();
    assert_eq!(run.tap(Action::Right), [Event::Moved]);
    run.wait(frames(48));
    assert_eq!(run.game.phase, Phase::Falling);
    assert_eq!(run.game.current.row, BUFFER_HEIGHT as i32 + 1);

    let mut run = blocked();
    let before = run.game.dealt(KIND_O);
    assert_eq!(run.wait(frames(48) + 1), []);
    assert_eq!(
        (run.game.phase.clone(), run.game.next_deadline()),
        (Phase::Over, None)
    );
    assert_eq!(run.game.dealt(KIND_O), before);
}

#[test]
fn what_sticks_out_at_the_top_is_gone() {
    let mut run = start_at(0);
    for row in BUFFER_HEIGHT + 2..BOARD_HEIGHT {
        run.game.board[row][5] = 1;
    }
    run.give(KIND_I);
    run.tap(Action::RotateCw);
    assert_eq!(run.game.current.visible_cells()[0].0, -2);
    run.drop();
    assert!(!run.game.board.reaches_buffer());
    let column: Vec<_> = (0..3)
        .map(|row| run.game.board[BUFFER_HEIGHT + row][5])
        .collect();
    assert_eq!(column, [1, 1, 1]);
    assert_eq!(run.game.phase, Phase::Entry { since: run.now });
}

// ---------- points and levels ----------

#[test]
fn lines_count_for_the_level_that_they_have_led_to() {
    for (lines, base) in [(1, 40), (2, 100), (3, 300), (4, 1200)] {
        for (level, before, now_at) in [(0, 0, 0), (0, 9, 1), (4, 0, 4), (18, 129, 19)] {
            let mut run = start_at(level);
            run.game.lines = before;
            let action = run.clear(lines);
            assert_eq!(
                (action.points, run.game.score),
                (base * (now_at + 1), action.points)
            );
            assert_eq!(
                (action.spin, action.combo, action.all_clear),
                (Spin::None, 0, false)
            );
            assert_eq!(run.game.level, now_at);
        }
    }
    // Again and again, it is never worth more.
    let mut run = start_at(0);
    let points = [(); 3].map(|()| run.clear(4).points);
    assert_eq!(points, [1200, 1200, 2400]);
}

/// The program compares the level with the tens and hundreds of the lines, but takes these two decimal
/// digits for hexadecimal ones.
#[test]
fn levels_rise_when_the_console_thinks_so() {
    for start in 0..20 {
        let mut expected = start;
        for lines in 0..800 {
            if lines > 0 && lines % 10 == 0 {
                let digits = (lines / 10).to_string();
                let taken_for = u32::from_str_radix(&digits, 16).unwrap();
                expected += u32::from(expected < taken_for);
            }
            assert_eq!(level(start, lines), expected, "{lines} lines from {start}");
        }
    }
    let firsts = [0, 5, 9, 10, 15, 16, 18, 19]
        .map(|start| (0..).find(|&lines| level(start, lines) > start).unwrap());
    assert_eq!(firsts, [10, 60, 100, 100, 100, 110, 130, 140]);
}

#[test]
fn the_way_to_the_next_level_can_be_a_long_one() {
    let progress = |start, lines| {
        let mut run = start_at(start);
        run.game.lines = lines;
        Progress::of(&run.game).level
    };
    assert_eq!(progress(0, 5), Some(0.5));
    assert_eq!(progress(9, 50), Some(0.5));
    assert_eq!(progress(9, 100), Some(0.0));
    assert_eq!(progress(9, 107), Some(0.7));
}

#[test]
fn only_the_rows_of_the_last_push_count() {
    let mut run = start_at(0);
    run.press(Action::SoftDrop);
    run.wait(200);
    run.release(Action::SoftDrop);
    let left = run.game.ghost().row - run.game.current.row;
    assert!((5..18).contains(&left), "{left} rows left");
    run.press(Action::SoftDrop);
    let events = run.wait(1000);
    assert!(is_locked(&events));
    assert_eq!(run.game.score, left as u32);
    // The key is still down, but the next piece falls by itself.
    run.wait_for_lock();
    assert_eq!(run.game.score, left as u32);

    // Whoever lets go before it locks gets nothing.
    let mut run = start_at(0);
    run.press(Action::SoftDrop);
    while run.game.current != run.game.ghost() {
        run.wait(1);
    }
    run.release(Action::SoftDrop);
    run.wait_for_lock();
    assert_eq!(run.game.score, 0);
}

#[test]
fn a_fast_piece_can_reach_the_ground_before_the_last_push_counts() {
    for (level, rows, points) in [(29, 1, 0), (19, 1, 0), (18, 1, 1), (0, 1, 1), (0, 2, 2)] {
        let mut run = start_at(level);
        run.game.current = run.game.ghost().moved(-rows, 0);
        run.press(Action::SoftDrop);
        run.wait_for_lock();
        assert_eq!(run.game.score, points, "level {level}, {rows} rows");
    }
}

#[test]
fn full_rows_go_within_twenty_pictures() {
    let mut run = start_at(0);
    run.clear(2);
    run.wait(frames(17));
    assert!(run.game.clearing().is_some());
    run.wait(frames(3));
    assert!(run.game.clearing().is_none());
}

// ---------- keys ----------

#[test]
fn a_held_direction_slides_like_on_the_console() {
    let mut run = start_at(0);
    run.press(Action::Left);
    let mut columns = Vec::new();
    // After 16 pictures, and then after every six.
    for wait in [frames(16) - 2, 3, frames(6) - 3, 3, 50] {
        run.wait(wait);
        columns.push(5 - run.game.current.col);
    }
    assert_eq!(columns, [1, 2, 2, 3, 3]);
}

#[test]
fn a_slide_makes_up_for_a_program_that_wakes_up_late() {
    let mut run = start_at(0);
    while run.tap(Action::Left) == [Event::Moved] {}
    run.press(Action::Right);
    let late = ms(5);
    let mut now = run.now;
    while run.game.current.col < 8 {
        now = run.game.next_deadline().unwrap() + late;
        run.game.update(now);
    }
    // One column at once, one after 16 pictures, and five more.
    let expected = ms(frames(16 + 5 * 6)) + late;
    assert!(now.abs_diff(expected) <= ms(2), "{now:?}");
}

#[test]
fn the_charge_outlasts_the_piece() {
    let mut run = start_at(0);
    run.press(Action::Left);
    run.wait(600);
    assert_eq!(run.game.current.col, 1);
    run.drop();
    run.wait(frames(10) + 1);
    assert_eq!(run.game.phase, Phase::Falling);
    let entering = run.game.mode.new_piece(run.game.current.kind);
    assert_eq!(run.game.current, entering);
    // The console looks once per picture, so it begins with the next one.
    run.wait(frames(1));
    let shifted = run.game.mode.new_piece(run.game.current.kind).col - run.game.current.col;
    assert_eq!(shifted, 1);
    run.wait(frames(6));
    let shifted = run.game.mode.new_piece(run.game.current.kind).col - run.game.current.col;
    assert_eq!(shifted, 2);
}

/// How long it takes for a T to move that comes in while a direction is held.
fn wait_for_a_step(run: &mut Run) -> u32 {
    run.give(KIND_T);
    run.game.mind_charge(run.now);
    let mut waited = 0;
    while run.game.current.col == 5 {
        run.wait(1);
        waited += 1;
        assert!(waited < 1000, "it never moves");
    }
    waited
}

#[test]
fn a_direction_pressed_between_pieces_goes_on_where_it_was() {
    for held_ms in [0, 100, 200] {
        let mut run = start_at(0);
        run.press(Action::Right);
        run.wait(held_ms);
        run.release(Action::Right);
        // Other keys have nothing to do with it.
        for _ in 0..4 {
            run.tap(Action::RotateCw);
        }
        run.drop();
        // It does not matter which one it is, or how long it is held before there is a piece.
        run.press(Action::Left);
        run.wait(30);
        assert_eq!(run.game.current.col, 6);
        // The picture in which a key goes down does not count.
        let left = frames(16) - held_ms.saturating_sub(frames(1));
        let waited = wait_for_a_step(&mut run);
        assert!(waited.abs_diff(left) <= 1, "{waited} ms after {held_ms} ms");
    }
}

#[test]
fn at_a_wall_the_charge_is_complete() {
    let mut run = start_at(0);
    while run.tap(Action::Left) == [Event::Moved] {}
    // Another press against the wall is enough.
    run.press(Action::Left);
    run.drop();
    run.wait(30);
    let waited = wait_for_a_step(&mut run);
    assert!(waited.abs_diff(frames(1)) <= 1, "{waited} ms");
}

#[test]
fn a_held_direction_slips_into_the_first_gap() {
    let mut run = start_at(18);
    // A shaft, with an opening to the left that is just high enough.
    for row in BUFFER_HEIGHT..BOARD_HEIGHT {
        run.game.board[row][..4].fill(1);
    }
    for row in [FLOOR - 6, FLOOR - 5] {
        run.game.board[row][..4].fill(0);
    }
    run.game.current = Piece {
        col: 4,
        ..entering(KIND_O)
    };
    run.press(Action::Left);
    while run.game.current.col == 4 {
        run.wait(1);
        assert_eq!(run.game.phase, Phase::Falling);
    }
    assert_eq!(run.game.current.row, FLOOR as i32 - 6);
    // It does not make up for the time that it has waited.
    assert_eq!(run.game.current.col, 3);
    run.wait(20);
    assert_eq!(run.game.current.col, 3);
}

#[test]
fn a_turn_that_makes_room_does_not_make_up_for_the_time_before() {
    let mut run = start_at(0);
    // Something is in the way of a flat I, but only in one row.
    run.game.board[BUFFER_HEIGHT][2] = 1;
    run.give(KIND_I);
    let start = run.game.current.col;
    run.press(Action::Left);
    run.wait(300);
    assert_eq!(run.game.current.col, start);
    run.tap(Action::RotateCw);
    run.wait(frames(6) - 3);
    assert_eq!(run.game.current.col, start - 1);
    run.wait(4);
    assert_eq!(run.game.current.col, start - 2);
}

#[test]
fn a_piece_that_is_pushed_down_does_not_slide() {
    let mut run = start_at(0);
    run.press(Action::Left);
    run.wait(frames(10));
    run.press(Action::SoftDrop);
    run.wait(300);
    assert_eq!(run.game.current.col, 4);
    // The charge has waited.
    run.release(Action::SoftDrop);
    run.wait(frames(6) - 3);
    assert_eq!(run.game.current.col, 4);
    run.wait(4);
    assert_eq!(run.game.current.col, 3);
}

#[test]
fn a_thumb_cannot_be_in_two_places() {
    let mut run = start_at(0);
    run.press(Action::SoftDrop);
    run.wait(200);
    assert_eq!(run.press(Action::Right), [Event::Moved]);
    // It is not pushed any more, and that was not the last push before it locks.
    let row = run.game.current.row;
    run.wait(frames(30));
    assert_eq!(run.game.current.row, row);
    assert_eq!(run.game.current.col, 8);
    run.wait_for_lock();
    assert_eq!(run.game.score, 0);
}

#[test]
fn a_push_takes_a_piece_as_far_as_on_the_console() {
    // There, every second picture counts, but a tap that is shorter would not do anything at all.
    for (held, rows) in [(0, 1), (1, 1), (3, 1), (4, 2), (5, 2), (6, 3), (20, 10)] {
        let mut run = start_at(0);
        run.press(Action::SoftDrop);
        run.wait(frames(held));
        run.release(Action::SoftDrop);
        run.wait(100);
        let pushed = run.game.current.row - BUFFER_HEIGHT as i32;
        assert_eq!(pushed, rows, "after {held} pictures");
    }
}

#[test]
fn down_has_to_be_pressed_for_every_piece() {
    let mut run = start_at(0);
    run.press(Action::SoftDrop);
    let events = run.wait(1000);
    assert!(is_locked(&events));
    assert_eq!(run.game.phase, Phase::Falling);
    // The first row takes as long as ever.
    let row = run.game.current.row;
    assert_eq!(row, BUFFER_HEIGHT as i32);
    // As it is still held, the game does not have to hear of it again.
    assert!(!run.game.misses(Action::SoftDrop));
    run.release(Action::SoftDrop);
    run.press(Action::SoftDrop);
    run.wait(frames(6) + 1);
    assert_eq!(run.game.current.row, row + 3);
}

#[test]
fn keys_pressed_between_pieces_have_no_effect() {
    let mut run = start_at(0);
    run.drop();
    for action in [
        Action::Left,
        Action::RotateCw,
        Action::SoftDrop,
        Action::Hold,
    ] {
        assert_eq!(run.tap(action), []);
    }
    let next = run.game.next_queue[0];
    run.wait(frames(10) + 1);
    assert_eq!(run.game.current, entering(next));
}

/// Whatever other modes go by.
#[test]
fn only_the_level_is_up_to_the_player() {
    let mut rng = StdRng::seed_from_u64(8);
    let standard = Game::new(GameMode::Classic, &Settings::default()).settings;
    for _ in 0..20 {
        let settings = Settings {
            classic_level: 0,
            ..random_settings(&mut rng)
        };
        assert_eq!(Game::new(GameMode::Classic, &settings).settings, standard);
    }
}
