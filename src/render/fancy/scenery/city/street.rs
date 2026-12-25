//! Which houses stand where in both halves of the city.

use super::super::super::main_menu::place_of_title;
use super::super::{Sun, View};
use super::bridge::Bridge;
use super::houses::{BRICK, Block, Front, GLASS, House, SAND, STONE};
use super::roofs::{Mast, Roof};

/// On the left and on the right, from the edges of the window to the bridge.
const HOUSES: [[House; 5]; 2] = [
    [
        House::new(SAND, Front::Holes, &[(4, 21.0), (3, 27.0)], Roof::Clock),
        House::new(BRICK, Front::Holes, &[(3, 16.0)], Roof::Tank),
        House::new(GLASS, Front::Glass, &[(5, 25.0)], Roof::Mast(6.0)),
        House::new(
            STONE,
            Front::Piers,
            &[(3, 16.0), (1, 21.0)],
            Roof::Spire(3.0),
        ),
        House::new(BRICK, Front::Holes, &[(4, 11.0)], Roof::Tank),
    ],
    [
        House::new(GLASS, Front::Glass, &[(4, 26.0)], Roof::Slope),
        House::new(SAND, Front::Holes, &[(3, 14.5)], Roof::Dome),
        House::new(
            STONE,
            Front::Piers,
            &[(5, 19.0), (3, 30.0), (1, 34.0)],
            Roof::Spire(6.0),
        ),
        House::new(BRICK, Front::Holes, &[(3, 15.0)], Roof::Tank),
        House::new(STONE, Front::Holes, &[(3, 11.0)], Roof::Mast(5.0)),
    ],
];
/// Where there is not enough room for all of them, those with these numbers come first.
const RANKS: [[usize; 5]; 2] = [[0, 1, 2, 3, 4], [0, 2, 1, 3, 4]];

/// If there is not even enough for the first one beside a board, one of these is there instead. They
/// are high, so that as many lines as possible light a window.
const NARROW: [[House; 3]; 2] = [
    [
        House::new(SAND, Front::Holes, &[(3, 25.0)], Roof::Tank),
        House::new(SAND, Front::Holes, &[(2, 25.0)], Roof::Tank),
        House::new(SAND, Front::Holes, &[(1, 25.0)], Roof::Tank),
    ],
    [
        House::new(GLASS, Front::Glass, &[(3, 23.0)], Roof::Slope),
        House::new(GLASS, Front::Glass, &[(2, 23.0)], Roof::Slope),
        House::new(GLASS, Front::Glass, &[(1, 23.0)], Roof::Slope),
    ],
];
/// So many columns of the bright side of a house may be behind a board.
const HIDDEN: i32 = 2;

impl View {
    /// The houses on both sides of the bridge, and their masts.
    pub(super) fn halves(&mut self, bridge: &Bridge) -> ([Vec<Block>; 2], Vec<Mast>) {
        let mut masts = Vec::new();
        let halves = [0, 1].map(|half| {
            let mut blocks = Vec::new();
            // Counted from the edge of the window.
            let mut away = 0;
            for (start, house) in self.plan(bridge, half) {
                blocks.extend(self.warehouses(half, [away, start]));
                let wide = self.width_of(house);
                let middle = start + wide / 2;
                let middle = [middle, self.width - 1 - middle][half];
                let (parts, mast) = self.house(house, middle);
                blocks.extend(parts);
                masts.extend(mast);
                away = start + wide;
            }
            blocks.extend(self.warehouses(half, [away, self.end_of_half(bridge, half)]));
            blocks
        });
        (halves, masts)
    }

    /// How many columns there are between the edge of the window and the bridge.
    fn end_of_half(&self, bridge: &Bridge, half: usize) -> i32 {
        let [left, right] = bridge.banks();
        [left, self.width - right][half]
    }

