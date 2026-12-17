//! The finite real branches of Laguerre's tick for a monic law.
//!
//! For a law `f` of degree `n` the ticks are `x − n f/(f′ ± √D)` with radicand
//! `D = (n − 1)² f′² − n(n − 1) f f″`. It is minus the Hessian determinant
//! of the homogenized law. Every Möbius map carries its defined projective
//! landings to the transformed pair; a zero homogeneous vector has no landing.
//! On positive inputs [`MonicLaw::reversed`] keeps each label when the
//! constant term is negative and exchanges the two when it is positive: where
//! the paired ticks are finite and nonzero, their landings are reciprocals in
//! exact arithmetic. Newton's tick has no such mirror. See
//! [`UnifiedLaw::laguerre`](crate::experimental::unified::UnifiedLaw::laguerre).
//!
//! ```
//! use morph::experimental::laguerre::MonicLaw;
//!
//! // Plastic's quintic x⁵ − x⁴ − 1 and its reversal x⁵ + x − 1.
//! let quintic = MonicLaw::new(&[-1.0, 0.0, 0.0, 0.0, -1.0]).unwrap();
//! let reversal = quintic.reversed().unwrap();
//! assert_eq!(reversal.lower(), [-1.0, 1.0, 0.0, 0.0, 0.0]);
//! let (next, mirror) = (quintic.tick(1.5).unwrap(), reversal.tick(1.0 / 1.5).unwrap());
//! assert!((next * mirror - 1.0).abs() < 1e-15);
//! ```

use std::vec::Vec;

/// A monic real law `xⁿ + cₙ₋₁xⁿ⁻¹ + … + c₁x + c₀` of degree `n ≥ 2`.
#[derive(Clone, Debug, PartialEq)]
pub struct MonicLaw {
    lower: Vec<f64>,
}

fn jet_radicand(n: f64, [value, slope, curvature]: [f64; 3]) -> f64 {
    (n - 1.0) * ((n - 1.0) * slope * slope - n * value * curvature)
}

impl MonicLaw {
    /// The law with lower coefficients `[c₀, c₁, …, cₙ₋₁]`, or `None` unless
    /// there are at least two and every one is finite.
    pub fn new(lower: &[f64]) -> Option<Self> {
        (lower.len() >= 2 && lower.iter().all(|c| c.is_finite())).then(|| Self {
            lower: lower.to_vec(),
        })
    }

    /// The coefficients below the leading one, lowest power first.
    pub fn lower(&self) -> &[f64] {
        &self.lower
    }

    /// The degree `n`.
    pub fn degree(&self) -> usize {
        self.lower.len()
    }

    /// The monic reversal `xⁿ f(1/x)/c₀`, or `None` unless `c₀ ≠ 0` and every
    /// coefficient of the result is finite. For `c₀ = −1` it is `−xⁿ f(1/x)`.
    pub fn reversed(&self) -> Option<Self> {
        let (&constant, rest) = self.lower.split_first()?;
        if constant == 0.0 {
            return None;
        }
        let lower: Vec<f64> = core::iter::once(1.0)
            .chain(rest.iter().rev().copied())
            .map(|c| c / constant)
            .collect();
        Self::new(&lower)
    }

    /// `[f(x), f′(x), f″(x)]` by Horner's rule.
    pub fn at(&self, x: f64) -> [f64; 3] {
        let (mut value, mut slope, mut half_curvature) = (1.0, 0.0, 0.0);
        for &c in self.lower.iter().rev() {
            half_curvature = half_curvature * x + slope;
            slope = slope * x + value;
            value = value * x + c;
        }
        [value, slope, 2.0 * half_curvature]
    }

    /// The radicand `(n − 1)² f′² − n(n − 1) f f″`, minus the Hessian of the
    /// binary form `yⁿ f(x/y)` at `(x, 1)`. It vanishes to second order at a
    /// double root and equals `(n − 1)² f′²` at a simple one.
    pub fn radicand(&self, x: f64) -> f64 {
        jet_radicand(self.degree() as f64, self.at(x))
    }

