//! How whole games play out. Time only passes when a test says so.

mod classic;

use std::ops::Range;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

use super::field::Field;
use super::movement::LastMove;
use super::piece::*;
use super::*;

const ENTRY_MS: u32 = 100;
const CLEAR_MS: u32 = 300;
const FLOOR: usize = BOARD_HEIGHT - 1;

/// Fills the lowest line of an empty board with two I and an O, side by side. Returns the game time
/// at which it is full.
pub(crate) fn clear_first_line(game: &mut Game) -> Duration {
    let mut now = Duration::ZERO;
    for (kind, col) in [(KIND_I, 1), (KIND_I, 5), (KIND_O, 8)] {
        now += ms(400);
        game.update(now);
        game.current = Piece {
            col,
            ..Piece::new(kind)
        };
        put_down(game, now);
    }
    assert!(matches!(game.phase, Phase::Clearing { .. }));
    now
}

/// Locks the piece in play right below where it is.
pub(crate) fn put_down(game: &mut Game, now: Duration) -> Vec<Event> {
    let action = if game.mode == GameMode::Classic {
        // There is no quicker way than to push it against the ground.
        game.current = game.ghost();
        Action::SoftDrop
    } else {
        Action::HardDrop
    };
    let events = game.press(action, now);
    game.release(action, now);
    events
}

/// A game in which this has just happened.
pub(crate) fn after(mode: GameMode, action: ClearAction) -> Game {
    let mut game = Game::new(mode, &Settings::default());
    game.score = action.points;
    game.history.action = Some((action, Duration::ZERO));
    game
}

/// Drops pieces until the board has been emptied for the first time. Returns the game time at which
/// that has just happened.
pub(crate) fn fill_to_the_top(game: &mut Game) -> Duration {
    let mut now = Duration::ZERO;
    while game.last_stack().is_none_or(|(_, age)| !age.is_zero()) {
        now += ms(50);
        game.update(now);
        game.press(Action::HardDrop, now);
        assert!(now < Duration::from_secs(60), "it never gets there");
    }
    now
}

/// A match that has come to this board, whose last rows are given, and where a piece has just come in.
/// Every `#` is a block.
pub(crate) fn on_board(settings: &Settings, rows: &[[u8; BOARD_WIDTH]], kind: usize) -> Game {
    let mut game = Game::seeded(GameMode::Versus, settings, 1);
    for (row, cells) in (BOARD_HEIGHT - rows.len()..).zip(rows) {
        game.board[row] = cells.map(|cell| if cell == b'#' { GARBAGE_CELL } else { EMPTY });
    }
    game.spawn(kind);
    game
}

/// The default settings, except for one.
pub(crate) fn with_changed(setting: Setting) -> Settings {
    let mut settings = Settings::default();
    setting.adjust(&mut settings, true);
    if settings == Settings::default() {
        // That was the highest value.
        setting.adjust(&mut settings, false);
    }
    settings
}

fn no_anim() -> Settings {
    Settings {
        clear_delay_ms: 0,
        ..Settings::default()
    }
}

/// Settings where held keys repeat at these intervals.
fn repeating(slide_step_ms: u32, drop_step_ms: u32) -> Settings {
    Settings {
        handling: Handling {
            slide_step_ms,
            drop_step_ms,
            ..Handling::default()
        },
        ..no_anim()
    }
}

struct Run {
    game: Game,
    now: Duration,
}

impl Run {
    fn new(mode: GameMode, settings: Settings) -> Self {
        Self {
            game: Game::new(mode, &settings),
            now: Duration::ZERO,
        }
    }

    /// Lets time pass, a millisecond at a time.
    fn wait(&mut self, millis: u32) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..millis {
            self.now += ms(1);
            events.extend(self.game.update(self.now));
        }
        events
    }

    /// Lets time pass until something locks the piece in play. Returns how long that took.
    fn wait_for_lock(&mut self) -> Duration {
        let start = self.now;
        while !self.wait(1).iter().any(|e| matches!(e, Event::Locked(_))) {
            assert!(self.now - start < Duration::from_secs(60), "never locks");
        }
        self.now - start
    }

    fn press(&mut self, action: Action) -> Vec<Event> {
        self.game.press(action, self.now)
    }

    fn release(&mut self, action: Action) {
        self.game.release(action, self.now);
    }

    fn tap(&mut self, action: Action) -> Vec<Event> {
        let events = self.press(action);
        self.release(action);
        events
    }

    /// Puts a piece of the given kind into play.
    fn give(&mut self, kind: usize) {
        self.game.spawn(kind);
    }

    /// Lowers the piece in play to the ground without locking it.
    fn land(&mut self) {
        while self.game.current != self.game.ghost() {
            self.tap(Action::SoftDrop);
        }
    }

    /// Drops the piece in play. Returns what came of it.
    fn drop(&mut self) -> Lock {
        let events = put_down(&mut self.game, self.now);
        let lock = events.into_iter().find_map(|event| match event {
            Event::Locked(lock) => Some(lock),
            _ => None,
        });
        lock.expect("that locks the piece")
    }

    /// Fills the lowest rows except for a gap. One block on top of them prevents an all clear.
    fn fill(&mut self, rows: usize, gap: Range<usize>) {
        for row in BOARD_HEIGHT - rows..BOARD_HEIGHT {
            for col in (0..BOARD_WIDTH).filter(|col| !gap.contains(col)) {
                self.game.board[row][col] = 1;
            }
        }
        self.game.board[FLOOR - rows][0] = 1;
    }

    /// Clears `lines` lines at once with an upright I. Returns what came of it.
    fn clear(&mut self, lines: usize) -> ClearAction {
        self.game.board = Board::new();
        self.fill(lines, 5..6);
        self.give(KIND_I);
        self.tap(Action::RotateCw);
        self.drop().action.expect("lines were cleared")
    }

    /// Puts a piece into play that was turned on the floor, right below a block on its left.
    fn turn_on_the_floor(&mut self, kind: usize) {
        self.game.board = Board::new();
        self.game.board[FLOOR - 1][3] = 1;
        self.give(kind);
        self.game.current.row = FLOOR as i32;
        self.game.last_move = LastMove::Rotate { far_kick: false };
    }

    /// Leaves an I lying somewhere it does not clear anything.
    fn miss(&mut self) -> Lock {
        self.game.board = Board::new();
        self.give(KIND_I);
        self.drop()
    }

    fn garbage_rows(&self) -> usize {
        let rows = self.game.board.visible_rows();
        rows.iter()
            .filter(|row| row.contains(&GARBAGE_CELL))
            .count()
    }
}

fn attack(lines: u32) -> GarbageAttack {
    GarbageAttack {
        lines,
        hole_column: 0,
    }
}

// ---------- scoring ----------

#[test]
fn clears_score_by_the_number_of_lines() {
    for (lines, points) in [(1, 100), (2, 300), (3, 500), (4, 800)] {
        let mut run = Run::new(GameMode::Marathon, no_anim());
        let action = run.clear(lines);
        assert_eq!((action.lines, action.points), (lines as u32, points));
        assert_eq!(run.game.lines, lines as u32);
        assert!(run.game.score >= points);
    }
}

