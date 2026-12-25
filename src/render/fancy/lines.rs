//! What there is to read and to choose from.

use super::color::Rgb;
use super::letters::Word;
use super::look::{ALERT, PAPER};
use super::picture::length;
use super::tower::Brush;
use crate::render::panel::{Line, Menu, Tone, Value};

/// From this width on, everything starts on the left, and there is room to show where a value is.
const WIDE: i32 = 40;
/// Columns between the edge of a wide area and what is in there.
pub const MARGIN: i32 = 3;
/// Where the picture of a value starts, and how wide it is.
const BAR: (i32, i32) = (15, 20);
/// Columns that an item is wider than its name.
const ITEM_PADDING: i32 = 4;
/// Where inputs start.
const INPUT_LEFT: i32 = 20;

/// How many rows a line takes in an area of this width. Items are `distance` rows apart.
fn rows(line: &Line, width: i32, distance: i32) -> i32 {
    match line {
        // It is on the left of its input.
        Line::Label(_) => 0,
        Line::Input { .. } => 3,
        Line::Hint(halves) if width < WIDE => halves.len() as i32,
        _ => distance,
    }
}

pub fn height<'a>(lines: impl IntoIterator<Item = &'a Line>, width: i32, distance: i32) -> i32 {
    let rows = |line| rows(line, width, distance);
    lines.into_iter().map(rows).sum()
}

