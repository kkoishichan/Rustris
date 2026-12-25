//! Menus and messages, and everything else that is set in lines.

use std::ops::Range;

use super::{Place, Sheet, first_or_last};
use crate::render::letters::Font;
use crate::render::panel::{Line, Menu, Value};
use crate::render::surface::{Ink, Surface};

/// From how many lines on a page has two columns, if there is room for them.
const LONG: usize = 8;
/// The longest text that comes and goes.
const LONGEST: &str = "Opponent ready!";

/// Texts next to each other.
pub type Row = Vec<(String, Ink)>;

/// What a page has to say apart from its lines. It takes as few lines as there is room for.
#[derive(Default)]
pub struct Note {
    /// Every text in parts, so that they can be one below the other in a narrow window.
    texts: Vec<(Vec<String>, Ink)>,
    /// Which of them are there in any case, even if there is little room.
    needed: Range<usize>,
    /// Whether it says something else for every item. Nothing should move when it does.
    is_changing: bool,
}

impl Note {
    /// Something that is good to know, if there is enough room for it.
    pub fn of(texts: &[&[&str]]) -> Self {
        let texts = texts.iter().map(|parts| {
            let parts = parts.iter().map(|part| part.to_string());
            (parts.collect(), Ink::Muted)
        });
        Self {
            texts: texts.collect(),
            ..Self::default()
        }
    }

    /// The same, but the first text always finds a place.
    pub fn beginning_with_a_fact(texts: &[&[&str]]) -> Self {
        Self {
            needed: 0..1,
            ..Self::of(texts)
        }
    }

    /// The number that counts, and others.
    pub fn of_numbers(number: String, others: &[String]) -> Self {
        Self {
            texts: vec![
                (vec![number], Ink::Normal),
                (vec![others.join("   ")], Ink::Muted),
            ],
            needed: 0..2,
            is_changing: false,
        }
    }

