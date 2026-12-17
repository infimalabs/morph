//! One unknown DC offset for the entire window, not a fresh zero for every tick.
use super::{LAWS, Law};

// Extract the linear stencil from the shared predictor, not a second law table.
fn stencil(law: Law) -> [i128; 4] {
    [
        -i128::from(law.next([1, 0, 0])),
        -i128::from(law.next([0, 1, 0])),
        -i128::from(law.next([0, 0, 1])),
        1,
    ]
}

struct Level {
    low: i128,
    high: i128,
    jump: i128,
    dc: i128,
    norm: i128,
    difference_norm: i128,
}

impl Level {
    fn read(law: Law, words: &[i64]) -> Option<Self> {
        let f = stencil(law);
        let mut residuals = words.windows(4).map(|w| {
            w.iter()
                .zip(f)
                .map(|(&v, k)| i128::from(v) * k)
                .sum::<i128>()
        });
        let mut last = residuals.next()?;
        let (mut low, mut high, mut jump) = (last, last, 0);
        for r in residuals {
            low = low.min(r);
            high = high.max(r);
            jump = jump.max((r - last).abs());
            last = r;
        }
        Some(Self {
            low,
            high,
            jump,
            dc: f.iter().sum(),
            norm: f.into_iter().map(i128::abs).sum(),
            difference_norm: f[0].abs()
                + f[3].abs()
                + f.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<i128>(),
        })
    }

    // Exact minimax residual in *row* units is spread/2. For dc=0 the
    // unknown offset changes nothing; the largest absolute residual remains.
    fn twice_row_error(&self) -> i128 {
        if self.dc == 0 {
            2 * self.high.max(-self.low)
        } else {
            self.high - self.low
        }
    }

    // Necessary peak error in *input sample* units. Differencing adjacent
    // rows combines weights on shared words BEFORE taking absolute values.
    fn sample_floor(&self) -> (i128, i128) {
        let (n, d) = (self.twice_row_error(), 2 * self.norm);
        if self.jump * d > n * self.difference_norm {
            (self.jump, self.difference_norm)
        } else {
            (n, d)
        }
    }
}

// Two overlapping applications of (E−1)(E³−E−1). The axis and diagonal
// bounds on the residual pair give an exact peak error in twelfths of a count.
pub(super) fn plastic_peak_twelfths(words: &[i16; 6]) -> i32 {
    let [a, b, c, d, e, f] = words.map(i32::from);
    let u = a - c - d + e;
    let v = b - d - e + f;
    // max(|u+v|, |u−v|) = |u| + |v|.
    (3 * u.abs().max(v.abs())).max(2 * (u.abs() + v.abs()))
}

pub(super) fn run() {
    // A plastic source with one unknown zero of -7 counts. Don't supply either
    // the name or the zero to the selector; unity and both directions can tie.
    let tape = [-7, -6, -3, -6, -2, -2, -1];
    let surviving = |w: &[i64]| {
        LAWS.iter()
            .filter(|&&law| Level::read(law, w).unwrap().twice_row_error() == 0)
            .count()
    };
    let (short, long) = (surviving(&tape[..4]), surviving(&tape));
    assert_eq!((short, long), (8, 1));
    let plastic = Law {
        q: 1,
        reciprocal: false,
    };
    let r = Level::read(plastic, &tape).unwrap();
    assert_eq!((r.low, r.high, r.dc), (7, 7, -1));
    println!(
        "unknown common zero: {short} laws fit the first transition, {long} fits all four; forward plastic needs offset -7 counts, not zero"
    );

    let edge = Level::read(plastic, &[0, 0, 0, 0, 5]).unwrap();
    assert_eq!(edge.sample_floor(), (5, 4));
    println!(
        "[0,0,0,0,5], plastic: row-wise zero bands overlap at ±1 count, but one corrected tape requires at least 5/4 counts per sample (peak)"
    );
}

#[cfg(test)]
mod tests {
    use super::super::DRIFT;
    use super::*;