impl Brush<'_> {
    pub fn tone(&self, tone: Tone) -> Rgb {
        match tone {
            Tone::Normal => PAPER,
            Tone::Highlight => self.look.sun,
            Tone::Alert => ALERT,
            Tone::Muted => self.look.faint(),
        }
    }

    /// Something flat that is lit from above: half a row of light, its face, half a row of shade.
    pub fn plate(&mut self, (x, row): (i32, i32), (width, height): (i32, i32), face: Rgb) {
        self.picture.fill((x, row), (width, height), face);
        for (y, color) in [
            (2 * row - 1, face.mix(Rgb::WHITE, 0.55)),
            (2 * (row + height), face.mix(self.look.land, 0.55)),
        ] {
            self.picture.paint((x, y), (width, 1), color);
        }
    }

    /// Something that went wrong. The sky can be as red as the text, so there is a dark label behind
    /// it.
    pub fn warning(&mut self, (x, row): (i32, i32), text: &str) {
        if !text.is_empty() {
            let size = (length(text) + 2, 1);
            self.picture.fill((x - 1, row), size, self.look.ink);
            self.picture.write(x, row, text, ALERT);
        }
    }

    /// An item. The cursor is a full line of blocks in the light of the sun.
    fn item(&mut self, (x, row): (i32, i32), width: i32, label: &str, is_selected: bool) {
        if is_selected {
            self.picture.fill((x, row), (width, 1), self.look.sun);
        }
        self.name((x + (width - length(label)) / 2, row), label, is_selected);
    }

    /// Items next to each other. The name of the first one starts at `x`.
    pub fn items(
        &mut self,
        (x, row): (i32, i32),
        gap: i32,
        labels: &[String],
        selected: Option<usize>,
    ) {
        let mut left = x - ITEM_PADDING / 2;
        for (i, label) in labels.iter().enumerate() {
            let width = length(label) + ITEM_PADDING;
            self.picture.fill((left, row), (width, 1), self.look.wall());
            self.item((left, row), width, label, selected == Some(i));
            left += width + gap;
        }
    }

    /// The same in the middle of an area.
    pub fn items_centered(
        &mut self,
        (x, row): (i32, i32),
        width: i32,
        labels: &[String],
        selected: Option<usize>,
    ) {
        let widths = labels.iter().map(|label| length(label) + ITEM_PADDING);
        let used: i32 = widths.sum();
        let gaps = labels.len() as i32 - 1;
        let gap = ((width - used) / (gaps + 2)).clamp(0, ITEM_PADDING);
        let left = x + (width - used - gap * gaps) / 2;
        self.items((left + ITEM_PADDING / 2, row), gap, labels, selected);
    }

    /// Draws a menu. `anchor` tells whether it is at the top (0) or at the bottom (1) of its area.
    pub fn menu(
        &mut self,
        (x, row): (i32, i32),
        (width, height): (i32, i32),
        menu: Menu,
        anchor: f32,
    ) {
        let lines = &menu.content.lines;
        let is_simple = lines.iter().all(|line| matches!(line, Line::Items(_)));
        let distance = if is_simple && 2 * lines.len() as i32 <= height {
            2
        } else {
            1
        };
        // If there is not enough room, it does without the empty lines.
        let is_tight = self::height(lines, width, distance) > height;
        let shown = lines.iter().filter(|line| !(is_tight && line.is_blank()));
        let needed = self::height(shown, width, distance) - (distance - 1);
        let mut row = row + ((height - needed).max(0) as f32 * anchor) as i32;
        let mut label = "";
        for (i, line) in lines.iter().enumerate() {
            let selected = menu.selected(i);
            if let Line::Label(text) = line {
                label = text;
            } else if !(is_tight && line.is_blank()) {
                self.line((x, row), width, line, selected);
                let color = match selected {
                    Some(_) => self.look.ink,
                    None => self.look.faint(),
                };
                let label = std::mem::take(&mut label);
                self.picture.write(x + MARGIN, row + 1, label, color);
                row += rows(line, width, distance);
            }
        }
    }

    fn line(&mut self, (x, row): (i32, i32), width: i32, line: &Line, selected: Option<usize>) {
        let is_wide = width >= WIDE;
        let (left, right) = if is_wide {
            (x + MARGIN, x + width - MARGIN)
        } else {
            (x + 1, x + width - 1)
        };
        let is_selected = selected.is_some();
        // The cursor is wider than the area, as if it was in front of it.
        if is_selected && is_wide {
            match line {
                Line::Items(labels) if labels.len() > 1 => {}
                Line::Input { .. } => self.plate((x - 1, row), (width + 2, 3), self.look.sun),
                _ => self
                    .picture
                    .fill((x - 1, row), (width + 2, 1), self.look.sun),
            }
        }
        let color = if is_selected { self.look.ink } else { PAPER };
        match line {
            Line::Text(text, tone) => {
                let color = self.tone(*tone);
                if is_wide {
                    self.picture.write(left, row, text, color);
                } else {
                    self.picture.write_centered((x, row), width, text, color);
                }
            }
            Line::Hint(halves) if is_wide => {
                let text = halves.join(" ");
                self.picture.write(left, row, &text, self.look.faint());
            }
            Line::Hint(halves) => {
                for (half, row) in halves.iter().zip(row..) {
                    self.picture
                        .write_centered((x, row), width, half, self.look.faint());
                }
            }
            // It is part of the next line.
            Line::Label(_) => {}
            Line::Pair(name, value) => {
                self.picture.write(left, row, name, self.look.faint());
                self.picture.write(right - length(value), row, value, PAPER);
            }
            Line::Items(labels) => match &labels[..] {
                [label] if is_wide => self.name((left, row), label, is_selected),
                [label] => self.item((x, row), width, label, is_selected),
                _ => self.items_centered((x, row), width, labels, selected),
            },
            Line::Choice(name, value) => {
                if is_selected && !is_wide {
                    self.picture.fill((x, row), (width, 1), self.look.sun);
                }
                self.name((left, row), name, is_selected);
                self.value((left, right), row, value, is_selected, is_wide);
            }
            Line::Input { text, .. } => {
                let place = x + INPUT_LEFT;
                let colors = [color];
                let word = Word::new(text, &colors, 1);
                word.write(self.picture, (place, 2 * row));
                if is_selected {
                    // The next character goes above this line. A bar would look like the digit 1.
                    let end = place + word.width() + i32::from(!text.is_empty());
                    self.picture
                        .paint((end, 2 * row + 5), (3, 1), self.look.ink);
                }
            }
        }
    }

    fn name(&mut self, (x, row): (i32, i32), name: &str, is_selected: bool) {
        if is_selected {
            self.picture.write_bold(x, row, name, self.look.ink);
        } else {
            self.picture.write(x, row, name, PAPER);
        }
    }

    /// Switches show both sides, numbers show how far they can go.
    fn value(
        &mut self,
        (left, right): (i32, i32),
        row: i32,
        value: &Value,
        is_selected: bool,
        is_wide: bool,
    ) {
        let Brush { look, .. } = *self;
        let (color, weak) = if is_selected {
            (look.ink, look.sun.mix(look.ink, 0.6))
        } else {
            (PAPER, look.quiet())
        };
        match value {
            Value::OneOf(names, current) => {
                let mut end = right;
                for (i, name) in names.iter().enumerate().rev() {
                    let start = end - length(name);
                    if i == *current {
                        self.picture.write_bold(start, row, name, color);
                    } else {
                        self.picture.write(start, row, name, weak);
                    }
                    end = start - 2;
                }
            }
            Value::Amount(text, part) => {
                self.picture
                    .write_bold(right - length(text), row, text, color);
                if is_wide {
                    let (start, width) = BAR;
                    let done = (part * width as f32).round() as i32;
                    let bar_color = if is_selected { look.ink } else { look.rim() };
                    for (from, to, color) in [(0, done, bar_color), (done, width, weak)] {
                        let bar = "━".repeat((to - from) as usize);
                        self.picture
                            .write(left - MARGIN + start + from, row, &bar, color);
                    }
                }
            }
        }
    }
}
