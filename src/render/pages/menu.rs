//! Menus and messages, and everything else that is set in lines.

use std::ops::Range;

use super::{Sheet, first_or_last};
use crate::render::letters::Font;
use crate::render::panel::{Content, Line, Menu, Value};
use crate::render::surface::{Ink, Surface};

/// From how many lines on a page has two columns, if there is room for them.
const LONG: usize = 8;
/// In windows that are narrower than this, a note takes more than one line.
pub const WIDE: i32 = 60;

/// What a page has to say apart from its lines.
#[derive(Default)]
pub struct Note {
    /// What is next to each other in a wide window.
    wide: Vec<(String, Ink)>,
    /// What is one below the other in a narrow one.
    narrow: Vec<(String, Ink)>,
}

impl Note {
    pub fn line(text: &str) -> Self {
        let parts = vec![(text.to_string(), Ink::Muted)];
        Self {
            wide: parts.clone(),
            narrow: parts,
        }
    }

    /// One sentence, in parts for a narrow window.
    pub fn sentence(parts: &[String]) -> Self {
        let muted = |text: &String| (text.clone(), Ink::Muted);
        Self {
            wide: vec![(parts.join(" "), Ink::Muted)],
            narrow: parts.iter().map(muted).collect(),
        }
    }

    /// The number that counts, and others.
    pub fn of_numbers(number: String, others: Vec<String>) -> Self {
        let number = (number, Ink::Normal);
        let all_others = (others.join("   "), Ink::Muted);
        let others = others.into_iter().map(|text| (text, Ink::Muted));
        Self {
            wide: std::iter::once(number.clone()).chain(others).collect(),
            narrow: vec![number, all_others],
        }
    }

    /// What a menu has to say below its last item, apart from a blank line.
    fn of_lines(lines: &[Line]) -> Self {
        let (mut wide, mut narrow) = (Vec::new(), Vec::new());
        for line in lines.iter().skip(1) {
            match line {
                Line::Hint(halves) => {
                    wide.push((halves.join(" ").trim_end().to_string(), Ink::Muted));
                    narrow.extend(halves.iter().map(|half| (half.clone(), Ink::Muted)));
                }
                Line::Text(text, tone) => {
                    wide.push((text.clone(), Ink::from(*tone)));
                    narrow.push((text.clone(), Ink::from(*tone)));
                }
                _ => {}
            }
        }
        Self { wide, narrow }
    }

    /// How many lines it takes. That does not depend on what it says right now, or everything else
    /// would move.
    pub fn lines(&self, width: i32) -> i32 {
        if width >= WIDE {
            i32::from(!self.narrow.is_empty())
        } else {
            self.narrow.len() as i32
        }
    }

    pub fn draw(&self, u: &mut dyn Surface, y: i32, font: Font) {
        let (width, _) = u.size();
        if width < WIDE {
            for (y, (text, ink)) in (y..).step_by(2).zip(&self.narrow) {
                u.write_centered((0, y), width, text, font, *ink);
            }
            return;
        }
        write_note(u, y, &self.wide, font);
    }
}

/// Writes texts next to each other, in the font of the terminal if there is no room for them in this
/// one. Returns whether there is enough at all.
pub fn write_note(
    u: &mut dyn Surface,
    y: i32,
    parts: &[(impl AsRef<str>, Ink)],
    font: Font,
) -> bool {
    let gap = if font == Font::Plain { 5 } else { 12 };
    write_row(u, y, parts, font, [gap, 2]) || write_row(u, y, parts, Font::Plain, [5, 2])
}

/// Writes texts into the middle of a row, so far from each other, if that leaves enough columns free.
/// Returns whether it does.
pub fn write_row(
    u: &mut dyn Surface,
    y: i32,
    parts: &[(impl AsRef<str>, Ink)],
    font: Font,
    [gap, least]: [i32; 2],
) -> bool {
    let parts = parts.iter().map(|(text, ink)| (text.as_ref(), *ink));
    let parts = parts.filter(|(text, _)| !text.is_empty());
    let widths = parts.clone().map(|(text, _)| font.width(text) + gap);
    let free = u.size().0 - (widths.sum::<i32>() - gap);
    let mut x = free / 2;
    if free >= least {
        for (text, ink) in parts {
            u.write((x, y), text, font, ink);
            x += font.width(text) + gap;
        }
    }
    free >= least
}

