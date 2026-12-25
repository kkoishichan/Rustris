//! The place where a game calls things out: large words, and small lines below them.

use super::color::Rgb;
use super::letters::Word;
use super::look::{ALERT, PAPER};
use super::motion::Clock;
use super::picture::length;
use super::tower::Brush;
use crate::game::Game;
use crate::render::news;

/// Rows of pixels from one line of large words to the next, at scale 1.
const LINE_HEIGHT: i32 = 7;

pub struct Stage {
    pub x: i32,
    pub width: i32,
    pub is_centered: bool,
    /// Which rows are still free.
    pub rows: std::ops::Range<i32>,
}

impl Stage {
    /// How to write some words into this many rows with letters as large as possible: their size, and
    /// what goes into each line.
    fn layout<'a>(&self, words: &'a str, scale: i32, rows: i32) -> Option<(i32, Vec<&'a str>)> {
        let layouts = [vec![words], words.split(' ').collect()];
        let sizes = (1..=scale).rev();
        let mut layouts = sizes.flat_map(|size| layouts.clone().map(|lines| (size, lines)));
        layouts.find(|(size, lines)| {
            let height = (lines.len() as i32 * LINE_HEIGHT - 1) * size;
            let mut widths = lines.iter().map(|line| Word::new(line, &[], *size).width());
            height <= 2 * rows && widths.all(|width| width <= self.width)
        })
    }

    /// Whether there is room for these words in large letters, and for so many rows below them.
    pub fn has_room(&self, words: &str, scale: i32, below: i32) -> bool {
        let rows = self.rows.len() as i32 - below;
        self.layout(words, scale, rows).is_some()
    }

    /// Calls something out. `letters` tells how many letters there are to see yet. So many rows are
    /// left for what comes `below`, and one more is left free if possible.
    pub fn shout(
        &mut self,
        brush: &mut Brush,
        words: &str,
        colors: &[Rgb],
        letters: usize,
        below: i32,
    ) {
        let rows = self.rows.len() as i32 - below;
        if let Some((size, lines)) = self.layout(words, brush.scale, rows) {
            let mut spelled = 0;
            let mut y = 2 * self.rows.start;
            for line in lines {
                let word = Word {
                    letters: letters.saturating_sub(spelled),
                    ..Word::new(line, colors, size)
                };
                if self.is_centered {
                    word.write_centered(brush.picture, (self.x, y), self.width);
                } else {
                    word.write(brush.picture, (self.x, y));
                }
                spelled += line.chars().count();
                y += LINE_HEIGHT * size;
            }
            self.rows.start = ((y - size) as f32 / 2.0).ceil() as i32;
        } else {
            let color = match colors {
                [color] => *color,
                _ => brush.look.sun,
            };
            self.line(brush, words, color, true);
        }
        if self.rows.len() as i32 > below {
            self.rows.start += 1;
        }
    }

    /// Adds a small line, if there is room for it.
    pub fn line(&mut self, brush: &mut Brush, text: &str, color: Rgb, is_bold: bool) {
        let Some(row) = self.rows.next() else {
            return;
        };
        let x = if self.is_centered {
            self.x + (self.width - length(text)) / 2
        } else {
            self.x
        };
        if color == ALERT {
            brush.warning((x, row), text);
        } else if is_bold {
            brush.picture.write_bold(x, row, text, color);
        } else {
            brush.picture.write(x, row, text, color);
        }
    }

    /// Calls out what has just happened in a game.
    pub fn news(&mut self, brush: &mut Brush, game: &Game, is_waiting: bool, clock: &mut Clock) {
        let headline = news::headline(game, is_waiting);
        let details = news::details(game).filter(|_| !is_waiting);
        for time in [&headline, &details]
            .into_iter()
            .flatten()
            .filter_map(|news| news.lasts)
        {
            clock.refresh_after(time);
        }
        let said = headline.as_ref().map(|news| news.lines.join(" "));
        let lines = details.map_or(Vec::new(), |news| news.lines);
        let is_new = |line: &&String| {
            let mut said = said.iter();
            !said.any(|said| line.eq_ignore_ascii_case(said))
        };
        let mut lines: Vec<&String> = lines.iter().filter(is_new).collect();
        if let (Some(news), Some(words)) = (&headline, &said) {
            let below = lines.len().min(2) as i32;
            let letters = clock.letters(news.age);
            self.shout(brush, words, &[brush.look.sun], letters, below);
        }
        // What matters most comes last.
        lines.drain(..lines.len().saturating_sub(self.rows.len()));
        for line in lines {
            self.line(brush, line, PAPER, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_as_large_as_possible() {
        let layout = |width, scale, rows| {
            let stage = Stage {
                x: 0,
                width,
                is_centered: false,
                rows: 0..rows,
            };
            stage.layout("GAME OVER", scale, rows)
        };
        let both = vec!["GAME", "OVER"];
        assert_eq!(layout(30, 1, 3), Some((1, vec!["GAME OVER"])));
        assert_eq!(layout(29, 1, 7), Some((1, both.clone())));
        assert_eq!(layout(29, 1, 6), None);
        assert_eq!(layout(10, 1, 7), None);
        assert_eq!(layout(30, 2, 13), Some((2, both)));
        assert_eq!(layout(30, 2, 12), Some((1, vec!["GAME OVER"])));
    }
}
