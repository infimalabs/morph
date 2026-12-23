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

    // Omit the common trace and the factor of two in both denominators.
    fn score(&self, (u, v): Pair) -> Option<(i128, i128)> {
        if (u, v) == (0, 0) {
            return None;
        }
        let (u, v) = (i128::from(u), i128::from(v));
        let (uu, vv) = (u * u, v * v);
        let axis = self.axis.checked_mul(uu - vv)?;
        let mixed = self.mixed.checked_mul(u * v)?.checked_mul(4)?;
        Some((axis.checked_add(mixed)?, uu.checked_add(vv)?))
    }

    fn compare(&self, current: Option<Binding>, left: Pair, right: Pair) -> Option<Ordering> {
        if current != Some(self.binding) {
            return None;
        }
        let (l, ld) = self.score(left)?;
        let (r, rd) = self.score(right)?;
        Some(l.checked_mul(rd)?.cmp(&r.checked_mul(ld)?))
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
        assert_eq!(contrasts.compare(current, (i64::MIN, 0), long_y), None);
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
