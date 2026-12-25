//! The square of the server's spawn protection.

/// Whether a block column lies within `radius` blocks of the column of the spawn point.
pub fn covers(spawn: (f64, f64), radius: i32, block: (i32, i32)) -> bool {
    let off = |spawn: f64, block: i32| (f64::from(block) - spawn.floor()).abs();
    off(spawn.0, block.0).max(off(spawn.1, block.1)) <= f64::from(radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_radius_counts_as_a_square_around_the_spawn_column() {
        let spawn = (-0.5, 10.5);
        assert!(covers(spawn, 16, (-17, 26)), "the corner");
        assert!(covers(spawn, 16, (15, -6)));
        assert!(!covers(spawn, 16, (16, 10)));
        assert!(!covers(spawn, 16, (-1, 27)));
    }
}
