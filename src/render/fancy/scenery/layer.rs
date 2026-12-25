//! What is worked out for a whole window before it gets a colour.

use super::Place;

/// A number for every pixel, such as how strong light is there: 1 is as bright as it gets.
#[derive(Clone)]
pub struct Layer {
    width: i32,
    height: i32,
    numbers: Vec<f32>,
}

impl Layer {
    /// Everywhere 0, in a window with these columns and rows of pixels.
    pub fn new((width, height): (i32, i32)) -> Self {
        Self {
            width,
            height,
            numbers: vec![0.0; (width * height) as usize],
        }
    }

    fn place(&self, x: i32, y: i32) -> Option<usize> {
        let is_inside = (0..self.width).contains(&x) && (0..self.height).contains(&y);
        is_inside.then_some((y * self.width + x) as usize)
    }

    /// There is nothing beyond the edges.
    pub fn at(&self, x: i32, y: i32) -> f32 {
        self.place(x, y).map_or(0.0, |place| self.numbers[place])
    }

    pub fn add(&mut self, x: i32, y: i32, number: f32) {
        if let Some(place) = self.place(x, y) {
            self.numbers[place] += number;
        }
    }

    /// Raises everything around a rectangle that is less than `reach` pixels away: to 1 in there, and
    /// with a soft edge.
    pub fn raise(&mut self, ((left, top), (width, height)): Place, reach: i32) {
        for y in (top - reach).max(0)..(top + height + reach).min(self.height) {
            let down = (top - y).max(y - top - height + 1).max(0) as f32;
            for x in (left - reach).max(0)..(left + width + reach).min(self.width) {
                let away = (left - x).max(x - left - width + 1).max(0) as f32;
                let near = (1.0 - away.hypot(down) / reach as f32).max(0.0);
                let number = &mut self.numbers[(y * self.width + x) as usize];
                *number = number.max(near * near * (3.0 - 2.0 * near));
            }
        }
    }

    /// Adds a soft spot. It is so strong in its middle, and `size` is how far it reaches in both
    /// directions until about a third of that is left.
    pub fn glow(&mut self, [x, y]: [f32; 2], strength: f32, size: [f32; 2]) {
        // From there on, one cannot see it.
        const REACH: f32 = 2.2;
        let fall = |place: i32, middle: f32, size: f32| {
            let way = (place as f32 + 0.5 - middle) / size;
            (-way * way).exp()
        };
        let range = |middle: f32, size: f32, end: i32| {
            let reach = REACH * size + 1.0;
            ((middle - reach) as i32).max(0)..((middle + reach) as i32 + 1).min(end)
        };
        let columns = range(x, size[0], self.width);
        for row in range(y, size[1], self.height) {
            let strength = strength * fall(row, y, size[1]);
            for column in columns.clone() {
                self.add(column, row, strength * fall(column, x, size[0]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_fades_in_every_direction() {
        let mut light = Layer::new((20, 10));
        light.glow([5.5, 4.5], 0.5, [3.0, 1.5]);
        assert_eq!(light.at(5, 4), 0.5);
        assert!(light.at(5, 4) > light.at(6, 4) && light.at(6, 4) > light.at(8, 4));
        assert!(light.at(7, 4) > light.at(5, 6));
        assert_eq!(light.at(19, 9), 0.0);
        // It does not matter where the window ends.
        light.glow([19.5, 9.5], 0.5, [3.0, 1.5]);
        assert_eq!((light.at(19, 9), light.at(20, 9)), (0.5, 0.0));
    }

    #[test]
    fn a_rectangle_has_soft_edges() {
        let mut layer = Layer::new((20, 10));
        layer.raise(((8, 4), (4, 2)), 3);
        let row: Vec<f32> = (0..20).map(|x| layer.at(x, 4)).collect();
        assert_eq!(row[8..12], [1.0; 4]);
        assert!(0.0 < row[6] && row[6] < row[7] && row[7] < 1.0);
        assert_eq!((row[5], row[6]), (0.0, row[13]));
        // Two of them do not add up.
        layer.raise(((8, 4), (4, 2)), 3);
        assert_eq!((layer.at(8, 4), layer.at(6, 4)), (1.0, row[6]));
    }
}
