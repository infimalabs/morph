use morph::moment::{CaptureError, Gram, Transitions};

use super::{
    Binding, Ordered, Pair, Refusal, Row, Sealed, Stamp, WINDOW, row, square_norm, turn_captures,
};

#[path = "cyclic.rs"]
mod cyclic;

// Open sweeps: a cap on the squared area-rate bill.
struct SweepBill {
    binding: Binding,
    ends: Option<(Pair, Pair)>,
    sum: i128,
}

impl SweepBill {
    // The verified rows are already in the frame of the calibrated origin.
    fn capture(binding: Binding, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        let mut bill = Self {
            binding,
            ends: None,
            sum: 0,
        };
        for pair in binding.pairs(rows)? {
            let next = pair.map_err(CaptureError::Pair)?;
            let first = if let Some((first, last)) = bill.ends {
                bill.sum = sweep_edge_bill(last, next)
                    .and_then(|edge| bill.sum.checked_add(edge))
                    .ok_or(CaptureError::Overflow)?;
                first
            } else {
                next
            };
            bill.ends = Some((first, next));
        }
        Ok(bill)
    }

    fn join(&self, next: &Self) -> Option<Self> {
        let binding = self.binding.then(next.binding)?;
        let (ends, seam) = match (self.ends, next.ends) {
            (Some((first, r)), Some((s, last))) => (Some((first, last)), sweep_edge_bill(r, s)?),
            (left, right) => (left.or(right), 0),
        };
        let sum = self.sum.checked_add(next.sum)?.checked_add(seam)?;
        Some(Self { binding, ends, sum })
    }

    fn within(&self, current: Option<Binding>, cap: i128) -> Option<bool> {
        (current == Some(self.binding)).then_some(self.sum <= cap)
    }
}

fn sweep_edge_bill((x, y): Pair, (u, v): Pair) -> Option<i128> {
    (i128::from(x) * i128::from(v))
        .checked_sub(i128::from(y) * i128::from(u))?
        .checked_pow(2)
}

fn peak_sweep_upper((xx, yy): (i128, i128), motion: &Transitions) -> Option<i128> {
    let (_, last) = motion.endpoints()?;
    let peak = i128::try_from(motion.peak_squared_step()?).ok()?;
    xx.checked_add(yy)?
        .checked_sub(square_norm(last)?)?
        .checked_mul(peak)
}

fn all_pairs_bill(gram: &Gram, (xx, yy): (i128, i128)) -> Option<i128> {
    let xy = gram.project(1, 1)?.checked_sub(xx)?.checked_sub(yy)? / 2;
    xx.checked_mul(yy)?.checked_sub(xy.checked_pow(2)?)
}

fn saved_sweep_cap(
    raw: &Sealed,
    ordered: Option<&Ordered>,
    current: Option<Binding>,
    cap: i128,
) -> Option<bool> {
    let count = raw.binding.count;
    if current != Some(raw.binding) || count < 2 {
        return None;
    }
    // Omitting the ordered capture is not the same as supplying a stale one.
    let motion = match ordered {
        Some(ordered) => Some(ordered.read(current)?),
        None => None,
    };
    let axes = (raw.gram.project(1, 0)?, raw.gram.project(0, 1)?);
    if let Some(motion) = motion {
        if peak_sweep_upper(axes, motion).is_some_and(|upper| upper <= cap) {
            return Some(true);
        }
        let steps = (count - 1) as i128;
        if motion
            .signed_sweep()
            .checked_pow(2)
            .zip(steps.checked_mul(cap))
            .is_some_and(|(squared, limit)| squared > limit)
        {
            return Some(false);
        }
    }

    let upper = all_pairs_bill(&raw.gram, axes)?;
    if count == 2 || upper <= cap {
        return Some(upper <= cap);
    }
    let (first, last) = motion?.endpoints()?;
    let tighter = upper.checked_sub(sweep_edge_bill(first, last)?)?;
    (count == 3 || tighter <= cap).then_some(tighter <= cap)
}

fn direct_sweep_integral(pairs: &[Pair]) -> i128 {
    pairs
        .windows(2)
        .map(|edge| {
            let (x, y) = edge[0];
            let (u, v) = edge[1];
            let [x, y, u, v] = [x, y, u, v].map(i128::from);
            // On a unit linear segment the signed area rate is constant.
            // Integrate its square using the midpoint and the unit-time slope.
            (((x + u) * (v - y) - (y + v) * (u - x)) / 2).pow(2)
        })
        .sum()
}

