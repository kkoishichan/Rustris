use std::fmt;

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
    /// Where the value is between the lowest (0) and the highest (1) that there is.
    Amount(String, f32),
}

impl Value {
    pub const OFF: &'static str = "Off";

    pub fn switch(is_on: bool) -> Self {
        Self::OneOf(&[Self::OFF, "On"], usize::from(is_on))
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneOf(names, current) => f.pad(names[*current]),
            Self::Amount(text, _) => f.pad(text),
        }
    }
}

pub(super) enum Line {
    Text(String, Tone),
    /// An explanation in two halves, one below the other where there is no room for all of it.
    Hint([String; 2]),
    /// Goes above an input.
    Label(String),
    /// A name on the left and its value on the right.
    Pair(String, String),
    /// Items next to each other.
    Items(Vec<String>),
    /// An item that asks whether the player is sure.
    Question(String),
    /// Something that has a value, which Left and Right change.
    Choice {
        name: String,
        value: Value,
        /// Whether it is not what it has been from the start.
        is_changed: bool,
    },
    /// Text of up to `max_len` characters that is being edited.
    Input {
        text: String,
        max_len: usize,
    },
}

impl Line {
    pub fn is_blank(&self) -> bool {
        matches!(self, Self::Text(text, _) if text.is_empty())
    }

    pub fn is_choice(&self) -> bool {
        matches!(self, Self::Choice { .. })
    }

    /// Whether the cursor can be on it.
    pub fn is_selectable(&self) -> bool {
        let is_item = matches!(self, Self::Items(_) | Self::Question(_));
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
    /// The line that the cursor is on, and which of the items there.
    cursor: Option<(usize, usize)>,
}

impl Menu<'_> {
    /// Which item of a line the cursor is on, if it is on that line at all.
    pub(super) fn selected(&self, line: usize) -> Option<usize> {
        let (_, item) = self.cursor.filter(|cursor| cursor.0 == line)?;
        Some(item)
    }
}

