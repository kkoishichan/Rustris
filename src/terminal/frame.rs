use crossterm::Command;
use crossterm::style::{Color, SetForegroundColor};

/// A screen as lines of text with embedded colour codes.
///
/// Every line begins and ends in the default colour and erases the rest of its row, so lines can be
/// compared with what is already on the terminal and redrawn one by one.
#[derive(Default)]
pub struct Frame {
    text: String,
    line_ends: Vec<usize>,
    color: Option<Color>,
    /// Width of the current line so far.
    column: usize,
    /// Spaces that are part of that, but not of `text` yet. At the end of a line nobody needs them.
    spaces: usize,
    /// Set if the current line goes up to the edge of the terminal.
    is_full: bool,
    /// The column that belongs in the middle of the terminal.
    pub center: usize,
    /// Columns that should stay visible, even if that means moving off-centre.
    pub width: usize,
    /// Columns without which the frame is of no use.
    pub min_width: usize,
    /// Lines at the top that are left out if the terminal is too low for them.
    pub header: usize,
    /// Columns of the terminal, 0 if that is unknown. Nothing is put beyond its edge.
    pub max_width: usize,
    /// Set if the wheel of the mouse must not do anything. Otherwise terminals turn it into arrow
    /// keys, which is fine in a menu, but not where they move a piece.
    pub captures_mouse: bool,
}

impl Frame {
    pub fn clear(&mut self) {
        self.text.clear();
        self.line_ends.clear();
        self.color = None;
        self.captures_mouse = false;
    }

    /// The column of the terminal at which the frame begins, so that it is centred if there is enough
    /// room. What this depends on has to be set before anything is put.
    pub fn left(&self) -> usize {
        let centered = (self.max_width / 2).saturating_sub(self.center);
        centered.min(self.max_width.saturating_sub(self.width))
    }

    pub fn put(&mut self, text: &str) {
        self.put_colored(text, None);
    }

    pub fn put_colored(&mut self, text: &str, color: impl Into<Option<Color>>) {
        let width = text.chars().count();
        let room = match self.max_width {
            0 => usize::MAX,
            max_width => max_width.saturating_sub(self.left() + self.column),
        };
        self.column += width;
        if room == 0 {
            return;
        }
        self.is_full = width >= room;
        // Spaces look the same in every colour, so they come before a change.
        let spaces = std::mem::take(&mut self.spaces);
        self.text.extend(std::iter::repeat_n(' ', spaces));
        self.set_color(color.into());
        self.text.extend(text.chars().take(room));
    }

    pub fn space(&mut self, width: usize) {
        self.spaces += width;
        self.column += width;
    }

    /// Width of the current line so far.
    pub fn column(&self) -> usize {
        self.column
    }

    /// Continues the line at a certain column, unless it is longer than that already.
    pub fn space_until(&mut self, column: usize) {
        self.space(column.saturating_sub(self.column));
    }

    pub fn end_line(&mut self) {
        self.set_color(None);
        // The cursor cannot get past the edge, so there it would erase what has just been put.
        if !self.is_full {
            self.text.push_str("\x1b[K");
        }
        self.line_ends.push(self.text.len());
        (self.column, self.spaces, self.is_full) = (0, 0, false);
    }

    fn set_color(&mut self, color: Option<Color>) {
        if self.color != color {
            self.color = color;
            SetForegroundColor(color.unwrap_or(Color::Reset))
                .write_ansi(&mut self.text)
                .expect("writing to a string cannot fail");
        }
    }

    pub fn line_count(&self) -> usize {
        self.line_ends.len()
    }

    pub fn lines(&self) -> impl Iterator<Item = &str> {
        let mut start = 0;
        self.line_ends.iter().map(move |&end| {
            let line = &self.text[start..end];
            start = end;
            line
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_starts_and_ends_in_the_default_colour() {
        let mut frame = Frame::default();
        frame.put("a");
        frame.put_colored("b", Color::Red);
        frame.space(2);
        frame.put_colored("c", Color::Red);
        frame.end_line();
        frame.end_line();
        frame.put_colored("d", None);
        frame.end_line();
        let lines: Vec<_> = frame.lines().collect();
        assert_eq!(
            lines,
            ["a\x1b[38;5;9mb  c\x1b[39m\x1b[K", "\x1b[K", "d\x1b[K"]
        );
        frame.clear();
        assert_eq!((frame.line_count(), frame.lines().count()), (0, 0));
    }

    #[test]
    fn lines_can_go_on_at_a_certain_column() {
        let mut frame = Frame::default();
        frame.put("äh");
        frame.space_until(4);
        frame.put_colored("x", Color::Red);
        assert_eq!(frame.column(), 5);
        frame.space_until(3);
        frame.put_colored("y", Color::Red);
        // Nobody sees spaces at the end.
        frame.space(9);
        frame.end_line();
        frame.put("z");
        frame.end_line();
        let lines: Vec<_> = frame.lines().collect();
        assert_eq!(lines, ["äh  \x1b[38;5;9mxy\x1b[39m\x1b[K", "z\x1b[K"]);
    }

    #[test]
    fn nothing_is_put_beyond_the_edge() {
        let mut frame = Frame {
            width: 4,
            max_width: 4,
            ..Frame::default()
        };
        frame.put("ab");
        frame.space(1);
        frame.put("cd");
        frame.space(1);
        frame.put_colored("e", Color::Red);
        assert_eq!(frame.column(), 7);
        frame.end_line();
        frame.put("abc");
        frame.space(1);
        frame.put("d");
        frame.end_line();
        frame.put("abcd");
        frame.end_line();
        // Only a line with room left erases what is behind it.
        assert!(frame.lines().eq(["ab c", "abc\x1b[K", "abcd"]));
    }

    #[test]
    fn frames_that_have_been_moved_reach_the_edge_as_well() {
        let mut frame = Frame {
            center: 2,
            width: 6,
            max_width: 8,
            ..Frame::default()
        };
        frame.put("abcdefgh");
        frame.end_line();
        frame.put("abcde");
        frame.end_line();
        assert!(frame.lines().eq(["abcdef", "abcde\x1b[K"]));
    }
}
