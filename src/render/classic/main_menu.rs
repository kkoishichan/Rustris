//! The title above a heap of pieces.

use super::canvas::Canvas;
use super::palette::{MUTED, RAINBOW, piece_color};
use super::title;
use crate::game::{KIND_COUNT, PIECE_STATES};
use crate::render::letters::{Font, quarters};
use crate::render::noise::{noise, pick};
use crate::render::pages::main_menu::Room;
use crate::render::pages::{first_or_last, scale_for};
use crate::render::surface::Surface;

/// How high the heap is at the edges and in the middle, with up to one more block here and there.
const HEAP_HEIGHTS: [f32; 2] = [6.0, 0.0];
/// How many heaps to try.
const HEAPS: u32 = 32;

/// The column of a block, and how many blocks are below it.
type Place = (usize, usize);
/// That, and the kind of piece that it belongs to.
type Block = (Place, usize);

/// The pieces below the title. Finding their places takes longer than everything else on the page.
#[derive(Default)]
pub struct Heap {
    columns: usize,
    blocks: Vec<Block>,
}

impl Heap {
    fn blocks_for(&mut self, columns: usize) -> &[Block] {
        if self.columns != columns {
            *self = Self {
                columns,
                blocks: heap(columns),
            };
        }
        &self.blocks
    }
}

/// Draws what is above the names of the modes.
pub fn draw_behind(canvas: &mut Canvas, heap: &mut Heap) {
    let size = canvas.size();
    let scale = scale_for(size);
    let ground = Room::new(size).modes / 2 - 2 * scale;
    let block = 2 * scale;
    let columns = size.0.div_euclid(block) + 1;
    let blocks = heap.blocks_for(columns as usize);
    for &((column, height), kind) in blocks {
        let row = ground - scale * (height as i32 + 1);
        let place = (block * column as i32, row);
        canvas.fill(place, (block, scale), piece_color(kind));
    }
    for x in 0..size.0 {
        canvas.put(x, ground, '▔', MUTED);
    }

    let (width, height) = title::size(scale);
    let is_large = width + 2 <= size.0;
    let (width, height) = if is_large {
        (width, height)
    } else {
        SMALL_TITLE
    };
    let left = (size.0 - width) / 2;
    // In the middle between the upper edge of the window and the highest block below the title.
    let below = blocks.iter().filter(|((column, _), _)| {
        let x = block * *column as i32;
        (left - block..left + width).contains(&x)
    });
    let highest = below.map(|((_, height), _)| *height as i32 + 1).max();
    let row = (ground - scale * highest.unwrap_or(0) - height).max(0) / 2;
    if is_large {
        title::draw(canvas, (left, row), scale);
    } else {
        draw_small_title(canvas, (left, row));
    }
}

/// Columns and rows of the title in small letters.
const SMALL_TITLE: (i32, i32) = (22, 3);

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
    let limits = (0..columns).map(|column| {
        let from_middle = (2.0 * column as f32 / columns as f32 - 1.0).abs();
        let [edge, middle] = HEAP_HEIGHTS;
        let height = middle + (edge - middle) * from_middle.powi(2);
        let height = (height + noise(0, column)) as usize;
        // Nothing but a long flat piece would fit there.
        if height < 2 { 0 } else { height }
    });
    let limits: Vec<usize> = limits.collect();
    let mut tops = vec![0; columns];
    let (mut blocks, mut lumps) = (Vec::new(), 0);
    // Columns where nothing fits any more.
    let mut is_done = vec![false; columns];
    for turn in first_turn.. {
        if lumps >= most {
            return None;
        }
        // The next piece goes where the heap is lowest.
        let open = (0..columns).filter(|&column| !is_done[column] && tops[column] < limits[column]);
        let Some(lowest) = open.min_by_key(|&column| (tops[column], pick(turn, column, 100)))
        else {
            break;
        };
        let fits = |(_, places): &(usize, [Place; 4])| {
            places.iter().all(|&(column, height)| {
                let is_closed = |top| height == top || places.contains(&(column, height - 1));
                (tops[column]..limits[column]).contains(&height) && is_closed(tops[column])
            })
        };
        // Together, they would look like one lump.
        let touches = |(kind, places): &(usize, [Place; 4])| {
            let own = blocks.iter().filter(|(_, other)| other == kind);
            let mut places = own.flat_map(|(other, _)| places.iter().map(move |own| (own, other)));
            places.any(|(a, b): (&Place, &Place)| a.0.abs_diff(b.0) + a.1.abs_diff(b.1) == 1)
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
            let blocks = heap(columns);
            for &((column, height), _) in &blocks {
                let is_block = |place| blocks.iter().any(|(other, _)| *other == place);
                assert!(height == 0 || is_block((column, height - 1)));
                assert!(height < 7);
            }
            // The title is above a place that is free.
            let is_free = |column: usize| blocks.iter().all(|((other, _), _)| *other != column);
            let middle = columns / 3..2 * columns / 3;
            assert!(middle.filter(|&column| is_free(column)).count() > columns / 6);
        }
    }

    /// In even wider heaps, that may happen here and there.
    #[test]
    fn pieces_of_a_colour_do_not_touch() {
        for columns in 17..=72 {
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