#[test]
fn points_grow_with_the_level() {
    let settings = Settings {
        level: 5,
        ..no_anim()
    };
    // The level of an opponent is worth something once it has lost.
    for (mode, points) in [(GameMode::Marathon, 500), (GameMode::Challenge, 100)] {
        assert_eq!(Run::new(mode, settings).clear(1).points, points);
    }
}

#[test]
fn back_to_back_needs_difficult_clears_in_a_row() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    assert!(!run.clear(4).back_to_back);
    run.miss();
    let again = run.clear(4);
    assert!(again.back_to_back);
    assert_eq!(again.points, 1200);
    // An ordinary clear ends the chain.
    assert!(!run.clear(1).back_to_back);
    assert!(!run.clear(4).back_to_back);

    // A T-spin without lines does not start one.
    let mut run = turned_on_the_floor(KIND_T);
    assert_eq!(run.drop().action.unwrap().spin, Spin::Mini);
    assert!(!run.clear(4).back_to_back);
}

#[test]
fn combo_counts_clears_in_a_row() {
    let mut run = Run::new(GameMode::Endless, no_anim());
    for combo in 0..4 {
        let action = run.clear(1);
        assert_eq!((action.combo, action.points), (combo, 100 + 50 * combo));
    }
    assert_eq!(run.miss().action, None);
    assert_eq!(run.clear(1).combo, 0);
}

#[test]
fn an_empty_board_is_an_all_clear() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.fill(1, 3..7);
    run.game.board[FLOOR - 1][0] = EMPTY;
    run.give(KIND_I);
    let action = run.drop().action.unwrap();
    assert!(action.all_clear);
    assert_eq!(action.points, 100 + 800);
    assert_eq!(run.game.tally().all_clears, 1);
}

/// What is called out is also what the statistics tell apart.
#[test]
fn every_kind_of_clear_is_counted() {
    let mut run = t_slot();
    run.tap(Action::RotateCw);
    run.drop();
    run.clear(4);
    // These two neither go on with the chain nor end it.
    run.miss();
    run.turn_on_the_floor(KIND_T);
    assert_eq!(run.drop().action.unwrap().spin, Spin::Mini);
    run.clear(4);
    run.clear(3);
    run.clear(4);
    run.clear(4);
    let tally = run.game.tally();
    assert_eq!(tally.clears, [0, 0, 1, 4]);
    assert_eq!(tally.t_spins, [0, 0, 1, 0]);
    assert_eq!(tally.mini_t_spins, [1, 0, 0]);
    assert_eq!((tally.back_to_backs, tally.longest_back_to_back), (3, 2));
    assert_eq!((tally.longest_combo, tally.all_clears), (3, 0));
}

/// A slot for a T-Spin Double, with an upright T already inside.
fn t_slot() -> Run {
    let mut run = Run::new(GameMode::Versus, no_anim());
    run.fill(2, 4..5);
    run.game.board[FLOOR - 1][3] = EMPTY;
    run.game.board[FLOOR - 1][5] = EMPTY;
    run.game.board[FLOOR - 2][3] = 1;
    run.give(KIND_T);
    run.game.current.rotation = 1;
    run.game.current.row = FLOOR as i32 - 1;
    run
}

#[test]
fn a_t_rotated_into_its_slot_is_a_t_spin() {
    let mut run = t_slot();
    assert_eq!(run.tap(Action::RotateCw), [Event::Rotated]);
    let lock = run.drop();
    let action = lock.action.unwrap();
    assert_eq!((action.spin, action.lines), (Spin::Full, 2));
    assert_eq!(action.points, 1200);
    assert_eq!(lock.attack.unwrap().lines, 4);
}

fn turned_on_the_floor(kind: usize) -> Run {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.turn_on_the_floor(kind);
    run
}

#[test]
fn a_t_spin_with_one_front_corner_open_is_a_mini() {
    let action = turned_on_the_floor(KIND_T).drop().action.unwrap();
    assert_eq!(
        (action.spin, action.lines, action.points),
        (Spin::Mini, 0, 100)
    );
}

#[test]
fn only_a_t_can_do_a_t_spin() {
    const KIND_L: usize = 5;
    assert_eq!(turned_on_the_floor(KIND_L).drop().action, None);
}

#[test]
fn a_t_that_moved_last_is_no_t_spin() {
    let mut run = turned_on_the_floor(KIND_T);
    run.tap(Action::Right);
    run.tap(Action::Left);
    assert_eq!(run.drop().action, None);

    // This one falls in between three blocks after it was turned.
    let mut run = Run::new(GameMode::Marathon, no_anim());
    for (row, col) in [(FLOOR - 2, 3), (FLOOR, 3), (FLOOR, 5)] {
        run.game.board[row][col] = 1;
    }
    run.give(KIND_T);
    run.tap(Action::RotateCw);
    assert_eq!(run.drop().action, None);
    assert_eq!(run.game.current.row, FLOOR as i32 - 1);
}

/// A "Fin": the T only gets into this hole with the last wall kick.
#[test]
fn a_t_spin_with_the_last_kick_is_never_a_mini() {
    let mut run = Run::new(GameMode::Versus, no_anim());
    for (row, cells) in [
        (35, "####......"),
        (36, "###......."),
        (37, "###.######"),
        (38, "###..#####"),
        (39, "###..#####"),
    ] {
        for (col, cell) in cells.bytes().enumerate() {
            run.game.board[row][col] = u8::from(cell == b'#');
        }
    }
    run.give(KIND_T);
    run.tap(Action::Right);
    run.land();
    run.tap(Action::Left);
    run.tap(Action::RotateCw);
    let lock = run.drop();
    let action = lock.action.unwrap();
    assert_eq!((action.spin, action.lines), (Spin::Full, 2));
    assert_eq!(lock.attack.unwrap().lines, 4);
}

#[test]
fn levels_rise_every_ten_lines_up_to_the_cap() {
    let settings = Settings {
        level_cap: Some(3),
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Endless, settings);
    let mut levels = Vec::new();
    for _ in 0..10 {
        run.clear(4);
        levels.push(run.game.level);
    }
    assert_eq!(levels, [1, 1, 2, 2, 3, 3, 3, 3, 3, 3]);

    // A start above the cap stays where it is.
    let settings = Settings {
        level: 7,
        ..settings
    };
    let mut run = Run::new(GameMode::Endless, settings);
    for _ in 0..4 {
        run.clear(4);
    }
    assert_eq!(run.game.level, 7);
}

#[test]
fn only_marathon_and_endless_have_rising_levels() {
    let settings = Settings {
        level: 5,
        ..no_anim()
    };
    for (mode, level) in [
        // Everybody has the same conditions in these two.
        (GameMode::Sprint, 1),
        (GameMode::Ultra, 1),
        // And nobody is in a hurry here.
        (GameMode::Zen, 1),
        // There, it takes a victory.
        (GameMode::Challenge, 5),
        (GameMode::Versus, 5),
    ] {
        let mut run = Run::new(mode, settings);
        for _ in 0..4 {
            run.clear(4);
        }
        assert_eq!(run.game.level, level, "{mode:?}");
    }
}

// ---------- the end of a game ----------

