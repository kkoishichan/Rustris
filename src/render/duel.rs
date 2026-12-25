use super::board::Field;
use crate::game::{BoardSnapshot, Game, MAX_NEXT_COUNT, Queue};

/// Columns between a queue and its board, and of what both players share in the middle. The first one
/// that fits into the window is used; the usual 80 columns are enough for the last one. The widths are
/// odd, so there is a column exactly in the middle of the screen.
const SPACINGS: [(usize, usize); 4] = [(2, 19), (2, 17), (1, 17), (0, 17)];
/// Columns of a queue and a board, of the borders on both sides of the board, and of the bar that shows
/// garbage.
const SIDE_WIDTH: usize = 8 + 20 + 2 + 1;

/// Chooses from `SPACINGS` for a window of this width.
pub(super) fn spacing(window_width: usize) -> (usize, usize) {
    let fits = |&(gap, shared): &(usize, usize)| 2 * (SIDE_WIDTH + gap) + shared <= window_width;
    let least = SPACINGS[SPACINGS.len() - 1];
    SPACINGS.into_iter().find(fits).unwrap_or(least)
}

/// Both sides of a match.
pub struct Duel<'a> {
    pub game: &'a Game,
    /// Not known before the opponent has sent it.
    pub opponent: Option<&'a BoardSnapshot>,
    /// How many matches the player and the opponent have won.
    pub wins: [u32; 2],
}

/// What there is to see of one player.
pub(super) struct Side {
    pub field: Field,
    pub queue: Queue,
    pub score: u32,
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
            score: player.score,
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
