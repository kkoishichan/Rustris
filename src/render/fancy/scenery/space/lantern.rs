//! Lanterns of paper that float on the water.

use super::super::Place;
use super::super::layer::Layer;
use crate::render::noise::noise;

/// Those that would be lower than this are only a spark.
pub const SPARK: f32 = 1.6;

/// A lantern on the water.
pub struct Lantern {
    /// The middle of its foot.
    pub place: [f32; 2],
    pub height: f32,
    pub number: usize,
    /// How much of its light there is.
    pub part: f32,
    /// How much brighter it burns than usual.
    pub flare: f32,
}

impl Lantern {
    /// The columns and the rows where it begins and ends, together with its image in the water.
    fn edges(&self) -> [f32; 4] {
        let ([x, y], half) = (self.place, 0.42 * self.height);
        [x - half, x + half, y - self.height, y + 0.5 * self.height]
    }

    /// Where one would be in front of another, only the first of them burns. The others go out bit by
    /// bit on their way there. This is how much of its light remains beside those that have been there
    /// before.
    pub fn part_beside(&self, others: &[Self]) -> f32 {
        /// Pixels between two of them so that both burn.
        const GAP: f32 = 3.0;
        let [left, right, top, foot] = self.edges();
        let parts = others.iter().map(|other| {
            let [its_left, its_right, its_top, its_foot] = other.edges();
            let across = (left - its_right).max(its_left - right);
            let gap = across.max(top - its_foot).max(its_top - foot);
            1.0 - other.part * (1.0 - gap / GAP).clamp(0.0, 1.0)
        });
        parts.fold(1.0, f32::min)
    }

    /// How much of its light there is at the lower edge of the window. It is out as long as one sees
    /// less than half of it there: its tip alone would be a dash.
    pub fn part_above(&self, edge: i32) -> f32 {
        let below = (self.place[1] - edge as f32) / self.height;
        (6.0 - 10.0 * below).clamp(0.0, 1.0)
    }

    /// Whether some of it is behind something in this place.
    pub fn is_behind(&self, ((x, y), (width, height)): Place) -> bool {
        let [left, right, top, foot] = self.edges();
        let [columns, rows] = [(x, width), (y, height)]
            .map(|(start, length)| [start, start + length].map(|edge| edge as f32));
        right > columns[0] && left < columns[1] && foot > rows[0] && top < rows[1]
    }

    fn size(&self) -> (i32, i32) {
        let width = (0.84 * self.height - 0.35).round().max(1.0);
        (width as i32, self.height.round().max(1.0) as i32)
    }

    /// Its lower left corner. The row is the first one of its image in the water.
    fn corner(&self) -> (i32, i32) {
        let [x, y] = self.place;
        let left = x - self.size().0 as f32 / 2.0;
        (left.round() as i32, y.round() as i32)
    }

    /// Its pixels, and how bright they are.
    pub fn pixels(&self) -> impl Iterator<Item = (i32, i32, f32)> + '_ {
        let ((width, height), (left, foot)) = (self.size(), self.corner());
        let places = (0..height).flat_map(move |down| (0..width).map(move |right| (right, down)));
        places.map(move |(right, down)| {
            let strength = self.paper(right, down) * (1.0 + 0.5 * self.flare);
            (left + right, foot - height + down, strength)
        })
    }

    /// How bright its paper is, so many pixels away from its upper left corner. One can see two of its
    /// sides: the one with the flame behind it, and one that turns away.
    fn paper(&self, right: i32, down: i32) -> f32 {
        let (width, height) = self.size();
        match (height, down) {
            (..3, 0) => return 0.86,
            (..3, _) => return 0.74,
            (3, _) => return [0.76, 0.92, 0.72][down as usize],
            _ => {}
        }
        let across = 2.0 * (right as f32 + 0.5) / width as f32 - 1.0;
        let is_mirrored = noise(71, self.number) >= 0.5;
        let across = if is_mirrored { -across } else { across };
        let edge = 0.15 + 0.3 * noise(72, self.number);
        let shade = if across > edge && width > 2 {
            0.17
        } else {
            0.0
        };
        if down == 0 {
            return if height < 5 { 0.5 } else { 0.4 } - shade;
        }
        let way = [
            (across + 0.25) / 0.75,
            ((down as f32 + 0.5) / height as f32 - 0.62) / 0.4,
        ];
        0.6 + 0.38 * (-way[0] * way[0] - way[1] * way[1]).exp() - shade
    }

    /// Adds its light on the water, and its image, which small waves break.
    pub fn shine(&self, light: &mut Layer) {
        let ((width, height), (left, foot)) = (self.size(), self.corner());
        let part = self.part;
        let rows = (1.35 * self.height).round() as i32;
        for down in 0..rows {
            let place = down as usize + self.number;
            let fade = (1.0 - down as f32 / rows as f32).powf(1.3);
            let is_foot = down == 0 && height > 4;
            let is_wave = down > 2 && place % 3 == 0;
            let fade = fade * if is_foot { 0.5 } else { 1.0 } * if is_wave { 0.55 } else { 1.0 };
            let is_calm = height < 5 || (down as f32) < 0.45 * rows as f32;
            let swing = if is_calm { 0 } else { [0, 1, 0, -1][place % 4] };
            for right in 0..width {
                let paper = self.paper(right, height - 1 - down * height / rows);
                light.add(
                    left + right + swing,
                    foot + down,
                    0.66 * part * fade * paper,
                );
            }
        }
        let middle = [left as f32 + width as f32 / 2.0, foot as f32];
        let size = [1.8, 0.85].map(|part| part * height as f32);
        light.glow(middle, (0.14 + 0.5 * self.flare) * part, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those that count have their foot above the edge, so nothing changes for them.
    #[test]
    fn a_lantern_lights_up_on_its_way_into_the_window() {
        let part = |foot: f32| {
            let lantern = Lantern {
                place: [20.0, foot],
                height: 10.0,
                number: 0,
                part: 1.0,
                flare: 0.0,
            };
            lantern.part_above(100)
        };
        assert_eq!([120.0, 107.0, 105.0, 100.0].map(part), [0.0, 0.0, 1.0, 1.0]);
        assert!((0.4..0.6).contains(&part(105.5)));
    }
}