    /// The houses that there is room for, and how far each of them is from the edge of the window.
    fn plan(&self, bridge: &Bridge, half: usize) -> Vec<(i32, &'static House)> {
        let end = self.end_of_half(bridge, half);
        let low = self.low_columns(bridge, half);
        let low = low.map(|away| away.clamp(0, end));
        if bridge.boards.is_some() && self.width_of(&HOUSES[half][0]) > low[0] {
            let mut towers = NARROW[half].iter();
            let tower = towers.find(|tower| self.width_of(tower) <= low[0]);
            return tower.map(|tower| (0, tower)).into_iter().collect();
        }
        // Only the main page has one, but the pages that it leads to should not have other houses.
        let has_title = bridge.boards.is_none();
        let mut ranks = RANKS[half].to_vec();
        let mut plan = Vec::new();
        for [start, end] in [[0, low[0]], [low[1], end]] {
            let mut row = Vec::new();
            ranks.retain(|number| {
                let at = row.partition_point(|other| other < number);
                row.insert(at, *number);
                let is_too_much = !self.fits(&self.in_a_row(half, &row, start), end, has_title);
                if is_too_much {
                    row.remove(at);
                }
                is_too_much
            });
            plan.extend(self.in_a_row(half, &row, start));
        }
        // The edge of the window may cut a little off the first one, but the title should not hide it.
        // It is there as long as the sun is up.
        let is_up = self.sun.y < self.horizon;
        let first = plan.first_mut().filter(|(start, _)| *start == 0);
        if let Some((start, house)) = first.filter(|_| has_title && is_up) {
            *start -= self.behind_title(house, self.width_of(house));
        }
        plan
    }

    /// Where the houses with these numbers are if they stand side by side from a column on.
    fn in_a_row(&self, half: usize, numbers: &[usize], start: i32) -> Vec<(i32, &'static House)> {
        let mut away = start;
        let mut row = Vec::new();
        for number in numbers {
            let house = &HOUSES[half][*number];
            row.push((away, house));
            away += self.width_of(house);
        }
        row
    }

    /// Whether all of them end before a column, and none is lost behind the title.
    fn fits(&self, row: &[(i32, &House)], end: i32, has_title: bool) -> bool {
        row.iter().all(|(away, house)| {
            let last = away + self.width_of(house);
            last <= end && !(has_title && 3 * self.behind_title(house, last) > self.width_of(house))
        })
    }

    /// How many columns of a house are behind the title of the main page if it ends so far from the
    /// edge of the window.
    fn behind_title(&self, house: &House, end: i32) -> i32 {
        let (start, below) = self.corner_of_title();
        if self.top_of(house) < below {
            (end - start).max(0)
        } else {
            0
        }
    }

    /// The first column of the title of the main page, and the row below it.
    pub(super) fn corner_of_title(&self) -> (i32, i32) {
        let ((start, top), (_, height)) = place_of_title((self.width, self.height));
        (start, top + height)
    }

    /// Nothing that is high stands in front of the sun, or behind a board, where it rises in the end.
    /// These are the first column there and the one after it, counted from the edge of the window.
    fn low_columns(&self, bridge: &Bridge, half: usize) -> [i32; 2] {
        let Sun { x, y, radius } = self.sun;
        let [start, end] = match &bridge.boards {
            Some(boards) => [boards[half].start, boards[half].end],
            // Its light needs room as well.
            None if y < self.horizon => [x - radius - 1, x + radius + self.in_pixels(9.0)],
            None => return [self.width; 2],
        };
        let [start, end] = [[start, end], [self.width - end, self.width - start]][half];
        let hidden = if bridge.boards.is_some() { HIDDEN } else { 0 };
        [start + hidden, end]
    }

    /// Low ones that fill a gap between two columns, counted from the edge of the window.
    fn warehouses(&mut self, half: usize, [start, end]: [i32; 2]) -> Vec<Block> {
        let whole = end - start;
        if whole < self.in_pixels(5.0) {
            return Vec::new();
        }
        let count = (whole as f32 / (11.0 * self.unit)).round().max(1.0) as i32;
        let edge = |i: i32| start + whole * i / count;
        let columns = (0..count).map(|i| [edge(i), edge(i + 1)]);
        let columns = columns.map(|[near, far]| {
            if half == 0 {
                [near, far]
            } else {
                [self.width - far, self.width - near]
            }
        });
        let columns: Vec<_> = columns.collect();
        columns
            .into_iter()
            .map(|columns| self.warehouse(columns))
            .collect()
    }
}
