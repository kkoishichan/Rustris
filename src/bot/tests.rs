//! What a bot plans is what happens, whatever the board and the rules are.

use rand::seq::SliceRandom;

use super::paths::{Paths, Placement};
use super::search::Outcome;
use super::*;
use crate::game::tests::{on_board, random_settings};
use crate::game::{
    BOARD_HEIGHT, BOARD_WIDTH, ClearAction, Handling, KIND_COUNT, KIND_I, KIND_S, KIND_T, Lock,
    Piece, Spin, VISIBLE_HEIGHT,
};

type Row = [u8; BOARD_WIDTH];

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// Knows as much as a bot of this level, but does not think for long.
fn hasty(level: u32) -> Skill {
    Skill {
        width: 3.0,
        depth: 3.0,
        ..Skill::of(level)
    }
}

/// The same without mistakes.
fn sure(level: u32) -> Skill {
    Skill {
        slips: 0.0,
        ..hasty(level)
    }
}

/// A bot in a game that has come to this board, with a new piece in play.
fn bot_on(rows: &[Row], kind: usize, settings: &Settings, skill: Skill) -> Bot {
    let mut bot = Bot::with_skill(skill, settings, 1);
    bot.game = on_board(&bot.game.settings, rows, kind);
    bot.plan = None;
    bot
}

/// An I in the gap clears four of these lines.
const TETRIS: [Row; 5] = [
    *b"####.#####",
    *b"####.#####",
    *b"####.#####",
    *b"####.#####",
    *b".#########",
];

/// So many rows with gaps of all kinds, among them slots for T-spins.
fn random_rows(rng: &mut StdRng, count: usize) -> Vec<Row> {
    const GAPS: [&[&[u8]]; 6] = [
        &[b"#..", b"...", b"#.#"],
        &[b"..#", b"...", b"#.#"],
        &[b"#..", b"#.#", b"..#", b"#.#"],
        &[b".##", b".##", b"..#"],
        &[b"...."],
        &[b".#."],
    ];
    let mut rows = Vec::new();
    while rows.len() < count {
        let col = rng.gen_range(0..=BOARD_WIDTH - 4);
        for gap in *GAPS.choose(rng).unwrap() {
            let mut row = [b'#'; BOARD_WIDTH];
            row[col..][..gap.len()].copy_from_slice(gap);
            rows.push(row);
        }
    }
    rows.truncate(count);
    rows
}

fn random_attack(rng: &mut StdRng) -> GarbageAttack {
    GarbageAttack {
        lines: rng.gen_range(1..=4),
        hole_column: rng.gen_range(0..BOARD_WIDTH),
    }
}

fn lock_among(events: &[Event]) -> Option<&Lock> {
    events.iter().find_map(|event| match event {
        Event::Locked(lock) => Some(lock),
        _ => None,
    })
}

/// Checks that a piece has done what was expected of it.
fn assert_as_expected(lock: &Lock, expected: Outcome, pending: u32) {
    let sent = expected.attack.saturating_sub(pending);
    let action = expected.action.map(|action| ClearAction { sent, ..action });
    assert_eq!(lock.action, action);
    assert_eq!(lock.attack.as_ref().map_or(0, |attack| attack.lines), sent);
}

/// If there is no time for something, it does not count as a way.
#[test]
fn every_way_ends_where_it_should() {
    let mut rng = StdRng::seed_from_u64(1);
    let (mut spins, mut clears, mut ends) = (0, 0, 0);
    for round in 0..100 {
        let settings = Settings {
            srs_enabled: round % 3 > 0,
            // Often, there is only time for a single key on the ground.
            lock_delay_ms: [Some(0), Some(100), Some(100), None][round % 4],
            move_reset: [Some(0), Some(1), None][round / 4 % 3],
            clear_delay_ms: 0,
            entry_delay_ms: 500,
            ..Settings::default()
        };
        // On a high stack, gravity would get in the way of slow fingers.
        let height = round % (VISIBLE_HEIGHT + 1);
        let key = if height > 12 { 1 } else { 50 };
        let skill = Skill {
            think: ms(key),
            key: ms(key),
            ..sure(12)
        };
        let rows = random_rows(&mut rng, height);
        for kind in [KIND_T, rng.gen_range(0..KIND_COUNT)] {
            let new_piece = || {
                let mut bot = bot_on(&rows, kind, &settings, skill);
                let question = bot.question().expect("a new piece is in play");
                (bot, question)
            };
            let (_, question) = new_piece();
            let paths = Paths::new(&question.situation.grid, question.piece, question.reach);
            for placement in &paths.placements {
                let (mut bot, question) = new_piece();
                bot.plan = Some(Plan {
                    keys: paths.keys(placement).into(),
                    target: Some(*placement),
                });
                let mut steps = (1..100).map(|step| bot.advance(ms(100 * step)));
                let events = steps.find(|events| lock_among(events).is_some());
                let events = events.expect("there was enough time");
                let mut situation = question.situation;
                let expected = situation.lock(placement);
                spins += u32::from(placement.spin != Spin::None);
                clears += u32::from(expected.action.is_some());
                ends += u32::from(expected.is_over);
                assert_eq!(bot.game.phase == Phase::Over, expected.is_over);
                assert_eq!(Grid::new(bot.game.field()), situation.grid);
                assert_as_expected(lock_among(&events).unwrap(), expected, 0);
            }
        }
    }
    let counts = (spins, clears, ends);
    assert!(spins > 50 && clears > 200 && ends > 10, "{counts:?}");
}

