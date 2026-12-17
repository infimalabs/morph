//! Positions for successive turns on one whole, from a counter alone.
//! Proof card `CORE.TURN` (`docs/proofs/turn.md`).
//!
//! Multiplication by an odd integer modulo 2^64 permutes all `u64` positions.
//! [`golden`] uses the nearest **odd** integer to `2^64 / phi`: a finite-grid
//! approximation to a golden rotation, not the irrational rotation itself.
//! Counting zero as the first point, every insertion before the full period
//! splits a widest circular gap. The golden widest/narrowest ratio is below
//! 2.6181 through exactly 24,157,817 points; it exceeds that threshold at
//! the next point. The slightly smaller threshold `phi^2` is exceeded at six.
//! Over all prefixes the maximum is 6,239,955,765 / 50,920,843, first reached
//! at 2,971,215,074 points. `examples/turn_gaps.rs` gives all three coordinates.
//!
//! For instance, the following prefix contains both zero and `u64::MAX`,
//! so its narrowest circular gap is one grid unit. The average gap already
//! exceeds 18 units, hence the widest gap is at least 19.
//!
//! ```
//! use morph::turn::golden;
//! let t = 1_018_231_460_777_725_123;
//! assert_eq!(golden(t), u64::MAX);
//! assert!((1_u128 << 64) > 18 * (u128::from(t) + 1));
//! ```
//!
//! [`rank`] scales a position onto whole units and
//! [`Partition::locate`](crate::partition::Partition::locate) names the
//! owner, so every turn goes to the party whose stretch of the whole holds
//! its position, and earlier turns never move. On the tested weight lists
//! each party stays within three turns of its exact share over 100,000 turns.
//!
//! Nothing is remembered, so the errors of successive share settings add: in
//! the tests one change of shares takes the drift past three turns. Where
//! shares change often, keep an account of what each party is owed instead.
//! A cut that moves in step with the positions defeats the evenness.
//!
//! [`cover`](crate::cover) lays `count` dots on a chart from these turns:
//! a golden turn or the plastic pair, then each dot's order. A golden turn
//! cannot reach three shares, since `1/phi^2 = 1 - 1/phi` makes a second
//! golden reading the first one reflected. The plastic pair without an
//! order share is not an even covering of a flat sheet: a fixed pair of
//! steps repeats short offsets, so its dots line up in rows
//! (`examples/turn_sheet.rs`).

/// `2^64 / phi`, rounded to the nearest odd integer.
/// See the ring table in `docs/proofs/turn.md` for the last denominator
/// shared with the irrational rotation; it is not a cutoff for a charted hole.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// `2^64 / rho` and `2^64 / rho^2` for the plastic ratio `rho`, each rounded
/// to the nearest odd integer.
/// The ring table in `docs/proofs/turn.md` gives the last shared denominators.
const PLASTIC: (u64, u64) = (0xC13F_A9A9_02A6_328F, 0x91E1_0DA5_C79E_7B1D);

/// Position of a turn under the golden rotation.
#[inline]
pub const fn golden(turn: u64) -> u64 {
    turn.wrapping_mul(GOLDEN)
}

/// Two positions for one turn: rotations by `1 / rho` and `1 / rho^2`. Read
/// against two partitions they spread turns jointly over the pairs of cells.
/// One golden position read twice does not, since its two readings move
/// together. No optimality is claimed; the tests bound the drift on one
/// fixture. Laid as dots on a flat sheet they line up in rows; with an order
/// share they fill a cube instead, see
/// [`cover::plastic`](crate::cover::plastic).
#[inline]
pub const fn plastic(turn: u64) -> (u64, u64) {
    (turn.wrapping_mul(PLASTIC.0), turn.wrapping_mul(PLASTIC.1))
}