    /// What a menu has to say below its last item, apart from a blank line.
    fn of_lines(lines: &[Line]) -> Self {
        let texts = lines.iter().skip(1).filter_map(|line| match line {
            Line::Hint(halves) => Some((halves.to_vec(), Ink::Muted)),
            Line::Text(text, tone) => Some((vec![text.clone()], Ink::from(*tone))),
            _ => None,
        });
        let texts: Vec<_> = texts.collect();
        // The default of a setting matters less than what it does, and what has gone wrong matters most.
        let alert = texts.iter().position(|(_, ink)| *ink == Ink::Alert);
        let first = alert.unwrap_or(0);
        Self {
            texts,
            needed: first..first + 1,
            is_changing: lines.iter().any(|line| matches!(line, Line::Hint(_))),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }

    /// Only what has to be there.
    pub fn shortened(&self) -> Self {
        let texts = self.texts.get(self.needed.clone()).unwrap_or_default();
        let mut texts = texts.to_vec();
        if self.is_changing {
            // Explanations have two parts, and what is there instead of one takes as much room.
            for (parts, _) in &mut texts {
                parts.resize(2, String::new());
            }
        }
        Self {
            needed: 0..texts.len(),
            is_changing: self.is_changing,
            texts,
        }
    }

    /// Every text in one piece.
    fn whole(&self) -> Row {
        let whole = self.texts.iter().map(|(parts, ink)| {
            let text = parts.join(" ");
            (text.trim_end().to_string(), *ink)
        });
        whole.collect()
    }

    /// How many columns it takes if everything is in one line, if every text has a line for itself, and
    /// if every part has one.
    fn widths(&self, font: Font) -> [i32; 3] {
        if self.is_changing {
            // The longest explanation that there is.
            let [all, each, part] = match font {
                Font::Plain => [56, 36, 20],
                _ => [168, 108, 60],
            };
            return [if self.texts.len() > 1 { all } else { each }, each, part];
        }
        let whole = self.whole();
        let widest = |texts: &mut dyn Iterator<Item = &String>| {
            let widths = texts.map(|text| font.width(text));
            widths.max().unwrap_or(0)
        };
        [
            width_of(&whole, font, gap(font)),
            widest(&mut whole.iter().map(|(text, _)| text)),
            widest(&mut self.texts.iter().flat_map(|(parts, _)| parts)),
        ]
    }

    /// Whether there is enough room for it in a window with so many columns.
    pub fn fits(&self, font: Font, width: i32) -> bool {
        self.widths(font)[2] <= width - 4
    }

    pub fn rows(&self, font: Font, width: i32) -> Vec<Row> {
        let [all, each, _] = self.widths(font);
        if self.texts.is_empty() {
            Vec::new()
        } else if all <= width - 4 {
            vec![self.whole()]
        } else if each <= width - 4 {
            self.whole().into_iter().map(|text| vec![text]).collect()
        } else {
            let texts = self.texts.iter();
            let parts =
                texts.flat_map(|(parts, ink)| parts.iter().map(|part| (part.clone(), *ink)));
            parts.map(|part| vec![part]).collect()
        }
    }
}

/// How far texts next to each other are apart.
pub fn gap(font: Font) -> i32 {
    if font == Font::Plain { 5 } else { 12 }
}

/// How many columns texts take next to each other. Those with nothing to say do not count.
pub fn width_of(row: &[(String, Ink)], font: Font, gap: i32) -> i32 {
    let texts = row.iter().filter(|(text, _)| !text.is_empty());
    let widths = texts.map(|(text, _)| font.width(text) + gap);
    (widths.sum::<i32>() - gap).max(0)
}

/// Writes texts into the middle of a row, so far from each other, if that leaves enough columns free.
/// Returns whether it does.
pub fn write_row(
    u: &mut dyn Surface,
    y: i32,
    row: &[(String, Ink)],
    font: Font,
    [gap, least]: [i32; 2],
) -> bool {
    let free = u.size().0 - width_of(row, font, gap);
    if free < least {
        return false;
    }
    let mut x = free / 2;
    for (text, ink) in row.iter().filter(|(text, _)| !text.is_empty()) {
        u.write((x, y), text, font, *ink);
        x += font.width(text) + gap;
    }
    true
}

/// Writes rows of texts, one below the other.
pub fn write_rows(u: &mut dyn Surface, y: i32, rows: &[Row], font: Font) {
    for (y, row) in (y..).step_by(font.pitch() as usize).zip(rows) {
        write_row(u, y, row, font, [gap(font), i32::MIN]);
    }
}

/// Puts texts next to each other as far as there is room for that. Those that are too long for a line
/// are broken between two words.
pub fn wrap(texts: &[impl AsRef<str>], font: Font, width: i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut add = |text: &str, space: &str| {
        let longer = lines.last().map(|line| format!("{line}{space}{text}"));
        match (longer, lines.last_mut()) {
            (Some(longer), Some(line)) if font.width(&longer) <= width => *line = longer,
            _ => lines.push(text.to_string()),
        }
    };
    for text in texts.iter().map(AsRef::as_ref) {
        if font.width(text) <= width {
            add(text, "  ");
            continue;
        }
        for (i, word) in text.split(' ').enumerate() {
            add(word, if i == 0 { "  " } else { " " });
        }
    }
    lines
}

/// The ways to write a few words in one or two lines, the most beautiful one first. Two lines are
/// better than smaller letters.
pub fn headlines<'a>(
    text: &'a str,
    fonts: &'a [Font],
) -> impl Iterator<Item = (Font, Vec<&'a str>)> + Clone {
    fonts.iter().flat_map(move |&font| {
        let ways = [vec![text], text.split(' ').collect()];
        ways.map(|lines| (font, lines))
    })
}

/// How lines are set: what they are written in, and how far it is from one to the next, and from one
/// group of them to the next.
#[derive(Clone, Copy)]
pub struct Grid {
    pub font: Font,
    pitch: i32,
    gap: i32,
    /// How many columns are between an edge of a pane and the text on it.
    pub padding: i32,
    /// Whether there is enough room for the units of numbers.
    has_units: bool,
}

impl Grid {
    /// Lines without any groups.
    pub fn new(font: Font, pitch: i32) -> Self {
        Self {
            font,
            pitch,
            gap: 0,
            padding: if font == Font::Plain { 1 } else { 4 },
            has_units: true,
        }
    }

    /// The ways to use the columns that there are, the most beautiful one first.
    pub fn all(font: Font) -> impl Iterator<Item = Self> {
        // An explanation tells the units as well.
        let widths: &[(i32, bool)] = match font {
            Font::Plain => &[(1, true)],
            _ => &[(4, true), (4, false), (2, true), (2, false)],
        };
        widths.iter().map(move |&(padding, has_units)| Self {
            padding,
            has_units,
            ..Self::new(font, font.pitch())
        })
    }