#[test]
fn the_clock_stops_when_the_goal_is_reached() {
    for (mode, goal, clear_delay_ms) in [
        (GameMode::Marathon, 150, 300),
        (GameMode::Sprint, 40, 300),
        (GameMode::Sprint, 40, 0),
    ] {
        let settings = Settings {
            clear_delay_ms,
            ..Settings::default()
        };
        let mut run = Run::new(mode, settings);
        run.game.lines = goal - 2;
        run.clear(1);
        assert!(!run.game.cleared());
        run.wait(700);
        run.clear(1);
        assert!(run.game.cleared());
        run.wait(CLEAR_MS + ENTRY_MS);
        assert_eq!(run.game.phase, Phase::Over);
        assert_eq!(run.game.elapsed(), ms(700));
    }
}

#[test]
fn ultra_ends_on_time() {
    let settings = Settings {
        ultra_time: 30,
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Ultra, settings);
    run.now = ms(29_999);
    run.game.update(run.now);
    assert_eq!(run.game.next_deadline(), Some(ms(30_000)));
    run.give(KIND_I);
    // The key arrives before anybody has noticed that the time is up.
    run.now = ms(30_000);
    let score = run.game.score;
    assert_eq!(run.press(Action::HardDrop), []);
    assert_eq!(run.game.score, score);
    assert_eq!(run.game.phase, Phase::Over);
    assert_eq!(run.game.time_remaining(), Some(Duration::ZERO));
}

/// Stacks blocks in the middle of the field, up to and including `top`.
fn tower(top: usize) -> Run {
    tower_in(GameMode::Marathon, top)
}

fn tower_in(mode: GameMode, top: usize) -> Run {
    let mut run = Run::new(mode, no_anim());
    for row in top..BOARD_HEIGHT {
        run.game.board[row][3..7].fill(1);
    }
    run
}

#[test]
fn a_piece_that_locks_above_the_field_ends_the_game() {
    let mut run = tower(BUFFER_HEIGHT);
    run.give(KIND_I);
    assert_eq!(run.game.phase, Phase::Falling);
    run.drop();
    assert_eq!(run.game.phase, Phase::Over);
}

#[test]
fn a_piece_above_the_field_can_still_get_away() {
    let mut run = tower(BUFFER_HEIGHT);
    run.give(KIND_O);
    for _ in 0..3 {
        run.tap(Action::Right);
    }
    run.drop();
    run.wait(ENTRY_MS);
    assert_eq!(run.game.phase, Phase::Falling);
}

/// A board on which only an O can appear, because the others need the column that is full.
fn no_room_but_for_an_o() -> Run {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    for row in BUFFER_HEIGHT - 2..BOARD_HEIGHT {
        run.game.board[row][3] = 1;
    }
    run
}

#[test]
fn the_held_piece_can_save_the_game() {
    for mode in [GameMode::Marathon, GameMode::Zen] {
        for (held, fits) in [(KIND_O, true), (KIND_I, false)] {
            let mut run = no_room_but_for_an_o();
            run.game.mode = mode;
            run.game.hold = Some(held);
            run.game.next_queue[0] = KIND_T;
            run.give(KIND_O);
            run.drop();
            run.tap(Action::Hold);
            let events = run.wait(ENTRY_MS);
            assert_eq!(run.game.current.kind, held);
            assert_eq!(run.game.hold, Some(KIND_T));
            let goes_on = fits || mode == GameMode::Zen;
            assert_eq!(run.game.phase == Phase::Falling, goes_on, "{mode:?}");
            // The stack only has to go if there is no other way.
            let emptied = events.iter().filter(|event| **event == Event::Emptied);
            assert_eq!(emptied.count(), usize::from(goes_on && !fits), "{mode:?}");
        }
    }
}

#[test]
fn a_piece_without_room_ends_the_game() {
    let mut run = tower(BUFFER_HEIGHT - 1);
    run.give(KIND_I);
    assert_eq!(run.game.phase, Phase::Over);
    assert_eq!(run.game.next_deadline(), None);
    assert_eq!(run.press(Action::HardDrop), []);

    // Turning it in advance does not help, even if there is room for it then.
    let mut run = no_room_but_for_an_o();
    run.game.next_queue[0] = KIND_I;
    run.game.phase = Phase::Entry { since: run.now };
    run.tap(Action::RotateCw);
    assert_eq!(run.wait(ENTRY_MS), []);
    assert_eq!(run.game.phase, Phase::Over);
}

#[test]
fn zen_goes_on_with_an_empty_board() {
    // What there is on the board and in the numbers once the stack has reached the top.
    let check = |run: &Run, events: &[Event], stack: [u8; BOARD_WIDTH]| {
        let game = &run.game;
        assert!(events.contains(&Event::Emptied), "{events:?}");
        assert_eq!(game.phase, Phase::Falling);
        assert_eq!((game.score, game.lines, game.level), (1234, 56, 1));
        assert_eq!(game.board, Board::new());
        assert_eq!(game.current.row, Piece::new(game.current.kind).row);
        assert!(!game.is_in_danger());
        let (rows, age) = game.last_stack().expect("there has been one");
        assert_eq!((rows[VISIBLE_HEIGHT - 1], age), (stack, Duration::ZERO));
    };
    let full = |top| {
        let mut run = tower_in(GameMode::Zen, top);
        (run.game.score, run.game.lines) = (1234, 56);
        assert!(run.game.last_stack().is_none() && !run.game.is_in_danger());
        run
    };
    let stack = [0, 0, 0, 1, 1, 1, 1, 0, 0, 0];

    // There is no room for the next piece.
    let mut run = full(BUFFER_HEIGHT - 1);
    run.game.phase = Phase::Entry { since: run.now };
    let mut events = run.wait(ENTRY_MS - 1);
    assert_eq!(events, []);
    events.extend(run.wait(1));
    check(&run, &events, stack);

    // Nor is there any for the piece that comes back from hold.
    let mut run = full(BUFFER_HEIGHT - 1);
    run.game.hold = Some(KIND_T);
    let events = run.press(Action::Hold);
    check(&run, &events, stack);
    assert_eq!(run.game.current.kind, KIND_T);

    // The piece itself has locked above the field.
    let mut run = full(BUFFER_HEIGHT);
    run.give(KIND_I);
    let mut events = run.tap(Action::HardDrop);
    assert_eq!(run.game.board, Board::new());
    let is_lock = |event: &Event| matches!(event, Event::Locked(_));
    let [lock, emptied] = [
        events.iter().position(is_lock),
        events.iter().position(|event| *event == Event::Emptied),
    ];
    assert!(lock < emptied, "{events:?}");
    let age = run.game.last_stack().map(|(_, age)| age);
    assert_eq!(age, Some(Duration::ZERO));
    events = run.wait(ENTRY_MS);
    assert_eq!((run.game.phase.clone(), events), (Phase::Falling, vec![]));
}