/// How lines are set: what they are written in, and how far it is from one to the next, and from one
/// group of them to the next.
#[derive(Clone, Copy)]
pub struct Grid {
    pub font: Font,
    pitch: i32,
    gap: i32,
}

impl Grid {
    /// The ways to do that, the most beautiful one first.
    pub fn all(font: Font) -> impl Iterator<Item = Self> {
        let distances: &[(i32, i32)] = match font {
            Font::Plain => &[(4, 4), (4, 2), (4, 0), (2, 2), (2, 0)],
            _ => &[(12, 6), (12, 0), (10, 4), (10, 0), (8, 4), (8, 0)],
        };
        let grid = move |&(pitch, gap): &(i32, i32)| Self { font, pitch, gap };
        distances.iter().map(grid)
    }

    /// How many pixels are between an edge of a pane and the text on it.
    pub fn padding(self) -> i32 {
        if self.font == Font::Plain { 1 } else { 5 }
    }
}

/// Some lines of a menu, one below the other.
pub struct Column<'a> {
    menu: Menu<'a>,
    lines: Range<usize>,
    grid: Grid,
    pub width: i32,
    /// Whether everything begins at the left edge. Otherwise it is in the middle.
    is_form: bool,
    /// Where names end and where their values begin, if there are any.
    axis: [i32; 2],
}

/// How wide the names and the values are in a font, and the distance between them. Together, they are
/// in the middle of a page.
fn axis_of(lines: &[Line], font: Font) -> [i32; 3] {
    let widest = |of: fn(&Line) -> Option<String>| {
        let widths = lines.iter().filter_map(of).map(|text| font.width(&text));
        widths.max().unwrap_or(0)
    };
    let names = widest(|line| match line {
        Line::Pair(text, _) | Line::Label(text) => Some(text.clone()),
        _ => None,
    });
    let values = widest(|line| match line {
        Line::Pair(_, text) => Some(text.clone()),
        // It keeps its place while somebody is typing.
        Line::Input { max_len, .. } => Some("0".repeat(max_len + 1)),
        _ => None,
    });
    [names, if font == Font::Plain { 2 } else { 7 }, values]
}

impl<'a> Column<'a> {
    pub fn new(menu: Menu<'a>, lines: Range<usize>, grid: Grid, width: i32) -> Self {
        let all = &menu.content.lines;
        let [names, gap, values] = axis_of(all, grid.font);
        let left = (width - names - gap - values) / 2;
        Self {
            menu,
            lines,
            grid,
            width,
            is_form: all.iter().any(Line::is_choice),
            axis: [left + names, left + names + gap],
        }
    }

    /// All lines of a menu.
    pub fn whole(menu: Menu<'a>, grid: Grid, width: i32) -> Self {
        Self::new(menu, 0..menu.content.lines.len(), grid, width)
    }

    /// The same, but all of them begin at the left edge.
    pub fn beside(menu: Menu<'a>, grid: Grid, width: i32) -> Self {
        Self {
            is_form: true,
            ..Self::whole(menu, grid, width)
        }
    }

    pub fn is_large(&self) -> bool {
        self.grid.font != Font::Plain
    }

    /// From one line of the menu to the next one.
    fn height_of(&self, line: usize) -> i32 {
        let Grid { font, pitch, gap } = self.grid;
        match &self.menu.content.lines[line] {
            // Something may appear in the first one, and then nothing else should move.
            blank if blank.is_blank() => {
                if line == 0 {
                    pitch
                } else {
                    gap
                }
            }
            // It is on the left of its input.
            Line::Label(_) => 0,
            // As much as two other lines, so nothing moves if they take its place.
            Line::Hint(halves) if font.width(&halves.join(" ")) > self.width => 2 * pitch,
            _ => pitch,
        }
    }

