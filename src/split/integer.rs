use crate::partition::Partition;

/// Golden weights `(1/phi, 1/phi^2)`, in that order, summing to `2^64`. The
/// one cumulative edge is the integer nearest `2^64 / phi`. A two-part preset;
/// equal or measured weights use the same boundary rounding.
///
/// ```
/// use morph::split::{GOLDEN, IntegerWeights, PLASTIC};
/// assert!(IntegerWeights::of(&GOLDEN).unwrap().ends(100).eq([62, 100]));
/// assert!(IntegerWeights::of(&PLASTIC).unwrap().ends(100).eq([43, 75, 100]));
/// ```
pub const GOLDEN: [u64; 2] = [0x9E37_79B9_7F4A_7C16, 0x61C8_8646_80B5_83EA];

/// Plastic weights `(t^3, t^4, t^5)` with `t = 1/rho`, in that order, summing
/// to `2^64`. Since `t^2 + t^3 = 1`, the cumulative edges are `t^3` and `t`;
/// each is stored as the integer nearest `2^64` times the edge. This preset
/// allows either adjacent pair to be grouped at its original outer boundaries.
pub const PLASTIC: [u64; 3] = [
    0x6E1E_F25A_3861_84E3,
    0x5320_B74E_CA44_ADAC,
    0x3EC0_5656_FD59_CD71,
];

/// Ordered integer weights with their exact positive sum, borrowed from the caller.
/// Unlike [`super::Weights`], this view never converts weights or cuts to binary64.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntegerWeights<'a> {
    parts: &'a [u64],
    total: u128,
}

impl<'a> IntegerWeights<'a> {
    /// Accept any nonempty slice with at least one nonzero weight.
    pub fn of(parts: &'a [u64]) -> Option<Self> {
        let total = parts.iter().map(|&w| u128::from(w)).sum();
        (total != 0).then_some(Self { parts, total })
    }