/// However badly somebody plays.
#[test]
fn zen_never_ends() {
    let mut rng = StdRng::seed_from_u64(3);
    for _ in 0..20 {
        let mut run = Run::new(GameMode::Zen, random_settings(&mut rng));
        let mut times_emptied = 0;
        for _ in 0..400 {
            let actions = [Action::Left, Action::Right, Action::RotateCw, Action::Hold];
            let mut events = run.tap(*actions.choose(&mut rng).unwrap());
            events.extend(run.tap(Action::HardDrop));
            run.now += Duration::from_secs(2);
            events.extend(run.game.update(run.now));
            times_emptied += events
                .iter()
                .filter(|event| **event == Event::Emptied)
                .count();
            assert_ne!(run.game.phase, Phase::Over);
            assert_eq!(run.game.level, 1);
        }
        assert!(times_emptied > 5, "{times_emptied}");
    }
}

// ---------- falling and locking ----------

#[test]
fn pieces_fall_as_fast_as_the_level_says() {
    for level in 1..=18 {
        let settings = Settings { level, ..no_anim() };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.give(KIND_I);
        run.game.current.row = 0;
        while run.game.current != run.game.ghost() {
            run.wait(1);
        }
        let n = f64::from(level - 1);
        let expected = (0.8 - n * 0.007).powf(n) * FLOOR as f64;
        let actual = run.now.as_secs_f64();
        assert!(
            (actual - expected).abs() < 0.02,
            "level {level}: {actual} s instead of {expected} s"
        );
    }
}

/// There, only the opponents get better and better.
#[test]
fn pieces_never_fall_faster_in_a_challenge() {
    let settings = Settings {
        level: 20,
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Challenge, settings);
    let row = run.game.current.row;
    run.wait(999);
    assert_eq!(run.game.current.row, row);
    run.wait(1);
    assert_eq!(run.game.current.row, row + 1);
}

#[test]
fn gravity_survives_any_level() {
    for level in [19, 20, 21, 115, 116, 117, 1000, u32::MAX] {
        let mut run = Run::new(GameMode::Endless, no_anim());
        run.game.level = level;
        run.give(KIND_I);
        run.wait(17);
        assert_eq!(run.game.current, run.game.ghost(), "level {level}");
    }
}

#[test]
fn a_suspended_game_does_not_make_up_for_the_lost_time() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    let row = run.game.current.row;
    run.now += Duration::from_secs(60);
    run.game.update(run.now);
    assert_eq!(run.game.current.row, row + 2);
}

#[test]
fn a_piece_locks_when_it_has_rested_for_the_lock_delay() {
    for (level, lock_delay_ms) in [(1, 100), (1, 500), (1, 2000), (10, 500), (20, 500)] {
        let settings = Settings {
            level,
            lock_delay_ms: Some(lock_delay_ms),
            ..no_anim()
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.give(KIND_O);
        run.land();
        assert_eq!(run.wait_for_lock(), ms(lock_delay_ms));

        // Landing by gravity is no different.
        run.wait(ENTRY_MS);
        run.give(KIND_O);
        while run.game.current != run.game.ghost() {
            run.wait(1);
        }
        assert_eq!(run.wait_for_lock(), ms(lock_delay_ms));
    }
}

#[test]
fn without_a_lock_delay_pieces_lock_on_landing() {
    let settings = Settings {
        lock_delay_ms: Some(0),
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    run.give(KIND_O);
    run.land();
    let events = run.game.update(run.now);
    assert!(matches!(events[..], [Event::Locked(_)]));
}

#[test]
fn with_an_unlimited_lock_delay_only_hard_drops_lock() {
    let settings = Settings {
        lock_delay_ms: None,
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    run.give(KIND_O);
    run.land();
    assert_eq!(run.wait(60_000), []);
    assert_eq!(run.game.current, run.game.ghost());
    run.drop();
}

#[test]
fn a_hard_drop_that_comes_too_late_spares_the_next_piece() {
    for entry_delay_ms in [0, 50, 100] {
        let settings = Settings {
            entry_delay_ms,
            ..no_anim()
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.land();
        run.wait_for_lock();
        run.wait(99);
        assert_eq!(run.tap(Action::HardDrop), []);
        run.wait(1);
        assert_eq!(run.game.phase, Phase::Falling);
        run.drop();
        // After a hard drop, another one is meant for the next piece.
        run.wait(entry_delay_ms);
        run.game.update(run.now);
        run.drop();
    }
}

#[test]
fn a_soft_drop_that_locks_can_come_too_late_as_well() {
    let settings = Settings {
        level: 10,
        lock_delay_ms: Some(0),
        entry_delay_ms: 0,
        ..repeating(33, 0)
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    run.wait_for_lock();
    run.wait(20);
    let piece = run.game.current;
    run.press(Action::SoftDrop);
    assert_eq!(run.wait(10), []);
    assert_eq!(run.game.current, piece);
    // If the key stays down, it is meant for this piece.
    assert!(run.wait_for_lock() < ms(167));
}

#[test]
fn moving_delays_the_lock_only_so_often() {
    // Turning a T on the floor kicks it up, so in the end it may have to fall once more.
    for (move_reset, at_least, at_most) in [(0, 500, 1600), (5, 900, 2100), (15, 1900, 3100)] {
        let settings = Settings {
            move_reset: Some(move_reset),
            ..no_anim()
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.give(KIND_T);
        run.land();
        let mut events = Vec::new();
        while !events.iter().any(|e| matches!(e, Event::Locked(_))) {
            run.tap(Action::RotateCw);
            events = run.wait(100);
            assert!(run.now < Duration::from_secs(30), "never locks");
        }
        let locked = run.now;
        assert!(
            (ms(at_least)..=ms(at_most)).contains(&locked),
            "{move_reset} resets: {locked:?}"
        );
    }
}

#[test]
fn turning_a_piece_on_the_ground_grants_no_further_resets() {
    // An I that stands on the floor and lies down later is no deeper than before.
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_I);
    run.tap(Action::RotateCw);
    run.land();
    let mut moves = 0;
    while !run.wait(480).iter().any(|e| matches!(e, Event::Locked(_))) {
        moves += 1;
        match moves {
            10 => {
                run.tap(Action::RotateCw);
                run.land();
            }
            n if n % 2 == 0 => _ = run.tap(Action::Left),
            _ => _ = run.tap(Action::Right),
        }
        assert!(moves < 20, "still in play after {:?}", run.now);
    }
}

#[test]
fn unlimited_resets_keep_a_piece_in_play() {
    let settings = Settings {
        move_reset: None,
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    run.give(KIND_T);
    for _ in 0..200 {
        run.tap(Action::RotateCw);
        assert!(!run.wait(100).iter().any(|e| matches!(e, Event::Locked(_))));
    }
}

#[test]
fn hold_swaps_once_per_piece() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_T);
    let next = run.game.next_queue[0];
    assert_eq!(run.tap(Action::Hold), [Event::Held]);
    assert_eq!((run.game.hold, run.game.current.kind), (Some(KIND_T), next));
    assert_eq!(run.tap(Action::Hold), []);
    run.drop();
    run.wait(ENTRY_MS);
    assert_eq!(run.tap(Action::Hold), [Event::Held]);
    assert_eq!(run.game.current.kind, KIND_T);
    assert_eq!(run.game.next_queue.len() as u32, MAX_NEXT_COUNT);

    let settings = Settings {
        hold_enabled: false,
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    assert_eq!(run.tap(Action::Hold), []);
    assert_eq!(run.game.hold, None);
}

#[test]
fn the_length_of_the_preview_does_not_change_what_comes() {
    let deal = |next_count| {
        let settings = Settings {
            next_count,
            ..no_anim()
        };
        let mut run = Run::new(GameMode::Endless, settings);
        run.game = Game::seeded(GameMode::Endless, &settings, 20);
        let mut kinds = Vec::new();
        for _ in 0..15 {
            kinds.push(run.game.current.kind);
            run.game.board = Board::new();
            run.drop();
            run.wait(ENTRY_MS);
        }
        kinds
    };
    assert_eq!(deal(0), deal(MAX_NEXT_COUNT));
}

#[test]
fn drops_score_per_row() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_I);
    run.tap(Action::SoftDrop);
    assert_eq!(run.game.score, 1);
    let rows = (run.game.ghost().row - run.game.current.row) as u32;
    run.drop();
    assert_eq!(run.game.score, 1 + 2 * rows);
}

// ---------- keys ----------

#[test]
fn every_tap_moves_one_column() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_O);
    let col = run.game.current.col;
    for taps in 1..=4 {
        assert_eq!(run.tap(Action::Left), [Event::Moved]);
        assert_eq!(run.game.current.col, col - taps);
        run.wait(20);
    }
}

#[test]
fn a_held_direction_slides_after_a_delay() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_O);
    let col = run.game.current.col;
    run.press(Action::Right);
    assert_eq!(run.game.current.col, col + 1);
    run.wait(166);
    assert_eq!(run.game.current.col, col + 1);
    run.wait(1);
    assert_eq!(run.game.current.col, col + 2);
    run.wait(32);
    assert_eq!(run.game.current.col, col + 2);
    run.wait(1);
    assert_eq!(run.game.current.col, col + 3);
    run.release(Action::Right);
    run.wait(300);
    assert_eq!(run.game.current.col, col + 3);
}