    /// One Laguerre tick `x − n f/(f′ + √D)`. Returns `None` for a nonfinite
    /// input, a negative or nonfinite radicand, a zero or nonfinite denominator,
    /// or a nonfinite result. The unscaled `f64` radicand can overflow even
    /// when the mathematical step is finite; that is not a fixed point.
    ///
    /// On positive inputs, reversal preserves this fixed `+` label when
    /// `c₀ < 0` and exchanges labels when `c₀ > 0`. Exchanging labels need
    /// not change a value where the two branches coincide.
    pub fn tick(&self, x: f64) -> Option<f64> {
        self.branch(x, 1.0)
    }

    /// The minus branch `x − n f/(f′ − √D)`, with the refusals of
    /// [`Self::tick`]. The two branches split the simple rests by slope:
    /// where `f′ > 0` the plus branch converges cubically and the rest repels
    /// the minus one, and where `f′ < 0` they trade places. In degree two the
    /// repelled branch's denominator vanishes at the rest instead.
    ///
    /// On positive inputs with `c₀ > 0`, reversal exchanges this label with
    /// the plus one: `reversed().tick_minus(1/x) = 1/tick(x)` wherever both
    /// land finite and nonzero.
    pub fn tick_minus(&self, x: f64) -> Option<f64> {
        self.branch(x, -1.0)
    }

    /// The tick whose square-root term carries `sign`.
    fn branch(&self, x: f64, sign: f64) -> Option<f64> {
        if !x.is_finite() {
            return None;
        }
        let jet = self.at(x);
        let n = self.degree() as f64;
        let radicand = jet_radicand(n, jet);
        if !radicand.is_finite() || radicand < 0.0 {
            return None;
        }
        let [value, slope, _] = jet;
        let denominator = slope + sign * radicand.sqrt();
        if !denominator.is_finite() || denominator == 0.0 {
            return None;
        }
        Some(x - n * value / denominator).filter(|next| next.is_finite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::unified::UnifiedLaw;

    /// A deterministic stream in [−3, 3).
    fn stream(seed: u64) -> impl FnMut() -> f64 {
        let mut state = seed;
        move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1_u64 << 53) as f64 * 6.0 - 3.0
        }
    }

    #[test]
    fn a_refusal_keeps_the_last_state_inside_the_hessian_cap() {
        use crate::experimental::pump::{Hold, hold, hold_with};

        let plastic = MonicLaw::new(&[-1.0, -1.0, 0.0]).unwrap();
        assert_eq!(
            hold_with(-1.0, 50, |x| plastic.tick(x)),
            Hold::Refused {
                state: -1.0,
                ticks: 0
            }
        );
        let Hold::Rested { state, .. } = hold(-1.0, 1.0, 50) else {
            panic!("Newton should reach the positive plastic root");
        };
        assert!(state > 1.0 && plastic.at(state)[0].abs() < 1e-12);

        let law = MonicLaw::new(&[-1.0, -1.75, 0.0]).unwrap();
        let step = |x| law.tick(x);
        let Hold::NotSettled { state, ticks: 1 } = hold_with(-1.5, 1, step) else {
            panic!("one tick lands inside the cap without testing the next tick");
        };
        assert!((state + 0.785_248_28).abs() < 1e-8);
        assert!(law.radicand(-1.5) > 0.0 && law.radicand(state) < 0.0);
        assert_eq!(hold_with(-1.5, 50, step), Hold::Refused { state, ticks: 1 });
    }

