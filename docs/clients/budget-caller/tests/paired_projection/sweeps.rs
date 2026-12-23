use core::cmp::Ordering;

use morph::moment::{CaptureError, Gram, Transitions};

use super::{
    Binding, Ordered, Pair, Refusal, Row, Sealed, Stamp, WINDOW, row, square_norm, turn_captures,
};

#[path = "cyclic.rs"]
mod cyclic;
#[path = "two_transfers.rs"]
mod two_transfers;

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
    positive_vs_negative: Ordering,
    best_vs_idle: Idle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Idle {
    Ranked(Ordering),
    NoImprovement, // Could tie or cost more.
    Unknown,
}

impl Idle {
    fn improves(self) -> Option<bool> {
        match self {
            Self::Ranked(order) => Some(order.is_lt()),
            Self::NoImprovement => Some(false),
            Self::Unknown => None,
        }
    }
}

#[derive(Clone, Copy)]
enum SignalLaw {
    Binary,
    IntegerSquares,
}

const BINARY_SQUARE_PEAK: u128 = 4;

// For a verified binary ring, k counts runs of length at least two.
fn binary_run_bounds(n: i128, v: i128, ones: Option<i128>, min_one_runs: i128) -> (i128, i128) {
    if v == 0 {
        return (0, 0);
    }
    let Some(ones) = ones else {
        return (i128::from(n > v).max(min_one_runs), v.min(n - v));
    };
    let r = v / 2;
    let (one_extras, zero_extras) = (ones - r, n - ones - r);
    (
        i128::from(one_extras > 0).max(min_one_runs) + i128::from(zero_extras > 0),
        r.min(one_extras) + r.min(zero_extras),
    )
}

fn idle_from_bounds(lower: Option<Ordering>, upper: Option<Ordering>) -> Idle {
    use Idle::{NoImprovement, Ranked, Unknown};
    use Ordering::{Equal, Greater, Less};

    match (lower, upper) {
        (Some(Greater), _) => Ranked(Greater),
        (_, Some(Less)) => Ranked(Less),
        (Some(Equal), Some(Equal)) => Ranked(Equal),
        (Some(Equal), _) => NoImprovement,
        _ => Unknown,
    }
}

fn closed_signal_steps(block: &Transitions) -> Option<i128> {
    let ((_, first), (_, last)) = block.endpoints()?;
    let seam = i128::from(first) - i128::from(last);
    block.project(0, 1)?.checked_add(seam.checked_pow(2)?)
}

// Polarize the open steps, then add the seam once.
fn closed_step_product(block: &Transitions) -> Option<i128> {
    let (dx, dy) = super::displacement(block)?;
    let open = block
        .project(1, 1)?
        .checked_sub(block.project(1, 0)?)?
        .checked_sub(block.project(0, 1)?)?
        / 2;
    open.checked_add(dx.checked_mul(dy)?)
}

// Bound k = Q/2 from the products of x,y with the next and previous signals.
fn shifted_bounds(
    gram: &Gram,
    block: &Transitions,
    (x, y): (i128, i128),
    v: i128,
    sweep: i128,
) -> Option<(i128, i128)> {
    let xy = gram.project(1, 1)?.checked_sub(x)?.checked_sub(y)? / 2;
    let det = x.checked_mul(y)?.checked_sub(xy.checked_pow(2)?)?;
    if det == 0 {
        return None;
    }

    // The closed step product and sweep have the same parity; v is even.
    let h = closed_step_product(block)?;
    let next = xy.checked_add(sweep.checked_sub(h)? / 2)?;
    let prev = next.checked_sub(sweep)?;
    let lag = y - v / 2;

    // det*Y − (i,lag) adj(G) (j,lag)ᵀ. Only the off-diagonal
    // residual needs the unknown correction −det*k.
    let base = det
        .checked_mul(y)?
        .checked_sub(x.checked_mul(lag.checked_pow(2)?)?)?;
    let cross = xy.checked_mul(lag)?;
    let residual = |i: i128, j: i128| {
        base.checked_add(cross.checked_mul(i.checked_add(j)?)?)?
            .checked_sub(y.checked_mul(i)?.checked_mul(j)?)
    };
    let a = residual(next, next)?;
    let b = residual(prev, prev)?;
    let c = residual(next, prev)?;
    let radius = a.checked_mul(b)?.checked_isqrt()?;
    // 2c = a + b + Y*S², so c ≥ radius. Round inward.
    let low = c - radius;
    Some((
        low / det + i128::from(low % det != 0),
        c.checked_add(radius)? / det,
    ))
}