#[test]
fn only_keys_that_repeat_can_be_missed() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    for action in [Action::Left, Action::Right, Action::SoftDrop] {
        assert!(run.game.misses(action));
        run.press(action);
        assert!(!run.game.misses(action));
        run.release(action);
        assert!(run.game.misses(action));
    }
    assert!(!run.game.misses(Action::HardDrop));
}

#[test]
fn the_direction_pressed_last_wins() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_O);
    run.press(Action::Left);
    run.wait(200);
    run.press(Action::Right);
    run.wait(400);
    assert_eq!(run.game.current.col, 8);
    // Left is still down and takes over again.
    run.release(Action::Right);
    run.wait(300);
    assert_eq!(run.game.current.col, 0);
}

#[test]
fn a_direction_does_not_catch_up_when_it_takes_over() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_O);
    for _ in 0..4 {
        run.tap(Action::Right);
    }
    run.press(Action::Left);
    run.wait(170);
    run.press(Action::Right);
    let col = run.game.current.col;
    // As long as nothing is due, nobody calls `update`.
    run.now += ms(120);
    run.release(Action::Right);
    run.game.update(run.now);
    assert_eq!(run.game.current.col, col - 1);
}

#[test]
fn a_held_soft_drop_goes_on() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.give(KIND_O);
    run.press(Action::SoftDrop);
    run.wait(330);
    assert_eq!(run.game.score, 11);
    run.release(Action::SoftDrop);
    run.wait(330);
    assert_eq!(run.game.score, 11);
}

#[test]
fn a_slide_without_an_interval_ends_at_the_wall() {
    let mut run = Run::new(GameMode::Marathon, repeating(0, 33));
    run.give(KIND_O);
    run.press(Action::Right);
    run.wait(166);
    assert_eq!(run.game.current.col, Piece::new(KIND_O).col + 1);
    run.wait(1);
    assert_eq!(run.game.current.col, 8);
    run.press(Action::Left);
    run.wait(167);
    assert_eq!(run.game.current.col, 0);
    // Right is still down and takes over again.
    run.release(Action::Left);
    run.wait(1);
    assert_eq!(run.game.current.col, 8);

    // An upright I does not touch the wall that it was lying against.
    run.give(KIND_I);
    run.wait(1);
    run.tap(Action::RotateCw);
    run.wait(1);
    assert!(run.game.current.cells().iter().all(|(_, col)| *col == 9));
}

#[test]
fn how_soon_and_how_fast_a_piece_slides_is_up_to_the_player() {
    let mut run = Run::new(GameMode::Marathon, repeating(100, 33));
    run.give(KIND_O);
    run.press(Action::Left);
    run.game.settings.handling.slide_delay_ms = 50;
    run.press(Action::Right);
    let col = run.game.current.col;
    let mut columns = Vec::new();
    for wait in [49, 1, 99, 1] {
        run.wait(wait);
        columns.push(run.game.current.col - col);
    }
    assert_eq!(columns, [0, 1, 1, 2]);
}

/// The board has a cave at the bottom right that an O fits into. The O in play is held against the
/// block above the entrance and one row too high to go in.
fn cave(settings: Settings) -> Run {
    let mut run = Run::new(GameMode::Marathon, settings);
    run.press(Action::Right);
    run.wait(200);
    run.game.board[FLOOR - 2][5..].fill(1);
    run.game.current = Piece {
        row: FLOOR as i32 - 2,
        col: 3,
        ..Piece::new(KIND_O)
    };
    run
}

#[test]
fn a_slide_without_an_interval_goes_on_when_something_gives_way() {
    let mut run = cave(repeating(0, 33));
    run.wait(1);
    assert_eq!(run.game.current.col, 3);
    run.tap(Action::SoftDrop);
    run.wait(1);
    assert_eq!(run.game.current.col, 8);
}

#[test]
fn a_slide_without_an_interval_is_complete_before_the_piece_locks() {
    let settings = Settings {
        lock_delay_ms: Some(0),
        ..repeating(0, 33)
    };
    let mut run = cave(settings);
    run.wait_for_lock();
    for col in [8, 9] {
        assert_ne!(run.game.board[FLOOR][col], EMPTY);
    }
    assert_eq!(run.game.board[FLOOR][3], EMPTY);
}

#[test]
fn a_soft_drop_without_an_interval_ends_on_the_ground() {
    let mut run = Run::new(GameMode::Marathon, repeating(33, 0));
    run.give(KIND_O);
    let rows = run.game.ghost().row - run.game.current.row;
    // Terminals that do not report releases only have taps.
    assert_eq!(run.tap(Action::SoftDrop), []);
    assert_eq!(run.game.current, run.game.ghost());
    assert_eq!(run.game.score, rows as u32);
    // The piece can still be moved.
    assert_eq!(run.tap(Action::Left), [Event::Moved]);
    assert_eq!(run.wait_for_lock(), ms(500));
}

#[test]
fn without_intervals_a_piece_does_not_pass_a_gap() {
    for (soft_drop, col, row) in [(false, 8, FLOOR - 3), (true, 6, FLOOR - 1)] {
        let mut run = Run::new(GameMode::Marathon, repeating(0, 0));
        run.fill(2, 6..8);
        run.give(KIND_O);
        run.land();
        run.press(Action::Right);
        run.now += ms(200);
        // It does not matter that the direction has been due for longer.
        if soft_drop {
            run.press(Action::SoftDrop);
        }
        run.game.update(run.now);
        let piece = run.game.current;
        assert_eq!((piece.col, piece.bottom()), (col, row as i32 + 1));
    }
}

