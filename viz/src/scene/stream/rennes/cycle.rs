use super::{hexagon, recording, rounded, sweep, sweep_extrema, sweeps};

#[derive(Debug, PartialEq)]
struct Lag {
    rows: usize,
    signs: [usize; 3],
    sum: i128,
}

#[derive(Debug, PartialEq)]
enum Refusal {
    TooShort,
    NotSingleTurn,
}

// For a single forward uniform turn, the sign at lag k is the sign of
// sin(2πk / period). Test the first two crossings; do not assume that
// getting those signs proves the waveform is a single turn.
fn bracket(rows: &[[i64; 3]]) -> Result<[Lag; 2], Refusal> {
    use Refusal::{NotSingleTurn, TooShort};
    let mut lags = (1..rows.len()).map(|k| {
        let (signs, sum) = sweeps(rows, k);
        Lag {
            rows: k,
            signs,
            sum,
        }
    });
    if lags.next().ok_or(TooShort)?.sum <= 0 {
        return Err(NotSingleTurn);
    }
    let mut previous = lags.find(|l| l.sum <= 0).ok_or(TooShort)?;
    // The half-turn is either exactly h or strictly between h-1 and h.
    let h = previous.rows;
    let half_exact = previous.sum == 0;
    if half_exact {
        previous = lags.next().ok_or(TooShort)?;
        if previous.sum >= 0 {
            return Err(NotSingleTurn);
        }
    }
    for next in lags {
        let k = next.rows;
        if next.sum > 0 {
            // The return is at k-1 if that sum vanishes, otherwise in
            // (k-1,k). Check consistency with the first crossing.
            let possible = match (half_exact, previous.sum == 0) {
                (true, true) => k == 2 * h + 1,
                (false, true) => k == 2 * h,
                (true, false) => false,
                (false, false) => k == 2 * h - 1 || k == 2 * h,
            };
            return if possible {
                Ok([previous, next])
            } else {
                Err(NotSingleTurn)
            };
        }
        if previous.sum == 0 || k > 2 * h || (k == 2 * h && (!half_exact || next.sum < 0)) {
            return Err(NotSingleTurn);
        }
        previous = next;
    }
    Err(TooShort)
}

// Least and greatest summed sweep at one lag, ×4, with every raw count
// anywhere within half a count of its record. A row meets only rows one lag
// away, so the rows `lag` apart form disjoint paths and the sum is linear in
// each row: choose each row's hexagon corner jointly along each path.
// Bounding each pair alone moves a shared row two ways at once.
fn summed_extrema(rows: &[[i64; 3]], lag: usize) -> (i128, i128) {
    let (mut lo, mut hi) = (0, 0);
    for start in 0..lag.min(rows.len()) {
        let mut path = rows[start..].iter().step_by(lag).map(|&row| hexagon(row));
        let mut previous = path.next().unwrap();
        let mut best = [(0, 0); 6];
        for next in path {
            best = std::array::from_fn(|c| {
                (0..6).fold((i128::MAX, i128::MIN), |(l, h), p| {
                    let area = sweep(previous[p], next[c]);
                    (l.min(best[p].0 + area), h.max(best[p].1 + area))
                })
            });
            previous = next;
        }
        lo += best.iter().map(|b| b.0).min().unwrap();
        hi += best.iter().map(|b| b.1).max().unwrap();
    }
    (lo, hi)
}

// The same bounds taken pair by pair and added.
fn paired_extrema(rows: &[[i64; 3]], lag: usize) -> (i128, i128) {
    rows.iter()
        .zip(&rows[lag..])
        .fold((0, 0), |(lo, hi), (&a, &b)| {
            let (l, h) = sweep_extrema(a, b);
            (lo + l, hi + h)
        })
}

