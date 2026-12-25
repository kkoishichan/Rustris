//! The title above a heap of pieces, and below the ground what there is to choose.

use super::canvas::Canvas;
use super::layout::{Headline, PAGE_HEIGHT};
use super::palette::{ACCENT, ALERT, MUTED, TEXT, piece_color};
use super::panel::draw_item;
use super::{MIN_SIZE, letters};
use crate::game::{GameMode, KIND_COUNT, PIECE_STATES};
use crate::render::noise::{noise, pick};
use crate::render::panel::Line;
use crate::render::{MainMenu, Menu, text};
use crate::terminal::Frame;

/// More rows than this do not make it look any better.
const MAX_HEIGHT: usize = 34;
/// Rows from the ground to the keys, at least.
const MENU_HEIGHT: usize = 9;
/// How high the heap is at the edges and in the middle, with up to one more block here and there.
const HEAP_HEIGHTS: [f32; 2] = [6.0, 1.0];
/// The width of what is selected in the strip of modes, and the distance between the others.
const MODE_WIDTH: usize = 20;
const MODE_DISTANCE: usize = 18;

pub fn draw(frame: &mut Frame, about: &MainMenu, menu: Menu, keys: &str) {
    frame.min_size = MIN_SIZE;
    let mut window = Canvas::new(frame);
    let (width, height) = (window.width, window.height.clamp(PAGE_HEIGHT, MAX_HEIGHT));
    let top = window.height.saturating_sub(height) / 2;
    let mut canvas = window.part(top, 0, height, width);
    // Whatever is left is spread evenly.
    let spare = height - PAGE_HEIGHT;
    let ground = height - MENU_HEIGHT - spare / 3;

    let title_top = (ground - letters::HEIGHT - HEAP_HEIGHTS[0] as usize - 1) / 2;
    let mut title = canvas.part(title_top, 0, letters::HEIGHT, width);
    Headline::title().draw(&mut title, width / 2);
    draw_heap(&mut canvas.part(0, 0, ground, width));
    canvas.put(ground, 0, &"═".repeat(width), TEXT);

    let mut lines = menu.content.lines.iter().zip(0..);
    let mut row = ground + 2 + spare / 6;
    for (line, i) in lines.by_ref() {
        let Line::Items(labels) = line else { continue };
        let mut place = canvas.part(row, 0, 2, width);
        if i == 0 {
            draw_modes(&mut place, about.mode, menu.selected(i).is_some());
            draw_about(&mut canvas.part(row + 2, 0, 2, width), about);
            row += 4;
        } else {
            draw_items(&mut place, labels, menu.selected(i));
        }
    }
    canvas.put_centered(height - 2, about.alert, ALERT);
    canvas.put_centered(height - 1, keys, MUTED);
}

/// The selected mode in the middle, and beside it the others as far as there is room for them.
fn draw_modes(canvas: &mut Canvas, mode: GameMode, is_selected: bool) {
    let modes = GameMode::ALL;
    let current = modes.iter().position(|m| *m == mode).unwrap_or(0);
    let center = canvas.width / 2;
    let left = center.saturating_sub(MODE_WIDTH / 2);
    let mut place = canvas.part(0, left, 1, MODE_WIDTH);
    draw_item(&mut place, text::mode(mode), is_selected);
    if is_selected {
        canvas.put(0, left.saturating_sub(3), "←", ACCENT);
        canvas.put(0, left + MODE_WIDTH + 2, "→", ACCENT);
    }
    // None of them is there twice.
    for step in 1..=(modes.len() - 1) / 2 {
        let distance = MODE_WIDTH / 2 + 4 + MODE_DISTANCE * step - MODE_DISTANCE / 2;
        let half = MODE_DISTANCE / 2;
        if distance + half <= center {
            let before = modes[(current + modes.len() - step) % modes.len()];
            let after = modes[(current + step) % modes.len()];
            canvas.put_around(0, center - distance, text::mode(before), MUTED);
            canvas.put_around(0, center + distance, text::mode(after), MUTED);
        }
    }
}

fn draw_about(canvas: &mut Canvas, about: &MainMenu) {
    let line = format!("{}     {}", about.objective, about.best);
    if line.chars().count() <= canvas.width {
        canvas.put_centered(0, line.trim_end(), TEXT);
    } else {
        canvas.put_centered(0, about.objective, TEXT);
        canvas.put_centered(1, about.best, TEXT);
    }
}