    /// The same columns with other distances between the lines, the largest ones first.
    pub fn distances(self) -> impl DoubleEndedIterator<Item = Self> {
        let distances: &[(i32, i32)] = match self.font {
            Font::Plain => &[(4, 4), (4, 2), (4, 0), (2, 2), (2, 0)],
            _ => &[(12, 6), (12, 0), (10, 4), (10, 0), (8, 4), (8, 0)],
        };
        distances
            .iter()
            .map(move |&(pitch, gap)| Self { pitch, gap, ..self })
    }

    /// What has to be free on both sides of a menu for a pane, if there can be one.
    fn margin(self, menu: Menu) -> i32 {
        let is_item = |line: &Line| line.is_selectable() || matches!(line, Line::Gone(_));
        let has_items = menu.content.lines.iter().any(is_item);
        if has_items { self.padding } else { 0 }
    }

    /// The least from a name to its value.
    fn space(self) -> i32 {
        if self.font == Font::Plain { 2 } else { 4 }
    }

    /// The most columns that a value can take.
    fn width_of(self, value: &Value) -> i32 {
        value.widths(self.font)[usize::from(!self.has_units)]
    }

    /// From one column of a menu to the next one, if there are so many columns for all of them.
    fn distance(self, width: i32) -> i32 {
        match (self.font, width) {
            (Font::Plain, _) => 6,
            (_, ..150) => 10,
            (_, ..190) => 12,
            _ => 17,
        }
    }
}

/// Some lines of a menu, one below the other.
#[derive(Clone)]
pub struct Column<'a> {
    menu: Menu<'a>,
    lines: Range<usize>,
    grid: Grid,
    pub width: i32,
    /// Whether everything begins at the left edge. Otherwise it is in the middle.
    is_form: bool,
    /// Where names end and where their values begin, if there are any that are next to each other.
    axis: [i32; 2],
    /// Where the lines begin that show amounts, and how long they are, if there is room for them.
    meter: Option<[i32; 2]>,
    /// All of its texts if they are next to each other.
    row: Option<Row>,
}

/// How many columns the widest text of some lines needs.
fn widest(lines: &[Line], font: Font, text_of: impl Fn(&Line) -> Option<String>) -> i32 {
    let widths = lines.iter().filter_map(text_of);
    let widths = widths.map(|text| font.width(&text));
    widths.max().unwrap_or(0)
}

/// How wide names and values are that meet in the middle of a page.
fn axis_of(lines: &[Line], font: Font) -> [i32; 2] {
    let names = widest(lines, font, |line| match line {
        Line::Pair(text, _) | Line::Label(text) => Some(text.clone()),
        _ => None,
    });
    let values = widest(lines, font, |line| match line {
        Line::Pair(_, text) => Some(text.clone()),
        // It keeps its place while somebody is typing.
        Line::Input { widest, .. } => Some(format!("{widest}_")),
        _ => None,
    });
    [names, values]
}

/// How wide the names and the values of all choices can get.
fn choices_of(lines: &[Line], grid: Grid) -> [i32; 2] {
    let names = widest(lines, grid.font, |line| match line {
        Line::Choice { name, .. } => Some(name.clone()),
        _ => None,
    });
    let values = lines.iter().map(|line| match line {
        Line::Choice { value, .. } => grid.width_of(value),
        _ => 0,
    });
    [names, values.max().unwrap_or(0)]
}

impl<'a> Column<'a> {
    pub fn new(menu: Menu<'a>, lines: Range<usize>, grid: Grid, width: i32) -> Self {
        let all = &menu.content.lines;
        let [names, values] = axis_of(&all[lines.clone()], grid.font);
        let left = (width - names - grid.space() - values) / 2;
        Self {
            menu,
            lines,
            grid,
            width,
            is_form: all.iter().any(Line::is_choice),
            axis: [left + names, left + names + grid.space()],
            meter: None,
            row: None,
        }
    }

    /// Puts all lines next to each other if they are texts and if there is enough room for that.
    fn in_a_row(mut self) -> Self {
        let lines = &self.menu.content.lines[self.lines.clone()];
        let texts = lines.iter().map(|line| match line {
            Line::Text(text, tone) => Some((text.clone(), Ink::from(*tone))),
            _ => None,
        });
        let row: Option<Row> = texts.collect();
        let font = self.grid.font;
        self.row = row.filter(|row| width_of(row, font, gap(font)) <= self.text_width());
        self
    }

