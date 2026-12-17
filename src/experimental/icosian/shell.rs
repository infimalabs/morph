use super::Icosian;

// For n: u32 the initial budget is at most 4*(2^32-1), so each
// coordinate is smaller than 2^17 in magnitude, and u-v fits i32.
fn squares(left: i64, parity: i32, exact: bool) -> impl Iterator<Item = (i32, i64)> {
    let r = left.isqrt() as i32;
    let (start, step) = if exact {
        // Only the two signed square roots can spend the entire remainder.
        let fits = r & 1 == parity && i64::from(r).pow(2) == left;
        (if fits { -r } else { r + 1 }, (2 * r).max(1))
    } else {
        (-r + ((r ^ parity) & 1), 2)
    };
    (start..=r)
        .step_by(step as usize)
        .map(move |v| (v, left - i64::from(v).pow(2)))
}

fn component(left: i64, [a, b]: [i32; 2], last: bool) -> impl Iterator<Item = ([i32; 2], i64)> {
    squares(left, a ^ b, false)
        .flat_map(move |(u, rest)| squares(rest, b, last).map(move |(v, rest)| ([u - v, v], rest)))
}

impl Icosian {
    /// Exact E8 shell index (half the squared length); zero only at the origin.
    /// Four doubled `i32` coordinate pairs can exceed `u64` in this metric.
    pub fn shell_number(self) -> u128 {
        self.0
            .map(|[a, b]| {
                let [a, b] = [a, b].map(i128::from);
                ((a + b).pow(2) + b * b) as u128
            })
            .into_iter()
            .sum::<u128>()
            / 4
    }

    /// All points of E8 squared length `2*n` in the marked order, once each.
    /// Shell zero contains just the origin. The iterator needs no heap storage
    /// and does not visit earlier shells to reach this one.
    ///
    /// For doubled coefficients `[a,b]` the contribution to the shell number
    /// is `((a+b)² + b²)/4`: this is the trace of the first numerator in
    /// [`Self::port_energy_fifths`] divided by ten. The integer change of
    /// coordinates `(u,v) = (a+b,b)` is invertible. For each parity pattern
    /// admitted by [`Self::from_doubled`], list exactly the ways the eight
    /// squares can sum to `4*n`.
    ///
    /// Shell one is the 240 roots. To stream several positive shells in
    /// order, keep the index alongside the point; use `shell(0)` separately
    /// if the origin is wanted.
    ///
    /// ```
    /// use morph::experimental::icosian::Icosian;
    /// let points = (1..=3).flat_map(|n| Icosian::shell(n).map(move |p| (n, p)));
    /// assert_eq!(points.count(), 240 + 2160 + 6720);
    /// ```
    pub fn shell(n: u32) -> impl Iterator<Item = Self> {
        (0..256)
            .filter_map(|mask| {
                let parities =
                    core::array::from_fn(|j| [(mask >> (2 * j)) & 1, (mask >> (2 * j + 1)) & 1]);
                Self::from_doubled(parities)
            })
            .flat_map(move |pattern| {
                let [a, b, c, d] = pattern.doubled();
                component(4 * i64::from(n), a, false).flat_map(move |(x, rest)| {
                    component(rest, b, false).flat_map(move |(y, rest)| {
                        component(rest, c, false).flat_map(move |(z, rest)| {
                            component(rest, d, true).map(move |(w, _)| Self([x, y, z, w]))
                        })
                    })
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn root_orbits_split_into_left_and_right_turns() {
        let zero = Icosian([[0; 2]; 4]);
        assert_eq!(zero.tick(), Some(zero));
        assert_eq!(Icosian::LEFT.checked_mul(zero), Some(zero));
        assert_eq!(zero.checked_mul(Icosian::RIGHT), Some(zero));

        let mut unseen: BTreeSet<_> = Icosian::shell(1).collect();
        let mut cycles = 0;
        while let Some(start) = unseen.pop_first() {
            let mut orbit = [start; 30];
            for n in 1..orbit.len() {
                orbit[n] = orbit[n - 1].tick().unwrap();
                assert!(unseen.remove(&orbit[n]), "repeated or missing root at {n}");
            }
            assert_eq!(orbit[29].tick(), Some(start));
            // Strides 6 and 25 on 30 distinct roots have periods 5 and 6.
            for (n, &q) in orbit.iter().enumerate() {
                assert_eq!(Icosian::LEFT.checked_mul(q), Some(orbit[(n + 6) % 30]));
                assert_eq!(q.checked_mul(Icosian::RIGHT), Some(orbit[(n + 25) % 30]));
            }
            cycles += 1;
        }
        assert_eq!(cycles, 8);
    }

    #[test]
    fn shells_match_the_trace_metric_and_theta_counts() {
        assert!(Icosian::shell(0).eq([Icosian([[0; 2]; 4])]));
        assert_eq!(Icosian([[0; 2]; 4]).shell_number(), 0);
        let large = Icosian::from_doubled([[i32::MIN; 2]; 4]).unwrap();
        assert_eq!(large.shell_number(), 5_u128 << 62);
        for (n, count) in (1..).zip([240, 2160, 6720, 17520, 30240]) {
            let mut points = BTreeSet::new();
            for p in Icosian::shell(n) {
                assert_eq!(Icosian::from_doubled(p.doubled()), Some(p));
                assert_eq!(p.shell_number(), u128::from(n));
                assert_eq!(p.port_energy_fifths()[0].trace(), Some(10 * i128::from(n)));
                assert!(points.insert(p));
            }
            assert_eq!(points.len(), count);
        }
    }
}
