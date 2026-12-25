/// A number from 0 to 1 that looks random, but is always the same for the same place.
pub fn noise(seed: u32, place: usize) -> f32 {
    // The last steps of SplitMix64.
    let mut n = (u64::from(seed) << 32 | place as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    n = (n ^ (n >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    n ^= n >> 31;
    (n >> 40) as f32 / (1 << 24) as f32
}

/// One of the numbers below `count` in the same way.
pub fn pick(seed: u32, place: usize, count: usize) -> usize {
    (noise(seed, place) * count as f32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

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
