//! The title, and a heap of pieces on both sides of the menu.

use super::canvas::Canvas;
use super::palette::{MUTED, RAINBOW, piece_color};
use super::title;
use crate::game::{KIND_COUNT, PIECE_STATES};
use crate::render::letters::{Font, quarters};
use crate::render::noise::{noise, pick};
use crate::render::pages::main_menu::Room;
use crate::render::pages::{first_or_last, scale_for};
use crate::render::surface::Surface;

/// How high the heap is at the edges, in blocks. In a wide window, there is one more for every so many
/// columns, and there can be one more here and there. In the middle, there is nothing.
const HEAP_HEIGHT: f32 = 5.0;
const HIGHER_EVERY: f32 = 24.0;
/// In even wider windows, there are more free columns between both sides.
const MOST_COLUMNS: usize = 64;
/// Neither side of a heap is wider than its whole width divided by this.
const SIDES: usize = 3;
/// If fewer columns are free on each side of the menu, a piece or two there would look like a mistake.
const LEAST_FREE: usize = 5;
/// How many heaps to try.
const HEAPS: u32 = 32;

/// The column of a block, and how many blocks are below it.
type Place = (usize, usize);
/// That, and the kind of piece that it belongs to.
type Block = (Place, usize);

/// The pieces beside the menu. Finding their places takes longer than everything else on the page.
#[derive(Default)]
pub struct Heap {
    /// How many columns of blocks there are, and how many of them are free on each side of the menu.
    columns: [usize; 2],
    blocks: Vec<Block>,
}

impl Heap {
    fn blocks_for(&mut self, columns: [usize; 2]) -> &[Block] {
        if self.columns != columns {
            let [whole, free] = columns;
            let count = if free < LEAST_FREE { 0 } else { SIDES * free };
            let count = count.min(whole).min(MOST_COLUMNS);
            let mut blocks = heap(count);
            for ((column, _), _) in &mut blocks {
                if *column >= count / 2 {
                    *column += whole - count;
                }
            }
            *self = Self { columns, blocks };
        }
        &self.blocks
    }
}

/// Draws what is around the menu.
pub fn draw_behind(canvas: &mut Canvas, heap: &mut Heap) {
    let size = canvas.size();
    let scale = scale_for(size);
    let room = Room::new(size);
    // It is at the end of the window, or there is only the line about the keys below it.
    let ground = size.1 / 2 - if room.has_keys() { 2 } else { 0 };
    let block = 2 * scale;
    let columns = [size.0 / block + 1, free_columns(&room, size.0) / block];
    for &((column, height), kind) in heap.blocks_for(columns.map(|count| count as usize)) {
        let row = ground - scale * (height as i32 + 1);
        let place = (block * column as i32, row);
        canvas.fill(place, (block, scale), piece_color(kind));
    }
    for x in 0..size.0 {
        canvas.put(x, ground, '▔', MUTED);
    }

    let (width, _) = title::size(scale);
    let is_large = width + 2 <= size.0;
    let width = if is_large { width } else { SMALL_TITLE };
    let left = (size.0 - width) / 2;
    let row = room.title / 2;
    if is_large {
        title::draw(canvas, (left, row), scale);
    } else {
        draw_small_title(canvas, (left, row));
    }
}

/// How many columns there are on each side of the menu in a window that has so many.
fn free_columns(room: &Room, width: i32) -> i32 {
    ((width - room.width_of_items()) / 2).max(0)
}

/// Columns of the title in small letters.
const SMALL_TITLE: i32 = 22;

fn draw_small_title(canvas: &mut Canvas, (x, row): (i32, i32)) {
    let mut left = 2 * x;
    for (letter, color) in "RUSTRIS".chars().zip(RAINBOW) {
        for (x, row, parts) in Font::Small.strokes((left, 2 * row), &letter.to_string()) {
            canvas.put(x, row, quarters(parts), color);
        }
        left += Font::Small.half_columns_of(letter) + Font::Small.gap();
    }
}

/// The place and the kind of every block. Of several heaps, this is the first one where no two pieces
/// of a colour touch, or else one where that hardly happens.
fn heap(columns: usize) -> Vec<Block> {
    let (mut best, mut lumps) = (Vec::new(), usize::MAX);
    for i in 0..HEAPS {
        if let Some(better) = pile_up(columns, 1000 * i, lumps) {
            (best, lumps) = better;
        }
    }
    best
}

