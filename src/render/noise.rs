/// A number from 0 to 1 that looks random, but is always the same for the same place.
pub fn noise(seed: u32, place: usize) -> f32 {
    // The last steps of SplitMix64.
    let mut n = (u64::from(seed) << 32 | place as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    n = (n ^ (n >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    n ^= n >> 31;
    (n >> 40) as f32 / (1 << 24) as f32
}

/// The same between whole numbers, on a line without corners.
pub fn smooth(seed: u32, place: f32) -> f32 {
    let (from, part) = (place.floor(), place - place.floor());
    let [low, high] = [from, from + 1.0].map(|place| noise(seed, place as i64 as usize));
    low + (high - low) * ease(part)
}

/// The same on a plane.
pub fn cloud(seed: u32, [x, y]: [f32; 2]) -> f32 {
    let [left, top] = [x, y].map(f32::floor);
    let [right, down] = [x - left, y - top].map(ease);
    let at = |dx: i64, dy: i64| {
        // Every place has a number of its own, up to 4000 of them in every direction.
        let place = (left as i64 + dx + 4000) * 8000 + top as i64 + dy;
        noise(seed, place as usize)
    };
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * right;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * right;
    upper + (lower - upper) * down
}

/// Heights with sharp ridges between valleys, from 0 to about 1. On the slopes of each of them, there
/// are smaller ones, and so on, in so many steps.
pub fn ridges(seed: u32, [mut x, mut y]: [f32; 2], details: u32) -> f32 {
    let (mut sum, mut whole, mut part, mut weight) = (0.0, 0.0, 1.0, 1.0);
    for step in 0..details {
        let ridge = 1.0 - (2.0 * cloud(seed + step, [x, y]) - 1.0).abs();
        let ridge = ridge * ridge;
        sum += part * weight * ridge;
        whole += part;
        // Valleys stay smooth.
        weight = (1.6 * ridge).min(1.0);
        part *= 0.5;
        (x, y) = (2.03 * x + 7.1, 2.03 * y + 3.3);
    }
    sum / whole
}

/// One of the numbers below `count` in the same way.
pub fn pick(seed: u32, place: usize, count: usize) -> usize {
    (noise(seed, place) * count as f32) as usize
}

/// Makes a way from 0 to 1 begin and end slowly.
pub fn ease(part: f32) -> f32 {
    part * part * (3.0 - 2.0 * part)
}

/// From 0 to 1 on the way between two places, in the same way.
pub fn rise(from: f32, to: f32, place: f32) -> f32 {
    ease(((place - from) / (to - from)).clamp(0.0, 1.0))
}

/// How high a round hill is so far away from its top, as a part of its height. A third of it is left at
/// `reach`. Soft spots of light have the same shape.
pub fn hill(away: f32, reach: f32) -> f32 {
    (-(away / reach).powi(2)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_no_steps_between_whole_numbers() {
        for place in [-3, 0, 7] {
            let [left, there, right] =
                [-0.001, 0.0, 0.001].map(|way| smooth(1, place as f32 + way));
            assert_eq!(there, noise(1, place as usize));
            assert!((left - there).abs() < 0.001 && (right - there).abs() < 0.001);
        }
        assert_eq!(smooth(1, 7.5), (noise(1, 7) + noise(1, 8)) / 2.0);
        for [x, y] in [[-3.0, 2.0], [0.0, 0.0], [7.0, -5.0]] {
            let there = cloud(1, [x, y]);
            for way in [[-0.001, 0.0], [0.001, 0.0], [0.0, -0.001], [0.0, 0.001]] {
                let beside = cloud(1, [x + way[0], y + way[1]]);
                assert!((beside - there).abs() < 0.001);
            }
        }
    }

    #[test]
    fn noise_is_spread_evenly() {
        for seed in 0..5 {
            let mut counts = [0; 10];
            for place in 0..10_000 {
                counts[pick(seed, place, 10)] += 1;
            }
            assert!(counts.iter().all(|count| (900..1100).contains(count)));
        }
    }
}
