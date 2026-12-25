use super::garbage::{GarbageAttack, calculate_attack};
use super::movement::LastMove;
use super::piece::{BUFFER_HEIGHT, KIND_T, T_FRONT_CORNERS};
use super::{Event, Game, GameMode, Lock, Phase};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl Game {
    /// Three-corner rule: a T that was rotated into place with three corners around its centre
    /// filled. It is a mini unless both corners it points at are among them, or the T has come a
    /// long way.
    fn detect_spin(&self) -> Spin {
        let piece = &self.current;
        let LastMove::Rotate { far_kick } = self.last_move else {
            return Spin::None;
        };
        if piece.kind != KIND_T {
            return Spin::None;
        }
        let filled = |corners: &[[i32; 2]; 2]| {
            corners
                .iter()
                .filter(|&&[dr, dc]| self.board.is_solid(piece.row + dr, piece.col + dc))
                .count()
        };
        let rotation = usize::from(piece.rotation);
        let front = filled(&T_FRONT_CORNERS[rotation]);
        let back = filled(&T_FRONT_CORNERS[(rotation + 2) % 4]);
        match (front, back) {
            (2, 1..) => Spin::Full,
            (1, 2) if far_kick => Spin::Full,
            (1, 2) => Spin::Mini,
            _ => Spin::None,
        }
    }

    /// Fixes the current piece in place, scores it and starts whatever comes next.
    pub(super) fn lock_piece(&mut self, events: &mut Vec<Event>) {
        let spin = self.detect_spin();
        let cells = self.current.cells();
        let is_out_of_sight = cells.iter().all(|&(row, _)| row < BUFFER_HEIGHT as i32);
        self.board.place(&self.current);
        let rows = self.board.full_rows();
        let lines = rows.len() as u32;
        let is_over_the_top = is_out_of_sight && lines == 0;
        let all_clear = lines > 0 && self.board.is_empty_without(&rows);

        let mut action = self.score(spin, lines, all_clear);
        let level_up = self.update_level();
        let mut attack = None;
        let since = self.time;

        if lines > 0 {
            if self.goal().is_some_and(|goal| self.lines >= goal) {
                self.finished_at = Some(self.time);
            }
            if let Some(action) = action.as_mut().filter(|_| self.mode == GameMode::Versus) {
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
        } else {
            let holes = self.incoming.take_holes();
            self.phase = if holes.is_empty() {
                Phase::Entry { since }
            } else {
                Phase::Rising {
                    holes,
                    risen: 0,
                    since,
                }
            };
        }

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

    fn score(&mut self, spin: Spin, lines: u32, all_clear: bool) -> Option<ClearAction> {
        let mut back_to_back = false;
        if lines > 0 {
            let difficult = lines == 4 || spin != Spin::None;
            back_to_back = difficult && self.back_to_back;
            self.back_to_back = difficult;
            self.streak += 1;
            self.lines += lines;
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
        points *= self.level;
        self.score = self.score.saturating_add(points);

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

    /// Returns whether the level went up.
    fn update_level(&mut self) -> bool {
        if !matches!(self.mode, GameMode::Marathon | GameMode::Endless) {
            return false;
        }
        let start = self.settings.level;
        let mut level = start + self.lines / 10;
        if let Some(cap) = self.settings.level_cap {
            level = level.min(cap.max(start));
        }
        std::mem::replace(&mut self.level, level) < level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::board::Board;
    use crate::game::piece::Piece;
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
