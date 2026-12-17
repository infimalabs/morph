//! Principal-branch lossless open stubs in a common normalized admittance.
//!
//! Voltage and current are referred to one plane and each stub has the same
//! characteristic admittance used for normalization. The model excludes losses,
//! dispersion, and junction parasitics.

use core::f64::consts::FRAC_PI_2;

/// The normalized susceptance and its derivative with respect to `f / f0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenStubRead {
    pub susceptance: f64,
    pub slope: f64,
}

/// Read one open stub with positive finite susceptance at `f / f0 = 1`.
/// The electrical length at `f0` is `atan(reference)` in `(0, π/2)`.
/// Returns `None` for invalid inputs, at or beyond the first pole (using
/// the represented electrical angle), or if the response cannot be represented.
pub fn open_stub(reference: f64, frequency: f64) -> Option<OpenStubRead> {
    parallel_open_stubs(core::slice::from_ref(&reference), frequency)
}

/// Read parallel open stubs at one common plane. Each `reference` is a
/// positive finite susceptance at `f / f0 = 1`. The two readings add; an empty
/// set reads zero. `frequency` must be finite and nonnegative, and every stub
/// must be below its first pole. Returns `None` on invalid inputs or overflow.
pub fn parallel_open_stubs(references: &[f64], frequency: f64) -> Option<OpenStubRead> {
    if !frequency.is_finite() || frequency < 0.0 {
        return None;
    }
    let mut susceptance = 0.0;
    let mut slope = 0.0;
    for &reference in references {
        if !reference.is_finite() || reference <= 0.0 {
            return None;
        }
        let theta = reference.atan();
        let value = if frequency == 1.0 {
            // Preserve the given calibration, including when atan rounds to π/2.
            reference
        } else {
            let phase = frequency * theta;
            if phase >= FRAC_PI_2 {
                return None;
            }
            phase.tan()
        };
        susceptance += value;
        slope += (theta * value).mul_add(value, theta);
    }
    (susceptance.is_finite() && slope.is_finite()).then_some(OpenStubRead { susceptance, slope })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cubic::{CubicStep, Orientation};

    fn split(b: f64) -> [f64; 2] {
        let t = CubicStep::new(1.0, Orientation::Reciprocal)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        [b * t.powi(2), b * t.powi(3)]
    }

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{actual} vs {expected}"
        );
    }

    #[test]
    fn reference_matrix_survives_four_masks_but_local_slopes_do_not() {
        let b = [1.0, 0.7];
        let children = b.map(split);
        let reads = |mask: usize, frequency| {
            core::array::from_fn::<_, 2, _>(|i| {
                if mask & (1 << i) == 0 {
                    open_stub(b[i], frequency)
                } else {
                    parallel_open_stubs(&children[i], frequency)
                }
                .unwrap()
            })
        };
        // S(a) R(delta) S(b), in real coordinates (V, I/(iY0)).
        let matrix = |[a, b]: [OpenStubRead; 2], phase: f64| {
            let (s, c) = phase.sin_cos();
            let (a, b) = (a.susceptance, b.susceptance);
            [c - s * b, -s, s + c * b + a * (c - s * b), c - a * s]
        };
        let phase = 0.43;
        let baseline = reads(0, 1.0);
        for mask in 0..4 {
            let at_reference = reads(mask, 1.0);
            for (actual, expected) in matrix(at_reference, phase)
                .into_iter()
                .zip(matrix(baseline, phase))
            {
                close(actual, expected, 1e-14);
            }
            for i in 0..2 {
                if mask & (1 << i) != 0 {
                    assert!(baseline[i].slope - at_reference[i].slope > 0.1);
                } else {
                    assert_eq!(at_reference[i].slope, baseline[i].slope);
                }
            }
        }
        let shifted = 1.05;
        let intact = matrix(reads(0, shifted), shifted * phase);
        for mask in [1, 2, 3] {
            let changed = matrix(reads(mask, shifted), shifted * phase);
            for (shunt, diagonal) in [(0, 3), (1, 0)] {
                if mask & (1 << shunt) != 0 {
                    assert!(changed[diagonal] - intact[diagonal] > 0.002);
                } else {
                    assert_eq!(changed[diagonal], intact[diagonal]);
                }
            }
        }
    }

    #[test]
    fn slope_and_domain_follow_the_principal_branch() {
        let stub = |q| open_stub(1.0, q);
        close(stub(0.0).unwrap().susceptance, 0.0, 0.0);
        close(stub(0.0).unwrap().slope, FRAC_PI_2 / 2.0, 1e-15);
        close(stub(1.0).unwrap().slope, FRAC_PI_2, 1e-15);
        assert!(stub(1.99).unwrap().susceptance > 100.0);
        for q in [-1.0, 2.0, 3.0, f64::INFINITY, f64::NAN] {
            assert!(stub(q).is_none());
        }
        for b in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert!(open_stub(b, 1.0).is_none());
        }
        assert_eq!(open_stub(1e17, 1.0).unwrap().susceptance, 1e17);
        assert!(open_stub(1e200, 1.0).is_none());
        assert_eq!(parallel_open_stubs(&[], 1.0).unwrap().slope, 0.0);
        assert!(parallel_open_stubs(&[0.1, 1.0], 2.0).is_none());

        let b = split(1.0);
        let h = 1e-5;
        let left = parallel_open_stubs(&b, 0.8 - h).unwrap().susceptance;
        let right = parallel_open_stubs(&b, 0.8 + h).unwrap().susceptance;
        close(
            parallel_open_stubs(&b, 0.8).unwrap().slope,
            (right - left) / (2.0 * h),
            1e-10,
        );
    }

    #[test]
    fn capacitor_limit_requires_all_leaves_to_shrink() {
        // A complete depth n has only n+1 distinct sizes, with binomial
        // multiplicities. Test that limit and one unequal refinement frontier.
        fn depth(b: f64, n: i32, q: f64) -> OpenStubRead {
            let [a, c] = split(1.0);
            let mut count = 1.0;
            let mut result = OpenStubRead {
                susceptance: 0.0,
                slope: 0.0,
            };
            for k in 0..=n {
                let read = open_stub(b * a.powi(n - k) * c.powi(k), q).unwrap();
                result.susceptance += count * read.susceptance;
                result.slope += count * read.slope;
                count *= f64::from(n - k) / f64::from(k + 1);
            }
            result
        }
        let [a, c] = split(1.0);
        let q = 1.4;
        let whole = depth(1.0, 16, q);
        close(whole.susceptance, q, 1e-8);
        close(whole.slope, 1.0, 1e-8);
        let mixed = depth(a, 8, q).susceptance + depth(c, 16, q).susceptance;
        assert!((mixed - q).abs() < (depth(1.0, 4, q).susceptance - q).abs());
        let retained = open_stub(a, q).unwrap().susceptance + depth(c, 16, q).susceptance;
        close(retained, open_stub(a, q).unwrap().susceptance + q * c, 1e-8);
        assert!(retained > q + 0.05);
    }
}
