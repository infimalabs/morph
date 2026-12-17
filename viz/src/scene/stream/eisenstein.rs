//! Bounded test signals. A contrast [u, v] means u + vω, ω² = −1 − ω.
use super::{ordered::sweep, rennes::recording};

mod curvature;

pub(super) fn split(row: [i64; 3]) -> (i128, [i128; 2]) {
    let [a, b, c] = row.map(i128::from);
    (a + b + c, [a - c, b - c])
}

fn join(sum: i128, [u, v]: [i128; 2]) -> Option<[i128; 3]> {
    let numerator = sum - u - v;
    if numerator % 3 != 0 {
        return None;
    }
    let c = numerator / 3;
    Some([c + u, c + v, c])
}

pub(super) fn conjugate([u, v]: [i128; 2]) -> [i128; 2] {
    [u - v, -v]
}

pub(super) fn times([a, b]: [i128; 2], [c, d]: [i128; 2]) -> [i128; 2] {
    [a * c - b * d, a * d + b * c - b * d]
}

// Keep today's contrast but take yesterday's sum. This probes compatibility,
// not next-row prediction: two of the three coordinates are already known.
fn delayed_sum(rows: &[[i64; 3]]) -> [usize; 4] {
    let mut previous = None;
    let mut counts = [0; 4];
    for &row in rows {
        let (sum, z) = split(row);
        let actual = row.map(i128::from);
        assert_eq!(join(sum, z), Some(actual));
        if let Some((last, old_sum, old_z)) = previous {
            assert_eq!(times(conjugate(old_z), z)[1], sweep(last, row));
            match join(old_sum, z) {
                None => counts[1] += 1,
                Some(frame) if frame == actual => counts[3] += 1,
                Some(_) => counts[2] += 1,
            }
        } else {
            counts[0] += 1;
        }
        previous = Some((row, sum, z));
    }
    counts
}

