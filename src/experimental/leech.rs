//! Two fixed coordinate frames of the Leech lattice. The Golay frame tests
//! membership, lists the shortest vectors and reads their energies on a
//! [`Trio`] of octads; Wilson's three octonion blocks count shortest-vector
//! energy readings. Missing a channel is not the same as observing zero.

#[cfg(test)]
mod chords;
mod golay;
#[cfg(test)]
mod plane;
pub use golay::{Trio, contains_golay_coordinates, golay_words, shortest_golay_coordinates};

/// Count shortest vectors compatible with three named squared block norms.
/// `None` means unobserved. A count of zero means incompatible, not quiet.
/// Even a full energy triple forgets signs and directions. Counts, not priors.
///
/// Wilson's three shell families have one exceptional coordinate and two
/// equal energies. The multiplicities below are **per position** of that
/// coordinate, not per permutation of three distinct entries.
///
/// ```
/// use morph::experimental::leech::shortest_completions;
/// assert_eq!(shortest_completions([None, None, Some(0)]), 4_320);
/// assert_eq!(shortest_completions([Some(0), Some(0), None]), 240);
/// ```
pub fn shortest_completions(readings: [Option<u8>; 3]) -> u32 {
    let mut total = 0;
    for (single, repeated, count) in [(4, 0, 240), (0, 2, 240 * 16), (2, 1, 240 * 16 * 16)] {
        for pos in 0..3 {
            if readings.iter().enumerate().all(|(i, &read)| {
                read.is_none_or(|e| e == if i == pos { single } else { repeated })
            }) {
                total += count;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::shortest_completions as count;

    #[test]
    fn any_named_sensor_partitions_the_shortest_shell() {
        assert_eq!(count([None; 3]), 196_560);
        for axis in 0..3 {
            for (energy, size) in [
                (0, 4_320),
                (1, 122_880),
                (2, 69_120),
                (3, 0),
                (4, 240),
                (5, 0),
            ] {
                let mut reads = [None; 3];
                reads[axis] = Some(energy);
                assert_eq!(count(reads), size);
            }
        }
    }

    #[test]
    fn hiding_an_octonion_does_not_require_it_to_vanish() {
        assert_eq!(count([Some(0), Some(0), None]), 240);
        assert_eq!(count([Some(0); 3]), 0);
        assert_eq!(count([Some(0), Some(0), Some(4)]), 240);
        assert_eq!(count([Some(2), Some(2), None]), 3_840);
        assert_eq!(count([Some(2), Some(1), None]), 61_440);
        assert_eq!(count([Some(2), Some(1), Some(2)]), 0);
    }
}
