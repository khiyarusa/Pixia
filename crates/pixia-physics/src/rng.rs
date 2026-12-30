//! Deterministic PCG32 random number generator (docs/05).
//!
//! Same seed + stream ⇒ same sequence on native and wasm32. No OS entropy.

use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    pub const MULTIPLIER: u64 = 6364136223846793005;

    /// Creates a generator from a seed and a stream selector.
    /// Requires: none. Ensures: identical seeds produce identical sequences.
    pub fn new(seed: u64, stream: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: (stream << 1) | 1,
        };
        rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        rng.next_u32();
        rng
    }

    pub fn from_parts(state: u64, inc: u64) -> Self {
        Self { state, inc }
    }

    pub fn state(&self) -> u64 {
        self.state
    }

    pub fn inc(&self) -> u64 {
        self.inc
    }

    /// Standard PCG-XSH-RR 32-bit output.
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(Self::MULTIPLIER).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// Uniform integer in `0..bound` (bound must be > 0), deterministic rejection-free.
    pub fn next_bounded(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        ((u64::from(self.next_u32()) * u64::from(bound)) >> 32) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcg32_is_deterministic_and_seed_sensitive() {
        let mut a = Pcg32::new(42, 54);
        let mut b = Pcg32::new(42, 54);
        let mut c = Pcg32::new(43, 54);
        let first: Vec<u32> = (0..8).map(|_| a.next_u32()).collect();
        let second: Vec<u32> = (0..8).map(|_| b.next_u32()).collect();
        let third: Vec<u32> = (0..8).map(|_| c.next_u32()).collect();
        assert_eq!(first, second);
        assert_ne!(first, third);
        assert_eq!(first[0], 0xa15c_02b7);
        assert_eq!(first[1], 0x7b47_f409);
        assert_eq!(first[2], 0xba1d_3330);
        assert_eq!(first[3], 0x83d2_f293);
    }

    #[test]
    fn bounded_output_stays_in_range() {
        let mut rng = Pcg32::new(7, 9);
        for bound in [1_u32, 2, 7, 100, 1000] {
            for _ in 0..50 {
                assert!(rng.next_bounded(bound) < bound);
            }
        }
        assert_eq!(rng.next_bounded(0), 0);
    }
}