#[test]
fn a_compatible_sum_can_shift_every_channel() {
    let rows = [[0, 0, 0], [1, 0, 0], [0, -1, -1], [-1, 0, -1]];
    assert_eq!(delayed_sum(&rows), [1, 1, 1, 1]);
    assert_eq!(join(1, split(rows[2]).1), Some([1, 0, 0]));
    assert_eq!(join(-1, [0, 0]), None);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_eisenstein_join() {
    let counts = delayed_sum(&recording());
    println!("previous sum: withheld/refused/wrong/exact {counts:?}");
    assert_eq!(counts, [1, 3391, 1607, 1]);
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Scores {
    undefined: usize,
    issued: usize,
    hits: usize,
    repeats: usize,
    integral: usize,
    norm_one: usize,
    units: usize,
}

// Ratio, persistence, straight line. In these fixtures contrast coefficients
// stay below 5 million, so even the fourth-degree products fit i128.
#[derive(Debug, Default)]
struct Loss {
    total: [f64; 3],
    peak: [f64; 3],
    wins: [usize; 3],
    ties: usize,
}

fn norm(z: [i128; 2]) -> i128 {
    times(conjugate(z), z)[0]
}

fn minus([x, y]: [i128; 2], [u, v]: [i128; 2]) -> [i128; 2] {
    [x - u, y - v]
}

struct Errors {
    numerators: [i128; 3],
    denominator: i128,
}

// Apply the motion from a to d to the latest contrast b. On consecutive
// triples d = b, giving the original b²/a and 2b−a forecasts.
fn errors([a, d]: [[i128; 2]; 2], b: [i128; 2], c: [i128; 2]) -> Option<Errors> {
    if a == [0, 0] || d == [0, 0] || b == [0, 0] {
        return None;
    }
    let denominator = norm(a);
    let step = minus(c, b);
    Some(Errors {
        numerators: [
            norm(minus(times(a, c), times(b, d))),
            denominator * norm(step),
            denominator * norm(minus(step, minus(d, a))),
        ],
        denominator,
    })
}

impl Loss {
    fn score(&mut self, cost: &Errors) {
        let numerators = cost.numerators;
        // Rank at a common denominator. Divide *before* summing errors:
        // otherwise the weight of a row depends on its earlier contrast.
        let best = *numerators.iter().min().unwrap();
        let mut winners = (0..3).filter(|&i| numerators[i] == best);
        let winner = winners.next().unwrap();
        if winners.next().is_some() {
            self.ties += 1;
        } else {
            self.wins[winner] += 1;
        }
        for (i, n) in numerators.into_iter().enumerate() {
            let loss = n as f64 / cost.denominator as f64;
            self.total[i] += loss;
            self.peak[i] = self.peak[i].max(loss);
        }
    }
}

// None breaks the clock. A measured zero settles a forecast but cannot
// supply either end of the next nonzero ratio. Compare on identical ticks.
fn ratios(rows: impl Iterator<Item = Option<[i64; 3]>>) -> (Scores, Loss) {
    let mut loss = Loss::default();
    let mut scores = Scores::default();
    let (mut older, mut last) = (None, None);
    for row in rows {
        let Some(row) = row else {
            (older, last) = (None, None);
            continue;
        };
        let (_, actual) = split(row);
        if let (Some(a), Some(b)) = (older, last)
            && let Some(cost) = errors([a, b], b, actual)
        {
            let denominator = cost.denominator;
            loss.score(&cost);
            scores.hits += usize::from(cost.numerators[0] == 0);
            let integral = times(conjugate(a), b).iter().all(|c| c % denominator == 0);
            let norm_one = norm(b) == denominator;
            scores.integral += usize::from(integral);
            scores.norm_one += usize::from(norm_one);
            scores.units += usize::from(integral && norm_one);
            scores.issued += 1;
            scores.repeats += usize::from(b == actual);
        } else {
            scores.undefined += 1;
        }
        (older, last) = (last, Some(actual));
    }
    (scores, loss)
}

#[test]
fn contrast_ratio_separates_field_order_from_integral_steps() {
    use super::ordered::sample;

    // Nine integral points z_k = (3+ω)^k (3+ω²)^(8-k), not rounded turns.
    let field = core::array::from_fn::<_, 9, _>(|k| {
        let [u, v] = (0..8).fold([1, 0], |z, i| {
            times(z, if i < k { [3, 1] } else { [2, -1] })
        });
        [i64::try_from(u).unwrap(), i64::try_from(v).unwrap(), 0]
    });
    for (rows, law, units) in [
        (core::array::from_fn(sample), [1, -1, 1], 7),
        (field, [7, -11, 7], 0),
    ] {
        // Each rational coordinate needs order two: the first minor
        // excludes order one and the same law holds on every triple.
        let z = rows.map(|row| split(row).1);
        for j in 0..2 {
            assert_ne!(z[0][j] * z[2][j], z[1][j] * z[1][j]);
            for w in z.windows(3) {
                assert_eq!(law[0] * w[0][j] + law[1] * w[1][j] + law[2] * w[2][j], 0);
            }
        }
        let expected = Scores {
            issued: 7,
            undefined: 2,
            hits: 7,
            repeats: 0,
            integral: units,
            norm_one: 7,
            units,
        };
        assert_eq!(ratios(rows.into_iter().map(Some)).0, expected);
        assert_eq!(ratios(rows.into_iter().rev().map(Some)).0, expected);
    }
}

#[test]
fn contrast_ratio_cannot_foresee_a_reversal_or_bridge_a_gap() {
    use super::ordered::sample;

    let (change, _) = ratios(
        [0, 1, 2, 3, 4, 3, 2, 1, 0]
            .into_iter()
            .map(|t| Some(sample(t))),
    );
    assert_eq!(
        (change.issued, change.hits, change.undefined, change.repeats),
        (7, 6, 2, 0)
    );
    let interrupted =
        |middle| ratios((0..7).map(|t| if t == 3 { middle } else { Some(sample(t)) }));
    let (gap, gap_loss) = interrupted(None);
    assert_eq!(gap_loss.wins, [2, 0, 0]);
    assert_eq!((gap.issued, gap.hits, gap.undefined), (2, 2, 4));
    let (zero, _) = interrupted(Some([9; 3]));
    assert_eq!((zero.issued, zero.hits, zero.undefined), (3, 2, 4));
}

#[test]
fn contrast_ratio_can_amplify_a_small_denominator() {
    // Large common offset, contrasts 2, 100, 100. Predicting 5000
    // rather than repeating 100 costs 4900², not 9800².
    let tiny = [2, 100, 100]
        .into_iter()
        .map(|x| Some([1000 + x, 1000, 1000]));
    let (_, loss) = ratios(tiny);
    assert_eq!(loss.total, [24_010_000., 0., 9_604.]);
    assert_eq!(loss.wins, [0, 1, 0]);

    // Three counters wrapping on unrelated schedules.
    let (scores, loss) = ratios((1..=1001).map(|t| Some([t % 7, t % 11, t % 13])));
    println!("counters: {scores:?} {loss:?}");
    assert_eq!((scores.issued, scores.undefined), (993, 8));
    assert_eq!((loss.wins, loss.ties), ([20, 259, 0], 714));
    assert!(loss.total[0] > loss.total[2] && loss.total[2] > loss.total[1]);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_contrast_ratio() {
    let rows = recording();
    for ((scores, loss), wins) in [
        ratios(rows.iter().copied().map(Some)),
        ratios(rows.into_iter().rev().map(Some)),
    ]
    .into_iter()
    .zip([[2526, 0, 2472], [2510, 0, 2488]])
    {
        println!("contrast ratio: {scores:?} {loss:?}");
        assert_eq!((loss.wins, loss.ties), (wins, 0));
        for i in 0..3 {
            assert!(loss.peak[i] < 0.002 * loss.total[i]);
        }
        assert!(loss.total[0] < loss.total[2] && loss.total[2] < loss.total[1]);
        assert_eq!(
            scores,
            Scores {
                issued: 4998,
                undefined: 2,
                ..Scores::default()
            }
        );
    }
}

// Take a candidate b/a from two receipts, test on a third, then keep
// scoring it and its conjugate. No proposed direction or turn length.
fn change_evidence(rows: &[[i64; 3]]) -> Option<(Option<usize>, Option<usize>)> {
    let [a, b, c] = rows.first_chunk::<3>()?.map(|row| split(row).1);
    if a == [0; 2] || b == [0; 2] || times(b, b) != times(a, c) {
        return None;
    }
    let mut alarm = None;
    let mut opposite = None;
    let mut run = 0;
    let mut last = c;
    for (i, &row) in rows.iter().enumerate().skip(3) {
        let now = split(row).1;
        let miss = times(b, last) != times(a, now);
        if miss {
            alarm.get_or_insert(i);
        }
        if miss && last != [0; 2] && times(conjugate(b), last) == times(conjugate(a), now) {
            run += 1;
            if run == 2 {
                opposite.get_or_insert(i);
            }
        } else {
            run = 0;
        }
        last = now;
    }
    Some((alarm, opposite))
}

#[test]
fn contrast_ratio_detects_a_change_before_it_can_distinguish_damage() {
    use super::ordered::sample;

    let forward = core::array::from_fn::<_, 13, _>(sample);
    let backward = core::array::from_fn::<_, 13, _>(|t| sample(12 - t));
    let unit = [1, 1];
    let inverse = conjugate(unit);
    assert_eq!(times(unit, inverse), [1, 0]);
    assert_eq!([unit[0] + inverse[0], unit[1] + inverse[1]], [1, 0]);
    let mixed = core::array::from_fn::<_, 13, _>(|t| {
        core::array::from_fn(|j| 2 * forward[t][j] + backward[t][j])
    });
    for (rows, step) in [
        (forward, Some(unit)),
        (backward, Some(inverse)),
        (mixed, None),
    ] {
        let z = rows.map(|row| split(row).1);
        for w in z.windows(3) {
            assert_eq!(w[2], [w[1][0] - w[0][0], w[1][1] - w[0][1]]);
            if let Some(q) = step {
                assert_eq!(times(q, w[0]), w[1]);
            } else {
                assert_ne!(times(w[1], w[1]), times(w[0], w[2]));
            }
        }
    }
    assert_eq!(change_evidence(&mixed), None);
    assert_eq!(change_evidence(&[[0; 3]; 5]), None);
    for (before, after) in [(forward, backward), (backward, forward)] {
        assert_eq!(before[6], after[6]);
        let mut turned = before;
        turned[7..].copy_from_slice(&after[7..]);
        let mut damaged = before;
        damaged[7] = turned[7];
        assert_eq!(&damaged[..8], &turned[..8]);
        assert_eq!(change_evidence(&turned[..7]), Some((None, None)));
        assert_eq!(change_evidence(&turned[..8]), Some((Some(7), None)));
        assert_eq!(change_evidence(&turned[..9]), Some((Some(7), Some(8))));
        assert_eq!(change_evidence(&damaged), Some((Some(7), None)));
        let mut shifted = before;
        for row in &mut shifted[7..] {
            *row = row.map(|x| x + 37);
        }
        assert_eq!(change_evidence(&shifted), Some((None, None)));
    }
}