    /// All lines of a menu, which begin at the left edge.
    pub fn beside(menu: Menu<'a>, grid: Grid, width: i32) -> Self {
        Self {
            is_form: true,
            ..Self::new(menu, 0..menu.content.lines.len(), grid, width)
        }
    }

    /// The least width with which no line is cut off, and the one with which every text is in one line.
    pub fn widths(&self) -> [i32; 2] {
        let (lines, font) = (&self.menu.content.lines[self.lines.clone()], self.grid.font);
        let space = self.grid.space();
        let axis = axis_of(lines, font);
        let axis = if axis == [0, 0] {
            0
        } else {
            axis[0] + space + axis[1]
        };
        let choices = lines.iter().map(|line| match line {
            Line::Choice { name, value, .. } => {
                font.width(name) + space + self.grid.width_of(value)
            }
            _ => 0,
        });
        let labels = widest(lines, font, |line| match line {
            // It can become a question.
            Line::Item(text) | Line::Gone(text) => Some(format!("{text}?")),
            Line::Question(text) => Some(text.clone()),
            Line::Hint(halves) => {
                let halves = halves.iter().max_by_key(|half| font.width(half));
                halves.cloned()
            }
            _ => None,
        });
        let least = choices.max().unwrap_or(0).max(axis).max(labels);
        // Nothing changes its size because of something that comes and goes.
        let texts = lines.iter().filter_map(|line| match line {
            Line::Text(text, _) => Some(text.as_str()),
            Line::Status(..) => Some(LONGEST),
            _ => None,
        });
        let words = texts.clone().flat_map(|text| text.split(' '));
        let words = words.map(|word| font.width(word)).max();
        let texts = texts.map(|text| font.width(text)).max();
        [words, texts].map(|widest| least.max(widest.unwrap_or(0)))
    }

    /// Whether there is nothing left of it.
    fn has_gone(&self) -> bool {
        let mut lines = self.menu.content.lines[self.lines.clone()].iter();
        lines.all(|line| matches!(line, Line::Gone(_)))
    }

    /// The most columns that a text can take. It is not on a pane, so that is a bit more than for an
    /// item.
    fn text_width(&self) -> i32 {
        let more = if self.is_form {
            0
        } else {
            self.grid.margin(self.menu)
        };
        self.width + 2 * more
    }

    /// The texts of a line that says something, one below the other.
    fn texts_of(&self, line: &Line) -> Vec<String> {
        let font = self.grid.font;
        let width = self.text_width();
        match line {
            Line::Text(text, _) | Line::Status(text, _) => wrap(&[text], font, width),
            Line::Hint(halves) => {
                let whole = halves.join(" ");
                if font.width(&whole) <= width {
                    vec![whole.trim_end().to_string()]
                } else {
                    halves.to_vec()
                }
            }
            _ => Vec::new(),
        }
    }

    /// From one line of the menu to the next one.
    fn height_of(&self, line: usize) -> i32 {
        let Grid {
            font, pitch, gap, ..
        } = self.grid;
        match &self.menu.content.lines[line] {
            blank if blank.is_blank() => gap,
            // It is on the left of its input.
            Line::Label(_) => 0,
            // What belongs together is closer to each other, but for as many settings there has to be
            // the same room as for a hint in their place.
            line @ Line::Text(..) => {
                pitch + font.pitch() * (self.texts_of(line).len() as i32 - 1).max(0)
            }
            line @ Line::Hint(_) => pitch * self.texts_of(line).len() as i32,
            // Whatever it says, nothing else moves.
            Line::Status(..) => {
                let is_wide = font.width(LONGEST) <= self.text_width();
                pitch * if is_wide { 1 } else { 2 }
            }
            _ => pitch,
        }
    }

    pub fn height(&self) -> i32 {
        let whole: i32 = self.lines.clone().map(|line| self.height_of(line)).sum();
        let texts = self
            .row
            .iter()
            .flatten()
            .filter(|(text, _)| !text.is_empty());
        let whole = whole - self.grid.pitch * (texts.count() as i32 - 1).max(0);
        (whole - self.grid.pitch + self.grid.font.height()).max(0)
    }

