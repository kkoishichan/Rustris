//! Screens to read: a slab, dark like the towers, in front of the sun.

use super::Act;
use super::letters::Word;
use super::lines::{self, MARGIN};
use super::look::{Look, PAPER};
use super::main_menu;
use super::motion::{Clock, Phase};
use super::picture::length;
use super::tower::Brush;
use crate::game::GameMode;
use crate::render::panel::{Line, Menu};
use crate::render::text;
use crate::storage::{RANKED_MODES, ScoreRecord};

/// How much light the landscape behind a page loses.
pub const DIMMED: f32 = 0.2;
/// Columns of a page with settings, and of one with addresses in large letters.
const WIDTH: i32 = 52;
const INPUT_WIDTH: i32 = 72;
/// Rows of the large title and what is around it.
const TITLE_ROWS: i32 = 5;
const RECORDS_WIDTH: i32 = 50;
/// Rows of the best result in large letters, and of everything together.
const BEST_ROWS: i32 = 8;
const RECORDS_HEIGHT: i32 = 20;
const CONTROLS_WIDTH: i32 = 64;

impl Brush<'_> {
    fn slab(&mut self, (x, row): (i32, i32), (width, height): (i32, i32)) {
        let rim = self.look.rim();
        self.picture.fill((x, row), (width, height), self.look.ink);
        self.picture.paint((x, 2 * row - 1), (width, 1), rim);
        self.edge((x - 1, row), height, false, rim);
        self.edge((x + width, row), height, true, rim);
    }
}

/// A menu or a message. `note` goes into the corner.
pub fn draw(brush: &mut Brush, menu: Menu, note: &str) {
    let content = menu.content;
    let rows = brush.picture.height - 1;
    let has_input = content
        .lines
        .iter()
        .any(|line| matches!(line, Line::Input { .. }));
    let width = if has_input { INPUT_WIDTH } else { WIDTH };
    let lines = lines::height(&content.lines, width, 1);
    let is_tight = TITLE_ROWS + lines + 1 > rows;
    let above = if is_tight { 2 } else { TITLE_ROWS };
    let height = (above + lines + 1).min(rows);
    let (x, row) = ((brush.picture.width - width) / 2, (rows - height) / 2);
    brush.slab((x, row), (width, height));
    let colors = [brush.tone(content.tone)];
    let note_row = if is_tight {
        brush
            .picture
            .write_bold(x + MARGIN, row, &content.title, colors[0]);
        row
    } else {
        let title = Word::new(&content.title, &colors, 1);
        title.write(brush.picture, (x + MARGIN, 2 * (row + 1)));
        row + 3
    };
    let note_left = x + width - MARGIN - length(note);
    brush
        .picture
        .write(note_left, note_row, note, brush.look.faint());
    brush.menu((x, row + above), (width, height - above), menu, 0.0);
}

