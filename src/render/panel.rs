use crossterm::style::Color;

use super::layout::{Area, Column, LEFT_WIDTH, PANEL_WIDTH, Screen};
use super::palette::{ACCENT, ALERT, MUTED};
use crate::game::VISIBLE_HEIGHT;
use crate::terminal::Frame;

/// The cursor goes left of an item.
const CURSOR: &str = "> ";

enum Line<T> {
    Text(String, Option<Color>),
    /// Goes above an input.
    Label(String),
    /// A name on the left and its value on the right.
    Pair(String, String),
    Item(T, String),
    /// Text of up to `max_len` characters that is being edited.
    Input {
        id: T,
        text: String,
        max_len: usize,
    },
}

/// A message or menu, usually inside the box.
///
/// Lines that the cursor can be on carry an id of type `T`. The order in which they are added is
/// also the order in which Up and Down visit them.
pub struct Panel<T> {
    title: String,
    lines: Vec<Line<T>>,
    keys: String,
}

impl<T: Copy + PartialEq> Panel<T> {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            lines: Vec::new(),
            keys: String::new(),
        }
    }

    /// Sets the explanation of keys at the bottom of the screen.
    pub fn keys(mut self, keys: &str) -> Self {
        self.keys = keys.to_string();
        self
    }

    /// The usual explanation for a menu, followed by what is special about it.
    pub fn menu_keys(self, keys: &str) -> Self {
        self.keys(&format!("↑↓ Select   Enter Confirm   {keys}"))
    }

    fn line(mut self, line: Line<T>) -> Self {
        self.lines.push(line);
        self
    }

    pub fn blank(self) -> Self {
        self.text("")
    }

    pub fn text(self, text: &str) -> Self {
        self.line(Line::Text(text.to_string(), None))
    }

    /// Something to pay attention to.
    pub fn highlight(self, text: &str) -> Self {
        self.line(Line::Text(text.to_string(), Some(ACCENT)))
    }

    /// Something that went wrong.
    pub fn alert(self, text: &str) -> Self {
        self.line(Line::Text(text.to_string(), Some(ALERT)))
    }

    /// Something of minor importance.
    pub fn muted(self, text: &str) -> Self {
        self.line(Line::Text(text.to_string(), Some(MUTED)))
    }

    pub fn pair(self, name: &str, value: &str) -> Self {
        self.line(Line::Pair(name.to_string(), value.to_string()))
    }

    pub fn item(self, id: T, label: &str) -> Self {
        self.line(Line::Item(id, label.to_string()))
    }

    /// A line of text that can be edited, below its label.
    pub fn input(self, id: T, label: &str, text: &str, max_len: usize) -> Self {
        self.line(Line::Label(label.to_string())).line(Line::Input {
            id,
            text: text.to_string(),
            max_len,
        })
    }

    fn ids(&self) -> impl DoubleEndedIterator<Item = T> + Clone {
        self.lines.iter().filter_map(|line| match line {
            Line::Text(..) | Line::Label(_) | Line::Pair(..) => None,
            Line::Item(id, _) | Line::Input { id, .. } => Some(*id),
        })
    }

    /// Whether the cursor is on a line that can be edited.
    pub fn is_input(&self, cursor: T) -> bool {
        let edits = |line: &Line<T>| matches!(line, Line::Input { id, .. } if *id == cursor);
        self.lines.iter().any(edits)
    }

    /// Where the cursor gets from `cursor` by moving down one item. Wraps around at the end.
    pub fn below(&self, cursor: T) -> T {
        following(self.ids(), cursor)
    }

    /// Like `below`, in the other direction.
    pub fn above(&self, cursor: T) -> T {
        following(self.ids().rev(), cursor)
    }

    /// Draws the panel as a screen of its own. Its box is where a solo game has the board.
    pub fn draw(&self, frame: &mut Frame, cursor: T) {
        Screen {
            left: Area::blank(LEFT_WIDTH),
            columns: vec![Column {
                name: &self.title,
                area: self.area(cursor, PANEL_WIDTH, VISIBLE_HEIGHT),
            }],
            right: Area::blank(PANEL_WIDTH),
            keys: &self.keys,
        }
        .draw(frame);
    }

    /// The panel in the middle of a part of another screen, without a box and a title.
    pub(super) fn area(&self, cursor: T, width: usize, height: usize) -> Area<'_> {
        let top = height.saturating_sub(self.lines.len()) / 2;
        let indent = self.indent(width);
        Area::new(width, move |frame, row| {
            if let Some(line) = row.checked_sub(top).and_then(|line| self.lines.get(line)) {
                draw_line(frame, line, cursor, indent, width);
            }
        })
    }

    pub(super) fn key_hints(&self) -> &str {
        &self.keys
    }

    /// Everything the cursor can be on is centred as a block, so that it lines up.
    fn indent(&self, width: usize) -> usize {
        let widths = self.lines.iter().map(|line| match line {
            Line::Item(_, label) => label.chars().count(),
            Line::Input { max_len, .. } => max_len + 1,
            _ => 0,
        });
        let indent = width.saturating_sub(widths.max().unwrap_or(0)) / 2;
        indent.max(CURSOR.len())
    }
}

fn following<T: PartialEq>(ids: impl Iterator<Item = T> + Clone, cursor: T) -> T {
    let mut rest = ids.clone().skip_while(|id| *id != cursor).skip(1);
    rest.next().or(ids.clone().next()).unwrap_or(cursor)
}

fn draw_line<T: PartialEq>(
    frame: &mut Frame,
    line: &Line<T>,
    cursor: T,
    indent: usize,
    width: usize,
) {
    let mut draw_indented = |text: &str, selected: bool, color: Option<Color>| {
        let cursor = if selected { CURSOR } else { "" };
        let line = format!("{cursor:>indent$}{text}");
        let color = if selected { Some(ACCENT) } else { color };
        frame.put_colored(&format!("{line:width$.width$}"), color);
    };
    match line {
        Line::Text(text, color) => {
            frame.put_colored(&format!("{text:^width$.width$}"), *color);
        }
        Line::Pair(name, value) => {
            let width = width - 2;
            let rest = width.saturating_sub(name.chars().count());
            frame.put_colored(&format!(" {name:.width$}"), MUTED);
            frame.put(&format!("{value:>rest$.rest$} "));
        }
        Line::Label(text) => draw_indented(text, false, Some(MUTED)),
        Line::Item(id, label) => draw_indented(label, *id == cursor, None),
        Line::Input { id, text, .. } if *id == cursor => {
            draw_indented(&format!("{text}█"), true, None);
        }
        Line::Input { text, .. } => draw_indented(text, false, None),
    }
}
