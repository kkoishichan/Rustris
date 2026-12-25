//! How a bot makes up its mind. In its head, it goes on with the pieces that it can see, and after each
//! of them it only keeps the best ideas.

use std::collections::{HashSet, VecDeque};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::grid::Grid;
use super::paths::{Paths, Placement, Reach, press};
use super::skill::Skill;
use crate::game::{
    Action, Chain, ClearAction, Field, Game, KIND_COUNT, KIND_T, Piece, calculate_attack,
};

/// How likely it is that a bot notices a place for a piece if it does not look closely.
const NOTICED: f64 = 0.1;

/// What it costs if there is no room left for a piece. Hardly anything else is that bad.
const THE_END: f32 = 100.0;

/// What matters about a game when a piece has locked and the next one is about to come.
#[derive(Clone, Copy, Debug)]
pub(super) struct Situation {
    pub grid: Grid,
    pub chain: Chain,
    pub hold: Option<usize>,
    /// How many of the next pieces are gone.
    pub taken: usize,
    /// Garbage that is on its way.
    pub pending: u32,
}

/// What comes of a piece that locks.
#[derive(Debug)]
pub(super) struct Outcome {
    pub action: Option<ClearAction>,
    /// All lines of the attack, whether they cancel garbage or reach the opponent.
    pub attack: u32,
    pub is_over: bool,
}

impl Situation {
    /// Goes on with a piece that locks. Whatever clears nothing lets all of the garbage in.
    pub fn lock(&mut self, placement: &Placement) -> Outcome {
        let piece = &placement.piece;
        let lines = self.grid.lock(piece);
        let all_clear = lines > 0 && self.grid.is_empty();
        let action = self.chain.extend(placement.spin, lines, all_clear);
        let mut attack = 0;
        let mut is_over = false;
        if lines > 0 {
            attack = action.as_ref().map_or(0, calculate_attack);
            self.pending = self.pending.saturating_sub(attack);
        } else {
            let garbage = std::mem::take(&mut self.pending);
            self.grid.raise(garbage);
            is_over = piece.is_out_of_sight() || (garbage > 0 && self.grid.reaches_buffer());
        }
        Outcome {
            action,
            attack,
            is_over,
        }
    }
}

/// A decision that a bot has to make, with all that it sees and remembers.
pub(super) struct Question {
    /// For its mistakes.
    pub(super) seed: u64,
    pub(super) skill: Skill,
    pub(super) reach: Reach,
    pub(super) situation: Situation,
    /// The piece in play.
    pub(super) piece: Piece,
    pub(super) next: Vec<usize>,
    pub(super) has_hold: bool,
    /// Whether this piece can go there. Others could.
    pub(super) can_hold: bool,
}

/// What a bot does with a piece.
#[derive(Debug)]
pub(super) struct Plan {
    /// What to press before the hard drop.
    pub(super) keys: VecDeque<Action>,
    /// Where the piece goes. `None` if nobody knows yet which piece that will be.
    pub(super) target: Option<Placement>,
}

impl Plan {
    /// Whether the keys still take the piece in play to where it should go.
    pub(super) fn still_works(&self, game: &Game) -> bool {
        let Some(target) = self.target else {
            return true;
        };
        let field = game.field();
        let mut piece = Some(game.current);
        for &key in &self.keys {
            piece = piece.and_then(|piece| match key {
                Action::Hold => {
                    let other = game.hold.or(game.next_queue.front().copied());
                    field.entry(other?)
                }
                // It does not matter if the piece has already got there by itself.
                Action::SoftDrop => Some(field.landing(piece)),
                _ => press(field, piece, key, game.settings.srs_enabled).map(|(piece, _)| piece),
            });
        }
        piece.is_some_and(|piece| field.landing(piece) == target.piece)
    }
}

/// Something that could be done with the next pieces.
struct Idea {
    /// Where that would lead.
    situation: Situation,
    /// What it would have brought in by then.
    gains: f32,
    /// The same with what the board is worth.
    value: f32,
    /// Which of the first moves it starts with.
    first: usize,
}

/// A piece on its way to a place, and what matters about the game before it locks there.
type Move<'a> = (&'a Paths<'a>, &'a Situation, &'a Placement);

impl Question {
    /// Makes the decision. That takes a few milliseconds at most, even for a very good bot.
    pub fn answer(&self) -> Plan {
        if self.can_hold && self.known() == 1 {
            // Whatever comes for it, from now on there is a choice.
            return Plan {
                keys: [Action::Hold].into(),
                target: None,
            };
        }
        let held = self.hold(&self.situation, Some(self.piece.kind));
        let pieces = [
            Some((self.piece, self.situation)),
            held.filter(|_| self.can_hold),
        ];
        let paths = pieces.map(|piece| {
            let (piece, situation) = piece?;
            let paths = Paths::new(&self.situation.grid, piece, self.reach);
            Some((paths, situation))
        });
        let ways = paths.iter().flatten();
        let mut moves: Vec<Move> = ways
            .flat_map(|(paths, situation)| {
                let places = paths.placements.iter();
                places.map(move |place| (paths, situation, place))
            })
            .collect();
        let mut rng = StdRng::seed_from_u64(self.seed);
        if rng.gen_bool(self.skill.slips.into()) {
            overlook(&mut moves, &mut rng);
        }
        let (paths, _, target) = moves[self.best_first(&moves, &mut rng)];
        let mut keys: VecDeque<_> = paths.keys(target).into();
        if target.piece.kind != self.piece.kind {
            keys.push_front(Action::Hold);
        }
        Plan {
            keys,
            target: Some(*target),
        }
    }

