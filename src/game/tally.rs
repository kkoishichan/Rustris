//! What a player has done in the course of a game, for whoever keeps count of it.

use serde::{Deserialize, Serialize};

use super::piece::KIND_COUNT;
use super::scoring::{ClearAction, Spin};

/// Field names are part of the file that keeps the statistics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    /// How many pieces of each kind have locked.
    pub pieces: [u32; KIND_COUNT],
    /// How many of them have cleared one, two, three and four lines, other than by a T-spin.
    pub clears: [u32; 4],
    /// Mini T-spins and full ones, by the lines that they have cleared, from none on.
    pub mini_t_spins: [u32; 3],
    pub t_spins: [u32; 4],
    pub all_clears: u32,
    /// How many clears were back-to-back, and the most of them without an ordinary one in between.
    pub back_to_backs: u32,
    pub longest_back_to_back: u32,
    /// The most clears one after the other, not counting the first of them.
    pub longest_combo: u32,
    /// Lines of garbage for the opponent.
    pub sent: u32,
    /// How many clears have been back-to-back since the last ordinary one. That only matters as long as
    /// the game goes on.
    #[serde(skip)]
    back_to_back: u32,
}

impl Tally {
    /// A piece has locked, and `action` is what it has achieved.
    pub(super) fn count(&mut self, kind: usize, action: Option<&ClearAction>) {
        self.pieces[kind] += 1;
        let Some(action) = action else {
            return;
        };
        let lines = action.lines as usize;
        let slot = match action.spin {
            Spin::None => self.clears.get_mut(lines - 1),
            Spin::Mini => self.mini_t_spins.get_mut(lines),
            Spin::Full => self.t_spins.get_mut(lines),
        };
        if let Some(slot) = slot {
            *slot += 1;
        }
        self.all_clears += u32::from(action.all_clear);
        self.longest_combo = self.longest_combo.max(action.combo);
        self.sent += action.sent;
        if action.back_to_back {
            self.back_to_backs += 1;
            self.back_to_back += 1;
            self.longest_back_to_back = self.longest_back_to_back.max(self.back_to_back);
        } else if lines > 0 {
            // A T-spin without lines does not end it.
            self.back_to_back = 0;
        }
    }

    /// Takes the games of another tally in as well.
    pub fn add(&mut self, other: &Self) {
        let add = |own: &mut [u32], other: &[u32]| {
            for (own, other) in own.iter_mut().zip(other) {
                *own = own.saturating_add(*other);
            }
        };
        add(&mut self.pieces, &other.pieces);
        add(&mut self.clears, &other.clears);
        add(&mut self.mini_t_spins, &other.mini_t_spins);
        add(&mut self.t_spins, &other.t_spins);
        for (own, other) in [
            (&mut self.all_clears, other.all_clears),
            (&mut self.back_to_backs, other.back_to_backs),
            (&mut self.sent, other.sent),
        ] {
            *own = own.saturating_add(other);
        }
        let longest = &mut self.longest_back_to_back;
        *longest = other.longest_back_to_back.max(*longest);
        self.longest_combo = self.longest_combo.max(other.longest_combo);
    }

    /// How many pieces have locked.
    pub fn total_pieces(&self) -> u32 {
        total(&self.pieces)
    }

    /// How many small T-spins there have been, whatever they have cleared.
    pub fn total_mini_t_spins(&self) -> u32 {
        total(&self.mini_t_spins)
    }
}

fn total(counts: &[u32]) -> u32 {
    counts.iter().fold(0, |sum, &n| sum.saturating_add(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Games in which everything has happened so many times.
    fn everything(n: u32) -> Tally {
        Tally {
            pieces: [n; KIND_COUNT],
            clears: [n; 4],
            mini_t_spins: [n; 3],
            t_spins: [n; 4],
            all_clears: n,
            back_to_backs: n,
            longest_back_to_back: n,
            longest_combo: n,
            sent: n,
            back_to_back: 0,
        }
    }

    #[test]
    fn games_add_up_but_their_chains_do_not() {
        let expected = Tally {
            longest_back_to_back: 3,
            longest_combo: 3,
            ..everything(5)
        };
        for (first, second) in [(2, 3), (3, 2)] {
            let mut all = everything(first);
            all.add(&everything(second));
            assert_eq!(all, expected);
        }
    }
}
