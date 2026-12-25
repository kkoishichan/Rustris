//! What a game calls out.

use std::time::Duration;

use super::text;
use crate::game::{ClearAction, Game, Spin};

/// For how long the details of a line clear can be read.
const DETAILS_TIME: Duration = Duration::from_secs(3);
/// The same for the large words, and for those that have to make room for others.
const HEADLINE_TIME: Duration = Duration::from_millis(1800);
const SHORT_HEADLINE_TIME: Duration = Duration::from_millis(900);
/// How long the start of a game is announced.
const GO_TIME: Duration = Duration::from_millis(700);

const T_SPIN: &str = "T-SPIN";

/// Something to be read for a while.
#[derive(Debug, PartialEq)]
pub struct News {
    pub lines: Vec<String>,
    /// How long ago they came.
    pub age: Duration,
    /// How much of that time is left, if it does not depend on the player.
    pub lasts: Option<Duration>,
}

impl News {
    /// News that are worth reading until they reach a certain age.
    fn until(age: Duration, end: Duration, lines: impl FnOnce() -> Vec<String>) -> Option<Self> {
        let lasts = end.checked_sub(age).filter(|left| !left.is_zero())?;
        Some(Self {
            lines: lines(),
            age,
            lasts: Some(lasts),
        })
    }

    /// The first line, if it says enough without the second one.
    pub fn in_short(&self) -> Option<&str> {
        let first = self.lines.first()?;
        (first == T_SPIN).then_some(first)
    }
}

/// What goes into the largest letters that there are, in one or two lines. `is_waiting` tells whether
/// the game waits for the player.
pub fn headline(game: &Game, is_waiting: bool) -> Option<News> {
    if is_waiting {
        return Some(News {
            lines: vec!["READY".to_string()],
            age: Duration::MAX,
            lasts: None,
        });
    }
    let clear = game.last_action();
    let clear = clear.map(|(action, age)| (clear_headline(action), age));
    let news = event_headline(clear, game.level, game.last_level_up());
    news.or_else(|| News::until(game.elapsed(), GO_TIME, || vec!["GO!".to_string()]))
}

/// Calls out the last clear, unless there are no words for it, and the last new level. The other times
/// are how long ago they were.
fn event_headline(
    clear: Option<(Vec<String>, Duration)>,
    level: u32,
    level_up: Option<Duration>,
) -> Option<News> {
    let new_level = || vec![format!("LEVEL {level}")];
    match (clear.filter(|(words, _)| !words.is_empty()), level_up) {
        // The clear that has led to the level comes first and makes room for it.
        (Some((words, age)), Some(since)) if since == age => {
            let end = SHORT_HEADLINE_TIME + HEADLINE_TIME;
            News::until(age, SHORT_HEADLINE_TIME, || words)
                .or_else(|| News::until(age, end, new_level))
        }
        // A later one takes its place for good.
        (Some((words, age)), _) => News::until(age, HEADLINE_TIME, || words),
        (None, Some(age)) => News::until(age, HEADLINE_TIME, new_level),
        (None, None) => None,
    }
}

/// Only what is rare enough to be worth it.
fn clear_headline(action: &ClearAction) -> Vec<String> {
    let lines = match (action.spin, action.lines) {
        _ if action.all_clear => vec!["ALL", "CLEAR"],
        (Spin::Full, 0) => vec![T_SPIN],
        (Spin::Full, lines) => vec![T_SPIN, text::clear(lines)],
        (_, 4) => vec!["TETRIS"],
        _ => vec![],
    };
    lines.into_iter().map(str::to_uppercase).collect()
}

/// Everything about the last line clear or T-spin, in short lines.
pub fn details(game: &Game) -> Option<News> {
    let (action, age) = game.last_action()?;
    News::until(age, DETAILS_TIME, || text::action(action))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::clear_first_line;
    use crate::game::{GameMode, Settings};

    #[test]
    fn news_go_after_a_while() {
        let mut game = Game::new(GameMode::Marathon, &Settings::default());
        let words = |game: &Game| headline(game, false).map(|news| news.lines.concat());
        assert_eq!(headline(&game, true).unwrap().lines, ["READY"]);
        assert_eq!(words(&game).as_deref(), Some("GO!"));
        let mut now = clear_first_line(&mut game);
        assert_eq!(words(&game), None);
        assert_eq!(details(&game).unwrap().lines, ["Single", "+100"]);
        while let Some(news) = details(&game) {
            now += news.lasts.unwrap();
            game.update(now);
        }
        assert_eq!(game.last_action().unwrap().1, DETAILS_TIME);
    }

    /// What is called out every 0.3 seconds after a clear, if there has been a new level some time
    /// before that.
    #[test]
    fn old_news_do_not_come_back() {
        let ms = Duration::from_millis;
        let said = |clear: Option<&str>, level_up: Option<u64>| {
            let mut said = Vec::new();
            for age in (0..3000).step_by(300) {
                let words = clear.map(|word| vec![word.to_string()]);
                let clear = Some((words.unwrap_or_default(), ms(age)));
                let level_up = level_up.map(|before| ms(before + age));
                let news = event_headline(clear, 2, level_up);
                said.push(news.map_or(String::new(), |news| news.lines.concat()));
            }
            said.dedup();
            said
        };
        assert_eq!(said(None, None), [""]);
        assert_eq!(said(Some("TETRIS"), None), ["TETRIS", ""]);
        assert_eq!(said(None, Some(0)), ["LEVEL 2", ""]);
        assert_eq!(said(Some("TETRIS"), Some(0)), ["TETRIS", "LEVEL 2", ""]);
        for before in [300, 1200, 2000, 5000] {
            assert_eq!(said(Some("TETRIS"), Some(before)), ["TETRIS", ""]);
        }
    }

    #[test]
    fn rare_clears_are_called_out() {
        let clear = |lines, spin, all_clear| {
            clear_headline(&ClearAction {
                lines,
                spin,
                back_to_back: false,
                combo: 0,
                all_clear,
                points: 100,
                sent: 0,
            })
            .join(" ")
        };
        assert_eq!(clear(3, Spin::None, false), "");
        assert_eq!(clear(4, Spin::None, false), "TETRIS");
        assert_eq!(clear(1, Spin::Mini, false), "");
        assert_eq!(clear(0, Spin::Full, false), "T-SPIN");
        assert_eq!(clear(2, Spin::Full, false), "T-SPIN DOUBLE");
        assert_eq!(clear(4, Spin::None, true), "ALL CLEAR");
    }
}
