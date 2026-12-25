use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::console::Console;
use crate::audio::Sfx;
use crate::game::{Action, BoardSnapshot, Event, Game, GameMode, Lock, Phase, Spin};
use crate::render::{Duel, DuelState, Screen};
use crate::terminal::{Key, MAX_REPEAT_INTERVAL, MAX_REPEAT_INTERVAL_WITH_RELEASES};

/// How long the game waits for the player before it starts, and after a pause, during which the board
/// was out of sight.
const READY_TIME: Duration = Duration::from_secs(1);
/// How long a game has to go on after a pause before it waits again after the next one.
const TIME_BETWEEN_WAITS: Duration = Duration::from_secs(10);

/// The most important keys during a game, where Esc does what `esc` says.
pub fn key_hints(game: &Game, esc: &str) -> String {
    let more = match game.mode {
        GameMode::Classic => "",
        _ if game.settings.hold_enabled => "Space Drop  C Hold  ",
        _ => "Space Drop  ",
    };
    format!("← → ↓ Move  ↑ Turn  {more}Esc {esc}")
}

/// Everything that can change in a match from one moment to the next: whether it waits for the player,
/// and both boards.
type View = (bool, BoardSnapshot, Option<BoardSnapshot>);

/// Shows a match that is being played. Somebody has to look after it so often that it does not get
/// painted again if there is nothing new since the last time, which `last` remembers.
pub fn show_match(
    console: &mut Console,
    duel: &Duel,
    is_waiting: bool,
    keys: &str,
    last: &mut Option<View>,
) -> io::Result<()> {
    let view = Some((is_waiting, duel.game.snapshot(), duel.opponent.cloned()));
    let screen = Screen::Duel(duel, DuelState::Playing { is_waiting, keys });
    if *last == view {
        return console.refresh(&screen);
    }
    *last = view;
    console.show(&screen)
}

/// Opens and closes the menu during a game.
pub fn is_menu_key(key: KeyCode) -> bool {
    matches!(key, KeyCode::Esc | KeyCode::Char('p'))
}

/// A game being played: the rules, driven by the clock and the keyboard, with sound effects.
pub struct Session {
    pub game: Game,
    /// When the game would have started if there had been no pauses.
    started: Instant,
    /// Game time of the current pause.
    paused: Option<Duration>,
    /// Game time of the last one. Time stands still until the clock gets past it.
    resumed: Duration,
    /// When a key that drops pieces was pressed last, and which piece was in play when it went down:
    /// how many had locked before. There may have been none.
    last_drop: Option<(Instant, Option<u32>)>,
}

impl Session {
    /// Starts a game at once.
    pub fn start(game: Game) -> Self {
        Self {
            game,
            started: Instant::now(),
            paused: None,
            resumed: Duration::ZERO,
            last_drop: None,
        }
    }

    /// Lets a game start with the first key, or after a moment.
    pub fn prepare(game: Game) -> Self {
        Self {
            started: Instant::now() + READY_TIME,
            ..Self::start(game)
        }
    }

    /// When the game goes on, if it has not yet.
    fn ready_at(&self) -> Instant {
        self.started + self.resumed
    }

    /// Whether the clock stands still until the player is ready.
    pub fn is_waiting(&self) -> bool {
        self.ready_at() > Instant::now()
    }

    /// Game time, which stands still during a pause.
    fn now(&self) -> Duration {
        self.paused
            .unwrap_or_else(|| self.started.elapsed().max(self.resumed))
    }

    pub fn pause(&mut self) {
        self.paused = Some(self.now());
    }

    /// Lets the game go on with the next key, or after a moment.
    pub fn resume(&mut self) {
        let Some(now) = self.paused.take() else {
            return;
        };
        // Pausing again and again would give time to think for free. In a race, that goes for each
        // pause, and pieces fall slowly there anyway.
        let is_another = !self.resumed.is_zero() && now - self.resumed < TIME_BETWEEN_WAITS;
        let wait = if self.game.mode.is_race() || is_another {
            Duration::ZERO
        } else {
            READY_TIME
        };
        self.resumed = now;
        self.started = Instant::now() + wait - now;
    }

    /// Lets the game run up to the present.
    pub fn advance(&mut self, console: &mut Console) -> Vec<Event> {
        let now = self.now();
        // Asking what is down, rather than waiting for releases, also works after a pause, and in
        // terminals that do not report them: there, every key press is a short one.
        for key in [KeyCode::Left, KeyCode::Right, KeyCode::Down] {
            if let Some(action) = action_for(key).filter(|_| !console.terminal.is_down(key)) {
                self.game.release(action, now);
            }
        }
        let events = self.game.update(now);
        console.audio.play_all(&sounds_for(&events));
        events
    }