/// Widest over narrowest gap between positions on the `2^64` circle,
/// including the gap across zero. Requires at least two strictly increasing
/// positions; returns `None` otherwise. Both gaps are selected exactly in
/// grid units, then converted to binary64 for division.
pub fn gap_ratio(sorted: &[u64]) -> Option<f64> {
    let (&first, &last) = (sorted.first()?, sorted.last()?);
    if first >= last {
        return None;
    }
    let around = first.wrapping_sub(last);
    let (mut lo, mut hi) = (around, around);
    for pair in sorted.windows(2) {
        let gap = pair[1].checked_sub(pair[0])?;
        if gap == 0 {
            return None;
        }
        lo = lo.min(gap);
        hi = hi.max(gap);
    }
    Some(hi as f64 / lo as f64)
}

/// The whole unit holding a position: `floor(position * total / 2^64)`.
/// Nondecreasing in the position and below a nonzero `total`; each unit
/// holds `floor(2^64 / total)` positions or one more. A zero total has no
/// units and gives zero.
#[inline]
pub const fn rank(position: u64, total: u64) -> u64 {
    ((position as u128 * total as u128) >> 64) as u64
}

/// A position as a share of the whole, on `[0, 1)`: its top 53 bits.
pub(crate) const fn share(position: u64) -> f64 {
    (position >> 11) as f64 / (1_u64 << 53) as f64
}

/// The order share of dot `dot` of `count`, the middle of its slot:
/// `(dot + 1/2) / count`. Keep valid slots below one even when the
/// midpoint rounds onto the upper edge. Leave out-of-range inputs alone.
pub(crate) const fn order(dot: u64, count: u64) -> f64 {
    let midpoint = (dot as f64 + 0.5) / count as f64;
    if midpoint == 1.0 && dot < count {
        1.0_f64.next_down()
    } else {
        midpoint
    }
}

#[cfg(test)]
mod tests {
    use super::{golden, plastic, rank};
    use crate::partition::Partition;
    use crate::split::Weights;
    use std::{vec, vec::Vec};

    const UNITS: u64 = 1 << 32;

    #[test]
    fn gap_ratio_reads_the_circle_including_the_wraparound_gap() {
        use super::gap_ratio;
        let quarter = 1_u64 << 62;
        assert_eq!(gap_ratio(&[0, quarter, 2 * quarter]), Some(2.0));
        assert_eq!(gap_ratio(&[quarter, 3 * quarter]), Some(1.0));
        assert_eq!(gap_ratio(&[0, u64::MAX]), Some(u64::MAX as f64));
        assert_eq!(gap_ratio(&[]), None);
        assert_eq!(gap_ratio(&[5]), None);
        assert_eq!(gap_ratio(&[1, 5, 5]), None);
        assert_eq!(gap_ratio(&[1, 4, 3]), None);
    }

    fn ends(weights: &[f64]) -> Vec<u64> {
        Weights::of(weights).unwrap().ends(UNITS).collect()
    }

    fn shares(weights: &[f64]) -> Vec<f64> {
        let total: f64 = weights.iter().sum();
        weights.iter().map(|weight| weight / total).collect()
    }

    fn owner(ends: &[u64], position: u64) -> usize {
        let partition = Partition::from_ends(ends).unwrap();
        partition.locate(rank(position, UNITS)).unwrap().0
    }

    #[test]
    fn each_step_is_a_bijection_of_the_counters() {
        for (step, inverse) in [
            (golden(1), 0xf1de_83e1_9937_733d),
            (plastic(1).0, 0xacb6_731f_6c88_ac6f),
            (plastic(1).1, 0xd3a8_d6fc_3de8_1f35),
        ] {
            assert_eq!(step.wrapping_mul(inverse), 1);
            // Project the public positions to the low eight bits. One pass
            // hits every slot exactly once and the same inverse decodes it.
            let mut seen = [false; 256];
            for turn in 0..256 {
                let p = turn * (step & 255) % 256;
                assert!(!seen[p as usize]);
                seen[p as usize] = true;
                assert_eq!(p.wrapping_mul(inverse) & 255, turn);
            }
        }
    }

