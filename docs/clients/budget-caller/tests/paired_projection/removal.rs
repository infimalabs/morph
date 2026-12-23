use morph::moment::Gram;

use super::{Binding, Pair, Row, Sealed, WINDOW, dot, raw_bill, row, turn_captures};

#[derive(Clone, Copy, PartialEq)]
enum Center {
    FixedZero,
    KeepMean,
    Refit,
}

struct Marked {
    saved: Sealed,
    index: usize,
    sample: Pair,
    sum: Option<(i128, i128)>,
}

impl Marked {
    // Seal the occurrence and optional first moment in the same pass as the Gram.
    fn capture(binding: Binding, rows: &[Row], index: usize, keep_sum: bool) -> Option<Self> {
        let mut marked = None;
        let mut sum = keep_sum.then_some((0_i128, 0_i128));
        let pairs = binding.pairs(rows).ok()?.enumerate().map(|(i, pair)| {
            let (x, y) = pair?;
            if i == index {
                marked = Some((x, y));
            }
            // At most usize::MAX signed i64 terms fit in i128.
            if let Some((sx, sy)) = &mut sum {
                *sx += i128::from(x);
                *sy += i128::from(y);
            }
            Ok::<_, super::Refusal>((x, y))
        });
        let gram = Gram::capture(pairs).ok()?;
        Some(Self {
            saved: Sealed { binding, gram },
            index,
            sample: marked?,
            sum,
        })
    }

    fn within_loss(
        &self,
        verified: Option<(Binding, usize)>,
        center: Center,
        (a, b): (i128, i128),
    ) -> Option<bool> {
        if verified? != (self.saved.binding, self.index) || b <= 0 || !(0..=b).contains(&a) {
            return None;
        }
        // A fixed coordinate zero needs neither the sum nor a rescaling.
        let (n, (sx, sy)) = match center {
            Center::FixedZero => (1, (0, 0)),
            _ => (self.saved.binding.count as i128, self.sum?),
        };
        let scale = n - i128::from(center == Center::Refit);
        if scale == 0 {
            return None;
        }
        let weight = a.checked_mul(scale)?;
        let gap = |u, v, s: i128| {
            let energy = self.saved.gram.project(u, v)?;
            let h = n.checked_mul(energy)?.checked_sub(s.checked_pow(2)?)?;
            let delta = n.checked_mul(dot((u, v), self.sample)?)?.checked_sub(s)?;
            weight
                .checked_mul(h)?
                .checked_sub(b.checked_mul(delta.checked_pow(2)?)?)
        };
        let xx = gap(1, 0, sx)?;
        let yy = gap(0, 1, sy)?;
        if xx < 0 || yy < 0 {
            return Some(false);
        }
        // Polarization gives twice the cross entry, so division is exact.
        let xy = gap(1, 1, sx.checked_add(sy)?)?
            .checked_sub(xx)?
            .checked_sub(yy)?
            / 2;
        Some(xx.checked_mul(yy)? >= xy.checked_pow(2)?)
    }
}

// Small-row oracle: subtract the actual centers, then scan the rows before and
// after dropping the first. Use a common denominator N(N−1) for both means.
fn direct<const N: usize>(rows: [Pair; N], center: Center, (a, b): (i128, i128)) -> bool {
    let scale = (N * (N - 1)) as i64;
    let mean = |points: &[Pair]| {
        let factor = scale / points.len() as i64;
        points
            .iter()
            .fold((0, 0), |(x, y), &(u, v)| (x + factor * u, y + factor * v))
    };
    let old = if center == Center::FixedZero {
        (0, 0)
    } else {
        mean(&rows)
    };
    let new = if center == Center::Refit {
        mean(&rows[1..])
    } else {
        old
    };
    let before = rows.map(|(x, y)| (scale * x - old.0, scale * y - old.1));
    let after = rows.map(|(x, y)| (scale * x - new.0, scale * y - new.1));
    // Sum the perpendicular outer products applied to the residual: adj(G) z.
    // This attains the worst fraction in full rank. In rank one any active
    // axis attains it; if both are silent there is no energy to lose.
    let (x, y) = before[0];
    let worst = before.iter().fold((0, 0), |(p, q), &(u, v)| {
        let cross = x * v - y * u;
        (p + v * cross, q - u * cross)
    });
    [(1, 0), (0, 1), worst].into_iter().all(|direction| {
        (b - a) * raw_bill(&before, direction) <= b * raw_bill(&after[1..], direction)
    })
}