#[test]
fn a_direction_held_across_pieces_keeps_sliding() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.press(Action::Left);
    run.wait(200);
    run.drop();
    run.wait(ENTRY_MS + 40);
    assert_eq!(run.game.phase, Phase::Falling);
    let leftmost = run.game.current.cells().map(|(_, col)| col);
    assert_eq!(leftmost.into_iter().min(), Some(0));
}

#[test]
fn a_soft_drop_held_across_pieces_starts_at_the_top() {
    for (clear_delay_ms, drop_step_ms, seen_for) in [(0, 17, 33), (300, 33, 33), (0, 100, 100)] {
        let settings = Settings {
            clear_delay_ms,
            lock_delay_ms: Some(0),
            ..repeating(33, drop_step_ms)
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.fill(1, 3..7);
        run.give(KIND_I);
        run.press(Action::SoftDrop);
        run.wait_for_lock();
        let score = run.game.score;
        while run.game.phase != Phase::Falling {
            run.wait(1);
        }
        assert_eq!(run.game.current, Piece::new(run.game.current.kind));
        run.wait(seen_for - 1);
        assert_eq!(run.game.score, score);
        run.wait(1);
        assert_eq!(run.game.score, score + 1);
    }
}

#[test]
fn every_new_piece_is_seen_at_the_top() {
    let is_at_the_top = |game: &Game| game.current == Piece::new(game.current.kind);
    let mut run = Run::new(GameMode::Marathon, repeating(33, 0));
    run.press(Action::SoftDrop);
    for action in [Action::Hold, Action::HardDrop, Action::Hold] {
        assert!(!is_at_the_top(&run.game));
        run.tap(action);
        while run.game.phase != Phase::Falling {
            run.wait(1);
        }
        run.wait(32);
        assert!(is_at_the_top(&run.game), "{action:?}");
        run.wait(1);
        assert_eq!(run.game.current, run.game.ghost(), "{action:?}");
    }
}

#[test]
fn a_tap_does_not_put_down_several_pieces() {
    for slide_delay_ms in [17, 167, 333] {
        let mut settings = Settings {
            lock_delay_ms: Some(0),
            entry_delay_ms: 0,
            ..repeating(33, 0)
        };
        settings.handling.slide_delay_ms = slide_delay_ms;
        let mut run = Run::new(GameMode::Marathon, settings);
        let locks = |events: &[Event]| {
            events
                .iter()
                .filter(|e| matches!(e, Event::Locked(_)))
                .count()
        };
        run.press(Action::SoftDrop);
        assert_eq!(locks(&run.wait(166)), 1);
        // This is no longer a tap.
        assert_eq!(locks(&run.wait(20)), 1);
    }
}

#[test]
fn keys_pressed_between_pieces_apply_to_the_next_one() {
    for (clear_delay_ms, sideways, columns) in [(0, Action::Left, -2), (300, Action::Right, 2)] {
        let settings = Settings {
            clear_delay_ms,
            ..Settings::default()
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.clear(1);
        run.wait(10);
        run.game.next_queue = [KIND_O, KIND_T, KIND_T, KIND_T, KIND_T, KIND_T].into();
        for action in [
            sideways,
            sideways,
            Action::RotateCw,
            Action::Hold,
            Action::HardDrop,
        ] {
            assert_eq!(run.tap(action), []);
        }
        let events = run.wait(CLEAR_MS + ENTRY_MS);
        assert_eq!(events, [Event::Held, Event::Rotated, Event::Moved]);
        let spawn = Piece::new(KIND_T);
        assert_eq!(run.game.hold, Some(KIND_O));
        assert_eq!(run.game.current.kind, KIND_T);
        assert_eq!(run.game.current.rotation, 1);
        assert_eq!(run.game.current.col, spawn.col + columns);
    }
}

// ---------- line clears and garbage ----------

#[test]
fn full_rows_can_be_seen_before_they_go() {
    let mut run = Run::new(GameMode::Marathon, Settings::default());
    run.clear(2);
    for progress in [0.0, 0.25, 0.5, 0.75] {
        let expected = Some((&[FLOOR - 1, FLOOR][..], progress));
        assert_eq!(run.game.clearing(), expected);
        run.wait(CLEAR_MS / 4);
    }
    assert_eq!(run.game.clearing(), None);
    assert!(matches!(run.game.phase, Phase::Entry { .. }));
    run.wait(ENTRY_MS);
    assert_eq!(run.game.phase, Phase::Falling);
}

#[test]
fn delays_last_as_long_as_the_settings_say() {
    for (clear_delay_ms, entry_delay_ms) in [(0, 0), (0, 500), (100, 0), (700, 50), (1000, 100)] {
        let settings = Settings {
            clear_delay_ms,
            entry_delay_ms,
            ..Settings::default()
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        run.clear(1);
        let start = run.now;
        let mut clearing_ms = 0;
        run.game.update(run.now);
        while run.game.phase != Phase::Falling {
            clearing_ms += u32::from(run.game.clearing().is_some());
            run.wait(1);
        }
        assert_eq!(clearing_ms, clear_delay_ms);
        assert_eq!(run.now - start, ms(clear_delay_ms + entry_delay_ms));
    }
}

#[test]
fn an_attack_is_sent_once() {
    let mut run = Run::new(GameMode::Versus, no_anim());
    run.fill(2, 4..6);
    run.give(KIND_O);
    assert_eq!(run.drop().attack.unwrap().lines, 1);
    run.wait(ENTRY_MS);
    // Pieces that clear nothing neither attack again nor cancel anything.
    run.game.receive_attack(attack(3));
    for _ in 0..3 {
        run.give(KIND_O);
        assert_eq!(run.drop().attack, None);
        run.wait(500);
    }
    assert_eq!(run.garbage_rows(), 3);
}

#[test]
fn clears_cancel_pending_garbage_first() {
    let mut run = Run::new(GameMode::Versus, no_anim());
    run.game.receive_attack(attack(3));
    run.fill(4, 5..6);
    run.give(KIND_I);
    run.tap(Action::RotateCw);
    assert_eq!(run.drop().attack.unwrap().lines, 1);
    assert_eq!(run.game.pending_garbage(), 0);
    run.wait(500);
    assert_eq!(run.garbage_rows(), 0);
}

#[test]
fn garbage_rises_row_by_row() {
    let mut run = Run::new(GameMode::Versus, no_anim());
    run.game.receive_attack(attack(4));
    run.give(KIND_O);
    let events = run.tap(Action::HardDrop);
    assert_eq!(events.last(), Some(&Event::GarbageRising));
    for rows in 0..4 {
        assert_eq!(run.garbage_rows(), rows);
        assert_eq!(run.game.pending_garbage() as usize, 4 - rows);
        run.wait(40);
    }
    assert_eq!((run.garbage_rows(), run.game.pending_garbage()), (4, 0));
    // The entry delay has long passed by then, so the next piece does not have to wait.
    assert_eq!(run.game.phase, Phase::Falling);
}

#[test]
fn garbage_that_pushes_the_stack_out_ends_the_game() {
    let mut run = Run::new(GameMode::Versus, no_anim());
    run.game.board[BUFFER_HEIGHT + 2][0] = 1;
    run.game.receive_attack(attack(3));
    run.give(KIND_O);
    run.drop();
    run.wait(3 * 40);
    assert_eq!(run.game.phase, Phase::Over);
}

#[test]
fn no_attack_can_bury_the_game_itself() {
    let mut run = Run::new(GameMode::Versus, no_anim());
    for _ in 0..3 {
        run.game.receive_attack(attack(u32::MAX));
    }
    assert_eq!(run.game.pending_garbage() as usize, BOARD_HEIGHT);
    run.drop();
    run.wait(40 * BOARD_HEIGHT as u32);
    assert_eq!(run.game.phase, Phase::Over);
}

#[test]
fn every_victory_counts_as_much_as_the_opponent() {
    let settings = Settings {
        level: 3,
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Challenge, settings);
    run.wait(50);
    for (score, level) in [(30_000, 4), (70_000, 5)] {
        run.game.beat_opponent();
        assert_eq!((run.game.score, run.game.level), (score, level));
        assert_eq!(run.game.last_level_up(), Some(Duration::ZERO));
    }
}

#[test]
fn a_victory_takes_all_garbage_away() {
    let mut run = Run::new(GameMode::Challenge, no_anim());
    run.game.receive_attack(attack(4));
    run.give(KIND_O);
    run.drop();
    run.wait(2 * 40);
    run.game.receive_attack(attack(3));
    assert_eq!((run.garbage_rows(), run.game.pending_garbage()), (2, 5));
    run.game.beat_opponent();
    // It stays until the next piece comes in, but there is no more of it.
    assert_eq!((run.garbage_rows(), run.game.pending_garbage()), (2, 0));
    assert_eq!(run.game.last_attack(), None);
    run.wait(ENTRY_MS);
    assert_eq!(run.game.phase, Phase::Falling);
    assert_eq!(run.garbage_rows(), 0);
    let stack: Vec<_> = (0..BOARD_WIDTH)
        .map(|col| run.game.board[FLOOR][col])
        .collect();
    assert_eq!(stack, [0, 0, 0, 0, 2, 2, 0, 0, 0, 0]);
    // What the next one sends stays.
    run.game.receive_attack(attack(2));
    run.drop();
    run.wait(2 * 40 + ENTRY_MS);
    assert_eq!(run.game.phase, Phase::Falling);
    assert_eq!(run.garbage_rows(), 2);
}

/// Neither the piece in play nor full rows that are about to go may end up somewhere else.
#[test]
fn garbage_waits_for_the_next_piece_before_it_goes() {
    let mut run = Run::new(GameMode::Challenge, Settings::default());
    let with_garbage = |run: &mut Run| {
        run.game.board = Board::new();
        run.fill(1, 3..7);
        run.game.board.push_garbage(0);
        run.give(KIND_I);
        run.land();
        run.game.current
    };
    // On the ground.
    let piece = with_garbage(&mut run);
    run.game.beat_opponent();
    run.wait(1);
    assert_eq!((run.game.current, run.garbage_rows()), (piece, 1));

    // While the row flashes that the piece has filled.
    run.drop();
    assert!(matches!(run.game.phase, Phase::Clearing { .. }));
    run.wait(CLEAR_MS);
    assert_eq!((run.garbage_rows(), run.game.board[FLOOR - 1][0]), (1, 1));
    run.wait(ENTRY_MS);
    assert_eq!((run.garbage_rows(), run.game.board[FLOOR][0]), (0, 1));

    // The next piece may also come back from hold.
    with_garbage(&mut run);
    run.game.beat_opponent();
    run.tap(Action::Hold);
    assert_eq!(
        (run.game.phase.clone(), run.garbage_rows()),
        (Phase::Falling, 0)
    );
}

#[test]
fn nobody_loses_to_an_opponent_who_is_gone() {
    // The next one may have sent something by the time the piece locks.
    for (garbage, sent, is_over) in [(3, 0, false), (3, 4, false), (0, 0, true)] {
        let mut run = Run::new(GameMode::Challenge, no_anim());
        for row in BUFFER_HEIGHT + garbage..BOARD_HEIGHT {
            run.game.board[row][4] = 1;
        }
        for _ in 0..garbage {
            run.game.board.push_garbage(0);
        }
        // There is only room for it above the visible rows.
        run.give(KIND_O);
        run.game.beat_opponent();
        run.game.receive_attack(attack(sent));
        run.drop();
        run.wait(40 * sent + ENTRY_MS);
        assert_eq!(run.game.phase == Phase::Over, is_over, "{garbage} + {sent}");
        // It does not go together with the garbage of the last one.
        assert_eq!(run.game.pending_garbage(), sent);
    }
}

// ---------- the loop around it ----------

/// Everything that the menu offers can come up. The lowest values, which are the most dangerous ones,
/// often do.
pub(crate) fn random_settings(rng: &mut StdRng) -> Settings {
    let mut settings = Settings::default();
    for setting in Setting::all() {
        let up = rng.r#gen();
        for _ in 0..rng.gen_range(0..=20) {
            setting.adjust(&mut settings, up);
        }
    }
    settings
}

/// Whatever the player and the clock do, the game stays consistent, and it never asks to be
/// updated again right away, which would keep the processor busy for nothing.
#[test]
fn random_games_stay_consistent() {
    const ACTIONS: [Action; 7] = [
        Action::Left,
        Action::Right,
        Action::SoftDrop,
        Action::HardDrop,
        Action::RotateCw,
        Action::RotateCcw,
        Action::Hold,
    ];
    let mut rng = StdRng::seed_from_u64(20);
    for round in 0..150 {
        let mode = GameMode::ALL[round % GameMode::ALL.len()];
        let settings = random_settings(&mut rng);
        let mut run = Run::new(mode, settings);
        run.game = Game::seeded(mode, &settings, rng.r#gen());
        for _ in 0..600 {
            let step = [0, 1, 7, 16, 33, 100, 400, 5000];
            run.now += ms(*step.choose(&mut rng).unwrap());
            let action = *ACTIONS.choose(&mut rng).unwrap();
            match rng.gen_range(0..10) {
                0..=5 => drop(run.press(action)),
                6..=8 => run.release(action),
                _ => run.game.receive_attack(attack(rng.gen_range(0..6))),
            }
            let game = &mut run.game;
            game.update(run.now);
            match (&game.phase, game.next_deadline()) {
                (Phase::Over, deadline) => assert_eq!(deadline, None),
                (phase, deadline) => {
                    let deadline = deadline.expect("a running game goes on");
                    assert!(deadline > run.now, "busy loop in {phase:?}, {settings:?}");
                }
            }
            // On the console, a piece may still find some room as long as it does not lock.
            let is_stuck = mode == GameMode::Classic && !game.board.fits(&game.current);
            if game.phase == Phase::Falling && !is_stuck {
                assert!(game.board.fits(&game.current));
                assert!(game.board.fits(&game.ghost()));
                // The opponent has to work it out from the visible rows.
                let in_sight = game.current.visible_cells().iter().all(|cell| cell.0 >= 0);
                if in_sight || !game.board.reaches_buffer() {
                    let ghost = game.ghost().visible_cells();
                    assert!(game.snapshot().ghost_cells().eq(ghost));
                }
                assert!(game.board.full_rows().is_empty());
            }
            assert_eq!(game.next_queue.len() as u32, game.settings.next_count);
            assert_eq!(game.snapshot().board.len(), BOARD_WIDTH * VISIBLE_HEIGHT);
            if game.phase == Phase::Over {
                break;
            }
        }
    }
}

/// A long game with the same moves at the same times, and what can be seen of it after each piece.
fn recorded(mode: GameMode, settings: &Settings) -> Vec<(BoardSnapshot, u32, Option<Duration>)> {
    let mut run = Run {
        game: Game::seeded(mode, settings, 1),
        now: Duration::ZERO,
    };
    let mut seen = Vec::new();
    // Beyond every goal, time limit and level cap.
    while run.game.phase != Phase::Over && run.game.lines < 200 {
        run.clear(1);
        run.wait(900);
        let game = &run.game;
        seen.push((game.snapshot(), game.level, game.next_deadline()));
    }
    seen
}

/// Otherwise a game could be anything but standard, and still count for the leaderboard.
#[test]
fn settings_only_have_an_effect_on_the_modes_that_offer_them() {
    let modes = GameMode::ALL.map(|mode| (mode, Setting::for_mode(mode).concat()));
    let solo = modes.iter().filter(|(mode, _)| *mode != GameMode::Versus);
    // Except for Classic, where next to nothing is up for choice.
    let modern = solo.clone().filter(|(mode, _)| *mode != GameMode::Classic);
    let everywhere = |setting| modern.clone().all(|(_, offered)| offered.contains(setting));
    for (mode, offered) in solo.clone() {
        let standard = recorded(*mode, &Settings::default());
        for setting in solo.clone().flat_map(|(_, offered)| offered) {
            if !everywhere(setting) {
                let has_effect = recorded(*mode, &with_changed(*setting)) != standard;
                assert_eq!(
                    has_effect,
                    offered.contains(setting),
                    "{mode:?}, {setting:?}"
                );
            }
        }
    }
}

#[test]
fn every_mode_goes_on_after_a_line_clear() {
    for mode in GameMode::ALL {
        let mut run = Run::new(mode, no_anim());
        run.clear(4);
        // How long it takes until the next piece is there, and then for its first row.
        let (entry_ms, row_ms) = match mode {
            GameMode::Classic => (475, 799),
            _ => (ENTRY_MS, 1000),
        };
        run.wait(entry_ms);
        let spawn = mode.new_piece(run.game.current.kind);
        run.wait(row_ms - 1);
        assert_eq!(
            (&run.game.phase, run.game.current),
            (&Phase::Falling, spawn)
        );
        run.wait(1);
        assert_eq!(run.game.current.row, spawn.row + 1, "{mode:?}");
        let (action, age) = run.game.last_action().unwrap();
        assert_eq!((action.lines, age), (4, ms(entry_ms + row_ms)));
    }
}

#[test]
fn pieces_turn_both_ways() {
    for srs_enabled in [true, false] {
        let settings = Settings {
            srs_enabled,
            ..no_anim()
        };
        let mut run = Run::new(GameMode::Marathon, settings);
        for kind in (0..KIND_COUNT).filter(|&kind| kind != KIND_O) {
            run.give(kind);
            for (action, rotation) in [
                (Action::RotateCw, 1),
                (Action::RotateCcw, 0),
                (Action::RotateCcw, 3),
            ] {
                run.tap(action);
                let turned = Piece {
                    rotation,
                    ..Piece::new(kind)
                };
                assert_eq!(run.game.current, turned);
            }
        }
        run.give(KIND_O);
        assert_eq!(run.tap(Action::RotateCw), []);
        // An I that stands at the wall only gets away from it with a kick of its own.
        run.give(KIND_I);
        run.tap(Action::RotateCcw);
        while run.tap(Action::Left) == [Event::Moved] {}
        let col = run.game.current.col;
        run.tap(Action::RotateCw);
        let kicked = run.game.current.col - col;
        assert_eq!(kicked, if srs_enabled { 1 } else { 0 });
    }
}

#[test]
fn shifting_on_the_ground_delays_the_lock_only_so_often() {
    let settings = Settings {
        move_reset: Some(3),
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    // The way through the air to this ledge does not count.
    run.game.board[BUFFER_HEIGHT + 1][8..].fill(1);
    run.give(KIND_O);
    for _ in 0..3 {
        run.tap(Action::Right);
    }
    for action in [Action::Right, Action::Left, Action::Right] {
        run.wait(400);
        run.tap(action);
    }
    run.wait(400);
    run.tap(Action::Left);
    assert_eq!(run.wait_for_lock(), ms(100));
}

#[test]
fn a_piece_does_not_lock_in_the_air() {
    let settings = Settings {
        move_reset: Some(0),
        ..no_anim()
    };
    let mut run = Run::new(GameMode::Marathon, settings);
    run.game.board[BUFFER_HEIGHT + 1][4] = 1;
    run.give(KIND_O);
    run.wait(400);
    run.tap(Action::Right);
    assert_eq!(run.wait(500), []);
    while run.game.current != run.game.ghost() {
        assert_eq!(run.wait(1), []);
    }
    assert_eq!(run.wait_for_lock(), ms(500));
}

#[test]
fn a_piece_that_appears_on_top_of_the_stack_locks_there() {
    let mut run = tower(BUFFER_HEIGHT);
    run.give(KIND_I);
    assert_eq!(run.wait_for_lock(), ms(500));
}

#[test]
fn a_piece_may_stick_out_of_the_field() {
    let mut run = Run::new(GameMode::Marathon, no_anim());
    run.game.board[BUFFER_HEIGHT + 3][9] = 1;
    run.give(KIND_I);
    run.tap(Action::RotateCw);
    while run.tap(Action::Right) == [Event::Moved] {}
    run.drop();
    run.wait(ENTRY_MS);
    assert_eq!(run.game.phase, Phase::Falling);
}

/// Both players' screens, and the network protocol, tell the pieces apart by these numbers.
#[test]
fn a_locked_piece_leaves_its_number_on_the_board() {
    for kind in 0..KIND_COUNT {
        let mut run = Run::new(GameMode::Marathon, no_anim());
        run.give(kind);
        assert_eq!(run.game.snapshot().current_kind, kind);
        assert!(run.tap(Action::HardDrop).contains(&Event::HardDropped));
        let board = run.game.snapshot().board;
        let mut cells = board.into_iter().filter(|&cell| cell != EMPTY);
        assert!(cells.by_ref().take(4).eq([kind as u8 + 1; 4]) && cells.next().is_none());
    }
}

#[test]
fn a_new_level_is_announced_once() {
    let mut run = Run::new(GameMode::Endless, no_anim());
    run.game.lines = 9;
    run.fill(1, 3..7);
    run.give(KIND_I);
    assert!(run.drop().level_up);
    assert!(!run.miss().level_up);
}