#[test]
fn fixed_origin_sweep_cap_survives_only_with_the_right_bill() {
    const CAP: i128 = 30;
    const ALL_PAIRS_CAP: i128 = 109;
    let (gram, ordered) = turn_captures([(0, 0), (1, 0), (1, 1)]);
    let current = Some(gram.binding);
    assert_eq!(
        saved_sweep_cap(&gram, Some(&ordered), current, 1),
        Some(true)
    );
    assert_eq!(
        saved_sweep_cap(&gram, Some(&ordered), current, 0),
        Some(false)
    );

    let paths = [[0, 1, -1, 0, 0, 0], [0, 0, 1, -1, 0, 0]]
        .map(|ys| std::array::from_fn::<_, 6, _>(|i| (i as i64, ys[i])));
    let [(left_g, left_m), (right_g, right_m)] = paths.map(turn_captures);
    assert_eq!(left_g.gram, right_g.gram);
    assert_eq!(left_m.motion, right_m.motion);
    for (raw, motion) in [(&left_g, &left_m), (&right_g, &right_m)] {
        let current = Some(raw.binding);
        assert_eq!(saved_sweep_cap(raw, Some(motion), current, CAP), None);
        assert_eq!(saved_sweep_cap(raw, None, current, CAP), None);
        assert_eq!(
            saved_sweep_cap(raw, None, current, ALL_PAIRS_CAP),
            Some(true)
        );
        assert_eq!(saved_sweep_cap(raw, None, current, ALL_PAIRS_CAP - 1), None);
        assert_eq!(saved_sweep_cap(raw, None, None, ALL_PAIRS_CAP), None);
    }
    let stale = Binding {
        stamp: Stamp {
            origin: (1, 0),
            ..left_g.binding.stamp
        },
        ..left_g.binding
    };
    let stale_ordered = Ordered {
        binding: stale,
        ..right_m
    };
    let current = Some(left_g.binding);
    assert_eq!(
        saved_sweep_cap(&left_g, None, Some(stale), ALL_PAIRS_CAP),
        None
    );
    assert_eq!(
        saved_sweep_cap(&left_g, Some(&stale_ordered), current, ALL_PAIRS_CAP),
        None
    );

    for (pairs, (exact, within)) in paths.into_iter().zip([(18, true), (42, false)]) {
        let binding = left_g.binding;
        let current = Some(binding);
        let rows = std::array::from_fn::<_, 6, _>(|i| row(i, pairs[i]));
        let whole = SweepBill::capture(binding, &rows).unwrap();
        assert_eq!(direct_sweep_integral(&pairs), exact);
        assert_eq!(whole.sum, exact);
        assert_eq!(whole.within(current, CAP), Some(within));
        for cut in 0..=rows.len() {
            let left = Binding {
                count: cut,
                ..binding
            };
            let right = Binding {
                first_tick: cut,
                count: rows.len() - cut,
                ..binding
            };
            let left = SweepBill::capture(left, &rows[..cut]).unwrap();
            let right = SweepBill::capture(right, &rows[cut..]).unwrap();
            let joined = left.join(&right).unwrap();
            assert_eq!(joined.sum, direct_sweep_integral(&pairs));
            assert_eq!(joined.within(current, CAP), Some(within));
        }
    }
    check_short_sweep_caps();
}

fn check_short_sweep_caps() {
    let pairs = [(1, 0), (0, 1)];
    let (raw, ordered) = turn_captures(pairs);
    let current = Some(raw.binding);
    assert_eq!(direct_sweep_integral(&pairs), 1);
    assert_eq!(saved_sweep_cap(&raw, None, current, 0), Some(false));
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), current, 0),
        Some(false)
    );
    assert_eq!(saved_sweep_cap(&raw, None, current, 1), Some(true));

    let paths = [[(1, 0), (0, 1), (2, 0)], [(1, 0), (2, 0), (0, 1)]];
    let [(left, first), (right, second)] = paths.map(turn_captures);
    assert_eq!(left.gram, right.gram);
    for (pairs, raw, ordered, exact) in [(paths[0], left, first, 5), (paths[1], right, second, 4)] {
        const CAP: i128 = 4;
        let current = Some(raw.binding);
        assert_eq!(direct_sweep_integral(&pairs), exact);
        assert_eq!(saved_sweep_cap(&raw, None, current, CAP), None);
        assert_eq!(
            saved_sweep_cap(&raw, Some(&ordered), current, CAP),
            Some(exact <= CAP)
        );
    }
}

