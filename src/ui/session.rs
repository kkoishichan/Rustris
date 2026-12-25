use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::console::Console;
use crate::audio::Sfx;
use crate::game::{Action, BoardSnapshot, Event, Game, Lock, Settings, Spin};
use crate::render::{Duel, DuelState, Screen};
use crate::terminal::{Key, MAX_REPEAT_INTERVAL, MAX_REPEAT_INTERVAL_WITH_RELEASES};

/// How long the game waits for the player before it starts, and after a pause, during which the board
/// was out of sight.
const READY_TIME: Duration = Duration::from_secs(1);
/// How long a game has to go on after a pause before it waits again after the next one.
const TIME_BETWEEN_WAITS: Duration = Duration::from_secs(10);

/// The most important keys during a game, where Esc does what `esc` says.
pub fn key_hints(settings: &Settings, esc: &str) -> String {
    let hold = if settings.hold_enabled {
        "C Hold  "
    } else {
        ""
    };
    format!("← → ↓ Move  ↑ Turn  Space Drop  {hold}Esc {esc}")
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
    /// When the key for hard drops was pressed last.
    last_drop: Option<Instant>,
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
        if action == Action::HardDrop {
            // Holding the key a moment too long must not drop the next pieces as well. Nobody presses
            // it again that fast, because the next piece only just appears.
            let now = Instant::now();
            let last = self.last_drop.replace(now);
            let interval = if is_down {
                MAX_REPEAT_INTERVAL_WITH_RELEASES
            } else {
                MAX_REPEAT_INTERVAL
            };
            if last.is_some_and(|last| now - last < interval) {
                return Vec::new();
            }
        }
        self.game.press(action, self.now())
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
    use crate::game::{ClearAction, GameMode};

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
            session.last_drop = session.last_drop.map(|_| last);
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

    #[test]
    fn a_key_held_since_before_the_game_counts() {
        let mut session = session();
        let repetition = key(KeyCode::Left, true);
        assert_eq!(session.react(repetition, true), [Event::Moved]);
        // From now on, the game does the repeating.
        assert_eq!(session.react(repetition, true), []);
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
