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
    /// What can be read for as long as the game waits for the player.
    pub fn waiting(word: &str) -> Self {
        Self {
            lines: vec![word.to_string()],
            age: Duration::MAX,
            lasts: None,
        }
    }

    /// News that are worth reading until they reach a certain age.
    fn until(age: Duration, end: Duration, lines: impl FnOnce() -> Vec<String>) -> Option<Self> {
        let lasts = end.checked_sub(age).filter(|left| !left.is_zero())?;
        Some(Self {
            lines: lines(),
            age,
            lasts: Some(lasts),
        })
    }

    /// Whether this is READY after a pause. There are pieces on the board then, and the player has to
    /// see them, so it cannot be in front of them.
    pub fn is_for_a_return(&self, game: &Game) -> bool {
        self.lasts.is_none() && !game.elapsed().is_zero()
    }
}

/// What is called out while the game waits for the player, and when it begins.
pub fn start(game: &Game, is_waiting: bool) -> Option<News> {
    if is_waiting {
        return Some(News::waiting("READY"));
    }
    News::until(game.elapsed(), GO_TIME, || vec!["GO!".to_string()])
}

/// What is worth large letters, in one or two lines.
pub fn headline(game: &Game) -> Option<News> {
    let clear = game.last_action();
    let clear = clear.map(|(action, age)| (clear_headline(action), age));
    event_headline(clear, game.level, game.last_level_up())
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
            News::until(age, SHORT_HEADLINE_TIME, || words).or_else(|| {
                let age = age.saturating_sub(SHORT_HEADLINE_TIME);
                News::until(age, HEADLINE_TIME, new_level)
            })
        }
        // Otherwise, what is newer takes the place of the other for good.
        (Some((words, age)), since) if since.is_none_or(|since| age < since) => {
            News::until(age, HEADLINE_TIME, || words)
        }
        (_, Some(age)) => News::until(age, HEADLINE_TIME, new_level),
        (_, None) => None,
    }
}

/// Only what is rare enough to be worth it.
fn clear_headline(action: &ClearAction) -> Vec<String> {
    let name = if action.all_clear {
        "All Clear".to_string()
    } else {
        rare_name(action).unwrap_or_default()
    };
    let words = name.split_whitespace();
    words.map(str::to_uppercase).collect()
}

/// What a clear or T-spin is called, unless it is a common one.
fn rare_name(action: &ClearAction) -> Option<String> {
    match (action.spin, action.lines) {
        (Spin::Full, 0) => Some("T-Spin".to_string()),
        (Spin::Full, lines) => Some(format!("T-Spin {}", text::clear(lines))),
        (_, 4) => Some(text::clear(4).to_string()),
        _ => None,
    }
}

/// Everything about the last line clear or T-spin that large letters do not say, in short parts. Where
/// there is no room for that, so many kinds of parts are left out.
pub fn details(game: &Game, left_out: usize) -> Option<News> {
    let (action, age) = game.last_action()?;
    let is_match = game.mode.is_match();
    News::until(age, DETAILS_TIME, || parts(action, is_match, left_out))
}