    pub fn draw(&self, u: &mut dyn Surface, (x, y): (i32, i32)) {
        let lines = &self.menu.content.lines;
        if let Some(row) = &self.row {
            write_row(u, y, row, self.grid.font, [gap(self.grid.font), i32::MIN]);
            return;
        }
        let mut end = y;
        let places = self.lines.clone().map(|i| {
            let y = end;
            end += self.height_of(i);
            (i, y)
        });
        let places: Vec<(usize, i32)> = places.collect();
        // Nothing is to be covered by a pane.
        for &(i, y) in places.iter().filter(|(i, _)| self.menu.cursor == Some(*i)) {
            let ink = match &lines[i] {
                Line::Question(_) => Ink::Alert,
                _ => Ink::Accent,
            };
            let padding = self.grid.padding;
            let size = (self.width + 2 * padding, self.grid.pitch);
            u.mark((x - padding, y), size, self.grid.font, ink);
        }
        let mut label = "";
        for (i, y) in places {
            if let Line::Label(text) = &lines[i] {
                label = text;
            }
            self.draw_line(u, (x, y), &lines[i], self.menu.cursor == Some(i), label);
        }
    }

    fn draw_line(
        &self,
        u: &mut dyn Surface,
        (x, y): (i32, i32),
        line: &Line,
        is_selected: bool,
        label: &str,
    ) {
        let (font, width) = (self.grid.font, self.width);
        let name_ink = match line {
            _ if !is_selected => Ink::Normal,
            Line::Question(_) => Ink::Alert,
            _ => Ink::Accent,
        };
        match line {
            Line::Text(..) | Line::Status(..) | Line::Hint(_) => {
                let ink = match line {
                    Line::Text(_, tone) | Line::Status(_, tone) => Ink::from(*tone),
                    _ => Ink::Muted,
                };
                let rows = (y..).step_by(font.pitch() as usize);
                for (y, text) in rows.zip(self.texts_of(line)) {
                    self.write(u, (x, y), &text, ink);
                }
            }
            Line::Label(_) | Line::Gone(_) => {}
            Line::Pair(name, value) => {
                let [end, start] = self.axis;
                u.write_right((x + end, y), name, font, Ink::Muted);
                u.write((x + start, y), value, font, Ink::Normal);
            }
            Line::Item(text) | Line::Question(text) => self.write(u, (x, y), text, name_ink),
            Line::Choice {
                name,
                value,
                is_changed,
            } => {
                u.write((x, y), name, font, name_ink);
                let text = if self.grid.has_units {
                    value.to_string()
                } else {
                    value.number().to_string()
                };
                let ink = if *is_changed || is_selected {
                    Ink::Accent
                } else if text == Value::OFF {
                    Ink::Muted
                } else {
                    Ink::Normal
                };
                u.write_right((x + width, y), &text, font, ink);
                if let (Value::Amount { part, .. }, Some([start, length])) = (value, self.meter) {
                    u.meter((x + start, y), length, *part, font);
                }
            }
            Line::Input { text, .. } => {
                let [end, start] = self.axis;
                u.write_right((x + end, y), label, font, Ink::Muted);
                let caret = if is_selected { "_" } else { "" };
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

/// Into how many columns the lines of a menu go.
#[derive(Clone, Copy, PartialEq)]
pub enum Split {
    One,
    Two,
    /// Every group of lines is a column.
    Groups,
}

impl Split {
    /// The ways to do that, the most beautiful one first.
    fn all(is_long: bool, font: Font) -> &'static [Self] {
        match font {
            _ if is_long => &[Self::Two, Self::Groups, Self::One],
            Font::Plain => &[Self::One],
            // That is better than another font.
            _ => &[Self::One, Self::Two],
        }
    }

    fn columns(self, lines: &[Line], body: Range<usize>) -> Vec<Range<usize>> {
        let blanks: Vec<usize> = body.clone().filter(|&i| lines[i].is_blank()).collect();
        let count =
            |range: Range<usize>| lines[range].iter().filter(|line| !line.is_blank()).count();
        let higher = |cut: &usize| count(body.start..*cut).max(count(*cut..body.end));
        // The higher column is as low as possible, and it is the first one.
        let middle = |cuts: &mut dyn Iterator<Item = usize>| {
            let cuts: Vec<usize> = cuts.collect();
            cuts.into_iter().rev().min_by_key(higher)
        };
        match (self, middle(&mut blanks.iter().copied())) {
            (Self::One, _) => vec![body],
            (Self::Two, Some(blank)) => vec![body.start..blank, blank + 1..body.end],
            (Self::Two, None) => match middle(&mut (body.start + 1..body.end)) {
                Some(cut) => vec![body.start..cut, cut..body.end],
                None => vec![body],
            },
            (Self::Groups, _) => {
                let starts =
                    std::iter::once(body.start).chain(blanks.iter().map(|blank| blank + 1));
                let ends = blanks.iter().copied().chain([body.end]);
                let groups = starts.zip(ends).map(|(start, end)| start..end);
                groups.filter(|group| !group.is_empty()).collect()
            }
        }
    }
}

/// Everything that a menu consists of, and where it goes.
#[derive(Clone)]
pub struct Plan<'a> {
    place: Place,
    /// The part above all columns.
    head: Column<'a>,
    columns: Vec<Column<'a>>,
    /// From one column to the next.
    gap: i32,
    /// Whether the place has enough columns for all of that.
    fits_across: bool,
}

impl<'a> Plan<'a> {
    /// The best way to put the lines of a menu before `end` into one of several places, each of which
    /// is for a certain font. All places for the same font are equally wide. Also returns which one it
    /// is. In low places, two columns are better than one.
    pub fn find(
        menu: Menu<'a>,
        end: usize,
        places: &[(Font, Place)],
        is_low: bool,
    ) -> Option<(usize, Self)> {
        let lines = menu.content.lines[..end].iter();
        let is_long = lines.filter(|line| !line.is_blank()).count() >= LONG;
        let ways = [Font::Small, Font::Plain].into_iter().flat_map(|font| {
            let places = (0..).zip(places);
            let places = places.filter(move |(_, (other, _))| *other == font);
            let splits = Split::all(is_long || is_low, font).iter();
            splits.flat_map(move |split| {
                let first = places.clone().take(1);
                let plans = first.flat_map(move |(_, (_, place))| {
                    Grid::all(font).map(move |grid| Self::new(menu, end, place, grid, *split))
                });
                let plans: Vec<Self> = plans.collect();
                // Whatever is too wide for one place is too wide for all of them, but there has to be a
                // last resort.
                let last = plans.len().saturating_sub(1);
                let plans = (0..).zip(plans);
                let plans = plans.filter(|(i, plan)| plan.fits_across || *i == last);
                let plans: Vec<Self> = plans.map(|(_, plan)| plan).collect();
                places.clone().flat_map(move |(i, (_, place))| {
                    let ways = plans.clone().into_iter();
                    let ways = ways.flat_map(|plan| plan.all_at(place));
                    ways.map(move |plan| (i, plan))
                })
            })
        });
        first_or_last(ways, |(_, plan)| plan.fits())
    }

    /// The same in another place that is as wide, with all distances that there can be between its
    /// lines.
    fn all_at(self, place: &Place) -> impl Iterator<Item = Self> + use<'a> {
        let place = place.clone();
        let grids = self.head.grid.distances();
        grids.map(move |grid| {
            let with_grid = |column: &Column<'a>| Column {
                grid,
                ..column.clone()
            };
            Self {
                place: place.clone(),
                head: with_grid(&self.head),
                columns: self.columns.iter().map(with_grid).collect(),
                ..self
            }
        })
    }