fn check_independent_sweep_certificates() {
    let side = 1_i64 << i32::BITS;
    let pairs = [(side, side); 2];
    let (raw, ordered) = turn_captures(pairs);
    let current = Some(raw.binding);
    assert_eq!(direct_sweep_integral(&pairs), 0);
    assert_eq!(saved_sweep_cap(&raw, None, current, 0), None);
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), current, 0),
        Some(true)
    );

    let half = i64::MAX / 2 + 1;
    let pairs = [(half, 0), (-half, 0)];
    let (raw, ordered) = turn_captures(pairs);
    let current = Some(raw.binding);
    assert_eq!(direct_sweep_integral(&pairs), 0);
    assert_eq!(saved_sweep_cap(&raw, None, current, 0), Some(true));
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), current, 0),
        Some(true)
    );

    // Two equal signed turns: S² and the old peak bound overflow, but J fits.
    let x = 3 * (side / 4);
    let y = side / 2;
    let pairs = [(x, 0), (0, y), (-x, 0)];
    let (raw, ordered) = turn_captures(pairs);
    let current = Some(raw.binding);
    let exact = direct_sweep_integral(&pairs);
    assert_eq!(saved_sweep_cap(&raw, None, current, exact - 1), None);
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), current, exact),
        Some(true)
    );
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), current, exact - 1),
        Some(false)
    );
}

#[test]
fn sweep_cap_refuses_unverified_rows_and_unrepresentable_bills() {
    let rows = [row(0, (1, 0)), row(1, (0, 1))];
    for (bad, refusal) in [
        ([(rows[0].0, None), rows[1]], Refusal::Missing),
        ([rows[0], row(2, (0, 1))], Refusal::Misaligned),
    ] {
        assert_eq!(
            SweepBill::capture(WINDOW, &bad).err(),
            Some(CaptureError::Pair(refusal))
        );
    }
    let whole = SweepBill::capture(WINDOW, &rows).unwrap();
    assert_eq!(whole.within(None, 1), None);
    let changed = Stamp {
        origin: (1, 0),
        ..WINDOW.stamp
    };
    assert_eq!(
        whole.within(
            Some(Binding {
                stamp: changed,
                ..WINDOW
            }),
            1
        ),
        None
    );
    let left = Binding { count: 1, ..WINDOW };
    let right = Binding {
        first_tick: 1,
        stamp: changed,
        ..left
    };
    assert!(
        SweepBill::capture(left, &rows[..1])
            .unwrap()
            .join(&SweepBill::capture(right, &rows[1..]).unwrap())
            .is_none()
    );

    let extreme = [row(0, (i64::MAX, 0)), row(1, (0, i64::MAX))];
    assert_eq!(
        SweepBill::capture(WINDOW, &extreme).err(),
        Some(CaptureError::Overflow)
    );
    let first = SweepBill::capture(left, &extreme[..1]).unwrap();
    let second = SweepBill::capture(
        Binding {
            stamp: WINDOW.stamp,
            ..right
        },
        &extreme[1..],
    )
    .unwrap();
    assert!(first.join(&second).is_none());

    // Two individually representable edges make an unrepresentable sum.
    let short = i64::from(i32::MAX) + 1;
    let first = (short, 0);
    let middle = (0, 2 * short);
    let rows = [row(0, first), row(1, middle), row(2, first)];
    let binding = Binding {
        count: rows.len(),
        ..WINDOW
    };
    assert_eq!(
        SweepBill::capture(binding, &rows).err(),
        Some(CaptureError::Overflow)
    );
    check_independent_sweep_certificates();
}

fn lag_rows<const N: usize>(cycle: [i64; N], lag: usize) -> [Row; N] {
    core::array::from_fn(|i| row(i, (cycle[i], cycle[(i + lag) % N])))
}

fn close_sweep(capture: &Transitions) -> Option<i128> {
    let ((a, b), (x, y)) = capture.endpoints()?;
    let seam = (i128::from(x) * i128::from(b)).checked_sub(i128::from(y) * i128::from(a))?;
    capture.signed_sweep().checked_add(seam)
}