    /// Stream one exclusive end per weight. Round the exact cumulative share of
    /// `budget` to the nearest integer, with ties to even. Zero weights repeat
    /// the preceding end (initially zero); the final end is always `budget`.
    /// Each end depends only on its cumulative weight and the total, so summing
    /// adjacent weights keeps exactly the ends at the remaining boundaries.
    ///
    /// To check whether rounding is needed, sum the weights in `u128`.
    /// Every end is exact if and only if that sum divides each individual
    /// `u128::from(budget) * u128::from(weight)`. For the least such positive
    /// budget, see `docs/proofs/weights.md#integer-weights`.
    ///
    /// ```
    /// use morph::split::IntegerWeights;
    /// let weights = IntegerWeights::of(&[1, 1, 1]).unwrap();
    /// assert!(weights.ends(10).eq([3, 7, 10]));
    /// ```
    pub fn ends(self, budget: u64) -> impl ExactSizeIterator<Item = u64> + 'a {
        let total = self.total;
        let (mut whole, mut remainder) = (0u128, 0u128);
        self.parts.iter().map(move |&weight| {
            // Carry the exact scaled prefix, not its rounded end. Only a single
            // weight is multiplied by the budget, even if the prefix exceeds u64.
            let step = u128::from(weight) * u128::from(budget);
            whole += step / total;
            remainder += step % total;
            // A u64 slice on a <=64-bit target has fewer than 2^60 elements,
            // so even two remainders (each < total) fit in u128.
            if remainder >= total {
                remainder -= total;
                whole += 1;
            }
            let twice = 2 * remainder;
            // The rounded prefix lies in 0..=budget.
            (whole + u128::from(twice > total || (twice == total && whole % 2 == 1))) as u64
        })
    }

    /// Write the same ends as [`Self::ends`] into caller storage and borrow
    /// them as a partition. A length other than one slot per weight returns
    /// `None` without writing anything.
    pub fn partition<'buf>(self, budget: u64, buffer: &'buf mut [u64]) -> Option<Partition<'buf>> {
        super::partition(self.ends(budget), self.parts.len(), buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::{GOLDEN, IntegerWeights, PLASTIC};

    /// Each ideal edge `c` is the root in (0, 1) of an integer polynomial,
    /// lowest coefficient first, increasing on [0, 3/2] and negative on [-1/2, c).
    const GOLDEN_EDGE: [i8; 3] = [-1, 1, 1]; // c^2 + c = 1, c = 1/phi
    const PLASTIC_FIRST: [i8; 4] = [-1, 3, -2, 1]; // c = t^3
    const PLASTIC_SECOND: [i8; 4] = [-1, 0, 1, 1]; // c^3 + c^2 = 1, c = t
    const WHOLE: u128 = 1 << 64;

    /// Unsigned 256-bit integer, big-endian 64-bit limbs; exact or panics.
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    struct Wide([u64; 4]);

    impl Wide {
        fn of(value: u128) -> Self {
            Self([0, 0, (value >> 64) as u64, value as u64])
        }

        fn add(self, other: Self) -> Self {
            let mut limbs = [0; 4];
            let mut carry = 0u128;
            for i in (0..4).rev() {
                let sum = u128::from(self.0[i]) + u128::from(other.0[i]) + carry;
                limbs[i] = sum as u64;
                carry = sum >> 64;
            }
            assert_eq!(carry, 0);
            Self(limbs)
        }

        fn mul(self, other: Self) -> Self {
            let mut limbs = [0u64; 8];
            for i in (0..4).rev() {
                let mut carry = 0u128;
                for j in (0..4).rev() {
                    let at = i + j + 1;
                    let cell = u128::from(limbs[at])
                        + u128::from(self.0[i]) * u128::from(other.0[j])
                        + carry;
                    limbs[at] = cell as u64;
                    carry = cell >> 64;
                }
                limbs[i] = carry as u64;
            }
            assert!(limbs[..4].iter().all(|&limb| limb == 0));
            Self([limbs[4], limbs[5], limbs[6], limbs[7]])
        }
    }

    /// Whether `numerator / denominator` lies above `scale * c`: the sign of the
    /// sum of `a_k numerator^k (denominator scale)^(d - k)`.
    fn above(poly: &[i8], scale: u128, numerator: i128, denominator: u128) -> bool {
        let degree = poly.len() - 1;
        let (mut positive, mut negative) = (Wide::of(0), Wide::of(0));
        for (k, &a) in poly.iter().enumerate() {
            let mut term = Wide::of(u128::from(a.unsigned_abs()));
            for _ in 0..k {
                term = term.mul(Wide::of(numerator.unsigned_abs()));
            }
            for _ in k..degree {
                term = term.mul(Wide::of(denominator * scale));
            }
            if (a < 0) != (numerator < 0 && k % 2 == 1) {
                negative = negative.add(term);
            } else {
                positive = positive.add(term);
            }
        }
        positive > negative
    }

    /// Whether `end` is the integer nearest `scale * c`. An irrational
    /// `scale * c` has no half-integer tie.
    fn nearest(poly: &[i8], scale: u128, end: u128) -> bool {
        if scale == 0 {
            return end == 0;
        }
        let twice = 2 * end as i128;
        !above(poly, scale, twice - 1, 2) && above(poly, scale, twice + 1, 2)
    }

    fn edges<const N: usize>(weights: [u64; N]) -> [u128; N] {
        let mut sum = 0;
        weights.map(|w| {
            sum += u128::from(w);
            sum
        })
    }

    /// The golden end and both plastic interior ends at one budget, each with
    /// the polynomial of its ideal edge.
    fn interior_ends(budget: u64) -> [(&'static [i8], u128); 3] {
        let mut golden = IntegerWeights::of(&GOLDEN).unwrap().ends(budget);
        let mut plastic = IntegerWeights::of(&PLASTIC).unwrap().ends(budget);
        [
            (&GOLDEN_EDGE[..], golden.next().unwrap().into()),
            (&PLASTIC_FIRST[..], plastic.next().unwrap().into()),
            (&PLASTIC_SECOND[..], plastic.next().unwrap().into()),
        ]
    }

    // Search between twice the two rates. A mediant is the cheapest
    // fraction inside its interval, but only odd numerators mark half units.
    fn first_change(edge: u128, grid: u128, gap: fn(i128, i128) -> i128) -> u64 {
        let mut best = u64::MAX;
        // Only an even separator forks the search. Its neighbours have
        // odd numerators, so every subsequent mediant toward it is odd.
        for take_left in [true, false] {
            let (mut a, mut b, mut c, mut d) = (0, 1, 1, 0);
            while b + d < best {
                let (p, n) = (a + c, b + d);
                let ideal = gap(2 * i128::from(n), p);
                let stored = 2 * u128::from(n) * edge;
                let half = p as u128 * grid;
                if p % 2 == 1 {
                    let up = stored > half || (stored == half && p % 4 == 3);
                    if up != (ideal > 0) {
                        best = n;
                        break;
                    }
                    // An agreeing tie flips at the next odd multiple.
                    if stored == half {
                        best = best.min(3 * n);
                    }
                }
                let left = ideal < 0 || stored < half;
                let right = ideal > 0 || stored > half;
                if left && (!right || take_left) {
                    (c, d) = (p, n);
                } else {
                    (a, b) = (p, n);
                }
            }
        }
        best
    }

    #[test]
    fn first_rank_to_cross_each_preset_edge() {
        use crate::ring::{Golden, Plastic};

        // Signs of q*c − p for c = φ−1, ρ²−ρ, ρ²−1 respectively.
        let gaps: [fn(i128, i128) -> i128; 3] = [
            |q, p| Golden([-q - p, q]).signum(),
            |q, p| Plastic([-p, -q, q]).signum(),
            |q, p| Plastic([-q - p, 0, q]).signum(),
        ];
        let witnesses = [
            (&GOLDEN[..], 0, 22_768_774_562, 14_071_876_561),
            (&PLASTIC[..], 0, 17_830_580_589, 7_669_997_357),
            (&PLASTIC[..], 1, 4_717_252_593, 3_560_948_628),
        ];
        for (i, (parts, cut, n, rank)) in witnesses.into_iter().enumerate() {
            let edge: u128 = parts[..=cut].iter().copied().map(u128::from).sum();
            assert_eq!(first_change(edge, WHOLE, gaps[i]), n);
            let poly = interior_ends(n)[i].0;
            let k = interior_ends(n - 1)[i].1;
            assert!(nearest(poly, (n - 1).into(), k));

            let mut ends = [0; 3];
            let ends = &mut ends[..parts.len()];
            let weights = IntegerWeights::of(parts).unwrap();
            let installed = weights.partition(n, ends).unwrap();
            let owner = installed.locate(rank).unwrap().0;
            let (before, after) = if i == 0 {
                (cut, cut + 1)
            } else {
                (cut + 1, cut)
            };
            assert_eq!(owner, before);
            ends[cut] = rank + u64::from(after == cut);
            for (j, &end) in ends[..parts.len() - 1].iter().enumerate() {
                let poly = interior_ends(n)[i - cut + j].0;
                assert!(nearest(poly, n.into(), end.into()));
            }
            let ideal = crate::partition::Partition::from_ends(ends).unwrap();
            assert_eq!(ideal.locate(rank).unwrap().0, after);

            // On smaller dyadic grids exhaust all budgets through the
            // third multiple of the first possible tie, using the wide oracle.
            for bits in 1..=9 {
                let grid = 1_u64 << bits;
                let w = ((edge * u128::from(grid) + WHOLE / 2) / WHOLE) as u64;
                let weights = [w, grid - w];
                let split = IntegerWeights::of(&weights).unwrap();
                let brute = (1..=3 * grid / 2).find(|&budget| {
                    let end = split.ends(budget).next().unwrap();
                    !nearest(poly, budget.into(), end.into())
                });
                assert_eq!(brute, Some(first_change(w.into(), grid.into(), gaps[i])));
            }
        }
    }

    #[test]
    fn presets_round_each_ideal_cumulative_edge() {
        // The oracle itself: 8/phi = 4.94 and 100 t = 75.49.
        assert!(nearest(&GOLDEN_EDGE, 8, 5) && !nearest(&GOLDEN_EDGE, 8, 4));
        assert!(nearest(&PLASTIC_SECOND, 100, 75) && !nearest(&PLASTIC_SECOND, 100, 76));
        let [golden, golden_total] = edges(GOLDEN);
        let [first, second, plastic_total] = edges(PLASTIC);
        assert_eq!((golden_total, plastic_total), (WHOLE, WHOLE));
        // Stored minus ideal edge, bracketed in thousandths of a grid unit.
        for (poly, edge, low, high) in [
            (&GOLDEN_EDGE[..], golden, 48, 49),
            (&PLASTIC_FIRST[..], first, -172, -171),
            (&PLASTIC_SECOND[..], second, -263, -262),
        ] {
            let thousandths = 1000 * edge as i128;
            assert!(!above(poly, WHOLE, thousandths - high, 1000));
            assert!(above(poly, WHOLE, thousandths - low, 1000));
        }
    }

    #[test]
    fn presets_equal_and_custom_weights_share_one_entry_point() {
        let lists: [&[u64]; 4] = [&GOLDEN, &PLASTIC, &[1, 1, 1], &[5, 0, 3]];
        for budget in (0..=4096).chain([1 << 32, u64::MAX - 3, u64::MAX]) {
            for list in lists {
                let ends = IntegerWeights::of(list).unwrap().ends(budget);
                assert_eq!(ends.len(), list.len());
                let last = ends.fold(0, |previous, end| {
                    assert!(previous <= end);
                    end
                });
                assert_eq!(last, budget);
            }
        }
        // Small budgets leave whole cells empty.
        assert!(IntegerWeights::of(&GOLDEN).unwrap().ends(1).eq([1, 1]));
        assert!(IntegerWeights::of(&PLASTIC).unwrap().ends(1).eq([0, 1, 1]));
    }

    #[test]
    fn represented_ends_leave_ideal_ends_only_beside_a_half_unit() {
        for budget in 0..=4096u64 {
            for (poly, end) in interior_ends(budget) {
                assert!(nearest(poly, budget.into(), end), "budget {budget}");
            }
        }
        // Near u64::MAX a represented end can sit one unit from the ideal end.
        for budget in u64::MAX - 63..=u64::MAX {
            let scale = u128::from(budget);
            for (poly, end) in interior_ends(budget) {
                let off_by_one = nearest(poly, scale, end - 1) || nearest(poly, scale, end + 1);
                assert!(nearest(poly, scale, end) || off_by_one, "budget {budget}");
            }
        }
        let [(_, golden), ..] = interior_ends(u64::MAX - 3);
        assert_eq!(golden, 11_400_714_819_323_198_484);
        assert!(nearest(&GOLDEN_EDGE, (u64::MAX - 3).into(), golden - 1));
        let [.., (_, second)] = interior_ends(u64::MAX);
        assert_eq!(second, 13_925_035_116_211_876_494);
        assert!(nearest(&PLASTIC_SECOND, u64::MAX.into(), second + 1));

        // The ideal golden end is one lower. Bracket it with 1/φ = φ − 1.
        let twice = 2 * i128::from(u64::MAX - 3);
        let gap = |odd| crate::ring::Golden([-twice - odd, twice]);
        assert_eq!(gap(2 * golden as i128 - 3).signum(), 1);
        assert_eq!(gap(2 * golden as i128 - 1).signum(), -1);

        // Independently bracket the ideal second end using t = ρ² − 1.
        // Its lower half-unit boundary lies above the represented end.
        let twice = 2 * i128::from(u64::MAX);
        let gap = |odd| crate::ring::Plastic([-twice - odd, 0, twice]);
        let lower = gap(2 * second as i128 + 1);
        assert_eq!(lower.norm(), None);
        assert_eq!(lower.signum(), 1);
        assert_eq!(gap(2 * second as i128 + 3).signum(), -1);
    }
}