    #[test]
    fn minimax_matches_explicit_offset_search_and_reversal() {
        // Try quarter-count zeros: |dc| is 1 or 2, so this grid contains every
        // midpoint optimum. Work in quarter-count words for the direct oracle.
        for law in LAWS {
            let mut clean = [1, -2, 3, 0, 0, 0, 0, 0];
            for i in 3..clean.len() {
                clean[i] = law.next(clean[i - 3..i].try_into().unwrap());
            }
            for b in [-7, 7] {
                let mut recorded = clean.map(|v| v + b);
                for changed in [false, true] {
                    if changed {
                        recorded[6..].iter_mut().for_each(|v| *v += 3);
                    }
                    let r = Level::read(law, &recorded).unwrap();
                    if !changed {
                        assert_eq!(
                            (r.low, r.high),
                            (r.dc * i128::from(b), r.dc * i128::from(b))
                        );
                    } else {
                        assert!(r.twice_row_error() > 0);
                    }
                    let optimum = (-64..=64)
                        .map(|z| {
                            recorded
                                .windows(4)
                                .map(|w| {
                                    let centered = |i: usize| 4 * w[i] - z;
                                    (centered(3)
                                        - law.next([centered(0), centered(1), centered(2)]))
                                    .abs()
                                })
                                .max()
                                .unwrap()
                        })
                        .min()
                        .unwrap();
                    assert_eq!(2 * r.twice_row_error(), i128::from(optimum));
                    let mut reverse = recorded;
                    reverse.reverse();
                    let back = Level::read(
                        Law {
                            reciprocal: !law.reciprocal,
                            ..law
                        },
                        &reverse,
                    )
                    .unwrap();
                    assert_eq!(back.sample_floor(), r.sample_floor());
                }
            }
            assert_eq!(Level::read(law, &[9; 7]).unwrap().twice_row_error(), 0);
            assert!(Level::read(law, &[1, 2, 3]).is_none());
        }
    }

    #[test]
    fn six_samples_need_one_shared_correction() {
        let plastic = Law {
            q: 1,
            reciprocal: false,
        };
        let spike = [0, 0, 0, 0, 4, 0];
        let (n, d) = Level::read(plastic, &spike).unwrap().sample_floor();
        assert_eq!(n, d); // The longer-window lower bound alone cannot reject ±1.

        // Each corrected tape is given in thirds so attainment is exact.
        for (observed, corrected, twelfths) in [
            ([0, 0, 0, 0, 4, 0], [-4, 4, 4, 0, 8, 4], 16),
            ([4, 0, 0, 0, 0, 4], [8, -4, 4, 4, 0, 8], 16),
            ([4, 0, 0, 0, 0, 2], [9, -3, 3, 3, -3, 3], 12),
            ([0, 0, 0, 0, 0, 4], [0, -3, 0, 3, 3, 9], 12),
            ([4; 6], [12; 6], 0),
        ] {
            assert_eq!(plastic_peak_twelfths(&observed), twelfths);
            assert_eq!(
                Level::read(plastic, &corrected).unwrap().twice_row_error(),
                0
            );
            let attained = observed
                .iter()
                .zip(corrected)
                .map(|(&y, x)| (3 * i64::from(y) - x).abs())
                .max()
                .unwrap();
            assert_eq!(4 * attained, i64::from(twelfths));
        }
    }

    #[test]
    fn overlapping_rows_can_refute_a_common_tape_at_one_count() {
        let p = Law {
            q: 1,
            reciprocal: false,
        };
        for (last, allowed) in [(4, true), (5, false)] {
            let r = Level::read(p, &[0, 0, 0, 0, last]).unwrap();
            assert!(r.twice_row_error() <= 2 * r.norm); // both local offset bands touch or overlap
            let (n, d) = r.sample_floor();
            assert_eq!(n <= d, allowed);
            // Attainment: subtract (last/4) times sign([1,0,-1,-1,1]);
            // the corrected row residuals agree, so there is one exact zero.
            let corrected_times_four = [-last, 0, last, last, 3 * last];
            assert_eq!(
                Level::read(p, &corrected_times_four)
                    .unwrap()
                    .twice_row_error(),
                0
            );
        }
        // For >2 rows even the contrast floor can pass falsely. At q=0,
        // ticks 0,3,6 need one value, but their ±1 intervals don't intersect.
        let drift = DRIFT.map(i64::from);
        let r = Level::read(
            Law {
                q: 0,
                reciprocal: false,
            },
            &drift,
        )
        .unwrap();
        let (n, d) = r.sample_floor();
        assert_eq!(n, d);
        let repeated = drift.iter().step_by(3);
        let lower = repeated.clone().max().unwrap() - 1;
        let upper = repeated.min().unwrap() + 1;
        assert!(lower > upper, "one latent phase must lie in every band");
    }
}