    pub fn height(&self) -> i32 {
        let whole: i32 = self.lines.clone().map(|line| self.height_of(line)).sum();
        whole - self.grid.pitch + self.grid.font.height()
    }

    pub fn draw(&self, u: &mut dyn Surface, (x, mut y): (i32, i32)) {
        let mut label = "";
        for i in self.lines.clone() {
            let line = &self.menu.content.lines[i];
            if let Line::Label(text) = line {
                label = text;
            }
            self.draw_line(u, (x, y), line, self.menu.selected(i), label);
            y += self.height_of(i);
        }
    }

    fn draw_line(
        &self,
        u: &mut dyn Surface,
        (x, y): (i32, i32),
        line: &Line,
        selected: Option<usize>,
        label: &str,
    ) {
        let (font, width) = (self.grid.font, self.width);
        let padding = self.grid.padding();
        let name_ink = match (selected, line) {
            (None, _) => Ink::Normal,
            (_, Line::Question(_)) => Ink::Alert,
            _ => Ink::Accent,
        };
        let is_bar = matches!(line, Line::Items(labels) if labels.len() > 1);
        if selected.is_some() && !is_bar {
            u.mark((x - padding, y), width + 2 * padding, font, name_ink);
        }
        match line {
            Line::Text(text, tone) => self.write(u, (x, y), text, Ink::from(*tone)),
            Line::Hint(halves) => {
                let whole = halves.join(" ");
                if font.width(&whole) <= width {
                    self.write(u, (x, y), whole.trim_end(), Ink::Muted);
                } else {
                    let rows = (y..).step_by(font.pitch() as usize);
                    for (y, half) in rows.zip(halves) {
                        self.write(u, (x, y), half, Ink::Muted);
                    }
                }
            }
            Line::Label(_) => {}
            Line::Pair(name, value) => {
                let [end, start] = self.axis;
                u.write_right((x + end, y), name, font, Ink::Muted);
                u.write((x + start, y), value, font, Ink::Normal);
            }
            Line::Question(text) => self.write(u, (x, y), text, name_ink),
            Line::Items(labels) => match labels.as_slice() {
                [label] => self.write(u, (x, y), label, name_ink),
                labels => {
                    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
                    if let Some(bar) = Bar::new(&labels, font, width + 2 * padding) {
                        let x = if self.is_form {
                            x
                        } else {
                            x + (width - bar.width()) / 2
                        };
                        bar.draw(u, (x, y), selected, selected.is_some(), Ink::Normal);
                    }
                }
            },
            Line::Choice {
                name,
                value,
                is_changed,
            } => {
                u.write((x, y), name, font, name_ink);
                let text = value.to_string();
                let ink = if *is_changed || selected.is_some() {
                    Ink::Accent
                } else if text == Value::OFF {
                    Ink::Muted
                } else {
                    Ink::Normal
                };
                u.write_right((x + width, y), &text, font, ink);
                let [names, values, least] = fields(font);
                let length = width - names - values;
                if let (Value::Amount(_, part), true) = (value, length >= least) {
                    u.meter((x + names, y), length, *part, font);
                }
            }
            Line::Input { text, .. } => {
                let [end, start] = self.axis;
                u.write_right((x + end, y), label, font, Ink::Muted);
                let caret = if selected.is_some() { "_" } else { "" };
                u.write((x + start, y), &format!("{text}{caret}"), font, name_ink);
            }
        }
    }

    /// Writes something that has a line for itself.
    fn write(&self, u: &mut dyn Surface, (x, y): (i32, i32), text: &str, ink: Ink) {
        if self.is_form {
            u.write((x, y), text, self.grid.font, ink);
        } else {
            u.write_centered((x, y), self.width, text, self.grid.font, ink);
        }
    }
}

