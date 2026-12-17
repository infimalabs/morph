use super::HIGH;

/// For each period, optimize over every binary pattern without enumerating 2^p masks.
/// A residue contributes its coefficient times the byte value, independently of the others.
/// Prefer the shorter period, then positive error on a tie.
pub(super) fn periodic(
    n: u64,
    k: u64,
    max_period: u32,
    pick: impl Fn(u64, u64) -> bool,
) -> (u32, u64, i128) {
    assert!((1..=64).contains(&max_period));
    let mut best: (u32, u64, i128) = (1, 0, 0);
    for p in 1..=max_period {
        let mut coefficients = [0_i128; 64];
        for i in 0..n {
            coefficients[(i % u64::from(p)) as usize] +=
                if pick(i, k) { i128::from(k) - 1 } else { -1 };
        }
        let mut ends = [(0, 0_i128); 2];
        for (r, &c) in coefficients[..p as usize].iter().enumerate() {
            if c != 0 {
                let (mask, error) = &mut ends[usize::from(c < 0)];
                *mask |= 1_u64 << r;
                *error += c * i128::from(HIGH);
            }
        }
        for (mask, error) in ends {
            if error.abs() > best.2.abs() {
                best = (p, mask, error);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_pick;

    #[test]
    fn optimizing_residues_matches_enumerating_the_streams_including_partial_blocks() {
        for n in [1, 5, 24, 39] {
            let mut most = 0;
            for p in 1..=8 {
                for mask in 0..1_u64 << p {
                    let value = |i| i128::from(((mask >> (i % p)) & 1_u64) * HIGH);
                    let estimated: i128 = (0..n)
                        .filter(|&i| block_pick(i, 4))
                        .map(|i| 4 * value(i))
                        .sum();
                    let actual: i128 = (0..n).map(value).sum();
                    most = most.max((estimated - actual).abs());
                }
            }
            assert_eq!(periodic(n, 4, 8, block_pick).2.abs(), most);
        }
    }
}
