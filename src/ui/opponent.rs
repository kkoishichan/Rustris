//! Who the player is up against in a game against the computer: one bot after the other, each a level
//! better than the last one.

use std::time::Duration;

use super::session::Session;
use crate::audio::Sfx;
use crate::bot::Bot;
use crate::game::{BoardSnapshot, Event, Game, Phase};

/// The most that a bot makes up for at once if the program or the terminal has been hanging. Gravity
/// does no more for the player either.
const MOST_AT_ONCE: Duration = Duration::from_secs(2);

pub struct Opponent {
    bot: Bot,
    /// Up to when it has played. It goes by the clock of the player, so it also stands still when that
    /// does.
    seen: Duration,
}

impl Opponent {
    /// One that is as good as the level of this game.
    pub fn new(game: &Game) -> Self {
        Self {
            bot: Bot::new(game.level, &game.settings, rand::random()),
            seen: game.elapsed(),
        }
    }

    /// All that the player gets to see of it.
    pub fn board(&self) -> BoardSnapshot {
        self.bot.game().snapshot()
    }

    /// Takes the garbage that comes from what the player has done.
    pub fn receive(&mut self, events: Vec<Event>) {
        for attack in events.into_iter().filter_map(Event::attack) {
            self.bot.receive_attack(attack);
        }
    }

    /// Plays on up to the present of the player's game, unless that is over. If the bot tops out, the
    /// next one takes its place. Returns what there is to hear.
    pub fn advance(&mut self, game: &mut Game) -> Vec<Sfx> {
        let mut sounds = Vec::new();
        if game.phase == Phase::Over {
            return sounds;
        }
        let passed = (game.elapsed() - self.seen).min(MOST_AT_ONCE);
        self.seen = game.elapsed();
        let events = self.bot.advance(self.bot.game().elapsed() + passed);
        for attack in events.into_iter().filter_map(Event::attack) {
            game.receive_attack(attack);
            sounds.push(Sfx::GarbageReceived);
        }
        if self.bot.game().phase == Phase::Over {
            game.beat_opponent();
            sounds.push(Sfx::LevelUp);
            *self = Self::new(game);
        }
        sounds
    }

    /// How long there is no need for `advance`.
    pub fn idle_time(&self, session: &Session) -> Option<Duration> {
        let due = self.bot.next_deadline()?;
        Some(session.time_until(self.seen + due.saturating_sub(self.bot.game().elapsed())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Action, GameMode, GarbageAttack, Lock, Settings};

    /// How often somebody looks at the game.
    const STEP: Duration = Duration::from_millis(50);

    fn start() -> (Game, Opponent) {
        let game = Game::new(GameMode::Challenge, &Settings::default());
        let opponent = Opponent::new(&game);
        (game, opponent)
    }

    /// Lets a moment go by for both of them. Returns what there is to hear.
    fn step(game: &mut Game, opponent: &mut Opponent) -> Vec<Sfx> {
        opponent.receive(game.update(game.elapsed() + STEP));
        opponent.advance(game)
    }

    /// Sends more garbage than anybody can take, and waits for the end. Returns what there is to hear.
    fn beat(game: &mut Game, opponent: &mut Opponent) -> Vec<Sfx> {
        let level = game.level;
        opponent.receive(vec![Event::Locked(Lock {
            action: None,
            level_up: false,
            attack: GarbageAttack::new(40),
        })]);
        let mut sounds = Vec::new();
        while game.level == level {
            sounds.extend(step(game, opponent));
        }
        sounds
    }

    /// Nothing ever waits for the next one, not even the piece of the player.
    #[test]
    fn whoever_beats_a_bot_meets_a_better_one() {
        let (mut game, mut opponent) = start();
        let mut score = 0;
        for level in 1..=3 {
            let since = game.elapsed();
            let sounds = beat(&mut game, &mut opponent);
            assert_eq!(sounds, [Sfx::LevelUp]);
            assert_eq!(game.level, level + 1);
            score += 10_000 * level;
            assert_eq!(game.score, score);
            assert!(game.phase == Phase::Falling);
            assert!(game.elapsed() - since < Duration::from_secs(30));
            assert_eq!(opponent.seen, game.elapsed());
            let new = opponent.board();
            assert!(new.board.iter().all(|cell| *cell == 0));
            assert_eq!((new.lines, new.pending_garbage), (0, 0));
        }
    }

    #[test]
    fn what_a_bot_clears_reaches_the_player() {
        let (mut game, mut opponent) = start();
        opponent.bot = Bot::new(5, &game.settings, 1);
        let sounds = loop {
            let sounds = step(&mut game, &mut opponent);
            if !sounds.is_empty() {
                break sounds;
            }
        };
        assert_eq!(sounds, [Sfx::GarbageReceived]);
        assert!(game.pending_garbage() > 0 && opponent.board().lines > 1);
    }

    #[test]
    fn a_bot_lives_by_the_clock_of_the_player() {
        let (mut game, mut opponent) = start();
        let play = |game: &mut Game, opponent: &mut Opponent| {
            for _ in 0..200 {
                step(game, opponent);
            }
            opponent.board()
        };
        let board = play(&mut game, &mut opponent);
        // It stands still while the game waits, and during a pause.
        for _ in 0..200 {
            assert_eq!(opponent.advance(&mut game), []);
        }
        assert_eq!(opponent.board(), board);
        assert_ne!(play(&mut game, &mut opponent), board);
        // And it stops for good when the player has lost.
        while game.phase != Phase::Over {
            step(&mut game, &mut opponent);
            opponent.receive(game.press(Action::HardDrop, game.elapsed()));
        }
        let board = opponent.board();
        assert_eq!(play(&mut game, &mut opponent), board);
        assert_eq!(game.level, 1);
    }

    /// Its clock starts with the bot, however long the game of the player has been going on.
    #[test]
    fn a_new_bot_says_when_it_moves() {
        let (mut game, mut opponent) = start();
        beat(&mut game, &mut opponent);
        // It still looks at its first piece.
        for _ in 0..2 {
            assert_eq!(step(&mut game, &mut opponent), []);
        }
        let bot = &opponent.bot;
        let wait = bot.next_deadline().unwrap() - bot.game().elapsed();
        let now = game.elapsed();
        let idle = opponent.idle_time(&Session::start(game)).unwrap();
        assert!(now < idle && idle <= now + wait, "{idle:?}");
    }

    /// Gravity does not make up for all of the lost time either.
    #[test]
    fn nobody_wins_or_loses_because_the_program_has_been_hanging() {
        for level in [1, 5, 20] {
            let (mut game, mut opponent) = start();
            opponent.bot = Bot::new(level, &game.settings, 1);
            for _ in 0..200 {
                step(&mut game, &mut opponent);
            }
            let lines = opponent.board().lines;
            opponent.receive(game.update(game.elapsed() + Duration::from_secs(600)));
            opponent.advance(&mut game);
            assert_eq!(game.level, 1);
            assert!(opponent.board().lines <= lines + 8);
        }
    }
}