/// Words next to each other, of which one is the current one.
pub struct Bar<'a> {
    labels: &'a [&'a str],
    font: Font,
    distance: i32,
}

impl<'a> Bar<'a> {
    /// They are as far apart as there is room for, up to a point.
    pub fn new(labels: &'a [&'a str], font: Font, width: i32) -> Option<Self> {
        let distances = if font == Font::Plain {
            [6, 5, 4, 3, 2]
        } else {
            [16, 13, 10, 8, 6]
        };
        let bars = distances.map(|distance| Self {
            labels,
            font,
            distance,
        });
        // With a pane around the first or the last one.
        let mut bars = bars.into_iter();
        bars.find(|bar| bar.width() + bar.distance <= width)
    }

    pub fn width(&self) -> i32 {
        let widths = self.labels.iter().map(|label| self.font.width(label));
        widths.sum::<i32>() + self.distance * (self.labels.len() as i32 - 1)
    }

    /// `x` is where the first word begins.
    pub fn draw(
        &self,
        u: &mut dyn Surface,
        (mut x, y): (i32, i32),
        current: Option<usize>,
        is_selected: bool,
        others: Ink,
    ) {
        let padding = self.distance / 2;
        for (i, label) in self.labels.iter().enumerate() {
            let width = self.font.width(label);
            let is_current = current == Some(i);
            let ink = if is_current { Ink::Accent } else { others };
            if is_current && is_selected {
                u.mark((x - padding, y), width + 2 * padding, self.font, ink);
            }
            u.write((x, y), label, self.font, ink);
            x += width + self.distance;
        }
    }
}

/// Everything that a menu consists of, and where it goes.
struct Plan<'a> {
    sheet: Sheet,
    /// The part above both columns.
    head: Column<'a>,
    columns: Vec<Column<'a>>,
    /// From one column to the next.
    gap: i32,
}

/// How much room the longest name of a choice needs, how much the longest value, and how long a line
/// between them has to be.
fn fields(font: Font) -> [i32; 3] {
    if font == Font::Plain {
        [13, 8, 5]
    } else {
        [41, 25, 12]
    }
}

/// How many pixels the lines of a menu take from left to right if there are so many for them.
fn width_of(content: &Content, font: Font, room: i32) -> i32 {
    if content.lines.iter().any(Line::is_choice) {
        let [names, values, least] = fields(font);
        let shortest = names + values;
        return match room - shortest {
            longer if longer >= least => shortest + longer.min(2 * least),
            _ => shortest,
        };
    }
    let least = if font == Font::Plain { 24 } else { 60 };
    axis_of(&content.lines, font).iter().sum::<i32>().max(least)
}

/// Between which lines a menu can be split so that the higher part is as low as possible.
fn split(lines: &[Line], body: Range<usize>) -> Option<usize> {
    let count = |lines: &[Line]| lines.iter().filter(|line| !line.is_blank()).count();
    let blanks = body.clone().filter(|&i| lines[i].is_blank());
    blanks.min_by_key(|&i| count(&lines[body.start..i]).max(count(&lines[i..body.end])))
}

impl<'a> Plan<'a> {
    fn new(
        menu: Menu<'a>,
        body: Range<usize>,
        sheet: Sheet,
        grid: Grid,
        middle: Option<usize>,
        width: i32,
    ) -> Self {
        let lines = &menu.content.lines;
        let gap = match (grid.font, width) {
            (Font::Plain, _) => 6,
            (_, ..190) => 12,
            _ => 17,
        };
        let count = if middle.is_some() { 2 } else { 1 };
        let room = (width - 2 * Self::margin(grid) - (count - 1) * gap) / count;
        let width = width_of(menu.content, grid.font, room);
        let column = |lines| Column::new(menu, lines, grid, width);
        let (head, columns) = match middle {
            Some(middle) => {
                // What comes before the first thing to select is about both columns.
                let is_text = |i: &usize| matches!(lines[*i], Line::Text(..) | Line::Hint(_));
                let start = body.start + body.clone().take_while(is_text).count();
                let columns = vec![column(start..middle), column(middle + 1..body.end)];
                (body.start..start, columns)
            }
            None => (body.start..body.start, vec![column(body)]),
        };
        let mut head = Column::new(menu, head, grid, 2 * width + gap);
        head.is_form = false;
        Self {
            sheet,
            head,
            columns,
            gap,
        }
    }

