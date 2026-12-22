use morph::moment::{CaptureError, Transitions};

use super::{
    Binding, Ordered, Pair, Refusal, Row, Sealed, Stamp, WINDOW, row, square_norm, trace,
    turn_captures,
};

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

fn saved_sweep_cap(
    raw: &Sealed,
    ordered: &Ordered,
    current: Option<Binding>,
    cap: i128,
) -> Option<bool> {
    let motion = ordered.read(current)?;
    if current != Some(raw.binding) {
        return None;
    }
    let (_, last) = motion.endpoints()?;
    let peak = i128::try_from(motion.peak_squared_step()?).ok()?;
    let upper = trace(|u, v| raw.gram.project(u, v))?
        .checked_sub(square_norm(last)?)?
        .checked_mul(peak)?;
    if upper <= cap {
        return Some(true);
    }
    let steps = i128::try_from(raw.binding.count.checked_sub(1)?).ok()?;
    (motion.signed_sweep().checked_pow(2)? > steps.checked_mul(cap)?).then_some(false)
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
    let (gram, ordered) = turn_captures([(0, 0), (1, 0), (1, 1)]);
    let current = Some(gram.binding);
    assert_eq!(saved_sweep_cap(&gram, &ordered, current, 1), Some(true));
    assert_eq!(saved_sweep_cap(&gram, &ordered, current, 0), Some(false));

    let paths = [[0, 1, -1, 0, 0, 0], [0, 0, 1, -1, 0, 0]]
        .map(|ys| std::array::from_fn::<_, 6, _>(|i| (i as i64, ys[i])));
    let [(left_g, left_m), (right_g, right_m)] = paths.map(turn_captures);
    assert_eq!(left_g.gram, right_g.gram);
    assert_eq!(left_m.motion, right_m.motion);
    for (raw, motion) in [(&left_g, &left_m), (&right_g, &right_m)] {
        assert_eq!(saved_sweep_cap(raw, motion, Some(raw.binding), CAP), None);
    }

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
}

struct CyclicSweeps<const N: usize> {
    binding: Binding,
    sweeps: [i128; N],
}

impl<const N: usize> CyclicSweeps<N> {
    fn distance(
        &self,
        current: Option<Binding>,
        lag: usize,
        odd: Option<(Binding, usize, i128)>,
    ) -> Option<i128> {
        if current != Some(self.binding) || lag >= N {
            return None;
        }
        let (mut at, mut distance) = if N % 2 == 0 && lag % 2 == 1 {
            let (binding, anchor, value) = odd?;
            if binding != self.binding || anchor >= N || anchor % 2 == 0 || value < 0 {
                return None;
            }
            (anchor, value)
        } else {
            (0, 0)
        };
        while at != lag {
            let middle = (at + 1) % N;
            distance = distance.checked_sub(self.sweeps[middle].checked_mul(2)?)?;
            if distance < 0 {
                return None;
            }
            at = (middle + 1) % N;
        }
        Some(distance)
    }

    fn within(
        &self,
        current: Option<Binding>,
        lag: usize,
        odd: Option<(Binding, usize, i128)>,
        (low, high): (i128, i128),
    ) -> Option<bool> {
        let distance = self.distance(current, lag, odd)?;
        if low > high {
            None
        } else if distance <= low {
            Some(true)
        } else if distance > high {
            Some(false)
        } else {
            None
        }
    }
}

fn lag_rows<const N: usize>(cycle: [i64; N], lag: usize) -> [Row; N] {
    core::array::from_fn(|i| row(i, (cycle[i], cycle[(i + lag) % N])))
}

fn close_sweep(capture: &Transitions) -> Option<i128> {
    let ((a, b), (x, y)) = capture.endpoints()?;
    let seam = (i128::from(x) * i128::from(b)).checked_sub(i128::from(y) * i128::from(a))?;
    capture.signed_sweep().checked_add(seam)
}

