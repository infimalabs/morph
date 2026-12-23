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

// For z_i=(i,y_i), place the saved y-step energy on the cheapest or
// dearest edges first. Only the two boundary capacities can be smaller.
fn tick_sweep_cap(k: i128, yy: i128, motion: &Transitions, cap: i128) -> Option<bool> {
    let ((0, start), (end, last)) = motion.endpoints()? else {
        return None;
    };
    if k < 2 || i128::from(end) != k || motion.project(1, 0)? != k {
        return None;
    }
    let (start, last) = (i128::from(start), i128::from(last));
    let energy = motion.project(0, 1)?;
    if energy == 0 {
        return Some(yy - start * start <= cap);
    }
    let interior = yy - start * start - last * last;
    let radius = interior.checked_isqrt()?;
    let step = i128::try_from(motion.peak_squared_step()? - 1).ok()?;
    let max_jump = step.isqrt();
    let base = (yy - last * last)
        .checked_add(interior)?
        .checked_sub((k - 1).checked_mul(last * last)?)?;

    // Sum i(i+1) for i in 0..m. All indices fit the verified i64 endpoint.
    let prefix = |m: i128| (m * (m - 1)).checked_mul(m + 1).map(|v| v / 3);
    let bound = |latest: bool| {
        let endpoint = if latest { last } else { start };
        let used = max_jump.min(endpoint.abs() + radius).pow(2);
        let remaining = energy - used;
        let full = (remaining / step).min(k - 2);
        let rest = remaining - full * step;
        // After all the interior edges, the remainder goes on the far end.
        let (lo, hi, next) = if latest {
            (k - 1 - full, k - 1, k - 2 - full)
        } else {
            (1, 1 + full, 1 + full)
        };
        let boundary = if latest { (k - 1) * k } else { 0 };
        base.checked_add(boundary.checked_mul(used)?)?
            .checked_add((prefix(hi)? - prefix(lo)?).checked_mul(step)?)?
            .checked_add((next * (next + 1)).checked_mul(rest)?)
    };
    if bound(false).is_some_and(|lower| cap < lower) {
        return Some(false);
    }
    (bound(true)? <= cap).then_some(true)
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

    if let Some(upper) = all_pairs_bill(&raw.gram, axes) {
        if count == 2 || upper <= cap {
            return Some(upper <= cap);
        }
        let (first, last) = motion?.endpoints()?;
        if let Some(edge) = sweep_edge_bill(first, last)
            && (count == 3 || upper - edge <= cap)
        {
            return Some(upper - edge <= cap);
        }
    }
    tick_sweep_cap((count - 1) as i128, axes.1, motion?, cap)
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

    let paths = [
        [0, 1, -1, 0, 0, 0],
        [0, 0, 1, -1, 0, 0],
        [0, 0, 0, 1, -1, 0],
    ]
    .map(|ys| std::array::from_fn::<_, 6, _>(|i| (i as i64, ys[i])));
    let captures = paths.map(turn_captures);
    let (left_g, left_m) = &captures[0];
    for (raw, motion) in &captures {
        assert_eq!(raw.gram, left_g.gram);
        assert_eq!(motion.motion, left_m.motion);
        let current = Some(raw.binding);
        let decide = |limit| saved_sweep_cap(raw, Some(motion), current, limit);
        assert_eq!(decide(17), Some(false));
        for limit in [18, CAP, 77] {
            assert_eq!(decide(limit), None);
        }
        assert_eq!(decide(78), Some(true));
        assert_eq!(saved_sweep_cap(raw, None, current, 78), None);
        assert_eq!(saved_sweep_cap(raw, None, current, CAP), None);
        assert_eq!(
            saved_sweep_cap(raw, None, current, ALL_PAIRS_CAP),
            Some(true)
        );
        assert_eq!(saved_sweep_cap(raw, None, current, ALL_PAIRS_CAP - 1), None);
        assert_eq!(saved_sweep_cap(raw, None, None, ALL_PAIRS_CAP), None);
    }
    let [(left_g, _), (_, right_m), _] = captures;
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

    for (pairs, exact) in paths.into_iter().zip([18, 42, 78]) {
        let within = exact <= CAP;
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
    check_tick_sweep_caps();
}

fn check_tick_sweep_caps() {
    let pairs = [(0, 0), (2, 0), (4, 0), (5, 1), (6, -1), (5, 0)];
    let (raw, ordered) = turn_captures(pairs);
    assert_eq!(ordered.motion.peak_squared_step(), Some(5));
    assert_eq!(ordered.motion.project(1, 0), Some(11));
    assert_eq!(direct_sweep_integral(&pairs), 162);
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), Some(raw.binding), 78),
        None
    );

    // Neither bound may contradict direct integration at the two adjacent caps.
    for mut code in 0..5_i64.pow(6) {
        let pairs = std::array::from_fn::<_, 6, _>(|i| {
            let y = code % 5 - 2;
            code /= 5;
            (i as i64, y)
        });
        let exact = direct_sweep_integral(&pairs);
        let (raw, ordered) = turn_captures(pairs);
        let yy = raw.gram.project(0, 1).unwrap();
        let decide = |limit| tick_sweep_cap(5, yy, &ordered.motion, limit);
        assert_ne!(decide(exact - 1), Some(true));
        assert_ne!(decide(exact), Some(false));
    }
    // On a line every increment exhausts its capacity, even on a flat trace.
    for slope in -2..=2 {
        let pairs = std::array::from_fn::<_, 6, _>(|i| (i as i64, slope * i as i64 - 1));
        let exact = direct_sweep_integral(&pairs);
        let (raw, ordered) = turn_captures(pairs);
        let decide = |limit| saved_sweep_cap(&raw, Some(&ordered), Some(raw.binding), limit);
        assert_eq!(decide(exact - 1), Some(false));
        assert_eq!(decide(exact), Some(true));
        assert_eq!(saved_sweep_cap(&raw, Some(&ordered), None, exact), None);
    }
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

    // The all-pairs product overflows, but the tick-axis upper bound fits.
    let h = 1_i64 << 60;
    let pairs = std::array::from_fn::<_, 8, _>(|i| (i as i64, if i == 6 { h } else { 0 }));
    let (raw, ordered) = turn_captures(pairs);
    let exact = direct_sweep_integral(&pairs);
    let current = Some(raw.binding);
    assert_eq!(saved_sweep_cap(&raw, None, current, exact), None);
    assert_eq!(
        saved_sweep_cap(&raw, Some(&ordered), current, exact),
        Some(true)
    );

    // Here even the weighted upper bound overflows. The lower still rejects.
    let pairs = [(0, 0), (1, 2 * h), (2, 0), (3, 0), (4, 0), (5, 0)];
    let (raw, ordered) = turn_captures(pairs);
    let exact = direct_sweep_integral(&pairs);
    let decide = |limit| saved_sweep_cap(&raw, Some(&ordered), Some(raw.binding), limit);
    assert_eq!(decide(exact - 1), Some(false));
    assert_eq!(decide(exact), None);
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