    /// Passes a key on to the game, if it has a meaning there. The game does its own repeating.
    pub fn press(&mut self, key: Key, console: &mut Console) -> Vec<Event> {
        let events = self.react(key, console.terminal.is_down(key.code));
        console.audio.play_all(&sounds_for(&events));
        events
    }

    /// Terminals that do not report releases never say that a key `is_down`.
    fn react(&mut self, key: Key, is_down: bool) -> Vec<Event> {
        // A key that has been held since before the game started or went on counts as soon as it is
        // repeated.
        let is_news = |action: &Action| !key.repeated || self.game.misses(*action);
        let Some(action) = action_for(key.code).filter(is_news) else {
            return Vec::new();
        };
        // The player is ready.
        self.started = self.started.min(Instant::now() - self.resumed);
        if self.drops_pieces(action) {
            let goes_on = self.is_same_press(is_down);
            if !self.is_meant_for_this_piece(goes_on) {
                return Vec::new();
            }
            if goes_on {
                return self.game.press_again(action, self.now());
            }
        }
        self.game.press(action, self.now())
    }

    /// Whether pressing the key once is about one piece, however long it is held.
    fn drops_pieces(&self, action: Action) -> bool {
        match action {
            Action::HardDrop => true,
            Action::SoftDrop => self.game.mode == GameMode::Classic,
            _ => false,
        }
    }

    /// Holding such a key a moment too long must not drop the next pieces as well, even if the terminal
    /// does not tell that it is still the same press. Nobody presses it again that fast, because the
    /// next piece only just appears.
    fn is_meant_for_this_piece(&mut self, goes_on: bool) -> bool {
        let is_in_play = self.game.phase == Phase::Falling;
        let piece = is_in_play.then(|| self.game.tally().total_pieces());
        let last = self.last_drop.filter(|_| goes_on);
        let first = last.map_or(piece, |(_, first)| first);
        self.last_drop = Some((Instant::now(), first));
        first == piece
    }

    /// Whether such a key has been held since it was pressed last, as far as anybody can tell.
    fn is_same_press(&self, is_down: bool) -> bool {
        let interval = if is_down {
            MAX_REPEAT_INTERVAL_WITH_RELEASES
        } else {
            MAX_REPEAT_INTERVAL
        };
        self.last_drop
            .is_some_and(|(last, _)| last.elapsed() < interval)
    }

    /// How long nothing happens unless a key is pressed. `None` once the game is over.
    pub fn idle_time(&self) -> Option<Duration> {
        let due = self.game.next_deadline()?;
        Some(self.time_until(due))
    }

    /// How long it takes until this game time, or until time does not stand still any more.
    pub fn time_until(&self, due: Duration) -> Duration {
        let next = if self.is_waiting() {
            self.ready_at()
        } else {
            self.started + due
        };
        next.saturating_duration_since(Instant::now())
    }
}

fn action_for(key: KeyCode) -> Option<Action> {
    match key {
        KeyCode::Left => Some(Action::Left),
        KeyCode::Right => Some(Action::Right),
        KeyCode::Down => Some(Action::SoftDrop),
        KeyCode::Char(' ') => Some(Action::HardDrop),
        KeyCode::Up | KeyCode::Char('x') => Some(Action::RotateCw),
        KeyCode::Char('z') => Some(Action::RotateCcw),
        KeyCode::Char('c') => Some(Action::Hold),
        _ => None,
    }
}

/// The sound effects for what has just happened, in playing order.
fn sounds_for(events: &[Event]) -> Vec<Sfx> {
    let mut sounds = Vec::new();
    for event in events {
        match event {
            // Several steps at once sound like one.
            Event::Moved if sounds.last() == Some(&Sfx::Move) => {}
            Event::Moved => sounds.push(Sfx::Move),
            Event::Rotated => sounds.push(Sfx::Rotate),
            Event::Held => sounds.push(Sfx::Hold),
            Event::HardDropped => sounds.push(Sfx::HardDrop),
            Event::Locked(lock) => {
                // A hard drop has already made the sound of the piece landing.
                if !events.contains(&Event::HardDropped) {
                    sounds.push(Sfx::Lock);
                }
                sounds.extend(sounds_for_lock(lock));
            }
            Event::Emptied => sounds.push(Sfx::Emptied),
            Event::GarbageRising => sounds.push(Sfx::GarbageRising),
        }
    }
    sounds
}

