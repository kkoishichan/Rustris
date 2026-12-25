use super::field::Field;
use super::garbage::{GarbageAttack, GarbageQueue, calculate_attack};
use super::movement::LastMove;
use super::{Event, Game, GameMode, Lock, Phase, classic};

/// How many lines it takes to reach the next level.
pub(super) const LINES_PER_LEVEL: u32 = 10;
/// What it is worth to beat an opponent, for every level that the opponent had.
const VICTORY_POINTS: u32 = 10_000;

/// From the least to the best.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spin {
    None,
    Mini,
    Full,
}

/// A line clear or T-spin: what it was and what it earned.
#[derive(Clone, Debug, PartialEq)]
pub struct ClearAction {
    pub lines: u32,
    pub spin: Spin,
    pub back_to_back: bool,
    /// Clears in a row before this one.
    pub combo: u32,
    pub all_clear: bool,
    pub points: u32,
    /// Lines of garbage for the opponent.
    pub sent: u32,
}

fn base_points(spin: Spin, lines: u32) -> u32 {
    match (spin, lines) {
        (Spin::None, 1) => 100,
        (Spin::None, 2) => 300,
        (Spin::None, 3) => 500,
        (Spin::None, 4) => 800,
        (Spin::Mini, 0) => 100,
        (Spin::Mini, 1) => 200,
        (Spin::Mini, 2) => 400,
        (Spin::Full, 0) => 400,
        (Spin::Full, 1) => 800,
        (Spin::Full, 2) => 1200,
        (Spin::Full, 3) => 1600,
        _ => 0,
    }
}

fn all_clear_points(lines: u32, back_to_back: bool) -> u32 {
    match lines {
        1 => 800,
        2 => 1200,
        3 => 1800,
        4 if back_to_back => 3200,
        4 => 2000,
        _ => 0,
    }
}

/// What makes clears in a row worth more than others.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Chain {
    /// Consecutive pieces that cleared lines.
    pub streak: u32,
    /// Whether the last clear was a difficult one: a Tetris or a T-spin.
    pub back_to_back: bool,
}

impl Chain {
    /// Goes on with a piece that has locked. Returns what that was and what it earns at level 1, if
    /// it was a line clear or a T-spin.
    pub fn extend(&mut self, spin: Spin, lines: u32, all_clear: bool) -> Option<ClearAction> {
        let mut back_to_back = false;
        if lines > 0 {
            let difficult = lines == 4 || spin != Spin::None;
            back_to_back = difficult && self.back_to_back;
            self.back_to_back = difficult;
            self.streak += 1;
        } else {
            self.streak = 0;
            if spin == Spin::None {
                return None;
            }
        }
        let combo = self.streak.saturating_sub(1);

        let base = base_points(spin, lines);
        let mut points = base + 50 * combo;
        if back_to_back {
            points += base / 2;
        }
        if all_clear {
            points += all_clear_points(lines, back_to_back);
        }

        Some(ClearAction {
            lines,
            spin,
            back_to_back,
            combo,
            all_clear,
            points,
            sent: 0,
        })
    }
}

impl Game {
    fn detect_spin(&self) -> Spin {
        match self.last_move {
            LastMove::Rotate { far_kick } => self.board.spin(&self.current, far_kick),
            LastMove::Fall | LastMove::Shift => Spin::None,
        }
    }