/// Throws one piece after the other onto the heap. Which ones depends on the number of the first turn.
/// Also returns how many of them touch another one of their colour, but gives up as soon as that is no
/// better than what there is already.
fn pile_up(columns: usize, first_turn: u32, most: usize) -> Option<(Vec<Block>, usize)> {
    let edge = HEAP_HEIGHT + columns as f32 / HIGHER_EVERY;
    let limits = (0..columns).map(|column| {
        let from_middle = (2.0 * column as f32 / columns as f32 - 1.0).abs();
        let height = (edge * from_middle.powi(2) + noise(0, column)) as usize;
        // Nothing but a long flat piece would fit there.
        if height < 2 { 0 } else { height }
    });
    let limits: Vec<usize> = limits.collect();
    let mut tops = vec![0; columns];
    let (mut blocks, mut lumps) = (Vec::new(), 0);
    // What is at every place, with some room around all of them.
    let width = columns + 2;
    let index = |(column, height): Place| (height + 1) * width + column + 1;
    let highest = limits.iter().copied().max().unwrap_or(0);
    let mut kinds_at = vec![None; width * (highest + 2)];
    // Columns where nothing fits any more.
    let mut is_done = vec![false; columns];
    for turn in first_turn.. {
        if lumps >= most {
            return None;
        }
        // The next piece goes where the heap is lowest.
        let open = (0..columns).filter(|&column| !is_done[column] && tops[column] < limits[column]);
        let Some(top) = open.clone().map(|column| tops[column]).min() else {
            break;
        };
        let lowest: Vec<usize> = open.filter(|&column| tops[column] == top).collect();
        let lowest = lowest[pick(turn, columns + 1, lowest.len())];
        let fits = |(_, places): &(usize, [Place; 4])| {
            places.iter().all(|&(column, height)| {
                let is_closed = |top| height == top || places.contains(&(column, height - 1));
                (tops[column]..limits[column]).contains(&height) && is_closed(tops[column])
            })
        };
        // Together, they would look like one lump.
        let touches = |(kind, places): &(usize, [Place; 4])| {
            let around = places.iter().flat_map(|&place| {
                let i = index(place);
                [i - width, i - 1, i + 1, i + width]
            });
            around.into_iter().any(|i| kinds_at[i] == Some(*kind))
        };
        let place = (lowest, tops[lowest]);
        let start = pick(turn, columns, KIND_COUNT);
        let kinds = (start..start + KIND_COUNT).map(|kind| kind % KIND_COUNT);
        let states =
            kinds.flat_map(|kind| PIECE_STATES[kind].iter().map(move |cells| (kind, cells)));
        let ways = states.flat_map(|(kind, cells)| {
            let ways = places_on(cells, place, columns).into_iter();
            ways.map(move |places| (kind, places))
        });
        let way = first_or_last(ways.filter(fits), |way| !touches(way));
        let Some((kind, places)) = way else {
            is_done[lowest] = true;
            continue;
        };
        lumps += usize::from(touches(&(kind, places)));
        for (column, height) in places {
            tops[column] = tops[column].max(height + 1);
            kinds_at[index((column, height))] = Some(kind);
            blocks.push(((column, height), kind));
        }
    }
    Some((blocks, lumps))
}

/// The ways to put a piece so that one of its blocks is at this place.
fn places_on(cells: &[[i32; 2]; 4], (column, height): Place, columns: usize) -> Vec<[Place; 4]> {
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
    fn the_heap_consists_of_pieces_without_holes_between_them() {
        for columns in [17, 40, 63, 100, 150] {
            let mut heap = Heap::default();
            let blocks = heap.blocks_for([columns, columns / SIDES]);
            for &((column, height), _) in blocks {
                let is_block = |place| blocks.iter().any(|(other, _)| *other == place);
                assert!(height == 0 || is_block((column, height - 1)));
                assert!(height < 12);
            }
            // The menu is there.
            let is_free = |column: usize| blocks.iter().all(|((other, _), _)| *other != column);
            let middle = columns / 3..2 * columns / 3;
            assert!(middle.filter(|&column| is_free(column)).count() > columns / 6);
        }
    }

    #[test]
    fn the_heap_is_not_behind_the_menu() {
        for free in 0..=30 {
            for whole in 2 * free + 5..=2 * free + 30 {
                let mut heap = Heap::default();
                let blocks = heap.blocks_for([whole, free]);
                let is_beside = |column: usize| column < free || column >= whole - free;
                assert!(blocks.iter().all(|((column, _), _)| is_beside(*column)));
                assert_eq!(blocks.is_empty(), free < LEAST_FREE, "{free} of {whole}");
            }
        }
    }

    #[test]
    fn pieces_of_a_colour_do_not_touch() {
        for columns in 17..=MOST_COLUMNS {
            let blocks = heap(columns);
            let pieces: Vec<&[Block]> = blocks.chunks(4).collect();
            let touches = |(a, b): (&[Block], &[Block])| {
                let mut pairs = a.iter().flat_map(|a| b.iter().map(move |b| (a, b)));
                pairs.any(|((a, kind), (b, other))| {
                    kind == other && a.0.abs_diff(b.0) + a.1.abs_diff(b.1) == 1
                })
            };
            let pairs = (0..pieces.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
            let lumps = pairs
                .filter(|&(i, j)| touches((pieces[i], pieces[j])))
                .count();
            assert_eq!(lumps, 0, "in {columns} columns");
        }
    }
}