fn sounds_for_lock(lock: &Lock) -> Vec<Sfx> {
    let mut sounds = Vec::new();
    if let Some(action) = &lock.action {
        sounds.push(match (action.spin, action.lines) {
            (Spin::None, lines) => Sfx::LineClear(lines),
            (Spin::Mini, 0) => Sfx::TSpinMini,
            (Spin::Full, 0) => Sfx::TSpin,
            (_, lines) => Sfx::TSpinClear(lines),
        });
        if action.combo > 0 {
            sounds.push(Sfx::Combo(action.combo));
        }
        if action.back_to_back {
            sounds.push(Sfx::BackToBack);
        }
        if action.all_clear {
            sounds.push(Sfx::AllClear);
        }
    }
    if lock.level_up {
        sounds.push(Sfx::LevelUp);
    }
    if lock.attack.is_some() {
        sounds.push(Sfx::GarbageSent);
    }
    sounds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{ClearAction, Settings};

    fn lock(action: Option<ClearAction>, level_up: bool) -> Event {
        Event::Locked(Lock {
            action,
            level_up,
            attack: None,
        })
    }

    #[test]
    fn nothing_that_happens_at_once_goes_unheard() {
        let tetris = ClearAction {
            lines: 4,
            spin: Spin::None,
            back_to_back: true,
            combo: 2,
            all_clear: true,
            points: 0,
            sent: 0,
        };
        assert_eq!(
            sounds_for(&[Event::HardDropped, lock(Some(tetris), true)]),
            [
                Sfx::HardDrop,
                Sfx::LineClear(4),
                Sfx::Combo(2),
                Sfx::BackToBack,
                Sfx::AllClear,
                Sfx::LevelUp
            ]
        );
    }

    #[test]
    fn the_game_stands_still_during_a_pause() {
        let moment = Duration::from_millis(20);
        let mut session = session();
        session.started -= 30 * moment;
        session.pause();
        let at = session.now();
        std::thread::sleep(moment);
        assert_eq!(session.now(), at);
        // Then it waits for the player.
        session.resume();
        session.started -= moment;
        assert_eq!(session.now(), at);
        assert!(session.is_waiting());
        let idle = session.idle_time().unwrap();
        assert!(idle > Duration::ZERO && idle < READY_TIME, "{idle:?}");
        session.started -= READY_TIME;
        assert!(!session.is_waiting());
        assert!(session.now() > at);
    }

    /// An opponent has deadlines of its own.
    #[test]
    fn everything_goes_by_the_clock_of_the_game() {
        let [soon, later] = [1, 100_000].map(Duration::from_secs);
        let mut session = session();
        session.started -= later / 2;
        assert_eq!(session.time_until(soon), Duration::ZERO);
        let left = session.time_until(later);
        assert!(left <= later / 2 && left > later / 3, "{left:?}");
        // Nothing happens before the game goes on.
        session.pause();
        session.resume();
        for due in [soon, later] {
            assert!(session.time_until(due) <= READY_TIME);
        }
    }

    #[test]
    fn a_game_starts_when_the_player_is_ready() {
        let game = || Game::new(GameMode::Sprint, &Settings::default());
        let mut session = Session::prepare(game());
        assert!(session.is_waiting());
        assert_eq!(session.now(), Duration::ZERO);
        assert_eq!(
            session.react(key(KeyCode::Left, false), false),
            [Event::Moved]
        );
        assert!(!session.is_waiting());
        // The other player does not wait.
        assert!(!Session::start(game()).is_waiting());
    }

    fn session() -> Session {
        Session::start(Game::new(GameMode::Marathon, &Settings::default()))
    }

    #[test]
    fn races_go_on_at_once() {
        for mode in [GameMode::Sprint, GameMode::Ultra] {
            let mut session = Session::start(Game::new(mode, &Settings::default()));
            session.pause();
            let at = session.now();
            session.resume();
            std::thread::sleep(Duration::from_millis(5));
            assert!(session.now() > at, "{mode:?}");
        }
    }

    #[test]
    fn pausing_again_and_again_is_of_no_use() {
        let mut session = session();
        for (secs, waits) in [(5, true), (3, false), (9, false), (11, true), (1, false)] {
            session.started = Instant::now() - session.resumed - Duration::from_secs(secs);
            session.pause();
            session.resume();
            assert_eq!(session.is_waiting(), waits, "{secs} s after the last one");
            // Another pause does not make that moment any longer.
            session.pause();
            session.resume();
            assert!(!session.is_waiting());
        }
    }

    fn key(code: KeyCode, repeated: bool) -> Key {
        Key { code, repeated }
    }

    #[test]
    fn a_key_ends_the_moment_after_a_pause() {
        let mut session = session();
        session.pause();
        session.resume();
        // This one has no meaning.
        assert_eq!(session.react(key(KeyCode::Char('q'), false), false), []);
        assert!(session.is_waiting());
        assert_eq!(
            session.react(key(KeyCode::Left, false), false),
            [Event::Moved]
        );
        assert!(!session.is_waiting());
    }

    #[test]
    fn a_held_space_bar_drops_one_piece() {
        let mut session = session();
        let mut drops = |after_ms, repeated, is_down| {
            // The next piece is there.
            session.started -= Duration::from_secs(1);
            session.game.update(session.now());
            // However long that has taken.
            let last = Instant::now() - Duration::from_millis(after_ms);
            session.last_drop = session.last_drop.map(|(_, piece)| (last, piece));
            let events = session.react(key(KeyCode::Char(' '), repeated), is_down);
            events.contains(&Event::HardDropped)
        };
        assert!(drops(0, false, false));
        // The terminal does not say that these are repetitions.
        assert!(!drops(60, false, false));
        assert!(!drops(60, false, false));
        assert!(drops(120, false, false));
        // It claims that the key has been released in between.
        assert!(!drops(20, false, true));
        assert!(drops(70, false, true));
        // It tells the truth.
        assert!(!drops(500, true, true));
    }

    /// By the rules of the console, that is what the key for soft drops does.
    #[test]
    fn a_held_key_pushes_one_piece_down() {
        let game = Game::new(GameMode::Classic, &Settings::default());
        let mut session = Session::start(game);
        let mut push = |after_ms| {
            session.started -= Duration::from_millis(after_ms);
            session.game.update(session.now());
            let last = Instant::now() - Duration::from_millis(after_ms);
            session.last_drop = session.last_drop.map(|(_, piece)| (last, piece));
            let before = session.game.current;
            session.react(key(KeyCode::Down, false), false);
            // What `advance` does when it is not told that a key is down.
            session.game.release(Action::SoftDrop, session.now());
            let has_locked = session.game.phase != Phase::Falling;
            has_locked || session.game.current != before
        };
        // The terminal does not say that all of these are repetitions, but the last one.
        while push(30) {}
        for _ in 0..30 {
            assert!(!push(30));
        }
        assert!(push(120));
    }

    /// From level 19 on, a piece can fall faster than a key is repeated. If it locks between two
    /// repetitions, a push is worth nothing where nobody can tell that the key is still down.
    #[test]
    fn a_push_is_worth_the_same_in_every_terminal() {
        let score = |level: u32, reports_releases: bool| {
            let settings = Settings {
                classic_level: level,
                ..Settings::default()
            };
            let mut session = Session::start(Game::new(GameMode::Classic, &settings));
            let rows = session.game.ghost().row - session.game.current.row;
            for press in 0.. {
                if session.game.tally().total_pieces() > 0 {
                    break;
                }
                // The clock of the game stands still in between, however long that takes.
                let time = Duration::from_millis(33);
                session.paused = Some(press * time);
                session.last_drop = session
                    .last_drop
                    .map(|(_, piece)| (Instant::now() - time, piece));
                let now = session.now();
                if !reports_releases {
                    session.game.release(Action::SoftDrop, now);
                }
                session.game.update(now);
                if press == 0 || !reports_releases {
                    session.react(key(KeyCode::Down, false), reports_releases);
                }
            }
            (session.game.score, rows as u32)
        };
        for (level, reports_releases) in [(0, true), (0, false), (18, true), (18, false)] {
            let (score, rows) = score(level, reports_releases);
            assert_eq!(
                score, rows,
                "level {level}, reports releases: {reports_releases}"
            );
        }
    }

    #[test]
    fn a_key_held_since_before_the_game_counts() {
        let mut session = session();
        let repetition = key(KeyCode::Left, true);
        assert_eq!(session.react(repetition, true), [Event::Moved]);
        // From now on, the game does the repeating.
        assert_eq!(session.react(repetition, true), []);
    }

    #[test]
    fn only_keys_that_do_something_are_explained() {
        let without_hold = Settings {
            hold_enabled: false,
            ..Settings::default()
        };
        for (mode, settings, expected) in [
            (
                GameMode::Sprint,
                Settings::default(),
                "Space Drop  C Hold  ",
            ),
            (GameMode::Sprint, without_hold, "Space Drop  "),
            (GameMode::Classic, Settings::default(), ""),
        ] {
            let hints = key_hints(&Game::new(mode, &settings), "Pause");
            assert_eq!(hints, format!("← → ↓ Move  ↑ Turn  {expected}Esc Pause"));
        }
    }

    #[test]
    fn a_landing_makes_one_sound() {
        assert_eq!(sounds_for(&[lock(None, false)]), [Sfx::Lock]);
        assert_eq!(
            sounds_for(&[Event::HardDropped, lock(None, false)]),
            [Sfx::HardDrop]
        );
        assert_eq!(
            sounds_for(&[Event::Moved, Event::Moved, Event::Rotated]),
            [Sfx::Move, Sfx::Rotate]
        );
        assert_eq!(sounds_for(&[]), []);
    }
}