/// Such as "Mini T-Spin", "Double", "B2B", "+1,850", "Combo x2", "Sent 6".
fn parts(action: &ClearAction, is_match: bool, left_out: usize) -> Vec<String> {
    let rare = rare_name(action);
    let clear = text::clear(action.lines);
    // What the player has seen anyway is the first to go.
    let is_told = rare.is_some() || clear.is_empty() || left_out > 0;
    let parts = [
        rare.filter(|_| action.all_clear),
        // Together with the lines, this would be too long for the middle of a match.
        (action.spin == Spin::Mini).then(|| "Mini T-Spin".to_string()),
        (!is_told).then(|| clear.to_string()),
        (action.back_to_back && left_out < 3).then(|| "B2B".to_string()),
        // That is not what a match is about.
        (!is_match).then(|| format!("+{}", text::grouped(action.points))),
        (action.combo > 0 && left_out < 2).then(|| format!("Combo x{}", action.combo)),
        (action.sent > 0).then(|| format!("Sent {}", action.sent)),
    ];
    parts.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::clear_first_line;
    use crate::game::{GameMode, Settings};

    #[test]
    fn news_go_after_a_while() {
        let mut game = Game::new(GameMode::Marathon, &Settings::default());
        let words = |game: &Game| start(game, false).map(|news| news.lines.concat());
        assert_eq!(start(&game, true).unwrap().lines, ["READY"]);
        assert_eq!(words(&game).as_deref(), Some("GO!"));
        let mut now = clear_first_line(&mut game);
        assert_eq!(words(&game), None);
        assert_eq!(details(&game, 0).unwrap().lines, ["Single", "+100"]);
        while let Some(news) = details(&game, 0) {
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
        // What comes second is just as new when it does.
        let clear = Some((vec!["TETRIS".to_string()], SHORT_HEADLINE_TIME));
        let level = event_headline(clear, 2, Some(SHORT_HEADLINE_TIME));
        assert_eq!(level.unwrap().age, Duration::ZERO);
        for before in [300, 1200, 2000, 5000] {
            assert_eq!(said(Some("TETRIS"), Some(before)), ["TETRIS", ""]);
        }
        // A new level that does not come from a clear can also be the newer one.
        let words = |age| Some((vec!["TETRIS".to_string()], ms(age)));
        let news = |clear, level| event_headline(words(clear), 2, Some(ms(level)));
        for (clear, level) in [(300, 0), (1500, 1200), (5000, 1700)] {
            assert_eq!(news(clear, level).unwrap().lines, ["LEVEL 2"]);
        }
        assert_eq!(news(1900, 1800), None);
    }

    #[test]
    fn everything_about_a_clear_is_told_once() {
        let single = ClearAction {
            lines: 1,
            spin: Spin::None,
            back_to_back: false,
            combo: 0,
            all_clear: false,
            points: 100,
            sent: 0,
        };
        for (lines, spin, all_clear, headline, details) in [
            (3, Spin::None, false, "", "Triple +100"),
            (4, Spin::None, false, "TETRIS", "+100"),
            (1, Spin::Mini, false, "", "Mini T-Spin Single +100"),
            (0, Spin::Mini, false, "", "Mini T-Spin +100"),
            (0, Spin::Full, false, "T-SPIN", "+100"),
            (2, Spin::Full, false, "T-SPIN DOUBLE", "+100"),
            (1, Spin::None, true, "ALL CLEAR", "Single +100"),
            (4, Spin::None, true, "ALL CLEAR", "Tetris +100"),
            (2, Spin::Full, true, "ALL CLEAR", "T-Spin Double +100"),
        ] {
            let action = ClearAction {
                lines,
                spin,
                all_clear,
                ..single
            };
            assert_eq!(clear_headline(&action).join(" "), headline);
            assert_eq!(parts(&action, false, 0).join(" "), details);
        }
    }

    #[test]
    fn what_the_player_has_seen_is_the_first_to_go() {
        let action = ClearAction {
            lines: 2,
            spin: Spin::Mini,
            back_to_back: true,
            combo: 3,
            all_clear: true,
            points: 4000,
            sent: 10,
        };
        for (is_match, left_out, expected) in [
            (
                false,
                0,
                "Mini T-Spin, Double, B2B, +4,000, Combo x3, Sent 10",
            ),
            (true, 0, "Mini T-Spin, Double, B2B, Combo x3, Sent 10"),
            (true, 1, "Mini T-Spin, B2B, Combo x3, Sent 10"),
            (true, 2, "Mini T-Spin, B2B, Sent 10"),
            (true, 3, "Mini T-Spin, Sent 10"),
        ] {
            assert_eq!(parts(&action, is_match, left_out).join(", "), expected);
        }
    }
}