    fn new(menu: Menu<'a>, end: usize, place: &Place, grid: Grid, split: Split) -> Self {
        let lines = &menu.content.lines;
        let width = place.x.end - place.x.start;
        let gap = grid.distance(width);
        // What comes before the first thing to select is about all columns.
        let start = lines[..end]
            .iter()
            .take_while(|line| line.is_text())
            .count();
        let ranges = split.columns(lines, start..end);
        let count = ranges.len() as i32;
        let room = width - 2 * grid.margin(menu) - (count - 1) * gap;

        // If there is room for lines that show amounts, all columns are equally wide.
        let [names, values] = choices_of(&lines[..end], grid);
        let least = if grid.font == Font::Plain { 5 } else { 12 };
        let fixed = names + values + 2 * grid.space();
        let is_form = lines.iter().any(Line::is_choice);
        let meter = room / count - fixed;
        let meter = (is_form && meter >= least).then(|| meter.min(2 * least));
        // Otherwise, a pane should not be too short for what it is.
        let usual = match (is_form, grid.font, count) {
            (true, ..) => 0,
            (_, Font::Plain, _) => 24,
            (_, _, 1) => 60,
            _ => 40,
        };
        let column = |range: &Range<usize>, width| Column {
            meter: meter.map(|length| [names + grid.space(), length]),
            ..Column::new(menu, range.clone(), grid, width)
        };
        let widths = ranges.iter().map(|range| column(range, room).widths());
        let widths: Vec<[i32; 2]> = widths.collect();
        // What is left if all columns are as narrow as possible.
        let mut spare = room - widths.iter().map(|[least, _]| least).sum::<i32>();
        let columns = ranges.iter().zip(&widths).map(|(range, &[least, whole])| {
            if let Some(length) = meter {
                return column(range, fixed + length);
            }
            let width = whole.max(usual).min(least + spare.max(0));
            spare -= width - least;
            column(range, width)
        });
        let columns: Vec<Column> = columns.collect();
        // A value should be closer to its own name than to the one beside it.
        let is_tight = is_form && meter.is_none() && grid.font != Font::Plain;
        let gap = if is_tight {
            gap + (spare / count).clamp(0, 7)
        } else {
            gap
        };
        let steps = columns.iter().map(|column| column.width + gap);
        let whole = steps.sum::<i32>() - gap;
        let mut head = Column::new(menu, 0..start, grid, whole);
        head.is_form = false;
        // Where there are several columns, texts are next to each other as well.
        if count > 1 {
            head = head.in_a_row();
        }
        let mut least = columns.iter().zip(widths);
        let is_whole = least.all(|(column, [least, _])| column.width >= least);
        // Not even the longest word of a text is cut off.
        let is_whole = is_whole && head.text_width() >= head.widths()[0];
        Self {
            place: place.clone(),
            head,
            columns,
            gap,
            fits_across: is_whole && whole + 2 * grid.margin(menu) <= width,
        }
    }

