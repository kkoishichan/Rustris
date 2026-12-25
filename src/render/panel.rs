use std::fmt;

use super::letters::Font;

/// How much a line of text matters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Normal,
    /// Something to pay attention to.
    Highlight,
    /// Something that went wrong.
    Alert,
    /// Something of minor importance.
    Muted,
}

/// What a choice is set to.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// The index of one of a few names.
    OneOf(&'static [&'static str], usize),
    Amount {
        /// A number and maybe its unit, which is in small letters.
        text: String,
        /// The widest text that there can be, so that nothing moves when the value changes.
        widest: &'static str,
        /// Where the value is between the lowest (0) and the highest (1) that there is.
        part: f32,
    },
}

impl Value {
    pub const OFF: &'static str = "Off";

    pub fn switch(is_on: bool) -> Self {
        Self::OneOf(&[Self::OFF, "On"], usize::from(is_on))
    }

    fn text(&self) -> &str {
        match self {
            Self::OneOf(names, current) => names[*current],
            Self::Amount { text, .. } => text,
        }
    }

    /// The value without its unit.
    pub(super) fn number(&self) -> &str {
        match self {
            Self::OneOf(..) => self.text(),
            Self::Amount { text, .. } => number_of(text),
        }
    }

    /// The most columns that it can take, with its unit and without that.
    pub(super) fn widths(&self, font: Font) -> [i32; 2] {
        match self {
            Self::OneOf(names, _) => {
                let widths = names.iter().map(|name| font.width(name));
                [widths.max().unwrap_or(0); 2]
            }
            Self::Amount { widest, .. } => [widest, number_of(widest)].map(|text| font.width(text)),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

fn number_of(amount: &str) -> &str {
    amount.trim_end_matches(char::is_lowercase)
}

pub(super) enum Line {
    Text(String, Tone),
    /// Something that comes and goes. It always has the same room.
    Status(String, Tone),
    /// An explanation in two halves, one below the other where there is no room for all of it.
    Hint([String; 2]),
    /// Goes above an input.
    Label(String),
    /// A name on the left and its value on the right.
    Pair(String, String),
    Item(String),
    /// An item that is not there at the moment. Its place stays free.
    Gone(String),
    /// An item that asks whether the player is sure.
    Question(String),
    /// Something that has a value, which Left and Right change.
    Choice {
        name: String,
        value: Value,
        /// Whether it is not what it has been from the start.
        is_changed: bool,
    },
    /// Text that is being edited.
    Input {
        text: String,
        /// The widest text that there can be.
        widest: &'static str,
    },
}

impl Line {
    pub fn is_blank(&self) -> bool {
        matches!(self, Self::Text(text, _) if text.is_empty())
    }

    pub fn is_choice(&self) -> bool {
        matches!(self, Self::Choice { .. })
    }

    /// Whether it says something, instead of being one of several things of the same kind.
    pub fn is_text(&self) -> bool {
        matches!(self, Self::Text(..) | Self::Status(..) | Self::Hint(_))
    }

    /// Whether the cursor can be on it.
    pub fn is_selectable(&self) -> bool {
        let is_item = matches!(self, Self::Item(_) | Self::Question(_));
        is_item || self.is_choice() || matches!(self, Self::Input { .. })
    }
}

/// The texts of a menu or a message.
pub(super) struct Content {
    pub title: String,
    pub tone: Tone,
    pub lines: Vec<Line>,
    /// Which keys there are to press.
    pub keys: String,
}

/// A menu with the cursor on one of its items.
#[derive(Clone, Copy)]
pub struct Menu<'a> {
    pub(super) content: &'a Content,
    /// The line that the cursor is on.
    pub(super) cursor: Option<usize>,
}

/// A menu or a message, whatever it looks like.
///
/// What the cursor can be on carries an id of type `T`.
pub struct Panel<T> {
    content: Content,
    /// The lines that the cursor can be on, and their ids.
    items: Vec<(usize, T)>,
    /// How many of them are side by side on the page. The first one has a row for itself in any case.
    columns: usize,
}

impl<T: Copy + PartialEq> Panel<T> {
    pub fn new(title: &str) -> Self {
        Self::toned(title, Tone::Normal)
    }

    /// A panel whose title is news, good or bad.
    pub fn toned(title: &str, tone: Tone) -> Self {
        Self {
            content: Content {
                title: title.to_string(),
                tone,
                lines: Vec::new(),
                keys: String::new(),
            },
            items: Vec::new(),
            columns: 1,
        }
    }

    /// Says how many items are side by side on the page, after the first one.
    pub fn side_by_side(self, columns: usize) -> Self {
        Self { columns, ..self }
    }

    /// Sets the explanation of keys at the bottom of the screen.
    pub fn keys(mut self, keys: &str) -> Self {
        self.content.keys = keys.to_string();
        self
    }

    /// The usual explanation for a menu, followed by what is special about it. This comes last.
    pub fn menu_keys(self, keys: &str) -> Self {
        self.keys(&format!("↑ ↓ Select   Enter OK   {keys}"))
    }

    fn line(mut self, line: Line) -> Self {
        self.content.lines.push(line);
        self
    }

    /// Adds a line that the cursor can be on.
    fn selectable(mut self, id: T, line: Line) -> Self {
        self.items.push((self.content.lines.len(), id));
        self.line(line)
    }

    /// Whether there is nothing below the title.
    pub fn is_empty(&self) -> bool {
        self.content.lines.is_empty()
    }

    pub fn blank(self) -> Self {
        self.text("")
    }

    pub fn text(self, text: &str) -> Self {
        self.toned_text(text, Tone::Normal)
    }

    pub fn alert(self, text: &str) -> Self {
        self.toned_text(text, Tone::Alert)
    }

    pub fn muted(self, text: &str) -> Self {
        self.toned_text(text, Tone::Muted)
    }

    fn toned_text(self, text: &str, tone: Tone) -> Self {
        self.line(Line::Text(text.to_string(), tone))
    }

    pub fn status(self, text: &str, tone: Tone) -> Self {
        self.line(Line::Status(text.to_string(), tone))
    }

    pub fn hint(self, halves: [&str; 2]) -> Self {
        self.line(Line::Hint(halves.map(str::to_string)))
    }

    pub fn pair(self, name: &str, value: &str) -> Self {
        self.line(Line::Pair(name.to_string(), value.to_string()))
    }

    pub fn item(self, id: T, label: &str) -> Self {
        self.selectable(id, Line::Item(label.to_string()))
    }

    /// Leaves the place of an item free, so that nothing else has to move.
    pub fn gone(self, label: &str) -> Self {
        self.line(Line::Gone(label.to_string()))
    }

    /// Adds an item that does not do anything before the player has been asked about it. Then its label
    /// is the question.
    pub fn item_or_question(self, id: T, label: &str, asked: Option<T>) -> Self {
        if asked == Some(id) {
            self.selectable(id, Line::Question(format!("{label}?")))
        } else {
            self.item(id, label)
        }
    }

    pub fn choice(self, id: T, name: &str, value: Value, is_changed: bool) -> Self {
        let name = name.to_string();
        let line = Line::Choice {
            name,
            value,
            is_changed,
        };
        self.selectable(id, line)
    }

    /// A line of text that can be edited, below its label.
    pub fn input(self, id: T, label: &str, text: &str, widest: &'static str) -> Self {
        let text = text.to_string();
        let label = Line::Label(label.to_string());
        self.line(label)
            .selectable(id, Line::Input { text, widest })
    }

    /// The menu with the cursor on this item.
    pub fn at(&self, cursor: T) -> Menu<'_> {
        let item = self.items.iter().find(|(_, id)| *id == cursor);
        Menu {
            content: &self.content,
            cursor: item.map(|(line, _)| *line),
        }
    }

    /// Whether the cursor is on something with an amount as its value.
    pub fn is_amount(&self, cursor: T) -> bool {
        let line = self.at(cursor).cursor;
        line.is_some_and(|line| match &self.content.lines[line] {
            Line::Choice { value, .. } => matches!(value, Value::Amount { .. }),
            _ => false,
        })
    }

    /// Whether the cursor is on a line that can be edited.
    pub fn is_input(&self, cursor: T) -> bool {
        let line = self.at(cursor).cursor;
        line.is_some_and(|line| matches!(self.content.lines[line], Line::Input { .. }))
    }

    /// The item that comes after another one. Wraps around at the end.
    pub fn after(&self, cursor: T) -> T {
        self.moved(cursor, |at, last| if at < last { at + 1 } else { 0 })
    }

    /// Like `after`, in the other direction.
    pub fn before(&self, cursor: T) -> T {
        self.moved(cursor, |at, last| if at > 0 { at - 1 } else { last })
    }

    /// The item below another one. Wraps around at the end.
    pub fn below(&self, cursor: T) -> T {
        self.moved(cursor, |at, last| match at {
            _ if self.row_of(at) == self.row_of(last) => 0,
            0 => 1,
            _ => last.min(at + self.columns),
        })
    }

    /// Like `below`, in the other direction.
    pub fn above(&self, cursor: T) -> T {
        self.moved(cursor, |at, last| match at {
            0 => last,
            _ => at.saturating_sub(self.columns),
        })
    }

    /// The next or the previous item in the same row, or the same one at the end of the row. Nothing if
    /// there are no other ones beside it.
    pub fn beside(&self, cursor: T, is_next: bool) -> Option<T> {
        let at = self.position(cursor).filter(|at| *at > 0)?;
        let other = if is_next { at + 1 } else { at - 1 };
        let is_there = other < self.items.len() && self.row_of(other) == self.row_of(at);
        let item = if is_there {
            self.items[other].1
        } else {
            cursor
        };
        (self.columns > 1).then_some(item)
    }

    /// `step` gets the numbers of an item and of the last one, and tells where it leads.
    fn moved(&self, cursor: T, step: impl Fn(usize, usize) -> usize) -> T {
        let at = self.position(cursor);
        at.map_or(cursor, |at| self.items[step(at, self.items.len() - 1)].1)
    }

    fn position(&self, cursor: T) -> Option<usize> {
        self.items.iter().position(|(_, id)| *id == cursor)
    }

    /// The first item is alone in its row.
    fn row_of(&self, item: usize) -> usize {
        item.div_ceil(self.columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_visits_items_in_order_and_wraps_around() {
        let panel = Panel::new("")
            .text("not an item")
            .item(1, "one")
            .blank()
            .input(2, "label", "two", "00000")
            .choice(3, "three", Value::switch(true), false);
        assert_eq!([1, 2, 3].map(|cursor| panel.below(cursor)), [2, 3, 1]);
        assert_eq!([1, 2, 3].map(|cursor| panel.above(cursor)), [3, 1, 2]);
        assert_eq!(Panel::<()>::new("").below(()), ());
        assert_eq!(
            [1, 2, 3].map(|cursor| panel.is_input(cursor)),
            [false, true, false]
        );
        assert_eq!(panel.at(3).cursor, Some(5));
        // Without another item, there is nowhere to go.
        let panel = Panel::new("").item(1, "one");
        assert_eq!([panel.below(1), panel.above(1)], [1, 1]);
    }

    #[test]
    fn arrows_follow_the_rows_of_items() {
        let menu = |columns| {
            let items = (1..6).fold(Panel::new("").item(0, "one"), |menu, id| menu.item(id, ""));
            items.side_by_side(columns)
        };
        for (columns, below, above, before, after) in [
            (
                1,
                [1, 2, 3, 4, 5, 0],
                [5, 0, 1, 2, 3, 4],
                [None; 6],
                [None; 6],
            ),
            // A row of three and one of two.
            (
                3,
                [1, 4, 5, 5, 0, 0],
                [5, 0, 0, 0, 1, 2],
                [None, Some(1), Some(1), Some(2), Some(4), Some(4)],
                [None, Some(2), Some(3), Some(3), Some(5), Some(5)],
            ),
            // Two rows of two, and one that is alone.
            (
                2,
                [1, 3, 4, 5, 5, 0],
                [5, 0, 0, 1, 2, 3],
                [None, Some(1), Some(1), Some(3), Some(3), Some(5)],
                [None, Some(2), Some(2), Some(4), Some(4), Some(5)],
            ),
        ] {
            let menu = menu(columns);
            let all = [0, 1, 2, 3, 4, 5];
            assert_eq!(all.map(|item| menu.below(item)), below);
            assert_eq!(all.map(|item| menu.above(item)), above);
            assert_eq!(all.map(|item| menu.beside(item, false)), before);
            assert_eq!(all.map(|item| menu.beside(item, true)), after);
            // This way leads to every one of them.
            assert_eq!(all.map(|item| menu.after(item)), [1, 2, 3, 4, 5, 0]);
            assert_eq!(all.map(|item| menu.before(item)), [5, 0, 1, 2, 3, 4]);
        }
    }
}
