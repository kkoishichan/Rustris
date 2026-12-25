//! A pavilion on a rock above a bay. Somebody has left a light on.

use super::super::super::color::Rgb;
use super::super::View;
use super::super::layer::Layer;
use super::limestone::Tower;

/// How far it is to the left of the middle of its rock, and how far its floor is above the top of that.
/// Lengths are in pixels of a window of the usual height.
const PLACE: [f32; 2] = [0.2, 0.4];
/// Half the width of its room, how far its eaves are from its middle, and how high the roof, the walls
/// and the base are.
const SIZES: [f32; 5] = [1.0, 2.1, 1.9, 1.6, 1.5];
/// In a smaller window, nobody could tell what it is.
const SMALLEST: f32 = 1.2;
/// What one sees of the room: its lamp, and what is further and further away from that.
const ROOM: [Rgb; 3] = [Rgb::hex(0xffd890), Rgb::hex(0x9a6440), Rgb::hex(0x5a3a40)];

impl View {
    /// `tones` are the ones of rock, from the shade to the light. Behind words or a board, there is no
    /// pavilion: one would take its light for a part of them. `clear` tells how close they are.
    pub(super) fn pavilion(&mut self, rock: &Tower, tones: &[Rgb; 5], clear: &Layer) {
        let [half, eaves, roof, wall, base] = SIZES.map(|length| self.in_pixels(length));
        let x = self.width - self.in_pixels(rock.place + PLACE[0]);
        let floor = self.horizon - self.in_pixels(rock.height + PLACE[1]);
        let (top, tip) = (floor - wall, floor - wall - roof - 1);
        let corners = [(0, tip), (-eaves - 1, top), (eaves + 1, top), (0, floor)];
        let is_free = |&(right, y): &(i32, i32)| clear.at(x + right, y) < 0.6;
        if self.unit < SMALLEST || !corners.iter().all(is_free) {
            return;
        }
        // The light comes from the left.
        let [_, shade, dim, front, lit] = *tones;
        let mut bar = |right: i32, y: i32, wide: i32, high: i32, tone: Rgb| {
            self.picture.paint((x + right, y), (wide, high), tone);
        };
        bar(-half - 2, floor, half + 2, base, front);
        bar(0, floor, half + 3, base, dim);
        bar(-half - 1, top, 1, wall, front);
        bar(half + 1, top, 1, wall, shade);
        // The further away from its lamp, the darker it is in the room. That does not reach up to the
        // ceiling.
        for away in (0..=half).rev() {
            let tone = ROOM[(away as usize).min(2)];
            bar(-away, top, 2 * away + 1, wall, tone);
        }
        bar(0, top, 1, wall / 3, ROOM[1]);
        // The roof gets flatter on its way down, and the ends of its eaves are bent up.
        for row in 0..roof {
            let part = (row + 1) as f32 / roof as f32;
            let reach = (eaves as f32 * part.powf(1.6)).round() as i32;
            let y = top - roof + row;
            bar(-reach, y, reach, 1, lit);
            bar(0, y, reach + 1, 1, dim);
            bar(0, y, reach.min(1) + 1, 1, front);
        }
        bar(-eaves - 1, top - 2, 1, 1, lit);
        bar(eaves + 1, top - 2, 1, 1, dim);
        bar(0, tip, 1, 1, front);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{HEIGHT, HORIZON, Landscape, Place, Sun, horizon};
    use super::super::bay::PEDESTAL;
    use super::*;
    use crate::game::GameMode;

    /// How many pixels of the lamp one sees while there is something to read at these places.
    fn lamp(size: (i32, i32), words: &[Place]) -> usize {
        let hole = Sun {
            x: 40,
            y: 54,
            radius: 16,
        };
        let mut landscape = Landscape::new(GameMode::Endless, 1, hole, size);
        landscape.space.in_front = words.to_vec();
        let picture = landscape.at_rest(size).picture;
        let sky = picture.colors_in(((0, 0), (size.0, landscape.horizon)));
        sky.filter(|color| *color == ROOM[0]).count()
    }

    #[test]
    fn nobody_takes_the_lamp_for_a_part_of_a_word() {
        let size = (251, 126);
        assert!((1..6).contains(&lamp(size, &[])));
        // Words end to the left of it, such as the best result after a game.
        for (gap, is_there) in [(30, true), (9, true), (2, false), (-6, false)] {
            let unit = horizon(size.1) as f32 / (HORIZON * HEIGHT);
            let end = size.0 - ((PEDESTAL.place + PLACE[0]) * unit) as i32 - gap;
            let words = ((end - 40, 50), (40, 12));
            assert_eq!(
                lamp(size, &[words]) > 0,
                is_there,
                "{gap} pixels to the left"
            );
        }
        assert_eq!(lamp((160, 60), &[]), 0);
    }
}
