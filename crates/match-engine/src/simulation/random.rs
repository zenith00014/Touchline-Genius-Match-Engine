/// Small, deterministic PRNG. A match stores its own instance so a seed
/// reproduces the same sequence independently of other matches.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    pub fn range_u32(&mut self, start: u32, end_exclusive: u32) -> u32 {
        assert!(start < end_exclusive, "random range must be non-empty");
        start + (self.next_u64() % u64::from(end_exclusive - start)) as u32
    }

    pub fn chance(&mut self, percent: u8) -> bool {
        if percent == 0 {
            return false;
        }
        if percent >= 100 {
            return true;
        }
        self.range_u32(0, 100) < u32::from(percent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_produces_same_sequence() {
        let mut left = SplitMix64::new(42);
        let mut right = SplitMix64::new(42);
        for _ in 0..100 {
            assert_eq!(left.next_u64(), right.next_u64());
        }
    }

    #[test]
    fn generated_ranges_are_bounded() {
        let mut random = SplitMix64::new(7);
        for _ in 0..100 {
            let value = random.range_u32(3, 9);
            assert!((3..9).contains(&value));
        }
    }
}