    #[test]
    fn whole_unit_fibers_match_their_integer_boundaries() {
        // Lift the small grid to the high byte: the public high-word reader
        // then equals floor(p*N/256) with no discarded low bits in the input.
        for n in 1..=256_u64 {
            let mut counts = [0; 256];
            for p in 0..256 {
                counts[rank(p << 56, n) as usize] += 1;
            }
            for j in 0..n {
                let first = (j * 256).div_ceil(n);
                let next = ((j + 1) * 256).div_ceil(n);
                assert_eq!(counts[j as usize], next - first);
            }
        }
        let d = 1_u128 << 64;
        for n in [1_u64, 2, 3, 7, 257] {
            for j in 0..n {
                let first = (u128::from(j) * d).div_ceil(n.into());
                let next = (u128::from(j + 1) * d).div_ceil(n.into());
                assert_eq!(rank(first as u64, n), j);
                assert_eq!(rank((next - 1) as u64, n), j);
                assert!((d / u128::from(n)..=d.div_ceil(n.into())).contains(&(next - first)));
            }
        }
    }

    #[test]
    fn golden_positions_split_a_widest_gap_into_at_most_three_lengths() {
        let whole = 1u128 << 64;
        let gaps = |placed: &[u128]| -> Vec<u128> {
            let next = placed[1..].iter().chain([&whole]);
            placed
                .iter()
                .zip(next)
                .map(|(low, high)| high - low)
                .collect()
        };
        let mut placed = vec![0u128];
        for turn in 1..=2_000 {
            let position = u128::from(golden(turn));
            let at = placed.partition_point(|&earlier| earlier < position);
            let before = gaps(&placed);
            assert_eq!(before[at - 1], *before.iter().max().unwrap());

            placed.insert(at, position);
            let mut after = gaps(&placed);
            after.sort_unstable();
            after.dedup();
            assert!(after.len() <= 3);
            assert!((after[after.len() - 1] as f64) < 2.6181 * after[0] as f64);
        }
    }

    /// Worst distance, in turns, of any party from its accumulated exact
    /// share, over every prefix of the phases in order.
    fn worst_drift(phases: &[(&[f64], u64)]) -> f64 {
        let cells = phases[0].0.len();
        let (mut got, mut owed) = (vec![0.0; cells], vec![0.0; cells]);
        let (mut turn, mut worst) = (0u64, 0.0f64);
        for &(weights, turns) in phases {
            let (ends, shares) = (ends(weights), shares(weights));
            for _ in 0..turns {
                turn += 1;
                got[owner(&ends, golden(turn))] += 1.0;
                for cell in 0..cells {
                    owed[cell] += shares[cell];
                    worst = worst.max((got[cell] - owed[cell]).abs());
                }
            }
        }
        worst
    }

    #[test]
    fn golden_turns_stay_within_three_of_every_share() {
        let lists: [&[f64]; 5] = [
            &[1.0, 1.0],
            &[5.0, 1.0],
            &[3.0, 2.0, 1.0],
            &[8.0, 5.0, 3.0, 2.0, 1.0, 1.0],
            &[1.0; 16],
        ];
        for weights in lists {
            assert!(worst_drift(&[(weights, 100_000)]) < 3.0);
        }
        // After one change of shares the two settings' errors add.
        let changed = worst_drift(&[(&[1.0, 3.0], 50_000), (&[3.0, 1.0], 50_000)]);
        assert!(changed > 3.0 && changed < 5.0, "{changed}");
    }

    fn pair_drift(positions: impl Fn(u64) -> (u64, u64)) -> f64 {
        let (who, what) = ([3.0, 2.0, 1.0], [1.0; 4]);
        let (who_ends, what_ends) = (ends(&who), ends(&what));
        let (who_shares, what_shares) = (shares(&who), shares(&what));
        let mut got = [[0.0f64; 4]; 3];
        let mut worst = 0.0f64;
        for turn in 1..=20_000u64 {
            let (first, second) = positions(turn);
            got[owner(&who_ends, first)][owner(&what_ends, second)] += 1.0;
            for (row, who_share) in got.iter().zip(&who_shares) {
                for (count, what_share) in row.iter().zip(&what_shares) {
                    let exact = turn as f64 * who_share * what_share;
                    worst = worst.max((count - exact).abs());
                }
            }
        }
        worst
    }