#[test]
fn cycle_bracket_needs_a_forward_half_turn_and_a_return() {
    use Refusal::{NotSingleTurn, TooShort};
    // Advance two ninths per row. The sampled sequence repeats after nine
    // rows but completes one revolution in four and a half.
    let rows: Vec<_> = (0..27)
        .map(|t| super::super::strides::frame(2 * t))
        .collect();
    let [a, b] = bracket(&rows).unwrap();
    assert_eq!((a.rows, b.rows), (4, 5));
    assert!(a.sum < 0 && b.sum > 0);
    for n in 0..=5 {
        assert_eq!(bracket(&rows[..n]), Err(TooShort));
    }
    let reverse: Vec<_> = rows.iter().rev().copied().collect();
    assert_eq!(bracket(&reverse), Err(NotSingleTurn));
    assert_eq!(bracket(&[[1, 1, 1]; 12]), Err(NotSingleTurn));
    let exact: Vec<_> = (0..18).map(super::super::ordered::sample).collect();
    let [a, b] = bracket(&exact).unwrap();
    assert_eq!((a.rows, a.sum, b.rows), (6, 0, 7));
    assert_eq!(bracket(&exact[..7]), Err(TooShort));
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_cycle_bracket() {
    let [a, b] = bracket(&recording()).unwrap();
    println!("negative/zero/positive: {a:?}, {b:?}");
    assert_eq!((a.rows, b.rows), (2001, 2002));
    assert_eq!(a.signs, [2893, 0, 106]);
    assert_eq!(b.signs, [0, 0, 2998]);
    assert!(a.sum < 0 && b.sum > 0);
}

#[test]
fn a_row_shared_by_two_sweeps_moves_once() {
    let rows = [[3, 0, -2], [0, 2, -1], [-2, 1, 2], [-1, -2, 1], [2, -1, 0]];
    for (lag, joint, paired) in [(1, (76, 292), (72, 296)), (2, (-20, 124), (-36, 140))] {
        // Every corner of every row, 8^5 choices: the sum is affine in each
        // count, so these hold both extrema.
        let (mut lo, mut hi) = (i128::MAX, i128::MIN);
        for choice in 0..1 << 15 {
            let doubled: Vec<[i64; 3]> = (0..5)
                .map(|r| {
                    std::array::from_fn(|j| {
                        2 * rows[r][j]
                            + if choice >> (3 * r + j) & 1 == 0 {
                                -1
                            } else {
                                1
                            }
                    })
                })
                .collect();
            let sum = sweeps(&doubled, lag).1;
            (lo, hi) = (lo.min(sum), hi.max(sum));
        }
        assert_eq!((lo, hi), joint);
        assert_eq!(summed_extrema(&rows, lag), joint);
        // Paired bounds are looser on both sides; at lag 2 the joint
        // bounds already straddle zero, but less widely.
        assert_eq!(paired_extrema(&rows, lag), paired);
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_lag_signs_under_rounding() {
    let full = recording();
    for scale in [100_000, 100, 10] {
        let step = i128::from(100_000 / scale);
        let rows: Vec<_> = full.iter().map(|&row| rounded(row, scale)).collect();
        for (lag, half_or_whole) in [(1000, 1), (1001, -1), (2001, -1), (2002, 1)] {
            let (lo, hi) = summed_extrema(&rows, lag);
            let paired = paired_extrema(&rows, lag);
            // The record itself lies in the box of its rounding.
            let record = 4 * sweeps(&full, lag).1;
            assert!(lo * step * step <= record && record <= hi * step * step);
            assert!(paired.0 <= lo && hi <= paired.1);
            let sign = |(l, h): (i128, i128)| (l > 0) as i8 - (h < 0) as i8;
            println!(
                "{scale} counts/V, lag {lag}: rounded sum ×4 {}, joint {lo}..{hi} sign {}, paired {paired:?} sign {}",
                4 * sweeps(&rows, lag).1,
                sign((lo, hi)),
                sign(paired)
            );
            // At ten counts per volt only the joint bound keeps lag 1,000.
            let coarse = scale == 10;
            let joint = if coarse && lag != 1000 {
                0
            } else {
                half_or_whole
            };
            assert_eq!(sign((lo, hi)), joint);
            assert_eq!(sign(paired), if coarse { 0 } else { half_or_whole });
        }
    }
}

#[test]
fn cycle_bracket_rejects_a_return_incompatible_with_the_half_turn() {
    // Only pairs starting on the first row contribute. Lag two already
    // sweeps backwards, yet even lag four has not returned.
    let rows = [
        [1, 0, 0],
        [0, 0, -1],
        [0, 0, 1],
        [0, 0, 1],
        [0, 0, 1],
        [0, 0, -1],
    ];
    assert_eq!(bracket(&rows), Err(Refusal::NotSingleTurn));
}
