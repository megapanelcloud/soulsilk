//! Random numbers for chances and spawn delays. Nothing here has to be secret.

use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::atomic::{AtomicU64, Ordering};

/// A random number.
pub fn number() -> u32 {
    static DRAWS: AtomicU64 = AtomicU64::new(0);
    let draw = DRAWS.fetch_add(1, Ordering::Relaxed);
    let bits = RandomState::new().hash_one(draw);
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the low bits are as random"
    )]
    let number = bits as u32;
    number
}

/// A random number from 0 up to 1.
pub fn unit() -> f64 {
    f64::from(number()) / (f64::from(u32::MAX) + 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_spread_over_the_range() {
        let draws: Vec<f64> = (0..4000).map(|_| unit()).collect();
        assert!(draws.iter().all(|d| (0.0..1.0).contains(d)));
        let low = draws.iter().filter(|d| **d < 0.25).count();
        assert!((800..1200).contains(&low), "{low}");
    }
}
