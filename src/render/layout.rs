use super::palette::{self, MUTED};
use crate::game::{BOARD_WIDTH, VISIBLE_HEIGHT};
use crate::terminal::Frame;

/// Board cells are two columns wide to look square.
pub const FIELD_WIDTH: usize = BOARD_WIDTH * 2;
/// Panels take the place of a board.
pub const PANEL_WIDTH: usize = FIELD_WIDTH;
/// Width of a piece in the queue or on hold.
pub const PIECE_WIDTH: usize = 8;
/// Distance between a box and what is beside it.
pub const GAP: usize = 2;
/// Width of the area left of a box with a single column. That is where the next queue is.
pub const LEFT_WIDTH: usize = GAP + PIECE_WIDTH + GAP;

const TITLE: [[&str; 6]; 7] = {
    let r = [
        "█████╗ ",
        "██╔═██╗",
        "█████╔╝",
        "██╔═██╗",
        "██║ ██║",
        "╚═╝ ╚═╝",
    ];
    let u = [
        "██╗ ██╗",
        "██║ ██║",
        "██║ ██║",
        "██║ ██║",
        "╚████╔╝",
        " ╚═══╝ ",
    ];
    let s = [
        " █████╗",
        "██╔═══╝",
        "╚████╗ ",
        " ╚══██╗",
        "█████╔╝",
        "╚════╝ ",
    ];
    let t = [
        "██████╗",
        "╚═██╔═╝",
        "  ██║  ",
        "  ██║  ",
        "  ██║  ",
        "  ╚═╝  ",
    ];
    let i = ["██╗", "██║", "██║", "██║", "██║", "╚═╝"];
    [r, u, s, t, r, i, s]
};

/// Draws one row of an area. Whatever it leaves out stays blank.
type DrawRow<'a> = Box<dyn Fn(&mut Frame, usize) + 'a>;

/// A part of a screen.
pub struct Area<'a> {
    pub width: usize,
    pub draw_row: DrawRow<'a>,
}

/// A column of the box. The name goes into its top border.
pub struct Column<'a> {
    pub name: &'a str,
    pub area: Area<'a>,
}

/// What every screen looks like: the title, below it a box as high as the playfield, and at the
/// bottom a line that tells which keys to press. The box is in the middle of the window.
pub struct Screen<'a> {
    pub left: Area<'a>,
    /// The first one is the one that a player cannot do without.
    pub columns: Vec<Column<'a>>,
    pub right: Area<'a>,
    pub keys: &'a str,
}

/// The lines that a box consists of.
#[derive(Clone, Copy)]
enum Line {
    Top,
    Row(usize),
    Bottom,
}

impl<'a> Area<'a> {
    pub fn new(width: usize, draw_row: impl Fn(&mut Frame, usize) + 'a) -> Self {
        Self {
            width,
            draw_row: Box::new(draw_row),
        }
    }

    pub fn blank(width: usize) -> Self {
        Self::new(width, |_, _| {})
    }

    fn draw(&self, frame: &mut Frame, line: Line) {
        let end = frame.column() + self.width;
        if let Line::Row(row) = line {
            (self.draw_row)(frame, row);
        }
        frame.space_until(end);
    }
}

impl Screen<'_> {
    pub fn draw(&self, frame: &mut Frame) {
        // Every column has a wall on its right, and the first one also has one on its left.
        let width = |column: &Column| column.area.width + 1;
        let box_width = 1 + self.columns.iter().map(width).sum::<usize>();
        frame.min_width = self.left.width + 1 + width(&self.columns[0]);
        frame.width = self.left.width + box_width + self.right.width;
        frame.center = self.left.width + box_width / 2;

        draw_title(frame);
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
        self.left.draw(frame, line);
        self.draw_box(frame, line);
        self.right.draw(frame, line);
        frame.end_line();
    }

    fn draw_box(&self, frame: &mut Frame, line: Line) {
        let [left, middle, right] = match line {
            Line::Top => ["╔", "╦", "╗"],
            Line::Row(_) => ["║"; 3],
            Line::Bottom => ["╚", "╩", "╝"],
        };
        frame.put(left);
        for (i, Column { name, area }) in self.columns.iter().enumerate() {
            let width = area.width;
            match line {
                Line::Row(_) => area.draw(frame, line),
                Line::Top => frame.put(&format!("{:═^width$}", format!(" {name} "))),
                Line::Bottom => frame.put(&"═".repeat(width)),
            }
            let is_last = i + 1 == self.columns.len();
            frame.put(if is_last { right } else { middle });
        }
    }
}

fn draw_title(frame: &mut Frame) {
    let width: usize = TITLE.iter().map(|letter| letter[0].chars().count()).sum();
    for row in 0..6 {
        frame.space(frame.center - width / 2);
        for (letter, color) in TITLE.iter().zip(palette::TITLE) {
            frame.put_colored(letter[row], color);
        }
        frame.end_line();
    }
    frame.end_line();
}