/// A menu or a message, whatever it looks like.
///
/// What the cursor can be on carries an id of type `T`.
pub struct Panel<T> {
    content: Content,
    /// The lines that the cursor can be on, and the ids of the items there.
    rows: Vec<(usize, Vec<T>)>,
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
            rows: Vec::new(),
        }
    }

    /// Sets the explanation of keys at the bottom of the screen.
    pub fn keys(mut self, keys: &str) -> Self {
        self.content.keys = keys.to_string();
        self
    }

    /// The usual explanation for a menu, followed by what is special about it. This comes last.
    pub fn menu_keys(self, keys: &str) -> Self {
        let is_wide = self.rows.iter().any(|(_, ids)| ids.len() > 1);
        let arrows = match (self.rows.len(), is_wide) {
            (_, false) => "↑ ↓",
            (1, true) => "← →",
            (_, true) => "← → ↑ ↓",
        };
        self.keys(&format!("{arrows} Select   Enter Confirm   {keys}"))
    }

    fn line(mut self, line: Line) -> Self {
        self.content.lines.push(line);
        self
    }

    /// Adds a line that the cursor can be on.
    fn row(mut self, id: T, line: Line) -> Self {
        self.rows.push((self.content.lines.len(), vec![id]));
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

    pub fn highlight(self, text: &str) -> Self {
        self.toned_text(text, Tone::Highlight)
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

    pub fn hint(self, halves: [&str; 2]) -> Self {
        self.line(Line::Hint(halves.map(str::to_string)))
    }

    pub fn pair(self, name: &str, value: &str) -> Self {
        self.line(Line::Pair(name.to_string(), value.to_string()))
    }

    pub fn item(self, id: T, label: &str) -> Self {
        self.row(id, Line::Items(vec![label.to_string()]))
    }

    /// Adds an item that does not do anything before the player has been asked about it. Then a
    /// question takes the place of its label.
    pub fn item_or_question(self, id: T, [label, question]: [&str; 2], asked: Option<T>) -> Self {
        if asked == Some(id) {
            self.row(id, Line::Question(question.to_string()))
        } else {
            self.item(id, label)
        }
    }

    /// Adds an item to the right of the last one.
    pub fn beside(mut self, id: T, label: &str) -> Self {
        match (self.content.lines.last_mut(), self.rows.last_mut()) {
            (Some(Line::Items(labels)), Some((_, ids))) => {
                labels.push(label.to_string());
                ids.push(id);
                self
            }
            _ => self.item(id, label),
        }
    }

    pub fn choice(self, id: T, name: &str, value: Value, is_changed: bool) -> Self {
        let name = name.to_string();
        let line = Line::Choice {
            name,
            value,
            is_changed,
        };
        self.row(id, line)
    }

    /// A line of text that can be edited, below its label.
    pub fn input(self, id: T, label: &str, text: &str, max_len: usize) -> Self {
        let text = text.to_string();
        let label = Line::Label(label.to_string());
        self.line(label).row(id, Line::Input { text, max_len })
    }

    /// The menu with the cursor on this item.
    pub fn at(&self, cursor: T) -> Menu<'_> {
        let find = |(line, ids): &(usize, Vec<T>)| {
            let item = ids.iter().position(|id| *id == cursor)?;
            Some((*line, item))
        };
        Menu {
            content: &self.content,
            cursor: self.rows.iter().find_map(find),
        }
    }

    /// Whether the cursor is on something with a few names as its values, such as On and Off.
    pub fn is_switch(&self, cursor: T) -> bool {
        let line = self.at(cursor).cursor.map(|(line, _)| line);
        line.is_some_and(|line| match &self.content.lines[line] {
            Line::Choice { value, .. } => matches!(value, Value::OneOf(..)),
            _ => false,
        })
    }

    /// Whether the cursor is on a line that can be edited.
    pub fn is_input(&self, cursor: T) -> bool {
        let line = self.at(cursor).cursor.map(|(line, _)| line);
        line.is_some_and(|line| matches!(self.content.lines[line], Line::Input { .. }))
    }

    /// Where the cursor gets from `cursor` by moving down. Wraps around at the end.
    pub fn below(&self, cursor: T) -> T {
        self.following(self.rows.iter(), cursor)
    }

    /// Like `below`, in the other direction.
    pub fn above(&self, cursor: T) -> T {
        self.following(self.rows.iter().rev(), cursor)
    }

    /// The first item of the row that comes after that of the cursor, if there is another one.
    fn following<'a>(&self, rows: impl Iterator<Item = &'a (usize, Vec<T>)> + Clone, cursor: T) -> T
    where
        T: 'a,
    {
        let mut ids = rows.map(|(_, ids)| ids);
        let first = ids.clone().next();
        let row = ids.by_ref().find(|ids| ids.contains(&cursor));
        let next = row.and_then(|_| ids.next()).or(first);
        next.filter(|ids| !ids.contains(&cursor))
            .map_or(cursor, |ids| ids[0])
    }

    /// The next item in reading order, or the one before. Wraps around as well.
    pub fn next(&self, cursor: T, is_forward: bool) -> T {
        let items: Vec<T> = self.rows.iter().flat_map(|(_, ids)| ids).copied().collect();
        let Some(at) = items.iter().position(|id| *id == cursor) else {
            return cursor;
        };
        let step = if is_forward { 1 } else { items.len() - 1 };
        items[(at + step) % items.len()]
    }

    /// The next item to the left or right. Wraps around as well. `None` if there is no other.
    pub fn next_to(&self, cursor: T, is_right: bool) -> Option<T> {
        let mut rows = self.rows.iter().map(|(_, ids)| ids);
        let ids = rows.find(|ids| ids.len() > 1 && ids.contains(&cursor))?;
        let at = ids.iter().position(|id| *id == cursor)?;
        let step = if is_right { 1 } else { ids.len() - 1 };
        Some(ids[(at + step) % ids.len()])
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
            .input(2, "label", "two", 5)
            .choice(3, "three", Value::switch(true), false);
        assert_eq!([1, 2, 3].map(|cursor| panel.below(cursor)), [2, 3, 1]);
        assert_eq!([1, 2, 3].map(|cursor| panel.above(cursor)), [3, 1, 2]);
        assert_eq!(Panel::<()>::new("").below(()), ());
        assert_eq!(
            [1, 2, 3].map(|cursor| panel.is_input(cursor)),
            [false, true, false]
        );
        // Left and Right are free for other uses.
        assert_eq!(panel.next_to(1, true), None);
    }

    #[test]
    fn items_next_to_each_other_are_one_row() {
        let panel = Panel::new("")
            .item(1, "one")
            .item(2, "two")
            .beside(3, "three")
            .beside(4, "four")
            .item(5, "five");
        assert_eq!([1, 2, 3, 4].map(|cursor| panel.below(cursor)), [2, 5, 5, 5]);
        let step = |is_forward| [1, 2, 3, 5].map(|cursor| panel.next(cursor, is_forward));
        assert_eq!([step(true), step(false)], [[2, 3, 4, 1], [5, 1, 2, 4]]);
        assert_eq!([5, 4, 3, 1].map(|cursor| panel.above(cursor)), [2, 1, 1, 5]);
        let right = |cursor| panel.next_to(cursor, true);
        let left = |cursor| panel.next_to(cursor, false);
        assert_eq!([2, 3, 4].map(right), [Some(3), Some(4), Some(2)]);
        assert_eq!([2, 3, 4].map(left), [Some(4), Some(2), Some(3)]);
        assert_eq!(panel.at(3).selected(1), Some(1));
        assert_eq!([0, 2].map(|line| panel.at(3).selected(line)), [None, None]);
        // Without another row, there is nowhere to go.
        let panel = Panel::new("").item(1, "one").beside(2, "two");
        assert_eq!([1, 2].map(|cursor| panel.below(cursor)), [1, 2]);
        assert_eq!([1, 2].map(|cursor| panel.above(cursor)), [1, 2]);
    }
}