    #[test]
    fn terminal_state_slices_separate_root_sheets_from_immediate_and_later_refusals() {
        use crate::experimental::pump::{Hold, hold_with};

        // Cell centres in the three displayed windows, using their rounded
        // bounds. Print the census, not a pixel-identical rendering claim.
        for (left, right, bottom, top) in [
            (-1.8383, 2.6982, 0.1098, 3.8902),
            (-1.2632, 2.1231, 0.5891, 3.4109),
            (-0.9535, 1.8133, 0.8472, 3.1528),
        ] {
            let mut counts = [0; 4]; // positive root, lower root, immediate, later
            let centre = |lo: f64, hi: f64, i: u32| lo + (hi - lo) * (f64::from(i) + 0.5) / 256.0;
            for j in 0..256 {
                let q = centre(bottom, top, j);
                let law = MonicLaw::new(&[-1.0, -q, 0.0]).unwrap();
                for i in 0..256 {
                    let start = centre(left, right, i);
                    match hold_with(start, 50, |x| law.tick(x)) {
                        Hold::Rested { state, .. } => {
                            let [residual, slope, _] = law.at(state);
                            assert!(residual.abs() < 1e-11 && slope > 0.0);
                            counts[usize::from(state < 0.0)] += 1;
                        }
                        Hold::Refused { state, ticks } => {
                            let disc = 81.0 - 12.0 * q.powi(3);
                            assert!(disc > 0.0);
                            let offset = 6.0 * q * state + 9.0;
                            assert!(offset * offset < disc && law.radicand(state) < 0.0);
                            assert_eq!(ticks == 0, start == state);
                            counts[2 + usize::from(ticks != 0)] += 1;
                        }
                        Hold::NotSettled { .. } => panic!("budget exhausted at {q}, {start}"),
                    }
                }
            }
            assert!(counts.iter().all(|&n| n > 0));
            std::println!("q in [{bottom}, {top}]: {counts:?}");
        }
    }

    #[test]
    fn the_cubic_case_is_the_unified_laguerre_tick() {
        for a in -6..=6 {
            for b in -6..=6 {
                // At the cusp the law is (x − 1)³ and the radicand vanishes
                // identically, so both evaluations are rounding noise.
                if (a, b) == (-3, 3) {
                    continue;
                }
                let (a, b) = (f64::from(a), f64::from(b));
                let unified = UnifiedLaw::new(a, b).unwrap();
                let law = MonicLaw::new(&[-1.0, b, a]).unwrap();
                for x in [0.1, 0.5, 1.0, 1.7, 4.0] {
                    match (law.tick(x), unified.laguerre(x)) {
                        (Some(general), Some(cubic)) => {
                            assert!(
                                (general - cubic).abs() <= 1e-12 * general.abs().max(1.0),
                                "{a}, {b}"
                            )
                        }
                        (None, None) => {}
                        other => panic!("{a}, {b}, {x}: {other:?}"),
                    }
                }
            }
        }
    }

    #[test]
    fn the_reversed_law_mirrors_both_ticks_in_degrees_three_to_seven() {
        type Tick = fn(&MonicLaw, f64) -> Option<f64>;
        let (plus, minus): (Tick, Tick) = (MonicLaw::tick, MonicLaw::tick_minus);
        let mut next = stream(7);
        // A negative constant keeps each label; a positive one exchanges them.
        let pairs = [
            (-1.0, plus, plus),
            (-1.0, minus, minus),
            (1.0, plus, minus),
            (1.0, minus, plus),
        ];
        let mut both = [0; 4];
        for degree in 3..=7 {
            for _ in 0..200 {
                let mut lower: Vec<f64> = (0..degree).map(|_| next()).collect();
                for (count, &(constant, forward, mirrored)) in both.iter_mut().zip(&pairs) {
                    lower[0] = constant;
                    let law = MonicLaw::new(&lower).unwrap();
                    let reversal = law.reversed().unwrap();
                    for x in [0.05, 0.4, 1.0, 1.3, 2.5, 9.0] {
                        match (forward(&law, x), mirrored(&reversal, 1.0 / x)) {
                            (Some(a), Some(b)) => {
                                assert!((a * b - 1.0).abs() < 1e-9, "{lower:?} {x}");
                                *count += 1;
                            }
                            (None, None) => {}
                            other => panic!("{lower:?} {x}: {other:?}"),
                        }
                    }
                }
            }
        }
        assert!(both.iter().all(|&count| count > 3000), "{both:?}");
        // Plastic's quintic x⁵ − x⁴ − 1 against x⁵ + x − 1.
        let quintic = MonicLaw::new(&[-1.0, 0.0, 0.0, 0.0, -1.0]).unwrap();
        let reversal = quintic.reversed().unwrap();
        assert_eq!(reversal.lower(), [-1.0, 1.0, 0.0, 0.0, 0.0]);
        let mirror = reversal.tick(1.0 / 1.5).unwrap();
        assert!((mirror - 0.755_725_190_839_694_7).abs() < 1e-15);
        assert!((quintic.tick(1.5).unwrap() * mirror - 1.0).abs() < 1e-15);
    }

