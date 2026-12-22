use rand::Rng;
use serde::{Deserialize, Serialize};

use super::piece::{BOARD_HEIGHT, BOARD_WIDTH};
use super::scoring::{ClearAction, Spin};

/// Garbage lines on their way from one player to the other, all with the same gap. Field names are
/// part of the network protocol.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GarbageAttack {
    pub lines: u32,
    pub hole_column: usize,
}

impl GarbageAttack {
    /// An attack with the gap in a random column, unless there is nothing to send.
    pub fn new(lines: u32) -> Option<Self> {
        (lines > 0).then(|| Self {
            lines,
            hole_column: rand::thread_rng().gen_range(0..BOARD_WIDTH),
        })
    }
}

/// Garbage sent by the opponent that has not reached the board yet.
#[derive(Default)]
pub struct GarbageQueue {
    pending: Vec<GarbageAttack>,
}

impl GarbageQueue {
    pub fn total_pending(&self) -> u32 {
        self.pending.iter().map(|attack| attack.lines).sum()
    }

    /// Queues an attack. A full board's worth buries any stack, so lines beyond that are dropped
    /// instead of letting a misbehaving peer grow the queue without limit.
    pub fn push(&mut self, attack: GarbageAttack) {
        let room = BOARD_HEIGHT as u32 - self.total_pending();
        let lines = attack.lines.min(room);
        if lines > 0 {
            self.pending.push(GarbageAttack { lines, ..attack });
        }
    }

    /// Uses `attack` to cancel pending lines, oldest first. Returns what is left of the attack.
    pub fn cancel(&mut self, mut attack: u32) -> u32 {
        self.pending.retain_mut(|incoming| {
            let cancelled = attack.min(incoming.lines);
            attack -= cancelled;
            incoming.lines -= cancelled;
            incoming.lines > 0
        });
        attack
    }

    /// Empties the queue into the gap column of each line, oldest attack first.
    pub fn take_holes(&mut self) -> Vec<usize> {
        self.pending
            .drain(..)
            .flat_map(|attack| std::iter::repeat_n(attack.hole_column, attack.lines as usize))
            .collect()
    }
}

fn combo_bonus(combo: u32) -> u32 {
    match combo {
        0..=1 => 0,
        2..=3 => 1,
        4..=5 => 2,
        6..=7 => 3,
        8..=10 => 4,
        _ => 5,
    }
}

/// Garbage lines an action sends.
pub fn calculate_attack(action: &ClearAction) -> u32 {
    if action.all_clear {
        return 10;
    }
    let base = match (action.spin, action.lines) {
        (Spin::None, 2) => 1,
        (Spin::None, 3) => 2,
        (Spin::None, 4) => 4,
        (Spin::Mini, 2) => 1,
        (Spin::Full, 1) => 2,
        (Spin::Full, 2) => 4,
        (Spin::Full, 3) => 6,
        _ => 0,
    };
    base + u32::from(action.back_to_back) + combo_bonus(action.combo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue(attacks: &[(u32, usize)]) -> GarbageQueue {
        let mut queue = GarbageQueue::default();
        for &(lines, hole_column) in attacks {
            queue.push(GarbageAttack { lines, hole_column });
        }
        queue
    }

    #[test]
    fn cancelling_starts_with_the_oldest_attack() {
        for (attacks, attack, left_over, holes) in [
            (&[(3, 0)][..], 0, 0, vec![0, 0, 0]),
            (&[(3, 0)], 3, 0, vec![]),
            (&[(5, 0)], 3, 0, vec![0, 0]),
            (&[(2, 0)], 5, 3, vec![]),
            (&[(2, 0), (3, 1)], 4, 0, vec![1]),
        ] {
            let mut queue = queue(attacks);
            assert_eq!(queue.cancel(attack), left_over);
            assert_eq!(queue.total_pending() as usize, holes.len());
            assert_eq!(queue.take_holes(), holes);
            assert_eq!(queue.total_pending(), 0);
        }
    }

    #[test]
    fn the_queue_never_holds_more_than_a_board() {
        let mut queue = queue(&[(u32::MAX, 1), (u32::MAX, 2), (1, 3)]);
        assert_eq!(queue.take_holes(), [1; BOARD_HEIGHT]);
    }

    #[test]
    fn attacks_have_a_gap_on_the_board() {
        assert_eq!(GarbageAttack::new(0), None);
        for _ in 0..100 {
            assert!(GarbageAttack::new(1).unwrap().hole_column < BOARD_WIDTH);
        }
    }

    /// The table from the README.
    #[test]
    fn attacks_follow_the_table() {
        let action = |spin, lines| ClearAction {
            lines,
            spin,
            back_to_back: false,
            combo: 0,
            all_clear: false,
            points: 0,
            sent: 0,
        };
        for (spin, by_lines) in [
            (Spin::None, &[0, 0, 1, 2, 4][..]),
            (Spin::Mini, &[0, 0, 1]),
            (Spin::Full, &[0, 2, 4, 6]),
        ] {
            for (lines, &expected) in by_lines.iter().enumerate() {
                assert_eq!(calculate_attack(&action(spin, lines as u32)), expected);
            }
        }

        let mut tetris = action(Spin::None, 4);
        tetris.back_to_back = true;
        assert_eq!(calculate_attack(&tetris), 5);
        tetris.all_clear = true;
        assert_eq!(calculate_attack(&tetris), 10);

        let bonus = [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4, 5, 5];
        for (combo, bonus) in bonus.into_iter().enumerate() {
            let double = ClearAction {
                combo: combo as u32,
                ..action(Spin::None, 2)
            };
            assert_eq!(calculate_attack(&double), 1 + bonus);
        }
    }
}