/// However somebody presses the keys, a bot knows the place that they lead to.
#[test]
fn no_place_is_missed() {
    const KEYS: [Action; 5] = [
        Action::Left,
        Action::Right,
        Action::RotateCw,
        Action::RotateCcw,
        Action::SoftDrop,
    ];
    let cells = |piece: &Piece| {
        let mut cells = piece.cells();
        cells.sort_unstable();
        cells
    };
    let mut rng = StdRng::seed_from_u64(2);
    for round in 0..150 {
        let settings = Settings {
            srs_enabled: round % 3 > 0,
            handling: Handling {
                drop_step_ms: 0,
                ..Handling::default()
            },
            ..Settings::default()
        };
        let rows = random_rows(&mut rng, round % 15);
        let kind = rng.gen_range(0..KIND_COUNT);
        let new_piece = || on_board(&settings, &rows, kind);
        let grid = Grid::new(new_piece().field());
        let reach = Reach {
            has_kicks: settings.srs_enabled,
            keys_on_ground: u32::MAX,
        };
        let paths = Paths::new(&grid, new_piece().current, reach);
        for _ in 0..30 {
            let mut game = new_piece();
            for _ in 0..rng.gen_range(0..12) {
                let key = *KEYS.choose(&mut rng).unwrap();
                game.press(key, Duration::ZERO);
                game.release(key, Duration::ZERO);
            }
            let events = game.press(Action::HardDrop, Duration::ZERO);
            let action = lock_among(&events).and_then(|lock| lock.action.as_ref());
            let spin = action.map_or(Spin::None, |action| action.spin);
            let leads_there = |place: &&Placement| cells(&place.piece) == cells(&game.current);
            let best = paths
                .placements
                .iter()
                .filter(leads_there)
                .map(|place| place.spin)
                .max();
            assert!(best >= Some(spin), "{best:?} instead of {spin:?}");
        }
    }
}

/// Every key takes a piece one column further below the overhang.
#[test]
fn it_only_slides_as_far_as_there_is_time_for() {
    let rows = [*b".......###", *b".........."];
    let game = on_board(&Settings::default(), &rows, KIND_I);
    let grid = Grid::new(game.field());
    for keys_on_ground in 0..=3 {
        let reach = Reach {
            has_kicks: false,
            keys_on_ground,
        };
        let paths = Paths::new(&grid, game.current, reach);
        let cells = paths
            .placements
            .iter()
            .flat_map(|place| place.piece.cells());
        let floor = BOARD_HEIGHT as i32 - 1;
        let farthest = cells
            .filter(|(row, _)| *row == floor)
            .map(|(_, col)| col)
            .max();
        assert_eq!(farthest, Some(6 + keys_on_ground as i32));
    }
}

#[test]
fn it_takes_what_is_there_to_be_taken() {
    let t_spin = [*b"###.......", *b"##...#####", *b"###.######"];
    let all_clear = [*b"###....###"];
    for (rows, kind, keys, spin, lines) in [
        (&TETRIS[..], KIND_I, 1, Spin::None, 4),
        (&t_spin, KIND_T, 4, Spin::Full, 2),
        (&all_clear, KIND_I, 0, Spin::None, 1),
    ] {
        let mut bot = bot_on(rows, kind, &Settings::default(), sure(12));
        bot.decide();
        assert_eq!(bot.plan.as_ref().unwrap().keys.len(), keys);
        let events = bot.advance(ms(2000));
        let lock = lock_among(&events).expect("there was enough time");
        let action = lock.action.as_ref().expect("lines were cleared");
        assert_eq!((action.spin, action.lines), (spin, lines));
        assert_eq!(action.all_clear, rows.len() == 1);
    }
}

