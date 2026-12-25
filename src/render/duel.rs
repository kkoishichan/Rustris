use super::board::Field;
use crate::game::{BoardSnapshot, Game, MAX_NEXT_COUNT, Queue};

/// Both sides of a match.
pub struct Duel<'a> {
    pub game: &'a Game,
    /// Not known before the opponent has sent it.
    pub opponent: Option<&'a BoardSnapshot>,
    /// How many matches the player and the opponent have won, unless there is only this one. Then its
    /// points count.
    pub wins: Option<[u32; 2]>,
}

/// What there is to see of one player.
pub(super) struct Side {
    pub field: Field,
    pub queue: Queue,
    pub lines: u32,
    pub pending_garbage: u32,
}

impl Side {
    fn new(player: &BoardSnapshot, field: Field) -> Self {
        let mut queue = player.queue.clone();
        // An opponent can claim anything.
        queue.next.truncate(MAX_NEXT_COUNT as usize);
        Self {
            field,
            queue,
            lines: player.lines,
            pending_garbage: player.pending_garbage,
        }
    }
}

impl Duel<'_> {
    /// The player and the opponent. If the match does not go on any more, nothing is going to land or
    /// to be cleared.
    pub(super) fn sides(&self, goes_on: bool) -> [Side; 2] {
        let settings = &self.game.settings;
        let (own, unknown) = (self.game.snapshot(), BoardSnapshot::default());
        let opponent = self.opponent.unwrap_or(&unknown);
        let [own_field, opponent_field] = if goes_on {
            [
                Field::of_player(self.game),
                Field::of_opponent(opponent, settings),
            ]
        } else {
            [&own, opponent].map(Field::new)
        };
        [
            Side::new(&own, own_field),
            Side::new(opponent, opponent_field),
        ]
    }
}