// Compare bills for equal-cost simultaneous transfers. The current binding
// must certify a complete ring, including the last-to-first seam.
#[derive(Debug, PartialEq)]
struct Transfer {
    positive_vs_negative: core::cmp::Ordering,
    best_vs_idle: Option<core::cmp::Ordering>,
}

fn closed_signal_steps(block: &Transitions) -> Option<i128> {
    let ((_, first), (_, last)) = block.endpoints()?;
    let seam = i128::from(first) - i128::from(last);
    block.project(0, 1)?.checked_add(seam.checked_pow(2)?)
}

fn compare_transfers(
    loads: &Ordered,
    ring: Option<Binding>,
    (p, d): (u64, u64),
    lag_two: Option<(Binding, i128)>, // verified D₂ of the second channel
) -> Option<Transfer> {
    use core::cmp::Ordering::{Equal, Less};

    let block = loads.read(ring)?;
    if d == 0 || lag_two.is_some_and(|(binding, q)| binding != loads.binding || q < 0) {
        return None;
    }
    let sweep = close_sweep(block)?;
    let vs_idle = || {
        if p == 0 || loads.binding.count <= 2 {
            return Some(Equal);
        }
        let p = i128::from(p);
        let saving = sweep.checked_abs()?.checked_mul(2 * i128::from(d))?;
        if let Some(v) = closed_signal_steps(block) {
            if v == 0 {
                return Some(Equal);
            }
            // On a nonconstant ring Q < 4V, even at the certificate boundary.
            if v.checked_mul(4 * p).is_some_and(|max| max <= saving) {
                return Some(Less);
            }
        }
        Some(lag_two?.1.checked_mul(p)?.cmp(&saving))
    };
    Some(Transfer {
        positive_vs_negative: if p == 0 { Equal } else { 0.cmp(&sweep) },
        best_vs_idle: vs_idle(),
    })
}

// Fixture source: pair the signal with its successor, not the load.
fn signal_lag_two<const N: usize>(pairs: [Pair; N], binding: Binding) -> Option<(Binding, i128)> {
    let rows = lag_rows(pairs.map(|(_, y)| y), 1);
    let signal = Ordered::capture(binding, &rows).ok()?;
    Some((binding, close_sweep(&signal.motion)?.checked_mul(-2)?))
}

// Small direct oracle: all neighbors come from the unchanged input.
// Compare bills multiplied by d² and independently check conservation.
fn edited_bill(pairs: &[Pair], p: i128, d: i128) -> i128 {
    let n = pairs.len();
    let mut total = 0;
    let mut bill = 0;
    for (i, &(x, _)) in pairs.iter().enumerate() {
        let left = pairs[(i + n - 1) % n].1;
        let right = pairs[(i + 1) % n].1;
        let next = d * i128::from(x) + p * (i128::from(left) - i128::from(right));
        total += next;
        bill += next * next;
    }
    let original: i128 = pairs.iter().map(|&(x, _)| i128::from(x)).sum();
    assert_eq!(total, d * original);
    bill
}