fn lag_one(capture: &Transitions) -> Option<i128> {
    let ((first, _), (last, _)) = capture.endpoints()?;
    let seam = i128::from(first) - i128::from(last);
    capture.project(1, 0)?.checked_add(seam.checked_mul(seam)?)
}

#[test]
fn a_cyclic_sweep_table_can_lose_odd_lag_distances() {
    // Fixtures supply the complete cycle, orientation, cadence and lag binding
    // before capture. Binding belongs to the scalar cycle, not one lag row.
    fn export<const N: usize>(
        cycle: [i64; N],
        trace: u64,
        read: impl Fn(&Transitions) -> i128,
    ) -> CyclicSweeps<N> {
        let binding = Binding {
            stamp: Stamp {
                trace,
                ..WINDOW.stamp
            },
            count: N,
            ..WINDOW
        };
        let sweeps = core::array::from_fn(|lag| {
            let capture = Ordered::capture(binding, &lag_rows(cycle, lag)).unwrap();
            read(capture.read(Some(binding)).unwrap())
        });
        CyclicSweeps { binding, sweeps }
    }

    fn direct(cycle: &[i64], lag: usize) -> i128 {
        cycle
            .iter()
            .zip(cycle.iter().cycle().skip(lag))
            .map(|(&a, &b)| (i128::from(a) - i128::from(b)).pow(2))
            .sum()
    }

    let odd = [0, 1, -1, 2, 3];
    let closed = export(odd, 1, |block| close_sweep(block).unwrap());
    for lag in 0..odd.len() {
        assert_eq!(
            closed.distance(Some(closed.binding), lag, None),
            Some(direct(&odd, lag)),
        );
    }
    let unclosed = export(odd, 1, Transitions::signed_sweep);
    assert_ne!(
        unclosed.distance(Some(unclosed.binding), 2, None),
        Some(direct(&odd, 2)),
    );

    let repeating = [2, -1, -1, 2, -1, -1];
    let other = [3, -2, 0, 1, 0, -2];
    let a = export(repeating, 2, |block| close_sweep(block).unwrap());
    let b = export(other, 3, |block| close_sweep(block).unwrap());
    assert_eq!(a.sweeps, b.sweeps);
    for lag in [0, 2, 4] {
        assert_eq!(direct(&repeating, lag), direct(&other, lag));
    }
    let mut saved = None;
    for (cycle, receipt, expected) in [(repeating, a, 0), (other, b, 24)] {
        let binding = receipt.binding;
        let current = Some(binding);
        let steps = Ordered::capture(binding, &lag_rows(cycle, 1)).unwrap();
        let anchor = lag_one(steps.read(current).unwrap()).unwrap();
        let one = Some((binding, 1, anchor));
        let pairs = Sealed::capture(binding, &lag_rows(cycle, 3)).unwrap();
        let three = Some((binding, 3, pairs.gram.project(1, -1).unwrap()));
        for lag in 0..cycle.len() {
            let actual = Some(direct(&cycle, lag));
            assert_eq!(receipt.distance(current, lag, one), actual);
            assert_eq!(receipt.distance(current, lag, three), actual);
            assert_eq!(
                receipt.distance(current, lag, None),
                actual.filter(|_| lag % 2 == 0),
            );
        }
        assert_eq!(receipt.distance(current, 3, one), Some(expected));
        assert_eq!(receipt.within(current, 3, one, (0, 0)), Some(expected == 0));
        assert_eq!(receipt.within(current, 3, None, (0, 0)), None);
        assert_eq!(receipt.distance(None, 3, one), None);
        if let Some(unbound) = saved {
            assert_eq!(receipt.distance(current, 3, Some(unbound)), None);
            assert_eq!(receipt.within(current, 3, one, (23, 24)), None);
        }
        saved = one;
    }

    let overflow = CyclicSweeps {
        binding: Binding { count: 3, ..WINDOW },
        sweeps: [0, i128::MIN, 0],
    };
    assert_eq!(overflow.distance(Some(overflow.binding), 2, None), None);
}
