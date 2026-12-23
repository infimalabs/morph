use super::{Binding, CaptureError, Ordering, Pair, Refusal, Row, Sealed, WINDOW, row};

struct Contrasts {
    binding: Binding,
    axis: i128,
    mixed: i128,
}

impl Contrasts {
    fn capture(binding: Binding, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        let mut axis = 0i128;
        let mut mixed = 0i128;
        for pair in binding.pairs(rows)? {
            let (x, y) = pair.map_err(CaptureError::Pair)?;
            let (x, y) = (i128::from(x), i128::from(y));
            axis = axis
                .checked_add(x * x - y * y)
                .ok_or(CaptureError::Overflow)?;
            mixed = mixed.checked_add(x * y).ok_or(CaptureError::Overflow)?;
        }
        Ok(Self {
            binding,
            axis,
            mixed,
        })
    }

    fn compare(&self, current: Option<Binding>, left: Pair, right: Pair) -> Option<Ordering> {
        use Ordering::{Equal, Greater, Less};

        if current != Some(self.binding) || left == (0, 0) || right == (0, 0) {
            return None;
        }

        let (u, v) = (i128::from(left.0), i128::from(left.1));
        let (p, q) = (i128::from(right.0), i128::from(right.1));
        let (uq, vp) = (u * q, v * p);
        let determinant = uq.cmp(&vp);
        if determinant == Equal {
            return Some(Equal);
        }

        // This sum can exceed i128 only when all four coordinates are MIN,
        // an already handled parallel pair. The difference is always in range.
        let sum = uq + vp;
        let difference = v * q - u * p;
        let axis = product_sign(self.axis, sum);
        let mixed = product_sign(self.mixed, difference);
        let bracket = match (axis, mixed) {
            (Equal, sign) | (sign, Equal) => sign,
            (a, b) if a == b => a,
            // Compare |A| * |sum| with |B| * 2|difference| without forming either.
            (a, b) => match compare_ratios(
                self.axis.unsigned_abs(),
                self.mixed.unsigned_abs(),
                2 * difference.unsigned_abs(),
                sum.unsigned_abs(),
            ) {
                Less => b,
                Equal => Equal,
                Greater => a,
            },
        };
        Some(if determinant == Less {
            bracket.reverse()
        } else {
            bracket
        })
    }
}

fn product_sign(a: i128, b: i128) -> Ordering {
    match a.cmp(&0) {
        Ordering::Less => 0.cmp(&b),
        Ordering::Equal => Ordering::Equal,
        Ordering::Greater => b.cmp(&0),
    }
}

// The callers supply positive denominators. Swapping and reciprocating
// the fractional remainders preserves the original order.
fn compare_ratios(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    loop {
        let whole = (a / b).cmp(&(c / d));
        if whole != Ordering::Equal {
            return whole;
        }
        let (left, right) = (a % b, c % d);
        if left == 0 || right == 0 {
            return left.cmp(&right);
        }
        (a, b, c, d) = (d, right, b, left);
    }
}

// Independent raw energy oracle for the small directions in this fixture.
fn raw_unsigned_bill(rows: &[Pair], (u, v): Pair) -> u128 {
    rows.iter()
        .map(|&(x, y)| {
            (i128::from(u) * i128::from(x) + i128::from(v) * i128::from(y))
                .unsigned_abs()
                .pow(2)
        })
        .sum()
}

#[test]
fn normalized_choices_outlive_absolute_reads() {
    let diagonals = [(1, 1), (1, -1)];
    let [left, right] = diagonals;
    for (sign, expected) in [(1, Ordering::Greater), (-1, Ordering::Less)] {
        let (binding, gram, contrasts, bills) = {
            let pairs = [(i64::MIN, 0), (0, i64::MIN), (1, sign)];
            let binding = Binding {
                count: pairs.len(),
                ..WINDOW
            };
            let rows = core::array::from_fn::<_, 3, _>(|i| row(i, pairs[i]));
            (
                binding,
                Sealed::capture(binding, &rows).unwrap().gram,
                Contrasts::capture(binding, &rows).unwrap(),
                diagonals.map(|direction| raw_unsigned_bill(&pairs, direction)),
            )
        };
        let [l, r] = bills;
        assert_eq!(l.abs_diff(r), 4); // Same squared norm: normalized gap is two.
        assert_eq!(l.cmp(&r), expected);
        assert_eq!(gram.project(left.0, left.1), None);
        assert_eq!(gram.project(right.0, right.1), None);
        assert_eq!(
            contrasts.compare(Some(binding), left, right),
            Some(expected)
        );
    }

    let base = [(2, 0), (0, 1), (0, 0), (0, 0)];
    let shifted = [(2, 0), (0, 1), (2, 0), (0, 2)];
    let binding = Binding {
        count: base.len(),
        ..WINDOW
    };
    let current = Some(binding);
    let x_axis = (1, 0);
    let long_y = (0, 3);
    for (pairs, crosses) in [(base, false), (shifted, true)] {
        let rows = core::array::from_fn::<_, 4, _>(|i| row(i, pairs[i]));
        let sealed = Sealed::capture(binding, &rows).unwrap();
        let contrasts = Contrasts::capture(binding, &rows).unwrap();
        // Raw energy favors long_y; comparing energies per squared norm reverses it.
        let x = raw_unsigned_bill(&pairs, x_axis);
        let y = raw_unsigned_bill(&pairs, long_y);
        assert!(x < y && 9 * x > y);
        assert_eq!(
            contrasts.compare(current, x_axis, long_y),
            Some(Ordering::Greater)
        );
        assert_eq!(
            contrasts.compare(current, left, right),
            Some(Ordering::Equal)
        );
        assert_eq!(sealed.above(binding, x_axis, (6, 1)), Some(crosses));
        assert_eq!(contrasts.compare(current, (0, 0), long_y), None);
        assert_eq!(
            contrasts.compare(current, (i64::MIN, 0), long_y),
            Some(Ordering::Greater)
        );
        assert_eq!(contrasts.compare(None, x_axis, long_y), None);
        let stale = Binding {
            stamp: super::Stamp {
                calibration: 2,
                ..binding.stamp
            },
            ..binding
        };
        assert_eq!(contrasts.compare(Some(stale), x_axis, long_y), None);
    }
}