    /// Thinks ahead, and returns which of the moves the best idea starts with.
    fn best_first(&self, moves: &[Move], rng: &mut StdRng) -> usize {
        let width = about(self.skill.width, rng);
        let depth = about(self.skill.depth, rng);
        let known = depth.min(self.known());
        let moves = moves.iter().enumerate();
        let mut ideas: Vec<_> = moves
            .filter_map(|(first, (_, situation, place))| {
                self.consider(situation, 0.0, place, first)
            })
            .collect();
        let mut best = 0;
        for ahead in 1.. {
            select(&mut ideas, width);
            let Some(idea) = ideas.first() else {
                // Nothing helps any more.
                break;
            };
            best = idea.first;
            if ahead < known {
                ideas = ideas.iter().flat_map(|idea| self.go_on(idea)).collect();
            } else if ahead == known && known < depth {
                ideas = ideas.into_iter().map(|idea| self.guess(idea)).collect();
            } else {
                break;
            }
        }
        best
    }

    /// How many pieces it knows of. Each of them can be used, because hold brings back what went there.
    fn known(&self) -> usize {
        let held = self.has_hold && self.situation.hold.is_some();
        1 + self.next.len() + usize::from(held)
    }

    /// Puts a piece on hold, even if nobody knows yet which one it is. Returns the piece that comes
    /// into play for it, if there is any use in that.
    fn hold(&self, situation: &Situation, kind: Option<usize>) -> Option<(Piece, Situation)> {
        let mut situation = *situation;
        let other = match std::mem::replace(&mut situation.hold, kind) {
            Some(held) => held,
            None => {
                situation.taken += 1;
                *self.next.get(situation.taken - 1)?
            }
        };
        let entry = situation.grid.entry(other)?;
        (self.has_hold && kind != Some(other)).then_some((entry, situation))
    }

    /// Everything that can be done after an idea with the next piece.
    fn go_on(&self, idea: &Idea) -> Vec<Idea> {
        let mut situation = idea.situation;
        let kind = self.next.get(situation.taken).copied();
        situation.taken += 1;
        let entry = kind.and_then(|kind| Some((situation.grid.entry(kind)?, situation)));
        let pieces = [entry, self.hold(&situation, kind)].into_iter().flatten();
        pieces
            .flat_map(|(piece, situation)| self.place(piece, &situation, idea))
            .collect()
    }

    /// Judges an idea by what can be done after it. Nobody knows which piece comes, so this is the
    /// average of all kinds.
    fn guess(&self, idea: Idea) -> Idea {
        let best = |kind| {
            let piece = idea.situation.grid.entry(kind)?;
            let ideas = self.place(piece, &idea.situation, &idea);
            ideas.iter().map(|idea| idea.value).reduce(f32::max)
        };
        let values = (0..KIND_COUNT).map(|kind| best(kind).unwrap_or(idea.value - THE_END));
        let value = values.sum::<f32>() / KIND_COUNT as f32;
        Idea { value, ..idea }
    }

    /// Goes on with an idea by putting a piece in all places that it can get to.
    fn place(&self, piece: Piece, situation: &Situation, idea: &Idea) -> Vec<Idea> {
        let paths = Paths::new(&situation.grid, piece, self.reach);
        let places = paths.placements.iter();
        places
            .filter_map(|place| self.consider(situation, idea.gains, place, idea.first))
            .collect()
    }

    /// Judges what comes of a piece that locks. `None` if that ends the game.
    fn consider(
        &self,
        situation: &Situation,
        gains: f32,
        placement: &Placement,
        first: usize,
    ) -> Option<Idea> {
        let taste = &self.skill.taste;
        let mut situation = *situation;
        let outcome = situation.lock(placement);
        if outcome.is_over {
            return None;
        }
        let gains = gains + taste.of_lock(placement.piece.kind, &outcome);
        let next = self.next.get(situation.taken..).unwrap_or(&[]);
        let has_t = situation.hold == Some(KIND_T) || next.contains(&KIND_T);
        Some(Idea {
            situation,
            gains,
            value: gains + taste.of_situation(&situation, has_t),
            first,
        })
    }
}

/// Leaves only a few moves to choose from.
fn overlook(moves: &mut Vec<Move>, rng: &mut StdRng) {
    let straight_down = moves[0];
    moves.retain(|_| rng.gen_bool(NOTICED));
    if moves.is_empty() {
        moves.push(straight_down);
    }
}

/// Keeps the best ideas, and of those that lead to the same only one. If there is nothing to choose
/// between them, that is the first one, because it takes the fewest keys.
fn select(ideas: &mut Vec<Idea>, width: usize) {
    ideas.sort_by(|a, b| b.value.total_cmp(&a.value));
    let mut known = HashSet::new();
    ideas.retain(|idea| {
        let Situation {
            grid, hold, taken, ..
        } = idea.situation;
        known.len() < width && known.insert((grid, hold, taken))
    });
}

/// Rounds up or down so that it is right on average.
fn about(number: f32, rng: &mut StdRng) -> usize {
    (number + rng.r#gen::<f32>()) as usize
}