#[test]
fn it_waits_for_a_tetris_unless_garbage_would_bury_it() {
    for (garbage, lines) in [(0, 0), (19, 3)] {
        let mut bot = bot_on(&TETRIS[..3], KIND_I, &Settings::default(), sure(12));
        bot.receive_attack(GarbageAttack {
            lines: garbage,
            hole_column: 0,
        });
        let question = bot.question().unwrap();
        let target = question.answer().target.unwrap();
        let mut grid = question.situation.grid;
        assert_eq!(grid.lock(&target.piece), lines);
    }
}

#[test]
fn it_only_uses_hold_where_it_can() {
    for (hold_enabled, hold_used) in [(true, false), (true, true), (false, false)] {
        let settings = Settings {
            hold_enabled,
            ..Settings::default()
        };
        let mut bot = bot_on(&TETRIS, KIND_S, &settings, sure(12));
        bot.game.hold = Some(KIND_I);
        bot.game.hold_used = hold_used;
        let plan = bot.question().unwrap().answer();
        let can_hold = hold_enabled && !hold_used;
        assert_eq!(plan.keys.contains(&Action::Hold), can_hold);
    }
}

/// There is so much garbage that they do not take long. The first ones are slow, and pieces fall on
/// before they are done with them.
#[test]
fn whole_games_go_as_planned() {
    let mut rng = StdRng::seed_from_u64(3);
    let mut pieces = 0;
    for level in [1, 3, 5, 7, 9, 12] {
        let mut bot = Bot::with_skill(hasty(level), &Settings::default(), 3);
        let mut board = None;
        while let Some(due) = bot.next_deadline() {
            if rng.gen_bool(0.01) {
                bot.receive_attack(random_attack(&mut rng));
            }
            let question = bot.question();
            let target = bot.plan.as_ref().and_then(|plan| plan.target);
            let events = bot.advance(due);
            if events.contains(&Event::HardDropped) {
                let lock = lock_among(&events).expect("a hard drop locks a piece");
                let mut situation = question.expect("a piece is in play").situation;
                let pending = situation.pending;
                let grid = situation.grid;
                assert_eq!(board.take().unwrap_or(grid), grid);
                let expected = situation.lock(&target.expect("it knows what it does"));
                // Nobody knows what garbage looks like before it is there.
                if pending == 0 || lock.action.as_ref().is_some_and(|action| action.lines > 0) {
                    assert_eq!(bot.game.pending_garbage(), situation.pending);
                    board = Some(situation.grid);
                }
                assert_as_expected(lock, expected, pending);
                pieces += 1;
            } else if lock_among(&events).is_some() {
                board = None;
            }
        }
    }
    assert!(pieces > 100, "{pieces}");
}

/// Also when the stack is at the very top.
#[test]
fn it_plays_on_under_all_rules() {
    let mut rng = StdRng::seed_from_u64(4);
    let mut pieces = 0;
    for _ in 0..150 {
        let settings = random_settings(&mut rng);
        let height = rng.gen_range(0..=VISIBLE_HEIGHT);
        let rows = random_rows(&mut rng, height);
        let level = *[1, 3, 8, 15, u32::MAX].choose(&mut rng).unwrap();
        let skill = Skill {
            depth: rng.gen_range(1.0..3.0),
            ..hasty(level)
        };
        let mut bot = bot_on(&rows, rng.gen_range(0..KIND_COUNT), &settings, skill);
        let mut now = Duration::ZERO;
        let mut last_lock = now;
        for _ in 0..80 {
            now += ms(*[0, 1, 16, 100, 1000].choose(&mut rng).unwrap());
            if rng.gen_bool(0.03) {
                bot.receive_attack(random_attack(&mut rng));
            }
            if rng.gen_bool(0.001) {
                // Somebody cheats, and buries the whole board.
                bot.receive_attack(GarbageAttack {
                    lines: 100,
                    hole_column: 0,
                });
            }
            if lock_among(&bot.advance(now)).is_some() {
                last_lock = now;
                pieces += 1;
            }
            if bot.game.phase == Phase::Over {
                break;
            }
            assert!(now - last_lock < ms(60_000), "stuck with {settings:?}");
        }
    }
    assert!(pieces > 1000, "{pieces}");
}