    /// Fixes the current piece in place, scores it and starts whatever comes next.
    pub(super) fn lock_piece(&mut self, events: &mut Vec<Event>) {
        let spin = self.detect_spin();
        self.board.place(&self.current);
        if self.mode == GameMode::Classic {
            self.board.clear_buffer();
        }
        let rows = self.board.full_rows();
        let lines = rows.len() as u32;
        // The garbage of a beaten opponent is about to make room. If there is none, the next piece will
        // tell.
        let is_over_the_top = self.current.is_out_of_sight() && lines == 0 && !self.drops_garbage;
        let all_clear = lines > 0 && self.board.is_empty_without(&rows);

        let level = self.own_level();
        self.lines += lines;
        let level_up = self.update_level();
        let mut action = match self.mode {
            // There, it is the level that counts which the lines have led to.
            GameMode::Classic => classic::clear(lines, self.level),
            _ => self
                .chain
                .extend(spin, lines, all_clear)
                .map(|action| ClearAction {
                    points: action.points * level,
                    ..action
                }),
        };
        let points = action.as_ref().map_or(0, |action| action.points);
        // Whoever has let go before that gets nothing for the way down.
        let pushed_rows = if self.held.is_dropping() {
            self.pushed_rows
        } else {
            0
        };
        self.score = self.score.saturating_add(points + pushed_rows);
        let mut attack = None;
        let since = self.time;

        if lines > 0 {
            if self.goal().is_some_and(|goal| self.lines >= goal) {
                self.finished_at = Some(self.time);
            }
            if let Some(action) = action.as_mut().filter(|_| self.mode.is_match()) {
                action.sent = self.incoming.cancel(calculate_attack(action));
                attack = GarbageAttack::new(action.sent);
            }
            self.phase = if self.settings.clear_delay_ms > 0 {
                Phase::Clearing { rows, since }
            } else {
                self.board.remove_rows(&rows);
                Phase::Entry { since }
            };
        } else if is_over_the_top && self.mode.can_be_lost() {
            self.phase = Phase::Over;
        } else if self.drops_garbage || self.pending_garbage() == 0 {
            // What the next opponent has sent waits until the garbage of the last one is gone.
            self.phase = Phase::Entry { since };
        } else {
            self.phase = Phase::Rising {
                holes: self.incoming.take_holes(),
                risen: 0,
                since,
            };
        }

        self.tally.count(self.current.kind, action.as_ref());
        if let Some(action) = &action {
            self.history.action = Some((action.clone(), self.time));
        }
        if level_up {
            self.history.level_up = Some(((), self.time));
        }
        events.push(Event::Locked(Lock {
            action,
            level_up,
            attack,
        }));
        if is_over_the_top && self.phase != Phase::Over {
            self.empty_board(events);
        }
        if matches!(self.phase, Phase::Rising { .. }) {
            events.push(Event::GarbageRising);
        }
    }

    /// Returns whether the level went up.
    fn update_level(&mut self) -> bool {
        if !self.mode.gets_faster() {
            return false;
        }
        let start = self.settings.level;
        let mut level = match self.mode {
            GameMode::Classic => classic::level(start, self.lines),
            _ => start + self.lines / LINES_PER_LEVEL,
        };
        if let Some(cap) = self.settings.level_cap {
            level = level.min(cap.max(start));
        }
        std::mem::replace(&mut self.level, level) < level
    }

    /// The opponent has topped out, and the next one is a level better. The player gets points for that
    /// and is rid of all garbage.
    pub fn beat_opponent(&mut self) {
        let points = VICTORY_POINTS.saturating_mul(self.level);
        self.score = self.score.saturating_add(points);
        self.level += 1;
        self.history.level_up = Some(((), self.time));
        self.history.attack = None;
        self.incoming = GarbageQueue::default();
        if let Phase::Rising { since, .. } = self.phase {
            self.phase = Phase::Entry { since };
        }
        // What is on the board has to wait: the piece in play may lie on it, and full rows may be about
        // to go.
        self.drops_garbage = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::board::Board;
    use crate::game::piece::{KIND_T, Piece};
    use crate::game::{GameMode, Settings};

    #[test]
    fn points_follow_the_guideline() {
        for (spin, by_lines) in [
            (Spin::None, &[0, 100, 300, 500, 800][..]),
            (Spin::Mini, &[100, 200, 400]),
            (Spin::Full, &[400, 800, 1200, 1600]),
        ] {
            for (lines, &points) in by_lines.iter().enumerate() {
                assert_eq!(base_points(spin, lines as u32), points);
            }
        }
        let all_clear = [1, 2, 3, 4].map(|lines| all_clear_points(lines, false));
        assert_eq!(all_clear, [800, 1200, 1800, 2000]);
        assert_eq!(all_clear_points(4, true), 3200);
    }

    #[test]
    fn a_t_spin_is_full_if_both_corners_it_points_at_are_filled() {
        const CORNERS: [(i32, i32); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
        let mut game = Game::new(GameMode::Marathon, &Settings::default());
        for (rotation, (down, right)) in [(-1, 0), (0, 1), (1, 0), (0, -1)].into_iter().enumerate()
        {
            for free in CORNERS {
                game.current = Piece {
                    rotation: rotation as u8,
                    row: 30,
                    ..Piece::new(KIND_T)
                };
                game.last_move = LastMove::Rotate { far_kick: false };
                game.board = Board::new();
                for (dr, dc) in CORNERS.into_iter().filter(|&corner| corner != free) {
                    game.board[(30 + dr) as usize][(game.current.col + dc) as usize] = 1;
                }
                let points_at_free = free.0 * down + free.1 * right > 0;
                let expected = if points_at_free {
                    Spin::Mini
                } else {
                    Spin::Full
                };
                assert_eq!(game.detect_spin(), expected, "{rotation} {free:?}");
            }
        }
    }
}
