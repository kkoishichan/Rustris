use super::scoring::LINES_PER_LEVEL;
use super::{Game, GameMode, classic};

/// How much of the way a game has covered, from 0 to 1.
pub struct Progress {
    /// To the next level, if there is one.
    pub level: Option<f32>,
    /// To the end of the game, if it has one.
    pub goal: Option<f32>,
}

impl Progress {
    pub fn of(game: &Game) -> Self {
        let is_highest = game.settings.level_cap.is_some_and(|cap| game.level >= cap);
        let level = match game.mode {
            GameMode::Classic => classic::level_progress(game.settings.level, game.lines),
            _ => (game.lines % LINES_PER_LEVEL) as f32 / LINES_PER_LEVEL as f32,
        };
        Self {
            level: (game.mode.gets_faster() && !is_highest).then_some(level),
            goal: match (game.goal(), game.time_remaining()) {
                (Some(goal), _) => Some((game.lines as f32 / goal as f32).min(1.0)),
                (None, Some(left)) => {
                    Some(1.0 - left.as_secs_f32() / game.settings.ultra_time as f32)
                }
                (None, None) => None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{GameMode, Settings};

    #[test]
    fn progress_depends_on_the_mode() {
        let of = |mode, lines, level| {
            let mut game = Game::new(mode, &Settings::default());
            (game.lines, game.level) = (lines, level);
            let Progress { level, goal } = Progress::of(&game);
            (level, goal)
        };
        assert_eq!(of(GameMode::Marathon, 75, 8), (Some(0.5), Some(0.5)));
        assert_eq!(of(GameMode::Endless, 75, 8), (Some(0.5), None));
        // There is no higher level.
        assert_eq!(of(GameMode::Endless, 155, 15), (None, None));
        assert_eq!(of(GameMode::Sprint, 10, 1), (None, Some(0.25)));
        // Four lines at once can be more than it takes.
        assert_eq!(of(GameMode::Sprint, 42, 1), (None, Some(1.0)));
        assert_eq!(of(GameMode::Ultra, 10, 1), (None, Some(0.0)));
        assert_eq!(of(GameMode::Versus, 10, 1), (None, None));
    }
}
