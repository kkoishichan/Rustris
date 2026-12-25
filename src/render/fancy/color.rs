use crossterm::style::Color;

/// Red, green and blue.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgb(pub [u8; 3]);

impl Rgb {
    pub const WHITE: Self = Self([255; 3]);
    pub const BLACK: Self = Self([0; 3]);

    /// From the notation of the web, such as 0xff8000.
    pub const fn hex(code: u32) -> Self {
        Self([(code >> 16) as u8, (code >> 8) as u8, code as u8])
    }

    /// A colour on the way from this one (0) to another one (1).
    pub fn mix(self, other: Self, part: f32) -> Self {
        let mut mixed = [self.0];
        mix_rows(&mut mixed, &[other.0], part);
        Self(mixed[0])
    }

    /// With light of another colour on top of it.
    pub fn lit(self, light: Self) -> Self {
        let mut sum = [self.0];
        light_row(&mut sum, &[light.0]);
        Self(sum[0])
    }

    /// How bright it looks, from 0 to 1.
    pub fn light(self) -> f32 {
        let [r, g, b] = self.0.map(f32::from);
        (0.3 * r + 0.59 * g + 0.11 * b) / 255.0
    }

    /// How well it stands out from another colour: from 1 to 21, as WCAG measures it.
    #[cfg(test)]
    pub fn contrast(self, other: Self) -> f32 {
        let luminance = |Self(channels): Self| {
            let [r, g, b] = channels.map(|value| {
                let value = f32::from(value) / 255.0;
                if value <= 0.04 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(self), luminance(other));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

/// Mixes every colour of a row with the one at the same place in another row. For many pixels, this is
/// a lot faster than one after the other.
pub fn mix_rows(row: &mut [[u8; 3]], other: &[[u8; 3]], part: f32) {
    let part = part.clamp(0.0, 1.0);
    let channels = row.as_flattened_mut().iter_mut();
    for (from, to) in channels.zip(other.as_flattened()) {
        let (start, end) = (f32::from(*from), f32::from(*to));
        // `round` would be a call of a function on most computers, for every channel of every pixel.
        *from = (start + (end - start) * part + 0.5) as u8;
    }
}

/// Adds light to every colour of a row in the same way.
pub fn light_row(row: &mut [[u8; 3]], light: &[[u8; 3]]) {
    let channels = row.as_flattened_mut().iter_mut();
    for (channel, light) in channels.zip(light.as_flattened()) {
        let dark = u32::from(255 - *channel) * u32::from(255 - light);
        *channel = 255 - ((dark + 127) / 255) as u8;
    }
}

impl From<Rgb> for Color {
    fn from(Rgb([r, g, b]): Rgb) -> Self {
        Self::Rgb { r, g, b }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_can_be_mixed_and_compared() {
        let (dark, bright) = (Rgb::hex(0x102030), Rgb::hex(0x304050));
        assert_eq!(dark.mix(bright, 0.5), Rgb([0x20, 0x30, 0x40]));
        assert_eq!(
            [0.0, 1.0].map(|part| dark.mix(bright, part)),
            [dark, bright]
        );
        assert!(dark.light() < bright.light());
        assert_eq!(dark.lit(Rgb::BLACK), dark);
        assert_eq!(dark.lit(Rgb::WHITE), Rgb::WHITE);
        assert_eq!(dark.lit(bright), bright.lit(dark));
        assert!(dark.lit(bright).light() > bright.light());
        assert_eq!(Rgb::BLACK.contrast(Rgb::WHITE).round(), 21.0);
        assert_eq!(bright.contrast(bright), 1.0);
    }
}