fn idle_from_products(
    gram: &Gram,
    block: &Transitions,
    steps: Option<i128>,
    sweep: i128,
    (p, d): (i128, i128),
    limit: Option<i128>,
) -> Option<Idle> {
    use Ordering::{Equal, Greater, Less};

    let x = gram.project(1, 0)?;
    let compare = |k: i128| Some(p.checked_mul(k)?.cmp(&limit?));
    // S² ≤ 2Xk. Keep the cancelled comparison if squaring S fails.
    let mut lower = if sweep == 0 {
        Some(Equal)
    } else {
        let cancelled = sweep
            .checked_abs()
            .and_then(|s| p.checked_mul(s))
            .zip((2 * d).checked_mul(x))
            .map(|(cost, saving)| cost.cmp(&saving));
        if cancelled == Some(Greater) {
            return Some(Idle::Ranked(Greater));
        }
        sweep
            .checked_pow(2)
            .and_then(|s| compare(1 + (s - 1).checked_div(x)? / 2))
            .or(cancelled)
    };
    let y = gram.project(0, 1)?;
    // 2Yk ≤ V(4Y−V). Each bound can settle the question independently.
    let mut upper = steps.and_then(|v| {
        let bound = v.checked_mul(y.checked_mul(4)?.checked_sub(v)?)?;
        compare(bound.checked_div(y)? / 2)
    });
    if lower != Some(Greater)
        && upper != Some(Less)
        && (lower, upper) != (Some(Equal), Some(Equal))
        && let Some(v) = steps
        && let Some((lo, hi)) = shifted_bounds(gram, block, (x, y), v, sweep)
    {
        lower = compare(lo).or(lower);
        upper = compare(hi).or(upper);
    }
    Some(idle_from_bounds(lower, upper))
}

