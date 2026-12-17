//! The two rank-32 lattices from the extended quadratic-residue code at 31.
//! Coordinates are integer numerators: `x` denotes `x / √8` in Euclidean space.

// First sixteen cyclic shifts of the nonzero squares modulo 31, extended
// with a parity coordinate. Their span has dimension sixteen and contains
// all the remaining shifts (checked by `rank_minus_one`).
const BASIS: [u32; 16] = {
    let mut squares = 0_u32;
    let mut k = 1;
    while k < 31 {
        squares |= 1 << ((k * k) % 31);
        k += 1;
    }
    let mut rows = [0; 16];
    let mut i = 0;
    while i < 16 {
        rows[i] = squares | (1 << 31);
        squares = ((squares << 1) & 0x7fff_ffff) | (squares >> 30);
        i += 1;
    }
    rows
};

/// Each of the 65,536 extended residue words once. Bit 31 is the parity place.
/// Consecutive messages in Gray order differ by a single basis word.
pub fn words() -> impl Iterator<Item = u32> {
    let mut word = 0;
    core::iter::once(0).chain((1..65536_u32).map(move |i| {
        word ^= BASIS[i.trailing_zeros() as usize];
        word
    }))
}

/// Membership in the binary code: the code is its own orthogonal complement.
pub fn contains_word(word: u32) -> bool {
    BASIS
        .iter()
        .all(|row| (row & word).count_ones().is_multiple_of(2))
}

// When all entries share parity m, bit 1 of x is (x-m)/2 modulo two,
// including for negative x. No subtraction or negation can overflow.
fn parity_word(x: &[i32; 32], parity: i32) -> Option<u32> {
    let mut bits = 0;
    for (i, &v) in x.iter().enumerate() {
        if v & 1 != parity {
            return None;
        }
        bits |= (((v as u32) >> 1) & 1) << i;
    }
    Some(bits)
}

/// Is `x / √8` in the lattice with 64 roots? All entries must be even and
/// the parities of their halves must form a code word.
pub fn contains_with_roots(x: &[i32; 32]) -> bool {
    parity_word(x, 0).is_some_and(contains_word)
}

/// Is `x / √8` in the rootless neighbour? All entries share parity `m`,
/// the halves of `xᵢ − m` form a word modulo two, and `Σ xᵢ = 0 mod 8`.
pub fn contains_without_roots(x: &[i32; 32]) -> bool {
    parity_word(x, x[0] & 1).is_some_and(contains_word)
        && x.iter().map(|&v| i64::from(v)).sum::<i64>() % 8 == 0
}

/// Each shortest vector of the rootless lattice, as its integer numerator.
/// To have `Σ xᵢ² = 32`, an even vector has two fours or eight twos: a
/// mixed shape would need a weight-four word. An odd vector has 32 ones.
/// The sum condition requires even sign parity on the eight twos; on the
/// ones it follows from every code word having weight divisible by four.
pub fn shortest_without_roots() -> impl Iterator<Item = [i32; 32]> {
    let fours = (0..32).flat_map(|i| {
        (i + 1..32).flat_map(move |j| {
            (0..4).map(move |s| {
                let mut x = [0; 32];
                x[i] = if s & 1 == 0 { 4 } else { -4 };
                x[j] = if s & 2 == 0 { 4 } else { -4 };
                x
            })
        })
    });
    let twos = words().filter(|w| w.count_ones() == 8).flat_map(|w| {
        (0..128_u32).map(move |mask| {
            let mut signs = (mask << 1) | (mask.count_ones() & 1);
            let mut left = w;
            let mut x = [0; 32];
            while left != 0 {
                x[left.trailing_zeros() as usize] = if signs & 1 == 0 { 2 } else { -2 };
                left &= left - 1;
                signs >>= 1;
            }
            x
        })
    });
    let ones = words().map(|w| core::array::from_fn(|i| if w >> i & 1 == 0 { 1 } else { -1 }));
    fours.chain(twos).chain(ones)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn code_is_its_own_dual() {
        // Half the ambient dimension AND self-orthogonal. Checking only
        // the weight enumerator would not detect repeated basis vectors.
        let all: HashSet<_> = words().collect();
        assert_eq!(all.len(), 1 << 16);
        assert!(BASIS.iter().copied().all(contains_word));
    }

    #[test]
    fn membership_includes_full_range_coordinates() {
        for value in [i32::MIN, i32::MIN + 1, i32::MAX - 1, i32::MAX] {
            let mut x = [value; 32];
            assert_eq!(contains_with_roots(&x), value % 2 == 0);
            assert!(contains_without_roots(&x));
            x[31] ^= 4;
            assert!(!contains_without_roots(&x));
            x[31] ^= 1;
            assert!(!contains_with_roots(&x) && !contains_without_roots(&x));
        }
    }

    #[test]
    fn shortest_shell_has_three_distinct_families() {
        let mut seen = HashSet::new();
        let mut sizes = [0; 3];
        for x in shortest_without_roots() {
            assert!(contains_without_roots(&x));
            assert_eq!(x.iter().map(|v| v * v).sum::<i32>(), 32);
            // For each shape, support and negative signs name the vector.
            let mask = |pred: fn(i32) -> bool| {
                x.iter()
                    .enumerate()
                    .fold(0u32, |m, (i, &v)| m | (u32::from(pred(v)) << i))
            };
            let support = mask(|v| v != 0);
            sizes[match support.count_ones() {
                2 => 0,
                8 => 1,
                32 => 2,
                _ => unreachable!(),
            }] += 1;
            assert!(seen.insert((support, mask(|v| v < 0))));
        }
        assert_eq!(sizes, [1984, 79360, 65536]);
        assert_eq!(seen.len(), 146880);
    }
}