    /// The height of the part above the columns, and of the columns.
    fn heights(&self) -> [i32; 2] {
        let columns = self.columns.iter().map(Column::height);
        let columns = columns.max().unwrap_or(0);
        let Grid { font, pitch, .. } = self.head.grid;
        let head = match self.head.height() {
            height if height > 0 && columns > 0 => height - font.height() + pitch,
            height => height,
        };
        [head, columns]
    }

    /// Whether the place has enough room for it.
    fn fits(&self) -> bool {
        self.fits_across && self.place.has_room_for(self.heights().iter().sum())
    }

    /// Where it begins and ends.
    pub fn rows(&self) -> Range<i32> {
        let height = self.heights().iter().sum();
        let start = self.place.middle(height);
        start..start + height
    }

    pub fn draw(&self, u: &mut dyn Surface) {
        let ([head, _], y) = (self.heights(), self.rows().start);
        let left = |width| (self.place.x.start + self.place.x.end - width) / 2;
        // If the item beside it has gone, an item is in the middle.
        let columns = self.columns.iter().filter(|column| !column.has_gone());
        let widths = columns.clone().map(|column| column.width + self.gap);
        let mut x = left(widths.sum::<i32>() - self.gap);
        for column in columns {
            column.draw(u, (x, y + head));
            x += column.width + self.gap;
        }
        // The pane of the first line would cover the ends of its commas.
        self.head.draw(u, (left(self.head.width), y));
    }
}

/// A menu or a message on a page of its own, with a note below its title and another one at the bottom.
/// Without that one, there is what comes after the last item.
pub fn draw(u: &mut dyn Surface, menu: Menu, [about, note]: [Option<Note>; 2]) {
    let lines = &menu.content.lines;
    let last = lines.iter().rposition(Line::is_selectable);
    let end = last.map_or(lines.len(), |last| last + 1);
    let about = about.unwrap_or_default();
    let note = note.unwrap_or_else(|| Note::of_lines(&lines[end..]));
    let sheets = Sheet::all(u.size(), [&about, &note]);
    let plans = Sheet::kinds(&sheets).filter_map(|sheets| {
        let places = sheets.iter().map(|sheet| (sheet.font, sheet.place.clone()));
        let places: Vec<_> = places.collect();
        let (i, plan) = Plan::find(menu, end, &places, false)?;
        Some((&sheets[i], plan))
    });
    if let Some((sheet, plan)) = first_or_last(plans, |(_, plan)| plan.fits()) {
        sheet.draw(u, menu);
        plan.draw(u);
    }
}