/// What has been achieved in a mode, the best result in large letters.
pub fn draw_records(
    brush: &mut Brush,
    mode: GameMode,
    records: &[ScoreRecord],
    act: &Phase<Act>,
    clock: &mut Clock,
) {
    let (width, rows) = (brush.picture.width, brush.picture.height);
    let x = (width - RECORDS_WIDTH) / 2;
    // The names of the modes are at the lower edge, or else above the records.
    let has_strip = rows >= 30;
    let row = if has_strip {
        let slide = match act.before {
            Some(Act::Records(before)) => main_menu::slide(&RANKED_MODES, before, mode, act, clock),
            _ => 0,
        };
        let strip = main_menu::strip_row(rows, brush.scale);
        brush.strip(&RANKED_MODES, mode, true, slide);
        let row = (strip - 1 - RECORDS_HEIGHT) / 2;
        brush.slab((x, row), (RECORDS_WIDTH, RECORDS_HEIGHT));
        row
    } else {
        let row = (rows - 1 - RECORDS_HEIGHT - 2) / 2;
        brush.slab((x, row), (RECORDS_WIDTH, RECORDS_HEIGHT + 2));
        let name = format!("← {} →", text::mode(mode));
        brush
            .picture
            .write_centered((x, row + 1), RECORDS_WIDTH, &name, brush.look.sun);
        row + 2
    };
    let Some((best, others)) = records.split_first() else {
        let place = (x, row + RECORDS_HEIGHT / 2);
        brush
            .picture
            .write_centered(place, RECORDS_WIDTH, text::NO_RECORD, PAPER);
        return;
    };
    let result = text::result(best, mode);
    let colors = [brush.look.sun];
    let words = [2, 1].map(|size| Word::new(&result, &colors, size));
    let fits = |word: &&Word| word.width() <= RECORDS_WIDTH - 2 * MARGIN;
    if let Some(word) = words.iter().find(fits) {
        let y = 2 * row + BEST_ROWS - word.height() / 2;
        word.write_centered(brush.picture, (x, y), RECORDS_WIDTH);
    }
    let below = row + BEST_ROWS;
    let lines = text::count(best.lines, "line");
    let about = format!("Level {}, {lines}", best.level);
    brush
        .picture
        .write_centered((x, below), RECORDS_WIDTH, &about, PAPER);
    for ((place, record), row) in (2..).zip(others).zip(below + 2..) {
        let result = text::result(record, mode);
        brush
            .picture
            .write(x + MARGIN, row, &format!("{place:>2} {result:>10}"), PAPER);
        // Every level is a small piece of its sky.
        for level in 0..record.level.min(20) {
            let color = Look::at_level(level + 1).glow;
            brush
                .picture
                .quadrants(x + 19 + level as i32, row, 0b1100, color);
        }
        let lines = text::count(record.lines, "line");
        let left = x + RECORDS_WIDTH - MARGIN - length(&lines);
        brush.picture.write(left, row, &lines, brush.look.faint());
    }
}

/// What the keys do. They look like those of a keyboard.
pub fn draw_controls(brush: &mut Brush, keys: &[(&str, &str)], version: &str) {
    const ROWS: i32 = 4;
    let height = TITLE_ROWS + 3 * ROWS + 2;
    let x = (brush.picture.width - CONTROLS_WIDTH) / 2;
    let row = (brush.picture.height - 1 - height) / 2;
    brush.slab((x, row), (CONTROLS_WIDTH, height));
    let paper = [PAPER];
    let title = Word::new("CONTROLS", &paper, 1);
    title.write(brush.picture, (x + MARGIN, 2 * (row + 1)));
    let left = x + CONTROLS_WIDTH - MARGIN - length(version);
    brush
        .picture
        .write(left, row + 3, version, brush.look.faint());
    let face = PAPER.mix(brush.look.land, 0.12);
    for (i, (names, action)) in (0..).zip(keys) {
        let x = x + MARGIN + i / ROWS * (CONTROLS_WIDTH / 2 - 1);
        let row = row + TITLE_ROWS + 1 + 3 * (i % ROWS);
        let mut left = x;
        for name in names.split(' ') {
            let width = length(name) + 4;
            brush.plate((left, row), (width, 1), face);
            brush
                .picture
                .write_bold(left + 2, row, name, brush.look.ink);
            left += width + 1;
        }
        brush.picture.write(x + 15, row, action, PAPER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Screen;
    use crate::render::fancy::tests::draw_at_rest;

    #[test]
    fn the_best_result_stays_inside_however_good_it_is() {
        for size in [(80, 24), (100, 34)] {
            let left = (size.0 - RECORDS_WIDTH as usize) / 2;
            // What there is on the page, and what is around it.
            let draw = |score| {
                let record = ScoreRecord {
                    score,
                    lines: 1,
                    level: 1,
                    time: None,
                    date: String::new(),
                };
                let records = [record];
                let screen = Screen::Records(GameMode::Endless, &records);
                let frame = draw_at_rest(&screen, size);
                let cells = frame.rows().map(|row| {
                    let (before, others) = row.split_at(left);
                    let (page, after) = others.split_at(RECORDS_WIDTH as usize);
                    (page.to_vec(), [before, after].concat())
                });
                cells.unzip::<_, _, Vec<_>, Vec<_>>()
            };
            let (page, around) = draw(1);
            for score in [999_999, 1_000_000, u32::MAX] {
                let other = draw(score);
                assert!(other.0 != page && other.1 == around, "{score} in {size:?}");
            }
        }
    }
}
