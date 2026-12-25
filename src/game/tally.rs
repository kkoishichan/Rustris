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
    /// The most clears one after the other, not counting the first of them.
    pub longest_combo: u32,
    /// Lines of garbage for the opponent.
    pub sent: u32,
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
        self.all_clears = self.all_clears.saturating_add(other.all_clears);
        self.longest_combo = self.longest_combo.max(other.longest_combo);
        self.sent = self.sent.saturating_add(other.sent);
    }

    /// How many pieces have locked.
    pub fn total_pieces(&self) -> u32 {
        total(&self.pieces)
    }

    /// How many T-spins have cleared something, small ones included.
    pub fn t_spin_clears(&self) -> u32 {
        total(&self.mini_t_spins[1..]).saturating_add(total(&self.t_spins[1..]))
    }
}

fn total(counts: &[u32]) -> u32 {
    counts.iter().fold(0, |sum, &n| sum.saturating_add(n))
}