fn compare_transfers(
    loads: &Ordered,
    ring: Option<Binding>,
    (p, d): (u64, u64),
    raw: Option<&Sealed>,
    lag_two: Option<(Binding, i128)>, // verified D₂ of the second channel
    signal_law: Option<(Binding, SignalLaw)>,
) -> Option<Transfer> {
    use Idle::Ranked;
    use Ordering::{Equal, Less};

    let block = loads.read(ring)?;
    if d == 0
        || raw.is_some_and(|capture| capture.binding != loads.binding)
        || lag_two.is_some_and(|(binding, q)| binding != loads.binding || q < 0 || q % 2 != 0)
        || signal_law.is_some_and(|(binding, _)| binding != loads.binding)
    {
        return None;
    }
    let sweep = close_sweep(block)?;
    let vs_idle = || {
        if p == 0 || loads.binding.count <= 2 {
            return Ranked(Equal);
        }
        let p = i128::from(p);
        let d = i128::from(d);
        let limit = sweep.checked_abs().and_then(|s| s.checked_mul(d));
        if let Some((_, q)) = lag_two {
            if sweep == 0 {
                return Ranked(q.cmp(&0));
            }
            if let (Some(cost), Some(limit)) = ((q / 2).checked_mul(p), limit) {
                return Ranked(cost.cmp(&limit));
            }
        }
        let steps = closed_signal_steps(block);
        let mut fallback = if sweep == 0 {
            Idle::NoImprovement
        } else {
            Idle::Unknown
        };
        if let Some(v) = steps {
            if v == 0 {
                return Ranked(Equal);
            }
            // On a nonconstant integer ring k = Q/2 ≤ 2V−1.
            if let Some(bound) = v.checked_mul(2).and_then(|k| p.checked_mul(k - 1))
                && limit.is_some_and(|limit| bound < limit)
            {
                return Ranked(Less);
            }
            let min_one_runs = match signal_law.map(|(_, law)| law) {
                Some(SignalLaw::Binary) => Some(0),
                // A change to or from a nonbinary square costs at least 1+9.
                Some(SignalLaw::IntegerSquares)
                    if block
                        .peak_squared_step()
                        .is_some_and(|peak| peak <= BINARY_SQUARE_PEAK) =>
                {
                    // A one-run contributes its first load minus its last.
                    Some((sweep.unsigned_abs() / 2) as i128)
                }
                _ => None,
            };
            if let Some(min_one_runs) = min_one_runs {
                let ones = raw.and_then(|capture| capture.gram.project(0, 1));
                let (low, high) =
                    binary_run_bounds(loads.binding.count as i128, v, ones, min_one_runs);
                let compare = |k| Some(p.checked_mul(k)?.cmp(&limit?));
                match idle_from_bounds(compare(low), compare(high)) {
                    ranked @ Ranked(_) => return ranked,
                    Idle::NoImprovement => fallback = Idle::NoImprovement,
                    Idle::Unknown => {}
                }
            }
        }
        raw.and_then(|raw| idle_from_products(&raw.gram, block, steps, sweep, (p, d), limit))
            .filter(|idle| *idle != Idle::Unknown)
            .unwrap_or(fallback)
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
    let (raw, loads) = turn_captures(pairs);
    let ring = Some(loads.binding);
    let q = signal_lag_two(pairs, loads.binding).unwrap();
    let binary = pairs.iter().all(|&(_, y)| y == 0 || y == 1);
    let law = if pairs.iter().all(|&(x, y)| x.checked_mul(x) == Some(y)) {
        if binary {
            let n = N as i128;
            let v = small_lag_distance(&pairs, 1);
            let k = small_lag_distance(&pairs, 2) / 2;
            let min_one_runs = close_sweep(&loads.motion).unwrap().abs() / 2;
            let ones = pairs.iter().map(|&(_, y)| i128::from(y)).sum();
            for population in [None, Some(ones)] {
                let (lo, hi) = binary_run_bounds(n, v, population, min_one_runs);
                assert!((lo..=hi).contains(&k));
            }
        }
        Some((loads.binding, SignalLaw::IntegerSquares))
    } else {
        binary.then_some((loads.binding, SignalLaw::Binary))
    };
    for (p, d) in [
        (0, 1),
        (1, 6),
        (1, 4),
        (1, 2),
        (3, 4),
        (1, 1),
        (3, 2),
        (2, 1),
        (3, 1),
    ] {
        let positive = edited_bill(&pairs, p, d);
        let negative = edited_bill(&pairs, -p, d);
        let idle = edited_bill(&pairs, 0, d);
        let order = positive.min(negative).cmp(&idle);
        let expected = Transfer {
            positive_vs_negative: positive.cmp(&negative),
            best_vs_idle: Idle::Ranked(order),
        };
        let gain = (p as u64, d as u64);
        for capture in [None, Some(&raw)] {
            let saved = compare_transfers(&loads, ring, gain, capture, None, law).unwrap();
            assert_eq!(saved.positive_vs_negative, expected.positive_vs_negative);
            if let Some(improves) = saved.best_vs_idle.improves() {
                assert_eq!(improves, order.is_lt());
            }
            if let Idle::Ranked(rank) = saved.best_vs_idle {
                assert_eq!(rank, order);
            }
            let exact = compare_transfers(&loads, ring, gain, capture, Some(q), law);
            assert_eq!(exact.as_ref(), Some(&expected));
        }
    }
}

fn small_lag_distance(pairs: &[Pair], lag: usize) -> i128 {
    pairs
        .iter()
        .enumerate()
        .map(|(i, &(_, y))| (i128::from(y) - i128::from(pairs[(i + lag) % pairs.len()].1)).pow(2))
        .sum()
}

fn check_binary_runs<const N: usize>() {
    // Bit k records a directly observed lag-two value for these counts.
    let mut observed = [[0_u16; 9]; 9];
    for word in 0..1_usize << N {
        let pairs = core::array::from_fn::<_, N, _>(|i| {
            let y = ((word >> i) & 1) as i64;
            (if i % 2 == 0 { y } else { -y }, y)
        });
        let v = small_lag_distance(&pairs, 1) as usize;
        let k = small_lag_distance(&pairs, 2) / 2;
        observed[v][word.count_ones() as usize] |= 1 << k;
        check_ring(pairs);
    }
    let interval = |(lo, hi): (i128, i128)| (2_u16 << hi) - (1_u16 << lo);
    for (v, populations) in observed.iter().enumerate() {
        let mut union = 0;
        for (ones, &mask) in populations.iter().enumerate() {
            if mask != 0 {
                let bounds = binary_run_bounds(N as i128, v as i128, Some(ones as i128), 0);
                assert_eq!(interval(bounds), mask);
                union |= mask;
            }
        }
        if union != 0 {
            assert_eq!(
                interval(binary_run_bounds(N as i128, v as i128, None, 0)),
                union
            );
        }
    }
}

fn check_binary_transfer(a: [Pair; 9], b: [Pair; 9]) {
    use Idle::{NoImprovement, Ranked, Unknown};
    use Ordering::{Equal, Greater, Less};

    for pairs in [a, b] {
        let (raw, loads) = turn_captures(pairs);
        let binding = loads.binding;
        let decide = |gain, capture, law| {
            compare_transfers(&loads, Some(binding), gain, capture, None, law)
                .map(|transfer| transfer.best_vs_idle)
        };
        let bits = Some((binding, SignalLaw::Binary));
        let squares = Some((binding, SignalLaw::IntegerSquares));
        let idle = edited_bill(&pairs, 0, 2);
        assert!(edited_bill(&pairs, 1, 2) < idle);
        assert!(edited_bill(&pairs, 3, 2) > idle);
        assert_eq!(decide((1, 2), None, bits), Some(Ranked(Less)));
        assert_eq!(decide((1, 2), None, squares), Some(Ranked(Less)));
        assert_eq!(decide((1, 2), Some(&raw), squares), Some(Ranked(Less)));
        assert_eq!(decide((3, 2), None, squares), Some(Unknown));
        assert_eq!(decide((3, 2), Some(&raw), bits), Some(Ranked(Greater)));
        assert_eq!(decide((3, 2), Some(&raw), squares), Some(Ranked(Greater)));
        assert_eq!(decide((3, 4), None, squares), Some(Unknown));
        assert_eq!(decide((3, 4), Some(&raw), squares), Some(Unknown));
        assert_eq!(decide((1, 1), Some(&raw), bits), Some(NoImprovement));
        assert_eq!(decide((3, 4), Some(&raw), bits), Some(Unknown));
        assert_eq!(decide((1, 6), None, None), Some(Ranked(Less)));
        let prefix = Binding {
            count: binding.count - 1,
            ..binding
        };
        for law in [SignalLaw::Binary, SignalLaw::IntegerSquares] {
            assert_eq!(decide((1, 2), Some(&raw), Some((prefix, law))), None);
        }
    }

    let mut nonbinary = a;
    nonbinary[3] = (-1, -1);
    let (raw_a, loads_a) = turn_captures(a);
    let (raw, loads) = turn_captures(nonbinary);
    assert_eq!(raw.gram, raw_a.gram);
    assert_eq!(loads.motion, loads_a.motion);
    let q = signal_lag_two(nonbinary, loads.binding);
    assert_eq!(q, Some((loads.binding, small_lag_distance(&nonbinary, 2))));
    assert!(edited_bill(&nonbinary, 1, 2) > edited_bill(&nonbinary, 0, 2));
    let decide = |lag| {
        compare_transfers(&loads, Some(loads.binding), (1, 2), Some(&raw), lag, None)
            .unwrap()
            .best_vs_idle
    };
    assert_eq!(decide(None), Unknown);
    assert_eq!(decide(q), Ranked(Greater));

    let pairs = [(1, 0), (0, 1), (0, 0)];
    let (_, loads) = turn_captures(pairs);
    assert_eq!(edited_bill(&pairs, 1, 1), edited_bill(&pairs, 0, 1));
    let tied = compare_transfers(
        &loads,
        Some(loads.binding),
        (1, 1),
        None,
        None,
        Some((loads.binding, SignalLaw::Binary)),
    )
    .unwrap();
    assert_eq!(tied.best_vs_idle, Ranked(Equal));
}

fn check_square_signal_transfers() {
    use Idle::{Ranked, Unknown};
    use Ordering::{Equal, Greater, Less};

    let saved = |gain, loads: &Ordered, law, lag| {
        let binding = loads.binding;
        compare_transfers(loads, Some(binding), gain, None, lag, Some((binding, law)))
            .unwrap()
            .best_vs_idle
    };
    let square = SignalLaw::IntegerSquares;
    let mut tied = [1_i64, -1, 0, 1, -1, 0].map(|x| (x, x * x));
    let mut bits = [(2, 1), (0, 1), (-2, 1), (0, 0), (0, 1), (0, 0)];
    for _ in 0..tied.len() {
        let a = super::ordered_track(tied);
        let b = super::ordered_track(bits);
        assert_eq!(
            closed_signal_steps(&a.motion),
            closed_signal_steps(&b.motion)
        );
        assert_eq!(close_sweep(&a.motion), close_sweep(&b.motion));
        assert_eq!(small_lag_distance(&tied, 2), 4);
        assert_eq!(small_lag_distance(&bits, 2), 2);
        assert_eq!(edited_bill(&tied, 2, 1), edited_bill(&tied, 0, 1));
        assert!(edited_bill(&bits, 2, 1) < edited_bill(&bits, 0, 1));
        assert_eq!(saved((2, 1), &a, square, None), Ranked(Equal));
        assert_eq!(saved((2, 1), &b, SignalLaw::Binary, None), Unknown);
        let exact = signal_lag_two(bits, b.binding);
        assert_eq!(saved((2, 1), &b, SignalLaw::Binary, exact), Ranked(Less));
        tied.rotate_left(1);
        bits.rotate_left(1);
    }

    let constant = [(2, 4); 3];
    let loads = super::ordered_track(constant);
    assert_eq!(edited_bill(&constant, 1, 2), edited_bill(&constant, 0, 2));
    assert_eq!(saved((1, 2), &loads, square, None), Ranked(Equal));

    const PEAK_BOUNDARY_SITES: usize = 21;
    let mut boundary = [(0, 0); PEAK_BOUNDARY_SITES];
    boundary[..4].copy_from_slice(&[(1, 1), (2, 4), (1, 1), (-1, 1)]);
    let loads = super::ordered_track(boundary);
    assert_eq!(loads.motion.peak_squared_step(), Some(10));
    assert_eq!(closed_signal_steps(&loads.motion), Some(20));
    assert_eq!(close_sweep(&loads.motion), Some(2));
    assert_eq!(small_lag_distance(&boundary, 2), 28);
    let denominator = 2_i128;
    let preferred = edited_bill(&boundary, 1, denominator);
    assert_eq!(preferred, 12 * denominator.pow(2));
    assert_eq!(
        edited_bill(&boundary, 0, denominator),
        7 * denominator.pow(2)
    );
    let exact = signal_lag_two(boundary, loads.binding);
    assert_eq!(exact, Some((loads.binding, 28)));
    assert_eq!(saved((1, 2), &loads, square, None), Unknown);
    assert_eq!(saved((1, 2), &loads, square, exact), Ranked(Greater));

    const SIGNED_SITES: usize = 5;
    let alphabet = [-1_i64, 0, 1];
    let words = alphabet.len().pow(SIGNED_SITES as u32);
    for mut word in 0..words {
        let pairs = core::array::from_fn::<_, SIGNED_SITES, _>(|_| {
            let x = alphabet[word % alphabet.len()];
            word /= alphabet.len();
            (x, x * x)
        });
        check_ring(pairs);
    }
}

fn check_saved_ring_axes() {
    use Idle::{NoImprovement, Ranked, Unknown};
    use Ordering::{Equal, Greater, Less};

    let pairs = [(0, 1), (-2, 0), (0, -1), (2, 0)];
    let compare = |pairs, gain| {
        let (raw, loads) = turn_captures(pairs);
        compare_transfers(&loads, Some(loads.binding), gain, Some(&raw), None, None)
            .unwrap()
            .best_vs_idle
    };
    for (gain, order) in [((3, 2), Less), ((2, 1), Equal), ((3, 1), Greater)] {
        assert_eq!(compare(pairs, gain), Ranked(order));
    }
    check_ring(pairs);

    // The axes allow k=3..6. The shifted products leave only k=4.
    let mixed = [(-1, 2), (-3, 1), (-2, 0), (1, 1)];
    for (p, bill) in [(3, 9), (4, 15), (5, 25)] {
        assert_eq!(edited_bill(&mixed, p, 2), 4 * bill);
        assert_eq!(compare(mixed, (p as u64, 2)), Ranked(bill.cmp(&15)));
    }
    check_ring(mixed);

    // Scaling both channels makes the residual product overflow. The
    // direction, a cheaper saving certificate and an exact Q still work.
    let scaled = mixed.map(|(x, y)| (x << 10, y << 10));
    assert_eq!(compare(scaled, (2, 1)), Unknown);
    assert_eq!(compare(scaled, (1, 1)), Ranked(Less));
    check_ring(scaled);

    // Constant offsets preserve the edit and sweep, but loosen just
    // one bound. Equality in the other does not prove the tie.
    let shift_x = |c: i64| pairs.map(|(x, y)| (x + c, y));
    let shift_y = |c: i64| pairs.map(|(x, y)| (x, y + c));
    assert_eq!(compare(shift_x(1), (2, 1)), Unknown);
    assert_eq!(compare(shift_y(1), (2, 1)), NoImprovement);
    // Overflow the X product, then the Y product. The opposite side survives.
    assert_eq!(compare(shift_x(1 << 62), (3, 2)), Ranked(Less));
    assert_eq!(compare(shift_y(1 << 61), (2, 1)), NoImprovement);
    assert_eq!(compare(shift_y(1 << 61), (3, 1)), Ranked(Greater));
    assert_eq!(compare(shift_y(1 << 61), (1, 2)), Ranked(Less));

    let rings = [1, -1].map(|s| [(0, 0), (0, s), (0, 0), (0, 1), (1, 0), (0, 1)]);
    let [(ga, a), (gb, b)] = rings.map(turn_captures);
    assert_eq!(ga.gram, gb.gram);
    assert_eq!(a.motion, b.motion);
    for (rows, raw, loads, bill) in [(rings[0], ga, a, 1), (rings[1], gb, b, 9)] {
        assert_eq!(edited_bill(&rows, 0, 1), 1);
        assert_eq!(edited_bill(&rows, 1, 1), bill);
        let ring = Some(loads.binding);
        for capture in [None, Some(&raw)] {
            let saved = compare_transfers(&loads, ring, (1, 1), capture, None, None).unwrap();
            assert_eq!(saved.best_vs_idle, NoImprovement);
            assert_eq!(saved.best_vs_idle.improves(), Some(false));
        }
        check_ring(rows);
    }
}

#[test]
fn a_preferred_transfer_can_still_raise_squared_load() {
    use Idle::{Ranked, Unknown};
    use Ordering::{Equal, Greater, Less};

    check_saved_ring_axes();

    let [a, b] = [
        [1_i64, -1, 0, 1, 0, -1, 0, 0, 0],
        [1_i64, -1, 0, 1, 0, 0, -1, 0, 0],
    ]
    .map(|xs| xs.map(|x| (x, x.checked_mul(x).unwrap())));
    check_binary_transfer(a, b);
    check_square_signal_transfers();
    check_binary_runs::<1>();
    check_binary_runs::<2>();
    check_binary_runs::<3>();
    check_binary_runs::<4>();
    check_binary_runs::<5>();
    check_binary_runs::<6>();
    check_binary_runs::<7>();
    check_binary_runs::<8>();
    let [(ga, left), (gb, right)] = [a, b].map(turn_captures);
    assert_eq!(ga.gram, gb.gram);
    assert_eq!(left.motion, right.motion);
    for (pairs, mut raw, loads, q, bill, result) in
        [(a, ga, left, 4, 52, Less), (b, gb, right, 6, 70, Greater)]
    {
        let ring = Some(loads.binding);
        assert_eq!(close_sweep(&loads.motion), Some(2));
        assert_eq!(closed_signal_steps(&loads.motion), Some(6));
        let exact = signal_lag_two(pairs, loads.binding);
        assert_eq!(exact, Some((loads.binding, q)));
        assert_eq!(edited_bill(&pairs, 0, 4), 64);
        assert_eq!(edited_bill(&pairs, 3, 4), bill);
        let compare =
            |g, extra| compare_transfers(&loads, ring, g, Some(&raw), extra, None).unwrap();
        let steps = |g| compare_transfers(&loads, ring, g, None, None, None).unwrap();
        assert_eq!(steps((1, 6)).best_vs_idle, Ranked(Less));
        assert_eq!(steps((1, 4)).best_vs_idle, Unknown);
        assert_eq!(compare((1, 4), None).best_vs_idle, Ranked(Less));
        assert_eq!(compare((3, 11), None).best_vs_idle, Ranked(Less));
        assert!(edited_bill(&pairs, 3, 11) < edited_bill(&pairs, 0, 11));
        assert_eq!(compare((3, 4), None).positive_vs_negative, Less);
        assert_eq!(compare((3, 4), None).best_vs_idle, Unknown);
        assert_eq!(compare((3, 4), exact).best_vs_idle, Ranked(result));
        if pairs == a {
            assert_eq!(compare((1, 1), exact).best_vs_idle, Ranked(Equal));
        }
        let mut other = loads.binding;
        other.stamp.trace += 1;
        let stale = Some((other, q));
        assert_eq!(
            compare_transfers(&loads, ring, (3, 4), None, stale, None),
            None
        );
        let odd = Some((loads.binding, 5));
        assert_eq!(
            compare_transfers(&loads, ring, (3, 4), None, odd, None),
            None
        );
        assert_eq!(
            compare_transfers(&loads, None, (1, 6), None, exact, None),
            None
        );
        assert_eq!(
            compare_transfers(&loads, ring, (1, 0), None, exact, None),
            None
        );
        raw.binding = other;
        let invalid = compare_transfers(&loads, ring, (1, 6), Some(&raw), exact, None);
        assert_eq!(invalid, None);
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
    let invalid = compare_transfers(&empty, Some(empty.binding), (1, 1), None, None, None);
    assert_eq!(invalid, None);
    let large = [(1, 0), (0, 1 << 45), (0, 0)];
    let loads = super::ordered_track(large);
    let q = signal_lag_two(large, loads.binding).unwrap();
    let verdict = compare_transfers(
        &loads,
        Some(loads.binding),
        (u64::MAX, 1),
        None,
        Some(q),
        None,
    )
    .unwrap();
    assert_eq!(verdict.positive_vs_negative, Less);
    assert_eq!(verdict.best_vs_idle, Unknown);
}

fn close_sweep(capture: &Transitions) -> Option<i128> {
    let ((a, b), (x, y)) = capture.endpoints()?;
    let seam = (i128::from(x) * i128::from(b)).checked_sub(i128::from(y) * i128::from(a))?;
    capture.signed_sweep().checked_add(seam)
}