#[test]
fn keeping_or_refitting_the_mean_can_reverse_removal() {
    use Center::*;
    let window = Binding { count: 6, ..WINDOW };
    let mark = Some((window, 0));
    let [minus, plus] = [-1, 1].map(|s| [(1, 0), (0, 0), (s, 0), (0, 0), (0, 1), (0, -1)]);
    let (a, b) = turn_captures(minus);
    let (c, d) = turn_captures(plus);
    assert_eq!(a.gram, c.gram);
    assert_eq!(b.motion, d.motion);
    for (points, fixed, refit) in [(minus, (1, 2), (3, 5)), (plus, (1, 3), (2, 5))] {
        let rows: [_; 6] = core::array::from_fn(|i| row(i, points[i]));
        let saved = Marked::capture(window, &rows, 0, true).unwrap();
        for (center, limit) in [(FixedZero, (1, 2)), (KeepMean, fixed), (Refit, refit)] {
            for cap in [limit, (1, 2), (10 * limit.0 - 1, 10 * limit.1)] {
                let expected = cap.0 * limit.1 >= cap.1 * limit.0;
                assert_eq!(direct(points, center, cap), expected);
                assert_eq!(saved.within_loss(mark, center, cap), Some(expected));
            }
        }
    }
}

#[test]
fn every_direction_matters_even_when_both_axes_pass() {
    use Center::*;
    let window = Binding { count: 3, ..WINDOW };
    // Dropping (1,1) from these rows loses half on each axis but all on (1,1).
    let points = [(1, 1), (1, -1), (0, 0)];
    let rows: [_; 3] = core::array::from_fn(|i| row(i, points[i]));
    let saved = Marked::capture(window, &rows, 0, false).unwrap();
    let mark = Some((window, 0));
    assert_eq!(saved.within_loss(mark, FixedZero, (1, 2)), Some(false));
    assert_eq!(saved.within_loss(mark, KeepMean, (1, 2)), None);
    assert_eq!(saved.within_loss(None, FixedZero, (1, 2)), None);
    for stale in [(WINDOW, 0), (window, 1)] {
        assert_eq!(saved.within_loss(Some(stale), FixedZero, (1, 2)), None);
    }
    assert!(Marked::capture(window, &rows, 3, false).is_none());
    for cap in [(-1, 2), (2, 1), (0, 0), (i128::MAX, i128::MAX)] {
        assert_eq!(saved.within_loss(mark, FixedZero, cap), None);
    }
    let single = Binding { count: 1, ..window };
    let one = Marked::capture(single, &rows[..1], 0, true).unwrap();
    assert_eq!(one.within_loss(Some((single, 0)), Refit, (1, 2)), None);

    // All ternary triples, including repeated, collinear and all-silent windows.
    for mut code in 0..9_usize.pow(3) {
        let points: [_; 3] = core::array::from_fn(|_| {
            let digit = (code % 9) as i64;
            code /= 9;
            (digit / 3 - 1, digit % 3 - 1)
        });
        let rows: [_; 3] = core::array::from_fn(|i| row(i, points[i]));
        let saved = Marked::capture(window, &rows, 0, true).unwrap();
        for center in [FixedZero, KeepMean, Refit] {
            for cap in [(0, 1), (1, 3), (1, 2), (2, 3), (1, 1)] {
                assert_eq!(
                    saved.within_loss(mark, center, cap),
                    Some(direct(points, center, cap))
                );
            }
        }
    }
}