#[test]
fn late_normalized_ranks_match_direct_small_projections() {
    let pairs = (-1..=1).flat_map(|x| [-1, 0, 1].map(move |y| (x, y)));
    let directions = (-1..=2)
        .flat_map(|u| [-1, 0, 1, 2].map(move |v| (u, v)))
        .filter(|&d| d != (0, 0));
    let binding = Binding { count: 2, ..WINDOW };
    let norm = |(u, v): Pair| (u * u + v * v) as u128;
    for first in pairs.clone() {
        for second in pairs.clone() {
            let rows = [row(0, first), row(1, second)];
            let saved = Contrasts::capture(binding, &rows).unwrap();
            for left in directions.clone() {
                let bill = raw_unsigned_bill(&[first, second], left);
                for right in directions.clone() {
                    let other = raw_unsigned_bill(&[first, second], right);
                    assert_eq!(
                        saved.compare(Some(binding), left, right),
                        Some((bill * norm(right)).cmp(&(other * norm(left)))),
                        "{first:?} {second:?}, {left:?} vs {right:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn late_normalized_ranks_resolve_full_width_ties_and_small_gaps() {
    let binding = Binding { count: 1, ..WINDOW };
    let sample = (2, 1);
    let saved = Contrasts::capture(binding, &[row(0, sample)]).unwrap();
    let l = i64::MAX / 5;
    let left = (l, 1);
    // Compare squared projections by angle to the sole row. With positive
    // along and perpendicular magnitudes, a larger perpendicular/along
    // ratio means less energy in that direction.
    let components = |(u, v): Pair| {
        let (u, v) = (i128::from(u), i128::from(v));
        (2 * u + v, (2 * v - u).abs())
    };
    let (along, across) = components(left);
    for delta in [-1, 0, 1] {
        let right = (3 * l + 4, 4 * l - 3 + delta);
        let (other_along, other_across) = components(right);
        // At delta=0 the probes are reflections with a factor of five.
        // Cancel that common part before cross multiplying the residuals.
        let gap = along * (other_across - 5 * across) - across * (other_along - 5 * along);
        let expected = gap.cmp(&0);
        assert_eq!(expected, delta.cmp(&0));
        let right_norm =
            i128::from(right.0).unsigned_abs().pow(2) + i128::from(right.1).unsigned_abs().pow(2);
        assert!(
            raw_unsigned_bill(&[sample], left)
                .checked_mul(right_norm)
                .is_none()
        );
        assert_eq!(saved.compare(Some(binding), left, right), Some(expected));
        assert_eq!(
            saved.compare(Some(binding), right, left),
            Some(expected.reverse())
        );
    }
    // Both direction norms and uq + vp would exceed signed i128.
    let min = i64::MIN;
    assert_eq!(
        saved.compare(Some(binding), (min, min), (min, min)),
        Some(Ordering::Equal)
    );
    assert_eq!(
        saved.compare(Some(binding), (min, min), (i64::MAX, i64::MAX)),
        Some(Ordering::Equal)
    );

    let binding = Binding { count: 3, ..WINDOW };
    let max = i64::MAX;
    let saved = Contrasts::capture(
        binding,
        &[row(0, (min, max)), row(1, (min, max)), row(2, (min, 2))],
    )
    .unwrap();
    // B = i128::MIN. In each row (MAX,MIN) aligns both terms and has
    // greater absolute projection on a smaller squared direction norm.
    assert_eq!(
        saved.compare(Some(binding), (min, min), (max, min)),
        Some(Ordering::Less)
    );
}
