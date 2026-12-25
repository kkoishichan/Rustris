//! Somebody to play against when there is nobody else. Like a person, a bot only knows what can be seen
//! on the screen, and all that it can do is press keys. Nothing in here reads a clock or does I/O:
//! callers pass in the time.

mod grid;
mod paths;
mod search;
mod skill;
mod taste;

#[cfg(test)]
mod tests;

use std::time::Duration;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::game::{Action, Event, Field, Game, GameMode, GarbageAttack, Phase, Settings};
use grid::Grid;
use paths::Reach;
use search::{Plan, Question, Situation};
use skill::Skill;

/// With so many next pieces, one more makes no difference.
const ENOUGH_NEXT: usize = 4;

/// Somebody at the keys: looks at the game, decides what to do, and carries it out.
pub struct Bot {
    game: Game,
    skill: Skill,
    reach: Reach,
    /// For the moments at which it presses keys, and for its mistakes.
    rng: StdRng,
    /// What it does with the piece in play or the next one, once it has made up its mind.
    plan: Option<Plan>,
    /// When its fingers are ready for the next key.
    ready_at: Duration,
    /// Soft drop is down until the piece is on the ground.
    is_dropping: bool,
}

impl Bot {
    /// Levels count from 1 and have no end. The rules are those of the player, but what held keys do is
    /// up to the bot, and its pieces never fall faster than at the start.
    ///
    /// The same bot plays the same game if it is attacked in the same way.
    pub fn new(level: u32, rules: &Settings, seed: u64) -> Self {
        Self::with_skill(Skill::of(level), rules, seed)
    }

    fn with_skill(skill: Skill, rules: &Settings, seed: u64) -> Self {
        let settings = Settings {
            level: 1,
            handling: skill.handling(),
            ..*rules
        };
        let mut rng = StdRng::seed_from_u64(seed);
        let mut bot = Self {
            game: Game::seeded(GameMode::Versus, &settings, rng.r#gen()),
            skill,
            reach: skill.reach(&settings),
            rng,
            plan: None,
            ready_at: Duration::ZERO,
            is_dropping: false,
        };
        bot.ready_at = bot.vary(skill.think);
        bot.decide();
        bot
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn receive_attack(&mut self, attack: GarbageAttack) {
        self.game.receive_attack(attack);
    }

    /// Plays on up to `now`, which is the time since the bot has started. However long the last call is
    /// ago, everything happens when it should.
    pub fn advance(&mut self, now: Duration) -> Vec<Event> {
        let mut events = Vec::new();
        loop {
            self.decide();
            let key = self.next_key();
            let due = [key, self.game.next_deadline()].into_iter().flatten().min();
            let Some(due) = due.filter(|due| *due <= now) else {
                break;
            };
            let was_falling = self.game.phase == Phase::Falling;
            let news = if key == Some(due) {
                self.press_next(due)
            } else {
                self.game.update(due)
            };
            self.react(&news, was_falling, due);
            events.extend(news);
        }
        events.extend(self.game.update(now));
        events
    }

    /// When something happens by itself: the bot presses a key, or its game goes on. Until then, there
    /// is no need for `advance`. `None` once the game is over.
    pub fn next_deadline(&self) -> Option<Duration> {
        let times = [self.next_key(), self.game.next_deadline()];
        times.into_iter().flatten().min()
    }

    /// Makes up its mind if it has to and can.
    fn decide(&mut self) {
        if self.plan.is_none() {
            self.plan = self.question().map(|question| question.answer());
        }
    }

    /// All that the bot knows about the piece in play or the next one.
    fn question(&mut self) -> Option<Question> {
        let game = &self.game;
        let field = game.field();
        let mut next: Vec<_> = game.next_queue.iter().copied().collect();
        let (piece, is_held_back) = match game.phase {
            Phase::Falling => (game.current, game.hold_used),
            // The next piece can be seen before it comes, and so can the board that it finds. Only when
            // it is there, another one is shown.
            Phase::Entry { .. } if next.len() >= ENOUGH_NEXT => {
                (field.entry(next.remove(0))?, false)
            }
            _ => return None,
        };
        Some(Question {
            seed: self.rng.r#gen(),
            skill: self.skill,
            reach: self.reach,
            situation: Situation {
                grid: Grid::new(field),
                chain: game.chain,
                hold: game.hold,
                taken: 0,
                pending: game.pending_garbage(),
            },
            piece,
            next,
            has_hold: game.settings.hold_enabled,
            can_hold: game.settings.hold_enabled && !is_held_back,
        })
    }

    /// When the bot presses another key, if it knows which.
    fn next_key(&self) -> Option<Duration> {
        let can = self.game.phase == Phase::Falling && !self.is_dropping;
        (self.plan.is_some() && can).then_some(self.ready_at)
    }

    fn press_next(&mut self, now: Duration) -> Vec<Event> {
        let Some(plan) = &mut self.plan else {
            return Vec::new();
        };
        if !plan.still_works(&self.game) {
            // Meanwhile, the piece has fallen too far.
            self.think_again(now);
            return Vec::new();
        }
        // Right after a piece that has locked by itself, a hard drop does nothing. Then there is
        // another one.
        let key = plan.keys.pop_front().unwrap_or(Action::HardDrop);
        if plan.target.is_some() {
            self.ready_at = now + self.vary(self.skill.key);
        } else {
            self.think_again(now);
        }
        let events = self.game.press(key, now);
        if key == Action::SoftDrop {
            self.is_dropping = true;
        } else {
            self.game.release(key, now);
        }
        events
    }

    fn think_again(&mut self, now: Duration) {
        self.plan = None;
        self.ready_at = now + self.vary(self.skill.think);
    }

    /// Takes notice of what has just happened.
    fn react(&mut self, events: &[Event], was_falling: bool, now: Duration) {
        let has_locked = events.iter().any(|event| matches!(event, Event::Locked(_)));
        if has_locked {
            self.plan = None;
        }
        if self.is_dropping && self.game.field().is_on_ground(&self.game.current) {
            self.game.release(Action::SoftDrop, now);
            self.is_dropping = false;
            self.ready_at = now + self.vary(self.skill.key);
        }
        if self.game.phase == Phase::Falling && (has_locked || !was_falling) {
            // A new piece has come into play.
            self.ready_at = now + self.vary(self.skill.think);
        }
    }

    /// Nobody is as regular as a machine.
    fn vary(&mut self, time: Duration) -> Duration {
        time.mul_f32(self.rng.gen_range(0.75..1.25))
    }
}