    #[test]
    fn each_branch_holds_the_rests_whose_slope_repels_the_other() {
        // x³ − 3x + 1 rests at 2cos(2π/9), 2cos(4π/9) and 2cos(8π/9); its
        // slope is negative only at the middle one.
        let law = MonicLaw::new(&[1.0, -3.0, 0.0]).unwrap();
        let rest = |k: f64| 2.0 * (k * core::f64::consts::PI / 9.0).cos();
        let held = |tick: fn(&MonicLaw, f64) -> Option<f64>, mut x: f64| {
            for _ in 0..12 {
                x = tick(&law, x)?;
            }
            Some(x)
        };
        for start in [-0.6, -0.2, 0.0, 0.2, 0.5, 0.8] {
            let middle = held(MonicLaw::tick_minus, start).unwrap();
            assert!((middle - rest(4.0)).abs() < 1e-12, "{start}");
            let outer = held(MonicLaw::tick, start).unwrap();
            assert!((outer - rest(4.0)).abs() > 1.0, "{start}");
        }
        // Next to a rest, the repelled branch lands about n/(n − 2) + 1 = 4
        // times farther from it.
        for (k, repelled) in [
            (
                2.0,
                MonicLaw::tick_minus as fn(&MonicLaw, f64) -> Option<f64>,
            ),
            (8.0, MonicLaw::tick_minus),
            (4.0, MonicLaw::tick),
        ] {
            let x = rest(k) + 1e-6;
            let ratio = (repelled(&law, x).unwrap() - rest(k)).abs() / 1e-6;
            assert!((ratio - 4.0).abs() < 1e-3, "{k}: {ratio}");
        }
        // In degree two the repelled branch refuses at the rest itself.
        let square = MonicLaw::new(&[-1.0, 0.0]).unwrap();
        assert_eq!(square.tick_minus(1.0), None);
        assert_eq!(square.tick(1.0), Some(1.0));
    }

    #[test]
    fn two_inverse_gap_moments_determine_the_candidates_not_the_roots() {
        // f=(t−1)(t+1)²; g has twice its constant, linear and quadratic terms.
        for (coefficients, residual) in [([-1.0, -1.0, 1.0], 0.0), ([-2.0, -2.0, 2.0], -1.0)] {
            let law = MonicLaw::new(&coefficients).unwrap();
            let [value, slope, curvature] = law.at(0.0);
            let sum = slope / value;
            assert_eq!((sum, sum * sum - curvature / value), (1.0, 3.0));
            let plus = law.tick(0.0).unwrap();
            let minus = law.tick_minus(0.0).unwrap();
            assert_eq!(plus, 1.0);
            assert_eq!(minus, -3.0 / 5.0);
            assert_eq!(law.at(plus)[0], residual);
        }

        // Zero slope: Newton has no finite step, but both model roots are finite.
        let quadratic = MonicLaw::new(&[-4.0, 0.0]).unwrap();
        assert_eq!(quadratic.tick(0.0), Some(2.0));
        assert_eq!(quadratic.tick_minus(0.0), Some(-2.0));
    }