    /// What has to be free on both sides: some air at the edge of the window, and a part of the pane.
    fn margin(grid: Grid) -> i32 {
        grid.padding() + if grid.font == Font::Plain { 1 } else { 3 }
    }

    fn width(&self) -> i32 {
        let widths = self.columns.iter().map(|column| column.width + self.gap);
        widths.sum::<i32>() - self.gap
    }

    /// The height of the part above the columns, and of the columns.
    fn heights(&self) -> [i32; 2] {
        let head = if self.head.lines.is_empty() {
            0
        } else {
            self.head.height() + self.head.grid.pitch
        };
        let columns = self.columns.iter().map(Column::height);
        [head, columns.max().unwrap_or(0)]
    }

    fn fits(&self, width: i32) -> bool {
        let margins = 2 * Self::margin(self.head.grid);
        self.width() + margins <= width && self.sheet.has_room_for(self.heights().iter().sum())
    }

    fn draw(&self, u: &mut dyn Surface) {
        let [head, columns] = self.heights();
        let mut x = (u.size().0 - self.width()) / 2;
        let y = self.sheet.middle(head + columns);
        self.head.draw(u, (x, y));
        for column in &self.columns {
            column.draw(u, (x, y + head));
            x += column.width + self.gap;
        }
    }
}

/// A menu or a message on a page of its own, with a note below its title and another one above the
/// keys. Without that one, there is what comes after the last item.
pub fn draw(u: &mut dyn Surface, menu: Menu, [about, note]: [Option<Note>; 2]) {
    let lines = &menu.content.lines;
    let size = u.size();
    let last = lines.iter().rposition(Line::is_selectable);
    let end = last.map_or(lines.len(), |last| last + 1);
    let note = note.unwrap_or_else(|| Note::of_lines(&lines[end..]));
    let notes = [about.unwrap_or_default(), note];
    let is_long = lines[..end].iter().filter(|line| !line.is_blank()).count() >= LONG;
    let middle = split(lines, 0..end).filter(|_| is_long);

    let sheets = Sheet::all(size, [0, 1].map(|i| notes[i].lines(size.0)));
    let plans = sheets.flat_map(|sheet| {
        // In two columns, if there is anything to split at all.
        let splits = middle.map(Some).into_iter().chain([None]);
        let ways = Grid::all(sheet.font).flat_map(move |grid| {
            let splits = splits.clone();
            splits.map(move |middle| (grid, middle))
        });
        ways.map(move |(grid, middle)| Plan::new(menu, 0..end, sheet.clone(), grid, middle, size.0))
    });
    let Some(plan) = first_or_last(plans, |plan| plan.fits(size.0)) else {
        return;
    };
    plan.sheet.draw(u, menu);
    plan.draw(u);
    for (note, y) in notes.iter().zip(plan.sheet.notes) {
        note.draw(u, y, plan.sheet.font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Setting, Settings};
    use crate::render::text;

    #[test]
    fn every_value_has_room_beside_its_name() {
        for font in [Font::Plain, Font::Small] {
            let [names, values, _] = fields(font);
            for setting in Setting::all() {
                let mut settings = Settings::default();
                // More often than there are values between the lowest and the highest one.
                for turn in 0..400 {
                    let (name, value) = text::setting(setting, &settings);
                    let widths = [name, &value.to_string()].map(|text| font.width(text));
                    assert!(widths[0] < names && widths[1] < values, "{name} {value}");
                    setting.adjust(&mut settings, turn >= 200);
                }
            }
        }
    }
}