/// If nobody knows what comes next, hold still gives it a choice. Without that, it leaves room for all
/// kinds of pieces.
#[test]
fn it_gets_by_with_little_to_see() {
    for hold_enabled in [true, false] {
        let settings = Settings {
            next_count: 0,
            hold_enabled,
            ..Settings::default()
        };
        let mut bot = Bot::with_skill(sure(12), &settings, 5);
        for frame in 0..1250 {
            bot.advance(ms(16 * frame));
        }
        assert_eq!(bot.game.hold.is_some(), hold_enabled);
        let height = BOARD_HEIGHT as i32 - Grid::new(bot.game.field()).top();
        assert!(bot.game.lines > 10 && height < 12);
    }
}

/// Two bots against each other. Returns whether the first one wins.
fn wins(skills: [Skill; 2], seed: u64) -> bool {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut bots = skills.map(|skill| Bot::with_skill(skill, &Settings::default(), rng.r#gen()));
    for frame in 1..100_000 {
        for side in 0..2 {
            let events = bots[side].advance(ms(16 * frame));
            if let Some(attack) = lock_among(&events).and_then(|lock| lock.attack.as_ref()) {
                bots[1 - side].receive_attack(GarbageAttack {
                    // Games take it from an rng that has no seed.
                    hole_column: rng.gen_range(0..BOARD_WIDTH),
                    ..*attack
                });
            }
            if bots[side].game.phase == Phase::Over {
                return side == 1;
            }
        }
    }
    unreachable!("nobody has lost")
}

#[test]
fn a_strong_bot_beats_a_weak_one() {
    for seed in 0..3 {
        assert!(wins([hasty(7), hasty(2)], seed));
        assert!(!wins([hasty(1), hasty(5)], seed));
    }
}

/// Fast fingers are not everything. Both bots play each match from either side, so if they were equally
/// good, each of them would win half of them.
#[test]
fn it_is_worth_it_to_think_ahead() {
    let clever = Skill::of(12);
    let dull = Skill {
        width: 1.0,
        depth: 1.0,
        ..clever
    };
    let on_the_left = (0..4).filter(|&seed| wins([clever, dull], seed));
    let on_the_right = (0..4).filter(|&seed| !wins([dull, clever], seed));
    let victories = on_the_left.count() + on_the_right.count();
    assert!(victories > 5, "{victories} of 8");
}

/// Gravity does not wait for anybody.
#[test]
fn it_thinks_again_if_a_piece_has_fallen_too_far() {
    // The way to the right leads over a wall.
    let rows = [*b".......#.."; 18];
    let mut bot = bot_on(&rows, KIND_I, &Settings::default(), sure(12));
    let question = bot.question().unwrap();
    let paths = Paths::new(&question.situation.grid, question.piece, question.reach);
    let place = |place: &&Placement| place.piece.cells().iter().all(|&(_, col)| col == 9);
    let target = *paths.placements.iter().find(place).unwrap();
    bot.ready_at = ms(5000);
    bot.plan = Some(Plan {
        keys: paths.keys(&target).into(),
        target: Some(target),
    });
    assert_eq!(bot.advance(ms(5000)), []);
    let events = bot.advance(ms(8000));
    assert!(lock_among(&events).is_some());
}

/// How often somebody looks makes no difference.
#[test]
fn the_same_bot_plays_the_same_game() {
    let record = |frame| {
        let mut bot = Bot::new(6, &Settings::default(), 7);
        let mut boards = Vec::new();
        for time in (0..40_000).step_by(frame) {
            bot.advance(ms(time as u64));
            if time % 9_600 == 0 {
                bot.receive_attack(GarbageAttack {
                    lines: 2,
                    hole_column: time / 9_600,
                });
            }
            if time % 96 == 0 {
                boards.push(bot.game.snapshot());
            }
        }
        boards
    };
    let boards = record(16);
    assert!(boards.last().unwrap().lines > 5);
    assert_eq!(record(16), boards);
    assert_eq!(record(96), boards);
}

#[test]
fn nothing_happens_before_the_next_deadline() {
    let mut bot = Bot::new(3, &Settings::default(), 8);
    let mut now = Duration::ZERO;
    let mut pieces = 0;
    while pieces < 10 {
        let due = bot.next_deadline().expect("the game goes on");
        assert!(due >= now);
        let before = bot.game.snapshot();
        let almost = due.saturating_sub(Duration::from_nanos(1)).max(now);
        assert_eq!((bot.advance(almost), bot.game.snapshot()), (vec![], before));
        pieces += u32::from(lock_among(&bot.advance(due)).is_some());
        now = due;
    }
    // It makes up its mind only once for each of them.
    assert!(now < ms(17_000), "{now:?}");
}