fn check_ring<const N: usize>(pairs: [Pair; N]) {
    let loads = super::ordered_track(pairs);
    let ring = Some(loads.binding);
    let q = signal_lag_two(pairs, loads.binding).unwrap();
    for (p, d) in [(0, 1), (1, 6), (3, 4), (1, 1), (2, 1)] {
        let positive = edited_bill(&pairs, p, d);
        let negative = edited_bill(&pairs, -p, d);
        let idle = edited_bill(&pairs, 0, d);
        let expected = Transfer {
            positive_vs_negative: positive.cmp(&negative),
            best_vs_idle: Some(positive.min(negative).cmp(&idle)),
        };
        let gain = (p as u64, d as u64);
        let saved = compare_transfers(&loads, ring, gain, None).unwrap();
        assert_eq!(saved.positive_vs_negative, expected.positive_vs_negative);
        if saved.best_vs_idle.is_some() {
            assert_eq!(saved, expected);
        }
        let exact = compare_transfers(&loads, ring, gain, Some(q));
        assert_eq!(exact, Some(expected));
    }
}

#[test]
fn a_preferred_transfer_can_still_raise_squared_load() {
    use core::cmp::Ordering::{Equal, Greater, Less};

    let [a, b] = [
        [1_i64, -1, 0, 1, 0, -1, 0, 0, 0],
        [1_i64, -1, 0, 1, 0, 0, -1, 0, 0],
    ]
    .map(|xs| xs.map(|x| (x, x.checked_mul(x).unwrap())));
    let [(ga, left), (gb, right)] = [a, b].map(turn_captures);
    assert_eq!(ga.gram, gb.gram);
    assert_eq!(left.motion, right.motion);
    for (pairs, loads, q, bill, result) in [(a, left, 4, 52, Less), (b, right, 6, 70, Greater)] {
        let ring = Some(loads.binding);
        assert_eq!(close_sweep(&loads.motion), Some(2));
        assert_eq!(closed_signal_steps(&loads.motion), Some(6));
        let exact = signal_lag_two(pairs, loads.binding);
        assert_eq!(exact, Some((loads.binding, q)));
        assert_eq!(edited_bill(&pairs, 0, 4), 64);
        assert_eq!(edited_bill(&pairs, 3, 4), bill);
        let compare = |g, extra| compare_transfers(&loads, ring, g, extra).unwrap();
        assert_eq!(compare((1, 6), None).best_vs_idle, Some(Less));
        assert_eq!(compare((3, 4), None).positive_vs_negative, Less);
        assert_eq!(compare((3, 4), None).best_vs_idle, None);
        assert_eq!(compare((3, 4), exact).best_vs_idle, Some(result));
        if pairs == a {
            assert_eq!(compare((1, 1), exact).best_vs_idle, Some(Equal));
        }
        let mut other = loads.binding;
        other.stamp.trace += 1;
        let stale = Some((other, q));
        assert_eq!(compare_transfers(&loads, ring, (3, 4), stale), None);
        assert_eq!(compare_transfers(&loads, None, (1, 6), exact), None);
        assert_eq!(compare_transfers(&loads, ring, (1, 0), exact), None);
        check_ring(pairs);
        let mut reverse = pairs;
        reverse.reverse();
        check_ring(reverse);
    }

    check_ring([(1, -1)]);
    check_ring([(1, 2), (2, -3)]);
    for code in 0..9_usize.pow(4) {
        let mut digits = code;
        check_ring(core::array::from_fn::<_, 4, _>(|_| {
            let pair = ((digits % 3) as i64 - 1, (digits / 3 % 3) as i64 - 1);
            digits /= 9;
            pair
        }));
    }
    let empty = super::ordered_track([]);
    let invalid = compare_transfers(&empty, Some(empty.binding), (1, 1), None);
    assert_eq!(invalid, None);
    let large = [(1, 0), (0, 1 << 45), (0, 0)];
    let loads = super::ordered_track(large);
    let q = signal_lag_two(large, loads.binding).unwrap();
    let verdict = compare_transfers(&loads, Some(loads.binding), (u64::MAX, 1), Some(q)).unwrap();
    assert_eq!(verdict.positive_vs_negative, Less);
    assert_eq!(verdict.best_vs_idle, None);
}

fn close_sweep(capture: &Transitions) -> Option<i128> {
    let ((a, b), (x, y)) = capture.endpoints()?;
    let seam = (i128::from(x) * i128::from(b)).checked_sub(i128::from(y) * i128::from(a))?;
    capture.signed_sweep().checked_add(seam)
}
