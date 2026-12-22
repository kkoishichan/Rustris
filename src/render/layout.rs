use super::palette::{self, MUTED};
use crate::game::{BOARD_WIDTH, VISIBLE_HEIGHT};
use crate::terminal::Frame;

/// Board cells are two columns wide to look square.
pub const FIELD_WIDTH: usize = BOARD_WIDTH * 2;
/// Panels take the place of a board.
pub const PANEL_WIDTH: usize = FIELD_WIDTH;
/// Width of the area left of the box.
const LEFT_WIDTH: usize = 12;
/// Width of the area right of the box. There is room for a panel.
const SIDE_WIDTH: usize = PANEL_WIDTH;

const TITLE_WIDTH: usize = 38;
const TITLE: [[&str; 6]; 6] = [
    [
        "██████╗",
        "╚═██╔═╝",
        "  ██║  ",
        "  ██║  ",
        "  ██║  ",
        "  ╚═╝  ",
    ],
    [
        "██████╗",
        "██╔═══╝",
        "█████╗ ",
        "██╔══╝ ",
        "██████╗",
        "╚═════╝",
    ],
    [
        "██████╗",
        "╚═██╔═╝",
        "  ██║  ",
        "  ██║  ",
        "  ██║  ",
        "  ╚═╝  ",
    ],
    [
        "█████╗ ",
        "██╔═██╗",
        "█████╔╝",
        "██╔═██╗",
        "██║ ██║",
        "╚═╝ ╚═╝",
    ],
    ["██╗", "██║", "██║", "██║", "██║", "╚═╝"],
    [
        " █████╗",
        "██╔═══╝",
        "╚████╗ ",
        " ╚══██╗",
        "█████╔╝",
        "╚════╝ ",
    ],
];

/// Draws one row of an area. Whatever it leaves out stays blank.
pub type DrawRow<'a> = Box<dyn Fn(&mut Frame, usize) + 'a>;

/// A column of a box. The name goes into its top border and may be empty.
pub struct Column<'a> {
    pub name: &'a str,
    pub width: usize,
    pub draw_row: DrawRow<'a>,
}

/// What every screen looks like: the title, below it a box as high as the playfield, and at the
/// bottom a line that tells which keys to press.
#[derive(Default)]
pub struct Screen<'a> {
    /// What is left of the box.
    pub left: Option<DrawRow<'a>>,
    pub columns: Vec<Column<'a>>,
    /// What is right of the box.
    pub side: Option<DrawRow<'a>>,
    /// The only column of a second box, right of all that.
    pub second: Option<Column<'a>>,
    pub keys: &'a str,
}

/// The lines that a box consists of.
#[derive(Clone, Copy)]
enum Line {
    Top,
    Row(usize),
    Bottom,
}

impl Screen<'_> {
    pub fn draw(&self, frame: &mut Frame) {
        let first = box_width(&self.columns);
        frame.min_width = LEFT_WIDTH + first;
        frame.width = frame.min_width + SIDE_WIDTH + box_width(self.second.as_slice());
        frame.center = match self.second {
            // Two boards are equally important.
            Some(_) => frame.width / 2,
            None => LEFT_WIDTH + first / 2,
        };

        draw_title(frame, frame.center - TITLE_WIDTH / 2);
        frame.header = frame.line_count();
        self.draw_line(frame, Line::Top);
        for row in 0..VISIBLE_HEIGHT {
            self.draw_line(frame, Line::Row(row));
        }
        self.draw_line(frame, Line::Bottom);
        frame.space(frame.center.saturating_sub(self.keys.chars().count() / 2));
        frame.put_colored(self.keys, MUTED);
        frame.end_line();
    }

    fn draw_line(&self, frame: &mut Frame, line: Line) {
        for (area, width, columns) in [
            (&self.left, LEFT_WIDTH, self.columns.as_slice()),
            (&self.side, SIDE_WIDTH, self.second.as_slice()),
        ] {
            let end = frame.column() + width;
            if let (Some(draw_row), Line::Row(row)) = (area, line) {
                draw_row(frame, row);
            }
            frame.space_until(end);
            draw_box(frame, columns, line);
        }
        frame.end_line();
    }
}

fn draw_title(frame: &mut Frame, indent: usize) {
    for row in 0..6 {
        frame.space(indent);
        for (letter, color) in TITLE.iter().zip(palette::TITLE) {
            frame.put_colored(letter[row], color);
        }
        frame.end_line();
    }
    frame.end_line();
}

/// Width of a box including its walls. Without columns there is no box.
fn box_width(columns: &[Column]) -> usize {
    let inside: usize = columns.iter().map(|column| column.width + 1).sum();
    if columns.is_empty() { 0 } else { inside + 1 }
}

fn draw_box(frame: &mut Frame, columns: &[Column], line: Line) {
    let [left, middle, right] = match line {
        Line::Top => ["╔", "╦", "╗"],
        Line::Row(_) => ["║"; 3],
        Line::Bottom => ["╚", "╩", "╝"],
    };
    for (i, column) in columns.iter().enumerate() {
        frame.put(if i == 0 { left } else { middle });
        let (name, width) = (column.name, column.width);
        let end = frame.column() + width;
        match line {
            Line::Row(row) => (column.draw_row)(frame, row),
            Line::Top if !name.is_empty() => {
                frame.put(&format!("{:═^width$}", format!(" {name} ")));
            }
            Line::Top | Line::Bottom => frame.put(&"═".repeat(width)),
        }
        frame.space_until(end);
    }
    if !columns.is_empty() {
        frame.put(right);
    }
}