    #[test]
    fn a_positive_constant_carries_the_mirror_across_to_the_minus_branch() {
        // x³ − x + 1: at x = 3 the forward tick lands at 9/28. From 1/3 the
        // reversal's plus tick lands at −8 and its minus tick at 28/9.
        let law = MonicLaw::new(&[1.0, -1.0, 0.0]).unwrap();
        let reversal = law.reversed().unwrap();
        let (a, b) = (law.tick(3.0).unwrap(), reversal.tick(1.0 / 3.0).unwrap());
        assert!((a - 9.0 / 28.0).abs() < 1e-15 && (b + 8.0).abs() < 1e-12);
        let mirror = reversal.tick_minus(1.0 / 3.0).unwrap();
        assert!((mirror - 28.0 / 9.0).abs() < 1e-14);
    }

    #[test]
    fn the_balance_line_turn_swaps_branches_only_right_of_its_pole() {
        // x³ + x² − 2x − 1, at (a, b) = (1, −2) on a − b = 3, is invariant under
        // σ(y) = −1/(1 + y). The dehomogenizing scale 1 + y is negative left
        // of the pole, and in odd degree that flips the branch rule once more.
        let law = MonicLaw::new(&[-1.0, -2.0, 1.0]).unwrap();
        let turn = |y: f64| -1.0 / (1.0 + y);
        let minus = |y: f64| law.tick_minus(y).unwrap();
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * a.abs().max(1.0);
        for y in [0.5, -0.3, -0.5] {
            assert!(near(law.tick(turn(y)).unwrap(), turn(minus(y))), "{y}");
        }
        for y in [-2.2, -3.0, -5.0] {
            let kept = law.tick(turn(y)).unwrap();
            assert!(near(kept, turn(law.tick(y).unwrap())), "{y}");
            assert!(!near(kept, turn(minus(y))), "{y}");
        }
        assert!(near(law.tick(turn(-3.0)).unwrap(), 11.0 / 9.0));
    }

    #[test]
    fn chart_changes_preserve_landings_not_affine_denominators() {
        // T(y)=2y turns x²−1 into g=4y²−1. MonicLaw stores g/4;
        // restoring the factor 4 multiplies its Hessian determinant by 16.
        let f = MonicLaw::new(&[-1.0, 0.0]).unwrap();
        let monic_g = MonicLaw::new(&[-0.25, 0.0]).unwrap();
        assert_eq!(f.radicand(2.0), 4.0);
        assert_eq!(16.0 * monic_g.radicand(1.0), 16.0);
        assert_eq!(2.0 * monic_g.tick(1.0).unwrap(), f.tick(2.0).unwrap());

        let square = MonicLaw::new(&[0.0, 0.0]).unwrap();
        assert_eq!(square.at(0.0), [0.0, 0.0, 2.0]);
        assert_eq!(square.tick(0.0), None); // [0:0], not infinity
        let pole = MonicLaw::new(&[-1.0, 3.0, -4.0]).unwrap();
        assert_eq!(pole.tick(1.0), None); // [3:0], visible after inversion
        assert_eq!(pole.reversed().unwrap().tick(1.0), Some(0.0));
        let coincident = MonicLaw::new(&[1.0, 2.0]).unwrap();
        assert_eq!(coincident.radicand(1.0), 0.0);
        assert_eq!(coincident.tick(1.0), Some(-1.0));
    }