/// Draws items next to each other.
fn draw_items(canvas: &mut Canvas, labels: &[String], selected: Option<usize>) {
    let widths = labels.iter().map(|label| label.chars().count());
    let text_width: usize = widths.clone().sum();
    // Space inside of the cursor, on both sides of the text.
    let margins = [3, 2, 1].into_iter();
    let fits = |margin: &usize| text_width + 2 * margin * labels.len() <= canvas.width;
    let margin = margins.clone().find(fits).unwrap_or(1);
    let width = text_width + 2 * margin * labels.len();
    let mut left = canvas.width.saturating_sub(width) / 2;
    for (i, (label, width)) in labels.iter().zip(widths).enumerate() {
        let width = width + 2 * margin;
        draw_item(
            &mut canvas.part(0, left, 1, width),
            label,
            selected == Some(i),
        );
        left += width;
    }
}

/// Fills the canvas from below with pieces, as if somebody had played there.
fn draw_heap(canvas: &mut Canvas) {
    let columns = canvas.width.div_ceil(2);
    for (column, row, kind) in heap(columns) {
        if let Some(row) = canvas.height.checked_sub(row + 1) {
            canvas.put(row, 2 * column, "██", piece_color(kind));
        }
    }
}

/// The column, the height above the ground and the kind of piece of every block.
fn heap(columns: usize) -> Vec<(usize, usize, usize)> {
    let limits: Vec<usize> = (0..columns)
        .map(|column| {
            let from_middle = (2.0 * column as f32 / columns as f32 - 1.0).abs();
            let [edge, middle] = HEAP_HEIGHTS;
            let height = middle + (edge - middle) * from_middle.powi(2);
            (height + noise(0, column)) as usize
        })
        .collect();
    let mut tops = vec![0; columns];
    let mut blocks = Vec::new();
    // Columns where nothing fits any more.
    let mut is_done = vec![false; columns];
    for turn in 0.. {
        // The next piece goes where the heap is lowest.
        let open = (0..columns).filter(|&column| !is_done[column] && tops[column] < limits[column]);
        let Some(lowest) = open.min_by_key(|&column| (tops[column], pick(turn, column, 100)))
        else {
            break;
        };
        let fits = |blocks: &[(usize, usize); 4]| {
            blocks.iter().all(|&(column, height)| {
                let is_closed = |top| height == top || blocks.contains(&(column, height - 1));
                (tops[column]..limits[column]).contains(&height) && is_closed(tops[column])
            })
        };
        let start = pick(turn, columns, KIND_COUNT);
        let kinds = (start..start + KIND_COUNT).map(|kind| kind % KIND_COUNT);
        let mut places = kinds.flat_map(|kind| {
            let states = PIECE_STATES[kind].iter();
            let place = |cells| places_on(cells, lowest, tops[lowest], columns);
            let places = states.flat_map(place).filter(fits);
            places.map(move |blocks| (kind, blocks)).collect::<Vec<_>>()
        });
        if let Some((kind, places)) = places.next() {
            for (column, height) in places {
                tops[column] = tops[column].max(height + 1);
                blocks.push((column, height, kind));
            }
        } else {
            is_done[lowest] = true;
        }
    }
    blocks
}

/// The ways to put a piece so that one of its blocks is at this place, as columns and heights.
fn places_on(
    cells: &[[i32; 2]; 4],
    column: usize,
    height: usize,
    columns: usize,
) -> Vec<[(usize, usize); 4]> {
    let place = |[down, right]: &[i32; 2]| {
        let blocks = cells.map(|[row, col]| {
            let column = usize::try_from(column as i32 + col - right).ok();
            let height = usize::try_from(height as i32 + down - row).ok();
            column.filter(|column| *column < columns).zip(height)
        });
        blocks
            .iter()
            .all(Option::is_some)
            .then(|| blocks.map(Option::unwrap_or_default))
    };
    cells.iter().filter_map(place).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heap_has_no_holes() {
        for columns in [17, 40, 100] {
            let blocks = heap(columns);
            for &(column, height, _) in &blocks {
                let is_block = |place| blocks.iter().any(|&(c, h, _)| (c, h) == place);
                assert!(height == 0 || is_block((column, height - 1)));
            }
            // Even in the middle, there is hardly a gap.
            assert!(blocks.len() > 2 * columns);
            assert!(blocks.iter().all(|(_, height, _)| *height < 7));
        }
    }
}