    #[test]
    fn plastic_turns_spread_over_two_partitions_at_once() {
        let jointly = pair_drift(plastic);
        assert!(jointly < 8.0, "{jointly}");
        assert!(pair_drift(|turn| (golden(turn), golden(turn))) > 1_000.0);
    }

    #[test]
    fn a_cut_moving_in_step_with_the_positions_defeats_them() {
        let (quarter, half) = (1u64 << 62, 1u64 << 63);
        let (mut got, mut owed, mut worst) = (0.0f64, 0.0f64, 0.0f64);
        for turn in 1..=256 {
            let position = golden(turn);
            let low = position < half;
            got += f64::from(u8::from(position < if low { quarter } else { half }));
            owed += if low { 0.25 } else { 0.5 };
            worst = worst.max((got - owed).abs());
        }
        assert!(worst > 30.0, "{worst}");
    }

    #[test]
    fn rank_scales_positions_onto_whole_units() {
        assert_eq!(rank(0, 3), 0);
        assert_eq!(rank(u64::MAX, 3), 2);
        assert_eq!(rank(u64::MAX, u64::MAX), u64::MAX - 1);
        assert_eq!(rank(u64::MAX, 0), 0);
        // 2^64 = 3 * third + 1, so the first unit holds one position more.
        let third = 6_148_914_691_236_517_205u64;
        assert_eq!(rank(third, 3), 0);
        assert_eq!(rank(third + 1, 3), 1);
        assert_eq!(rank(2 * third, 3), 1);
        assert_eq!(rank(2 * third + 1, 3), 2);
    }

    /// Descends by mediants from 0/1 and 1/1 toward a word over 2^64 and
    /// the root of `sign`, which has the sign of an increasing polynomial at
    /// `a / b`. Returns the endpoint the last shared move left in place,
    /// which is the last convergent both share, and the first separating
    /// mediant, whose denominator is the last count with the same ring.
    fn shared_descent(word: u64, sign: fn(i128, i128) -> i128) -> (i128, i128, i128) {
        let (mut low, mut high) = (1_i128, 1_i128);
        let (mut low_num, mut high_num) = (0_i128, 1_i128);
        let mut kept = high;
        loop {
            let (a, b) = (low_num + high_num, low + high);
            let to_word = (a << 64) - b * i128::from(word);
            let to_root = sign(a, b);
            assert!(to_word != 0 && to_root != 0);
            if (to_word < 0) != (to_root < 0) {
                return (kept, a, b);
            }
            if to_word < 0 {
                (kept, low_num, low) = (high, a, b);
            } else {
                (kept, high_num, high) = (low, a, b);
            }
        }
    }

    /// Recompute the published table, including the crossing numerator.
    #[test]
    fn the_stated_ring_figures_follow_from_the_words() {
        let golden_root: fn(i128, i128) -> i128 = |a, b| a * a + a * b - b * b;
        let longitude_root: fn(i128, i128) -> i128 = |a, b| a * a * a + a * a * b - b * b * b;
        let height_root: fn(i128, i128) -> i128 = |a, b| a * a * a - b * (b - a) * (b - a);
        let mut rows = include_str!("turn/rings.csv").lines().skip(1);
        for (name, word, root) in [
            ("Golden", golden(1), golden_root),
            ("Plastic longitude", plastic(1).0, longitude_root),
            ("Plastic height", plastic(1).1, height_root),
        ] {
            let (shared, a, b) = shared_descent(word, root);
            assert_eq!(
                rows.next().unwrap(),
                std::format!("{name},{shared},{a}/{b}")
            );
        }
        assert_eq!(rows.next(), None);
    }
}