    #[test]
    fn forward_basin_separates_eventual_refusal_from_convergence() {
        // Pick the unique positive rest first; the second charge is close
        // enough to the fold for several real ticks on the escaping branch.
        for r in [crate::ring::Plastic::RHO, 1.587] {
            let q = r * r - 1.0 / r;
            let law = MonicLaw::new(&[-1.0, -q, 0.0]).unwrap();
            let d = (81.0 - 12.0 * q * q * q).sqrt();
            let (a, b) = ((-9.0 - d) / (6.0 * q), (-9.0 + d) / (6.0 * q));
            let k = (r - a) / (r - b);
            let chart = |x| k * (x - b) / (x - a);
            let unchart = |y| (k * b - a * y) / (k - y);
            // Reciprocal Newton on g(s) = s² − 1/s, independent of law.tick.
            let step = |s: f64| 1.0 / (s - (s * s - 1.0 / s) / (2.0 * s + 1.0 / (s * s)));
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..52 {
                let mid = (lo + hi) / 2.0;
                if step(mid) > k {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let cut = hi * hi;
            for (y0, converges) in [
                (cut * 0.95, false),
                (cut * 1.05, true),
                ((1.0 + k) / 2.0, true),
                (k * 1.01, false),
            ] {
                let mut x = unchart(y0);
                let mut ticks = 0;
                for _ in 0..24 {
                    let y: f64 = chart(x);
                    if y < 0.0 {
                        assert!(law.radicand(x) < 0.0);
                        assert_eq!(law.tick(x), None);
                        break;
                    }
                    if (x - r).abs() < 1e-12 {
                        break;
                    }
                    let s = y.sqrt();
                    let (plus, minus) = if x > b { (s, -s) } else { (-s, s) };
                    let next = law.tick(x).unwrap();
                    for (actual, expected) in [
                        (chart(next), step(plus)),
                        (chart(law.tick_minus(x).unwrap()), step(minus)),
                    ] {
                        assert!((actual - expected).abs() < 2e-7 * expected.abs().max(1.0));
                    }
                    x = next;
                    ticks += 1;
                }
                if converges {
                    assert!((x - r).abs() < 1e-12);
                } else {
                    assert!(a < x && x < b && ticks >= 1);
                    if y0 < cut {
                        assert!(ticks >= 2); // crossed k before entering the cap
                    }
                }
            }
        }
    }

    #[test]
    fn forward_basin_edge_cycle_is_not_an_affine_pole() {
        // Positive rescaling x = d^(1/3) z identifies x³−qx−d with
        // z³−(q/d^(2/3))z−1. These scales keep the edge ties exact.
        let cycle = MonicLaw::new(&[-2.5, -3.0, 0.0]).unwrap();
        assert_eq!(cycle.tick(-2.0), Some(-0.5));
        assert_eq!(cycle.tick(-0.5), Some(-2.0));
        assert!(cycle.radicand(-1.0) < 0.0);
        assert_eq!(cycle.tick(-1.0), None);
        let pole = MonicLaw::new(&[-5.75, -6.0, 0.0]).unwrap();
        assert_eq!(pole.radicand(-1.0), 9.0);
        assert_eq!(pole.tick(-1.0), None);
    }

    #[test]
    fn an_overflowed_radicand_is_not_a_rest() {
        let large = MonicLaw::new(&[1e200, 1e200]).unwrap();
        assert_eq!(large.at(0.0), [1e200, 1e200, 2.0]);
        assert_eq!(large.tick(0.0), None);
        let at_root = MonicLaw::new(&[0.0, 1.0]).unwrap();
        assert_eq!(at_root.tick(0.0), Some(0.0));
    }

    #[test]
    fn refusals() {
        assert_eq!(MonicLaw::new(&[1.0]), None);
        assert_eq!(MonicLaw::new(&[f64::NAN, 0.0]), None);
        assert_eq!(MonicLaw::new(&[0.0, 1.0]).unwrap().reversed(), None);
        let law = MonicLaw::new(&[-1.0, 1.0, 0.0]).unwrap();
        assert_eq!(law.tick(f64::NAN), None);
        assert_eq!(law.tick(f64::INFINITY), None);
        // x³ + x − 1 has a negative radicand beyond x ≈ 3.11.
        assert!(law.radicand(4.0) < 0.0);
        assert_eq!(law.tick(4.0), None);
        // x² − 1 at x = −1: f′ = −2 and √D = 2.
        assert_eq!(MonicLaw::new(&[-1.0, 0.0]).unwrap().tick(-1.0), None);
        // x³ − 4x² + 3x − 1 from unity: L′ = −2 and √D = 2.
        assert_eq!(MonicLaw::new(&[-1.0, 3.0, -4.0]).unwrap().tick(1.0), None);
    }
}
