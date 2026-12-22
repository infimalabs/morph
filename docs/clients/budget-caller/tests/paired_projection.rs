use core::cmp::Ordering;

use morph::moment::{CaptureError, Gram, Transitions};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stamp {
    trace: u64,
    calibration: u64, // includes channel order, units and equal cadence
    frame: u64,
    origin: Pair,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Binding {
    stamp: Stamp,
    first_tick: usize,
    count: usize,
}

type Pair = (i64, i64);
type Sample = (usize, i64);
type Row = (Option<Sample>, Option<Sample>);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Refusal {
    Missing,
    Misaligned,
}

impl Binding {
    fn pairs(
        self,
        rows: &[Row],
    ) -> Result<impl Iterator<Item = Result<Pair, Refusal>>, CaptureError<Refusal>> {
        if rows.len() != self.count {
            return Err(CaptureError::Pair(Refusal::Missing));
        }
        Ok(rows.iter().enumerate().map(move |(i, &row)| {
            let (Some((tx, x)), Some((ty, y))) = row else {
                return Err(Refusal::Missing);
            };
            if tx != ty || Some(tx) != self.first_tick.checked_add(i) {
                return Err(Refusal::Misaligned);
            }
            Ok((x, y))
        }))
    }

    fn then(self, next: Self) -> Option<Self> {
        if self.stamp != next.stamp || self.first_tick.checked_add(self.count)? != next.first_tick {
            return None;
        }
        Some(Self {
            count: self.count.checked_add(next.count)?,
            ..self
        })
    }
}

struct Sealed {
    binding: Binding,
    gram: Gram,
}

impl Sealed {
    fn capture(binding: Binding, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        let gram = Gram::capture(binding.pairs(rows)?)?;
        Ok(Self { binding, gram })
    }

    fn above(&self, current: Binding, (u, v): Pair, (num, den): (i128, i128)) -> Option<bool> {
        if current != self.binding {
            return None;
        }
        above_limit(self.gram.project(u, v)?, (u, v), (num, den))
    }
}

fn above_limit(bill: i128, (u, v): Pair, (num, den): (i128, i128)) -> Option<bool> {
    if den <= 0 || (u, v) == (0, 0) {
        return None;
    }
    let norm = square_norm((u, v))?;
    Some(bill.checked_mul(den)? > num.checked_mul(norm)?)
}

struct Ordered {
    binding: Binding,
    motion: Transitions,
}

impl Ordered {
    fn capture(binding: Binding, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        let motion = Transitions::capture(binding.pairs(rows)?)?;
        Ok(Self { binding, motion })
    }

    fn join(&self, next: &Self) -> Option<Self> {
        let binding = self.binding.then(next.binding)?;
        let motion = self.motion.join(&next.motion)?;
        Some(Self { binding, motion })
    }

    fn read(&self, current: Option<Binding>) -> Option<&Transitions> {
        (current == Some(self.binding)).then_some(&self.motion)
    }
}

const WINDOW: Binding = Binding {
    stamp: Stamp {
        trace: 1,
        calibration: 1,
        frame: 1,
        origin: (0, 0),
    },
    first_tick: 0,
    count: 2,
};

fn row(tick: usize, (x, y): Pair) -> Row {
    (Some((tick, x)), Some((tick, y)))
}

fn raw_bill(pairs: &[Pair], (u, v): Pair) -> i128 {
    pairs
        .iter()
        .map(|&(x, y)| (i128::from(u) * i128::from(x) + i128::from(v) * i128::from(y)).pow(2))
        .sum()
}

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

#[test]
fn changed_projection_after_expiry() {
    let directions = [(1, 1), (1, -1), (-2, 3)];
    let (sealed, bills) = {
        let pairs = [(1, 2), (-3, -4)];
        let rows = [row(0, pairs[0]), row(1, pairs[1])];
        let bills = directions.map(|direction| raw_bill(&pairs, direction));
        (Sealed::capture(WINDOW, &rows).unwrap(), bills)
    };
    assert_eq!(bills, [58, 2, 52]);
    for (direction, bill) in directions.into_iter().zip(bills) {
        assert_eq!(sealed.gram.project(direction.0, direction.1), Some(bill));
    }
    assert_eq!(sealed.above(WINDOW, (1, 1), (5, 2)), Some(true));
    assert_eq!(sealed.above(WINDOW, (1, -1), (5, 2)), Some(false));
    assert_eq!(sealed.above(WINDOW, (1, -1), (1, 1)), Some(false));
    assert_eq!(sealed.above(WINDOW, (0, 0), (1, 1)), None);
    assert_eq!(sealed.above(WINDOW, (1, 1), (1, 0)), None);
    let recalibrated = Binding {
        stamp: Stamp {
            calibration: 2,
            ..WINDOW.stamp
        },
        ..WINDOW
    };
    assert_eq!(sealed.above(recalibrated, (1, 1), (5, 2)), None);
}

#[test]
fn incomplete_or_overflowed_window_cannot_decide() {
    let first = row(0, (1, 2));
    for (rows, expected) in [
        ([first, (Some((1, 3)), None)], Refusal::Missing),
        ([first, (Some((1, 3)), Some((2, 4)))], Refusal::Misaligned),
        ([first, row(0, (3, 4))], Refusal::Misaligned),
    ] {
        assert_eq!(
            Sealed::capture(WINDOW, &rows).err(),
            Some(CaptureError::Pair(expected))
        );
    }
    assert_eq!(
        Sealed::capture(WINDOW, &[first]).err(),
        Some(CaptureError::Pair(Refusal::Missing))
    );
    let min = i64::MIN;
    assert_eq!(
        Sealed::capture(WINDOW, &[row(0, (min, 0)), row(1, (min, 0))]).err(),
        Some(CaptureError::Overflow)
    );
    let one = Binding { count: 1, ..WINDOW };
    let sealed = Sealed::capture(one, &[row(0, (0, min))]).unwrap();
    assert_eq!(sealed.gram.project(1, 2), None);
    assert_eq!(sealed.above(one, (1, 2), (1, 1)), None);
    assert_eq!(sealed.above(one, (0, 1), (1, 2)), None);

    // Raw projection cancels before squaring. The doubled mixed term overflows.
    let big = i64::MAX;
    let cancelling = Sealed::capture(WINDOW, &[row(0, (big, big)), row(1, (big, big))]).unwrap();
    assert_eq!(raw_bill(&[(big, big); 2], (1, -1)), 0);
    assert_eq!(cancelling.gram.project(1, -1), None);
}

fn jerk([a, b, c, d]: [i64; 4]) -> i64 {
    d - 3 * c + 3 * b - a
}

#[test]
fn equal_acceleration_energies_can_hide_sampled_jerk() {
    // Each column holds signed positions of one component at four unit ticks.
    let (a, b, direct) = {
        let positions_a = [[0, 0, -1, -2], [0, 0, 0, 2]];
        let positions_b = [[0, 0, 1, 4], [0, 0, 0, 0]];
        let direct =
            [positions_a, positions_b].map(|p| p.map(jerk).map(|j| j * j).iter().sum::<i64>());
        let capture = |positions: [[i64; 4]; 2]| {
            let rows = positions.map(|[a, b, c, d]| (c - 2 * b + a, d - 2 * c + b));
            Sealed::capture(WINDOW, &[row(0, rows[0]), row(1, rows[1])]).unwrap()
        };
        (capture(positions_a), capture(positions_b), direct)
    };
    for model in [&a, &b] {
        assert_eq!(model.gram.project(1, 0), Some(1));
        assert_eq!(model.gram.project(0, 1), Some(4));
    }
    assert_eq!(direct, [5, 1]);
    assert_eq!(
        [a.gram.project(-1, 1), b.gram.project(-1, 1)],
        direct.map(|bill| Some(i128::from(bill)))
    );
    assert_eq!(
        [a.gram.project(1, 1), b.gram.project(1, 1)],
        [Some(5), Some(9)]
    );
    // The raw limit is 3; for (-1, 1) the normalized limit is 3/2.
    assert_eq!(a.above(WINDOW, (-1, 1), (3, 2)), Some(true));
    assert_eq!(b.above(WINDOW, (-1, 1), (3, 2)), Some(false));
}

const DIRECTIONS: [Pair; 3] = [(1, 1), (1, -1), (-2, 3)];

struct RawMotion {
    projected: [i128; DIRECTIONS.len()],
    total: i128,
    peak: Option<u128>,
    turns: [i128; 2],
}

fn direct_motion(pairs: &[Pair]) -> RawMotion {
    let mut raw = RawMotion {
        projected: [0; DIRECTIONS.len()],
        total: 0,
        peak: None,
        turns: [0; 2],
    };
    for step in pairs.windows(2) {
        let (x, y) = step[0];
        let (s, t) = step[1];
        let (x, y, s, t) = (i128::from(x), i128::from(y), i128::from(s), i128::from(t));
        let squared_step = (s - x).pow(2) + (t - y).pow(2);
        raw.total += squared_step;
        raw.peak = raw.peak.max(Some(squared_step.unsigned_abs()));
        for (bill, (u, v)) in raw.projected.iter_mut().zip(DIRECTIONS) {
            let (u, v) = (i128::from(u), i128::from(v));
            *bill += ((u * s + v * t) - (u * x + v * y)).pow(2);
        }
        // Raw residuals against the independently rotated previous pair, ±90°.
        raw.turns[0] += (s + y).pow(2) + (t - x).pow(2);
        raw.turns[1] += (s - y).pow(2) + (t + x).pow(2);
    }
    raw
}

fn squared_changes(motion: &Transitions) -> i128 {
    trace(|u, v| motion.project(u, v)).unwrap()
}

fn motion_case(pairs: [Pair; 4], binding: Binding) -> (Ordered, Gram, RawMotion) {
    let raw = direct_motion(&pairs);
    let rows: [Row; 4] = std::array::from_fn(|tick| row(tick, pairs[tick]));
    let gram = Sealed::capture(binding, &rows).unwrap().gram;
    for (u, v) in DIRECTIONS {
        assert_eq!(gram.project(u, v), Some(raw_bill(&pairs, (u, v))));
    }
    let [left, right] = [
        Binding {
            count: 2,
            ..binding
        },
        Binding {
            first_tick: 2,
            count: 2,
            ..binding
        },
    ];
    let first = Ordered::capture(left, &rows[..2]).unwrap();
    let second = Ordered::capture(right, &rows[2..]).unwrap();
    (first.join(&second).unwrap(), gram, raw)
}

#[test]
fn order_peak_and_calibrated_direction_survive_join_after_expiry() {
    let binding = Binding { count: 4, ..WINDOW };
    let translated_binding = Binding {
        stamp: Stamp {
            origin: (-2, 0),
            ..WINDOW.stamp
        },
        ..binding
    };
    let (cases, closed, closed_turns) = {
        let (a, b, neg_a, neg_b) = ((1, 2), (2, 1), (-1, -2), (-2, -1));
        let first = [a, neg_a, b, neg_b];
        let reordered = [a, b, neg_a, neg_b];
        assert_eq!((first[0], first[3]), (reordered[0], reordered[3]));
        let mut reversed = first;
        reversed.reverse();
        let translated = first.map(|(x, y)| (x + 2, y));
        let closed = [a, neg_a, b, neg_b, a];
        let cases = [
            motion_case(first, binding),
            motion_case(reordered, binding),
            motion_case(reversed, binding),
            motion_case(translated, translated_binding),
        ];
        let turns = direct_motion(&closed).turns;
        (
            cases,
            Transitions::capture(closed.map(Ok::<_, Refusal>)).unwrap(),
            turns,
        )
    };

    let raw = cases.each_ref().map(|(_, _, raw)| raw);
    let gram = |i: usize| [(1, 0), (0, 1), (1, 1)].map(|(u, v)| cases[i].1.project(u, v).unwrap());
    assert_eq!(gram(0), [10, 10, 36]);
    assert_eq!(gram(0), gram(1));
    assert_eq!(gram(0), gram(2));
    assert_eq!(raw.map(|r| r.total), [58, 22, 58, 58]);
    assert_eq!(
        raw.map(|r| r.peak),
        [Some(20), Some(18), Some(20), Some(20)]
    );
    assert_eq!(
        raw.map(|r| r.turns),
        [[24, 36], [48, 12], [36, 24], [64, 52]]
    );
    let current = [binding, binding, binding, translated_binding];
    let motions: [&Transitions; 4] =
        std::array::from_fn(|i| cases[i].0.read(Some(current[i])).unwrap());
    assert_eq!(motions.map(Transitions::signed_sweep), [3, -9, -3, -3]);
    const PEAK_LIMIT: u128 = 19;
    const PROJECTION_LIMIT: i128 = 19;
    assert_eq!(
        motions.map(|m| m.peak_squared_step().is_some_and(|peak| peak <= PEAK_LIMIT)),
        [false, true, false, false],
    );
    for (motion, raw) in motions.into_iter().zip(raw) {
        assert_eq!(squared_changes(motion), raw.total);
        assert_eq!(motion.peak_squared_step(), raw.peak);
        assert_eq!(4 * motion.signed_sweep(), raw.turns[1] - raw.turns[0]);
        for ((u, v), bill) in DIRECTIONS.into_iter().zip(raw.projected) {
            let observed = motion.project(u, v).unwrap();
            assert_eq!(observed, bill);
            let direct = bill > PROJECTION_LIMIT * (i128::from(u).pow(2) + i128::from(v).pow(2));
            assert_eq!(
                above_limit(observed, (u, v), (PROJECTION_LIMIT, 1)),
                Some(direct),
            );
        }
    }
    let above =
        |i: usize, (u, v), limit| above_limit(motions[i].project(u, v).unwrap(), (u, v), limit);
    assert_eq!(above(0, (1, 1), (PROJECTION_LIMIT, 1)), Some(true));
    assert_eq!(above(1, (1, 1), (PROJECTION_LIMIT, 1)), Some(false));
    assert_eq!(above(0, (1, -1), (4, 1)), Some(false));
    assert_eq!(closed.signed_sweep(), 0);
    assert_eq!(closed_turns[0], closed_turns[1]);
}

#[test]
fn ordered_capture_and_all_split_points_keep_signed_endpoints() {
    let extreme = (i64::MIN, i64::MAX);
    let next = (i64::MIN + 1, i64::MAX - 2);
    let closed = [extreme, next, extreme];
    let rows: [Row; 3] = std::array::from_fn(|i| row(i, closed[i]));
    for pairs in [&closed[..0], &closed[..1], &closed[..2], &closed[..]] {
        let binding = Binding {
            count: pairs.len(),
            ..WINDOW
        };
        let rows = &rows[..pairs.len()];
        let expected = pairs.first().copied().zip(pairs.last().copied());
        let whole = Ordered::capture(binding, rows).unwrap();
        assert_eq!(whole.read(Some(binding)).unwrap().endpoints(), expected);
        for split in 0..=rows.len() {
            let left = Binding {
                count: split,
                ..binding
            };
            let right = Binding {
                first_tick: split,
                count: rows.len() - split,
                ..binding
            };
            let left = Ordered::capture(left, &rows[..split]).unwrap();
            let right = Ordered::capture(right, &rows[split..]).unwrap();
            let joined = left.join(&right).unwrap();
            assert_eq!(joined.read(Some(binding)).unwrap().endpoints(), expected);
        }
    }
    let reverse = Ordered::capture(WINDOW, &[row(0, next), row(1, extreme)]).unwrap();
    assert_eq!(
        reverse.read(Some(WINDOW)).unwrap().endpoints(),
        Some((next, extreme))
    );
}

fn displacement(motion: &Transitions) -> Option<(i128, i128)> {
    let (first, last) = motion.endpoints()?;
    Some((
        i128::from(last.0) - i128::from(first.0),
        i128::from(last.1) - i128::from(first.1),
    ))
}

// The fixture uses integer quarter-unit coordinates for samples and origins.
// Both the sweep and the score gap then use squared quarter-units.
fn sweep_bounds(
    sweep: i128,
    (dx, dy): (i128, i128),
    (cx, cy): Pair,
    (hx, hy): (u64, u64),
) -> Option<[i128; 2]> {
    let correction = i128::from(cx)
        .checked_mul(dy)?
        .checked_sub(i128::from(cy).checked_mul(dx)?)?;
    let mid = sweep.checked_sub(correction)?;
    let radius = dy
        .checked_abs()?
        .checked_mul(i128::from(hx))?
        .checked_add(dx.checked_abs()?.checked_mul(i128::from(hy))?)?;
    Some([mid.checked_sub(radius)?, mid.checked_add(radius)?])
}

fn check_origin_bounds<const N: usize>(
    rows: [Pair; N],
    center: Pair,
    (hx, hy): (u64, u64),
    expected: [i128; 2],
) {
    let binding = Binding { count: N, ..WINDOW };
    let (ordered, direct_gaps) = {
        let rows = rows.map(|(x, y)| (4 * x, 4 * y));
        let samples: [Row; N] = std::array::from_fn(|i| row(i, rows[i]));
        let ordered = Ordered::capture(binding, &samples).unwrap();
        let (hx, hy) = (i64::try_from(hx).unwrap(), i64::try_from(hy).unwrap());
        let gaps = [(-hx, -hy), (-hx, hy), (hx, -hy), (hx, hy)].map(|(x, y)| {
            let shifted = rows.map(|(u, v)| (u - (center.0 + x), v - (center.1 + y)));
            let [plus, minus] = direct_motion(&shifted).turns;
            minus - plus
        });
        (ordered, gaps)
    };

    let motion = ordered.read(Some(binding)).unwrap();
    let bounds = sweep_bounds(
        motion.signed_sweep(),
        displacement(motion).unwrap(),
        center,
        (hx, hy),
    )
    .unwrap();
    assert_eq!(bounds, expected);
    assert_eq!(
        bounds.map(|s| 4 * s),
        [
            direct_gaps.into_iter().min().unwrap(),
            direct_gaps.into_iter().max().unwrap(),
        ],
    );
}

#[test]
fn a_fixed_origin_box_can_preserve_or_refuse_a_turn() {
    let rows = [(1, 2), (-1, -2), (2, 1), (-2, -1)];
    check_origin_bounds(rows, (0, 0), (1, 1), [24, 72]); // Strictly +90°.
    check_origin_bounds(rows, (0, 0), (2, 2), [0, 96]); // A tie is possible.
    check_origin_bounds(rows, (0, 0), (4, 4), [-48, 144]); // Both signs.
    let [a, b, c, d] = rows;
    check_origin_bounds([d, c, b, a], (0, 0), (1, 1), [-72, -24]);

    // A shifted, nonsquare box has different weights on the two axes.
    check_origin_bounds([a, b, c, (-2, 0)], (1, -2), (1, 3), [68, 156]);
    check_origin_bounds([(0, 0), (1, 0), (0, 1), (0, 0)], (1, -2), (4, 4), [16, 16]);
    check_origin_bounds([(1, 0), (0, 1), (1, 0)], (1, -2), (4, 4), [0, 0]);

    let motion =
        Transitions::capture([(0, 0), (i64::MIN, i64::MIN)].map(Ok::<_, Refusal>)).unwrap();
    assert_eq!(
        sweep_bounds(
            motion.signed_sweep(),
            displacement(&motion).unwrap(),
            (0, 0),
            (u64::MAX, u64::MAX)
        ),
        None
    );
}

// Nominal coordinates relative to the calibrated origin, and independent
// half-widths. A verified return adds an edge, not another uncertain row.
type BoxRow = (Pair, (u64, u64));

fn wedge((x, y): Pair, (s, t): Pair) -> i128 {
    // Even the extreme i64 determinant fits: |det| <= 2^127 - 2^63.
    i128::from(x) * i128::from(t) - i128::from(y) * i128::from(s)
}

fn chord_bounds(rows: &[BoxRow], closed: bool) -> Option<[i128; 2]> {
    let outside = ((0, 0), (0, 0));
    let mut before = if closed { rows.last()?.0 } else { outside.0 };
    let end = if closed { *rows.first()? } else { outside };
    let mut sweep = 0_i128;
    let mut radius = 0_i128;
    for (i, &(p, (a, b))) in rows.iter().enumerate() {
        let (after, (c, d)) = rows.get(i + 1).copied().unwrap_or(end);
        // Linear error uses the chord across p; the product error uses
        // the outgoing edge. A missing endpoint neighbor contributes zero.
        let dx = (i128::from(after.0) - i128::from(before.0)).abs();
        let dy = (i128::from(after.1) - i128::from(before.1)).abs();
        radius = radius
            .checked_add(i128::from(a).checked_mul(dy + i128::from(d))?)?
            .checked_add(i128::from(b).checked_mul(dx + i128::from(c))?)?;
        sweep = sweep.checked_add(wedge(p, after))?;
        before = p;
    }
    Some([sweep.checked_sub(radius)?, sweep.checked_add(radius)?])
}

fn corners(((x, y), (a, b)): BoxRow) -> Option<[Pair; 4]> {
    let (l, r) = (x.checked_sub_unsigned(a)?, x.checked_add_unsigned(a)?);
    let (d, u) = (y.checked_sub_unsigned(b)?, y.checked_add_unsigned(b)?);
    Some([(l, d), (l, u), (r, d), (r, u)])
}

fn extend_sweep(paths: &[(Pair, [i128; 2])], q: Pair) -> Option<[i128; 2]> {
    let mut low = i128::MAX;
    let mut high = i128::MIN;
    for &(p, [lo, hi]) in paths {
        let edge = wedge(p, q);
        low = low.min(lo.checked_add(edge)?);
        high = high.max(hi.checked_add(edge)?);
    }
    Some([low, high])
}

fn corner_bounds(rows: &[BoxRow], closed: bool) -> Option<[i128; 2]> {
    let (&first, rest) = rows.split_first()?;
    let starts = corners(first)?.map(|p| (p, [0, 0]));
    let mut bounds = [i128::MAX, i128::MIN];
    for i in 0..if closed { 4 } else { 1 } {
        let mut paths = if closed { &starts[i..=i] } else { &starts[..] };
        let mut layer;
        for &sample in rest {
            let mut next = corners(sample)?.map(|q| (q, [0, 0]));
            for (q, range) in &mut next {
                *range = extend_sweep(paths, *q)?;
            }
            layer = next;
            paths = &layer;
        }
        // A zero vector adds no edge cost on the open path.
        let target = if closed { starts[i].0 } else { (0, 0) };
        let [lo, hi] = extend_sweep(paths, target)?;
        bounds = [bounds[0].min(lo), bounds[1].max(hi)];
    }
    Some(bounds)
}

fn prefer_turn(
    rows: &[BoxRow],
    binding: Binding,                  // calibration includes the row error model
    verified: Option<(Binding, bool)>, // host confirms the window and closure
) -> Option<Ordering> {
    let (current, closed) = verified?;
    if current != binding || rows.len() != binding.count {
        return None;
    }
    let strict = |[lo, hi]: [i128; 2]| match (lo > 0, hi < 0) {
        (true, _) => Some(Ordering::Greater),
        (_, true) => Some(Ordering::Less),
        _ => None,
    };
    strict(chord_bounds(rows, closed)?).or_else(|| strict(corner_bounds(rows, closed)?))
}

// Independent oracle on small fixtures: evaluate both rotation errors,
// without using determinants or the corner propagation.
fn raw_sweep(points: &[Pair], closed: bool) -> i128 {
    let [plus, minus] = direct_motion(points).turns;
    let mut gap = minus - plus;
    if closed {
        let [plus, minus] = direct_motion(&[*points.last().unwrap(), points[0]]).turns;
        gap += minus - plus;
    }
    gap / 4
}

fn check_sample_boxes<const N: usize>(rows: [BoxRow; N], closed: bool) -> [i128; 2] {
    let mut low = i128::MAX;
    let mut high = i128::MIN;
    for mask in 0..4_usize.pow(N as u32) {
        let points: [Pair; N] = std::array::from_fn(|i| {
            let ((x, y), (a, b)) = rows[i];
            let offset = |bit: usize, r: u64| {
                let r = i64::try_from(r).unwrap();
                if mask & (bit << (2 * i)) == 0 { -r } else { r }
            };
            (x + offset(1, a), y + offset(2, b))
        });
        let sweep = raw_sweep(&points, closed);
        low = low.min(sweep);
        high = high.max(sweep);
    }
    assert_eq!(corner_bounds(&rows, closed), Some([low, high]));
    let [lo, hi] = chord_bounds(&rows, closed).unwrap();
    assert!(lo <= low && high <= hi);
    let binding = Binding { count: N, ..WINDOW };
    let expected = if low > 0 {
        Some(Ordering::Greater)
    } else if high < 0 {
        Some(Ordering::Less)
    } else {
        None
    };
    assert_eq!(
        prefer_turn(&rows, binding, Some((binding, closed))),
        expected
    );
    [low, high]
}

#[test]
fn bounded_sample_errors_can_reverse_a_turn() {
    const SIDE: i64 = 10;
    let square = [(0, 0), (SIDE, 0), (SIDE, SIDE), (0, SIDE)];
    let boxes = |r| square.map(|p| (p, (r, r)));
    let [lo, _] = chord_bounds(&boxes(2), true).unwrap();
    assert!(lo > 0);
    let [lo, hi] = chord_bounds(&boxes(3), true).unwrap();
    assert!(lo <= 0 && hi > 0);
    // The diagonals have component magnitudes 10 ± 2r. The inset and
    // outset squares attain both product extremes simultaneously.
    let side = SIDE.unsigned_abs();
    for r in 0..=side / 2 {
        let diagonal = [side - 2 * r, side + 2 * r].map(|d| 2 * i128::from(d).pow(2));
        assert_eq!(check_sample_boxes(boxes(r), true), diagonal);
    }
    let mut reversed = boxes(4);
    reversed.reverse();
    let [low, high] = check_sample_boxes(boxes(4), true);
    assert_eq!(check_sample_boxes(reversed, true), [-high, -low]);

    let [a, b, c, d] = boxes(4);
    let open = [a, b, c, d, a];
    let [lo, hi] = check_sample_boxes(open, false);
    let opposite: [Pair; 5] = [(-4, 4), (6, 4), (6, 6), (4, 6), (4, -4)];
    for (point, (center, (x, y))) in opposite.iter().zip(open) {
        assert!(point.0.abs_diff(center.0) <= x && point.1.abs_diff(center.1) <= y);
    }
    let negative = raw_sweep(&opposite, false);
    let positive = raw_sweep(&open.map(|(p, _)| p), false);
    assert_eq!((negative, positive), (-56, 200));
    assert!(lo <= negative && hi >= positive);
    let unequal = [((3, 1), (1, 0)), ((2, 6), (0, 2)), ((-4, 2), (2, 1))];
    for closed in [false, true] {
        check_sample_boxes(unequal, closed);
    }

    let binding = Binding { count: 4, ..WINDOW };
    assert_eq!(prefer_turn(&boxes(3), binding, None), None);
    let stale = Binding {
        first_tick: 1,
        ..binding
    };
    assert_eq!(prefer_turn(&boxes(3), binding, Some((stale, true))), None);
    let huge = [((0, 0), (u64::MAX, u64::MAX)); 2];
    assert_eq!(prefer_turn(&huge, WINDOW, Some((WINDOW, false))), None);
}

#[test]
fn an_equal_change_total_is_not_an_equal_peak_or_evidence_of_a_step() {
    let (summaries, raw) = {
        let tracks = [
            [(0, 0), (2, 0), (2, 0), (2, 0), (2, 0)],
            [(0, 0), (1, 0), (2, 0), (3, 0), (2, 0)],
        ];
        (
            tracks.map(|pairs| Transitions::capture(pairs.map(Ok::<_, Refusal>)).unwrap()),
            tracks.map(|pairs| direct_motion(&pairs)),
        )
    };
    assert_eq!(raw.each_ref().map(|r| r.total), [4, 4]);
    assert_eq!(raw.each_ref().map(|r| r.peak), [Some(4), Some(1)]);
    for (summary, raw) in summaries.iter().zip(raw) {
        assert_eq!(squared_changes(summary), raw.total);
        assert_eq!(summary.peak_squared_step(), raw.peak);
    }

    let tick = row(1, (2, 3));
    let one = Binding {
        count: 1,
        first_tick: 1,
        ..WINDOW
    };
    let single = Ordered::capture(one, &[tick]).unwrap();
    let still = Ordered::capture(WINDOW, &[row(0, (2, 3)), tick]).unwrap();
    assert_eq!(
        squared_changes(&single.motion),
        squared_changes(&still.motion)
    );
    assert_eq!(single.motion.peak_squared_step(), None);
    assert_eq!(still.motion.peak_squared_step(), Some(0));
}

fn square_norm((x, y): Pair) -> Option<i128> {
    i128::from(x).pow(2).checked_add(i128::from(y).pow(2))
}

fn trace(project: impl Fn(i64, i64) -> Option<i128>) -> Option<i128> {
    project(1, 0)?.checked_add(project(0, 1)?)
}

struct TurnFit {
    binding: Binding,
    dot: i128,
    sweep: i128,
}

impl TurnFit {
    fn from_captures(pairs: &Sealed, ordered: &Ordered) -> Option<Self> {
        let motion = ordered.read(Some(pairs.binding))?;
        let (first, last) = motion.endpoints()?;
        let sample_energy = trace(|u, v| pairs.gram.project(u, v))?;
        let incident = sample_energy
            .checked_sub(square_norm(first)?)?
            .checked_add(sample_energy.checked_sub(square_norm(last)?)?)?;
        let change = trace(|u, v| motion.project(u, v))?;
        Some(Self {
            binding: pairs.binding,
            dot: incident.checked_sub(change)? / 2,
            sweep: motion.signed_sweep(),
        })
    }

    // Both rotations are supplied as (cosine numerator, sine numerator)
    // over the same positive denominator. Compare the scores, not residuals.
    fn prefer(&self, current: Binding, scale: i64, a: Pair, b: Pair) -> Option<Ordering> {
        if current != self.binding || scale <= 0 {
            return None;
        }
        let score = |c: Pair| {
            if square_norm(c)? != i128::from(scale).pow(2) {
                return None;
            }
            self.dot
                .checked_mul(i128::from(c.0))?
                .checked_add(self.sweep.checked_mul(i128::from(c.1))?)
        };
        match score(a)?.cmp(&score(b)?) {
            Ordering::Equal => None,
            winner => Some(winner),
        }
    }
}

fn turn_captures<const N: usize>(pairs: [Pair; N]) -> (Sealed, Ordered) {
    let binding = Binding { count: N, ..WINDOW };
    let rows: [Row; N] = std::array::from_fn(|i| row(i, pairs[i]));
    (
        Sealed::capture(binding, &rows).unwrap(),
        Ordered::capture(binding, &rows).unwrap(),
    )
}

const TURN_SCALE: i64 = 5;
const CCW: Pair = (0, TURN_SCALE);
const CW: Pair = (0, -TURN_SCALE);
const OBLIQUE: Pair = (3, 4);

fn direct_scaled_residual([(x, y), (s, t)]: [Pair; 2], (c, r): Pair) -> i64 {
    let dx = TURN_SCALE * s - (c * x - r * y);
    let dy = TURN_SCALE * t - (r * x + c * y);
    dx.pow(2) + dy.pow(2)
}

#[test]
fn late_supplied_rotations_need_both_adjacent_scores() {
    let cases = [2, -2].map(|s| {
        let pairs = [(1, 0), (s, 1)];
        let raw = [CCW, CW, OBLIQUE].map(|turn| direct_scaled_residual(pairs, turn));
        (turn_captures(pairs), raw)
    });
    assert_eq!(
        cases.each_ref().map(|(_, raw)| *raw),
        [[100, 200, 50], [100, 200, 170]]
    );
    for ((pairs, ordered), [ccw, cw, oblique]) in cases {
        let fit = TurnFit::from_captures(&pairs, &ordered).unwrap();
        assert_eq!(fit.prefer(WINDOW, TURN_SCALE, CCW, CW), Some(cw.cmp(&ccw)));
        assert_eq!(
            fit.prefer(WINDOW, TURN_SCALE, CCW, OBLIQUE),
            Some(oblique.cmp(&ccw))
        );
    }
}

#[test]
fn equal_displacement_can_hide_a_different_rotation_choice() {
    let cases = [[1, 7, 1], [-5, 1, -5]].map(|xs| {
        let direct =
            [1_i64, -1].map(|c| xs.windows(2).map(|w| (w[1] - c * w[0]).pow(2)).sum::<i64>());
        (turn_captures(xs.map(|x| (x, 0))), direct)
    });
    let [((left, a), errors_a), ((right, b), errors_b)] = cases;
    assert_eq!(left.gram, right.gram);
    assert_eq!(left.gram.project(1, 0), Some(51));
    for (pairs, ordered, direct, half_turn_error) in
        [(left, a, errors_a, 128), (right, b, errors_b, 32)]
    {
        let motion = ordered.read(Some(pairs.binding)).unwrap();
        assert_eq!(motion.project(1, 0), Some(72));
        assert_eq!(motion.peak_squared_step(), Some(36));
        assert_eq!(motion.signed_sweep(), 0);
        assert_eq!(displacement(motion), Some((0, 0)));
        let fit = TurnFit::from_captures(&pairs, &ordered).unwrap();
        let [identity, half] = direct;
        assert_eq!([identity, half], [72, half_turn_error]);
        assert_eq!(
            fit.prefer(pairs.binding, 1, (1, 0), (-1, 0)),
            Some(half.cmp(&identity))
        );
    }
}

#[test]
fn late_rotation_does_not_guess_through_invalid_evidence() {
    let (pairs, ordered) = turn_captures([(1, 0), (2, 0)]);
    let fit = TurnFit::from_captures(&pairs, &ordered).unwrap();
    assert_eq!(fit.prefer(WINDOW, TURN_SCALE, CCW, CW), None); // distinct candidates tie
    let changed = Binding {
        stamp: Stamp {
            origin: (1, 0),
            ..WINDOW.stamp
        },
        ..WINDOW
    };
    assert_eq!(fit.prefer(changed, TURN_SCALE, CCW, OBLIQUE), None);
    assert_eq!(fit.prefer(WINDOW, TURN_SCALE, CCW, (TURN_SCALE, 1)), None);

    let (pairs, ordered) = turn_captures([(i64::MAX, 0); 2]);
    let large = TurnFit::from_captures(&pairs, &ordered).unwrap();
    assert_eq!(
        large.prefer(WINDOW, 1, (0, 1), (1, 0)),
        Some(Ordering::Less)
    );
    assert_eq!(large.prefer(WINDOW, TURN_SCALE, CCW, OBLIQUE), None);
}

#[test]
fn refuses_unverified_motion_bindings_and_seams() {
    let left_rows = [row(0, (1, 2)), row(1, (-1, -2))];
    let left = Ordered::capture(WINDOW, &left_rows).unwrap();
    let right = Binding {
        first_tick: 2,
        ..WINDOW
    };
    let capture = |binding: Binding| {
        let t = binding.first_tick;
        Ordered::capture(binding, &[row(t, (2, 1)), row(t + 1, (-2, -1))]).unwrap()
    };
    let right_valid = capture(right);
    let joined = left.join(&right_valid).unwrap();
    let binding = Binding { count: 4, ..WINDOW };
    assert_eq!(
        joined.read(Some(binding)).map(Transitions::signed_sweep),
        Some(3)
    );
    assert!(joined.read(None).is_none());
    assert!(
        joined
            .read(Some(Binding {
                first_tick: 1,
                ..binding
            }))
            .is_none()
    );
    assert!(right_valid.join(&left).is_none());
    for rejected in [
        Binding {
            first_tick: 1,
            ..right
        }, // overlap
        Binding {
            first_tick: 3,
            ..right
        }, // gap
        Binding {
            stamp: Stamp {
                calibration: 2,
                ..right.stamp
            },
            ..right
        },
        Binding {
            stamp: Stamp {
                frame: 2,
                ..right.stamp
            },
            ..right
        },
        Binding {
            stamp: Stamp {
                origin: (2, 0),
                ..right.stamp
            },
            ..right
        },
        Binding {
            stamp: Stamp {
                trace: 2,
                ..right.stamp
            },
            ..right
        },
    ] {
        assert!(left.join(&capture(rejected)).is_none(), "{rejected:?}");
    }
    for (rows, refusal) in [
        ([left_rows[1], left_rows[0]], Refusal::Misaligned),
        (
            [left_rows[0], (Some((1, -1)), Some((2, -2)))],
            Refusal::Misaligned,
        ),
        ([left_rows[0], (Some((1, -1)), None)], Refusal::Missing),
    ] {
        assert_eq!(
            Ordered::capture(WINDOW, &rows).err(),
            Some(CaptureError::Pair(refusal))
        );
    }
    assert_eq!(
        Ordered::capture(WINDOW, &left_rows[..1]).err(),
        Some(CaptureError::Pair(Refusal::Missing))
    );
}

// Once the direction is fixed, only its signed displacement is needed.
struct StepBill {
    binding: Binding,
    direction: Pair,
    energy: i128,
    displacement: i128,
}

fn dot((u, v): Pair, (x, y): Pair) -> Option<i128> {
    (i128::from(u) * i128::from(x)).checked_add(i128::from(v) * i128::from(y))
}

impl StepBill {
    fn corrected(&self, current: Option<Binding>, drift: Option<Pair>) -> Option<i128> {
        if current != Some(self.binding) {
            return None;
        }
        let k = i128::try_from(self.binding.count.checked_sub(1)?).ok()?;
        let shift = dot(self.direction, drift?)?;
        let factor = self
            .displacement
            .checked_mul(2)?
            .checked_add(k.checked_mul(shift)?)?;
        self.energy.checked_add(shift.checked_mul(factor)?)
    }
}

fn corrected_rows<const N: usize>(pairs: [Pair; N], drift: Pair) -> [Pair; N] {
    std::array::from_fn(|i| {
        let adjust = |x, d| i64::try_from(i128::from(x) + i as i128 * i128::from(d)).unwrap();
        (adjust(pairs[i].0, drift.0), adjust(pairs[i].1, drift.1))
    })
}

#[test]
fn linear_drift_reprices_step_energy_but_not_peak_after_expiry() {
    let binding = Binding { count: 4, ..WINDOW };
    let capture = |pairs: [Pair; 4], direction: Pair, drift: Pair| {
        let ((sealed, ordered), raw) = (
            turn_captures(pairs),
            // Independent oracle: correct the actual readings before differencing.
            direct_motion(&corrected_rows(pairs, drift)),
        );
        let motion = ordered.read(Some(binding)).unwrap();
        let (dx, dy) = displacement(motion).unwrap();
        let (u, v) = (i128::from(direction.0), i128::from(direction.1));
        let bill = StepBill {
            binding,
            direction,
            energy: motion.project(direction.0, direction.1).unwrap(),
            displacement: u
                .checked_mul(dx)
                .and_then(|x| x.checked_add(v.checked_mul(dy)?))
                .unwrap(),
        };
        (bill, (sealed.gram, ordered.motion), raw)
    };

    let drift = (1, 0);
    let closed = [1, -1].map(|s| capture([(0, 0), (2 * s, 0), (s, 0), (0, 0)], (1, 0), drift));
    let [(_, original, _), (_, mirrored, _)] = &closed;
    assert_eq!(original, mirrored); // Includes both endpoints, peak and sweep.
    assert_eq!(original.1.peak_squared_step(), Some(4));
    for (bill, _, raw) in &closed {
        assert_eq!((bill.energy, bill.displacement), (6, 0));
        assert_eq!(raw.total, 9);
        assert_eq!(bill.corrected(Some(binding), Some(drift)), Some(raw.total));
    }
    let peaks = closed.map(|(_, _, raw)| raw.peak.unwrap());
    assert_eq!(peaks, [9, 4]);
    assert_eq!(peaks.map(|peak| peak <= 8), [false, true]);

    // Same step energy in reverse, but the cross term changes sign.
    let drift = (1, 2);
    let [forward, backward] = {
        let mut track = [(0, 0), (1, 2), (2, 1), (3, 0)];
        let first = capture(track, (1, -1), drift);
        track.reverse();
        [first, capture(track, (1, -1), drift)]
    };
    for (bill, _, raw) in [&forward, &backward] {
        assert_eq!(bill.energy, 9);
        assert_eq!(
            bill.corrected(Some(binding), Some(drift)),
            Some(raw.projected[1])
        );
    }
    assert_eq!([forward.2.projected[1], backward.2.projected[1]], [6, 18]);
    let bill = forward.0;
    assert_eq!(bill.corrected(None, Some(drift)), None);
    assert_eq!(bill.corrected(Some(binding), None), None);
    let stale = Binding {
        first_tick: 1,
        ..binding
    };
    assert_eq!(bill.corrected(Some(stale), Some(drift)), None);
    let mut moved = binding;
    moved.stamp.frame += 1;
    assert_eq!(bill.corrected(Some(moved), Some(drift)), None);
    assert_eq!(bill.corrected(Some(binding), Some((i64::MAX, 0))), None);
}

#[derive(Debug, PartialEq)]
struct StepEnvelope {
    binding: Binding,
    displacement: (i128, i128),
    energy: i128,
}

impl StepEnvelope {
    fn certify(&self, current: Option<Binding>, drift: Option<Pair>, cap: u128) -> Option<()> {
        (current == Some(self.binding)).then_some(())?;
        self.certify_with(drift?, cap, |_| None)
    }

    fn certify_with(
        &self,
        drift: Pair,
        cap: u128,
        project: impl FnOnce(Pair) -> Option<i128>,
    ) -> Option<()> {
        let k = i128::try_from(self.binding.count.checked_sub(1)?).ok()?;
        if k == 0 {
            return None;
        }
        let (x, y) = self.displacement;
        let (dx, dy) = drift;
        let norm = |x: i128, y: i128| x.checked_mul(x)?.checked_add(y.checked_mul(y)?);
        let px = x.checked_add(k.checked_mul(i128::from(dx))?)?;
        let py = y.checked_add(k.checked_mul(i128::from(dy))?)?;
        let a = norm(px, py)?;
        let scatter = k.checked_mul(self.energy)?.checked_sub(norm(x, y)?)?;
        let b = (k - 1).checked_mul(scatter)?;
        let q = k
            .checked_mul(k)?
            .checked_mul(i128::try_from(cap).ok()?)?
            .checked_sub(a)?
            .checked_sub(b)?;
        if q < 0 {
            return None;
        }
        if a == 0 || b == 0 {
            return Some(());
        }
        let q2 = q.checked_mul(q);
        let passes = |r: i128| {
            if r == 0 {
                return Some(());
            }
            (q2? >= r.checked_mul(4)?).then_some(())
        };
        if a.checked_mul(b).and_then(passes).is_some() {
            return Some(());
        }
        passes(self.projected_cross_bound(k, (px, py), project)?)
    }

    fn projected_cross_bound(
        &self,
        k: i128,
        (px, py): (i128, i128),
        project: impl FnOnce(Pair) -> Option<i128>,
    ) -> Option<i128> {
        // The old steps centered at D/k and the corrected steps centered at p/k
        // are the same. Read their spread along p, not another radial bound.
        let (x, y) = self.displacement;
        let old = project((i64::try_from(px).ok()?, i64::try_from(py).ok()?))?;
        let along = px.checked_mul(x)?.checked_add(py.checked_mul(y)?)?;
        let scatter = k.checked_mul(old)?.checked_sub(along.checked_mul(along)?)?;
        (k - 1).checked_mul(scatter)
    }
}

impl Ordered {
    fn step_envelope(&self) -> Option<StepEnvelope> {
        Some(StepEnvelope {
            binding: self.binding,
            displacement: displacement(&self.motion)?,
            energy: trace(|u, v| self.motion.project(u, v))?,
        })
    }

    fn certify_peak(&self, current: Option<Binding>, drift: Option<Pair>, cap: u128) -> Option<()> {
        let motion = self.read(current)?;
        self.step_envelope()?
            .certify_with(drift?, cap, |(u, v)| motion.project(u, v))
    }
}

fn ordered_track<const N: usize>(pairs: [Pair; N]) -> Ordered {
    let binding = Binding { count: N, ..WINDOW };
    let rows: [Row; N] = std::array::from_fn(|i| row(i, pairs[i]));
    Ordered::capture(binding, &rows).unwrap()
}

#[test]
fn drift_corrected_peak_caps_can_be_certified_without_replay() {
    fn capture<const N: usize>(pairs: [Pair; N], drift: Pair) -> (StepEnvelope, RawMotion) {
        let (ordered, raw) = (
            ordered_track(pairs),
            direct_motion(&corrected_rows(pairs, drift)),
        );
        let saved = ordered.step_envelope().unwrap();
        (saved, raw)
    }

    let drift = (-2, 0);
    let (saved, raw) = capture([(0, 0), (0, 0), (2, 0), (6, 0)], drift);
    let binding = Some(saved.binding);
    assert_eq!((raw.total, raw.peak), (8, Some(4)));
    assert_eq!(saved.certify(binding, Some(drift), 6), Some(()));
    assert_eq!(saved.certify(binding, Some(drift), 5), None);
    assert_eq!(saved.certify(None, Some(drift), 6), None);
    assert_eq!(saved.certify(binding, None, 6), None);
    let changed = Binding {
        first_tick: 1,
        ..saved.binding
    };
    assert_eq!(saved.certify(Some(changed), Some(drift), 6), None);
    assert_eq!(saved.certify(binding, Some(drift), u128::MAX), None);
    assert_eq!(saved.certify(binding, Some((i64::MAX, 0)), 6), None);

    let no_drift = Some((0, 0));
    let (equal, raw) = capture([(0, 0), (2, 0), (1, 0), (0, 0)], (0, 0));
    assert_eq!(raw.peak, Some(4));
    assert_eq!(equal.certify(Some(equal.binding), no_drift, 4), Some(()));
    assert_eq!(equal.certify(Some(equal.binding), no_drift, 3), None);

    let drift = (1, 0);
    let (positive, hit) = capture([(0, 0), (2, 0), (1, 0), (0, 0)], drift);
    let (negative, fit) = capture([(0, 0), (-2, 0), (-1, 0), (0, 0)], drift);
    assert_eq!((hit.peak, fit.peak), (Some(9), Some(4)));
    assert_eq!(positive, negative);
    for (cap, expected) in [(8, None), (9, Some(()))] {
        assert_eq!(
            positive.certify(Some(positive.binding), Some(drift), cap),
            expected
        );
    }

    let drift = (0, 1);
    let (single, raw) = capture([(0, 0), (3, 4)], drift);
    assert_eq!(raw.peak, Some(34));
    assert_eq!(
        single.certify(Some(single.binding), Some(drift), 34),
        Some(())
    );
    assert_eq!(single.certify(Some(single.binding), Some(drift), 33), None);
    let (empty, raw) = capture([(0, 0)], drift);
    assert_eq!(raw.peak, None);
    assert_eq!(empty.certify(Some(empty.binding), Some(drift), 34), None);
}

#[test]
fn a_saved_direction_can_clear_a_cap_that_scalar_bounds_cannot() {
    let drift = (-2, 3);
    let cap = 22;
    let (cases, raw) = {
        // Integrate the independently supplied steps, then correct the rows
        // before measuring the raw steps. The retained route sees no rows.
        let tracks = [[(0, 0), (3, 1), (3, -1)], [(2, 2), (3, -1), (1, -1)]].map(|steps| {
            let mut pairs = [(0, 0); 4];
            for (i, (x, y)) in steps.into_iter().enumerate() {
                pairs[i + 1] = (pairs[i].0 + x, pairs[i].1 + y);
            }
            pairs
        });
        (
            tracks.map(ordered_track),
            tracks.map(|pairs| direct_motion(&corrected_rows(pairs, drift))),
        )
    };
    assert_eq!(
        raw.each_ref().map(|r| (r.total, r.peak)),
        [(35, Some(17)), (35, Some(25))]
    );

    let [safe, unsafe_to_clear] = &cases;
    let [a, b] = cases.each_ref().map(|block| block.step_envelope().unwrap());
    assert_eq!(a, b); // Same k, D and E.
    let peaks = cases
        .each_ref()
        .map(|block| block.motion.peak_squared_step());
    assert_eq!(peaks, [Some(10); 2]);
    assert_eq!(a.certify(Some(a.binding), Some(drift), cap), None);

    // Even P + |d|² (before adding the projection term) exceeds the cap.
    let old_peak = i128::try_from(peaks[0].unwrap()).unwrap();
    let drift_norm = square_norm(drift).unwrap();
    let slack = i128::try_from(cap).unwrap() - old_peak - drift_norm;
    assert!(slack < 0);
    // Strengthen the rival by centering its drift projection at d·D/k.
    let k = i128::try_from(a.binding.count - 1).unwrap();
    let (x, y) = a.displacement;
    let mean_num = i128::from(drift.0) * x + i128::from(drift.1) * y;
    let projected = safe.motion.project(drift.0, drift.1).unwrap();
    let centered_slack = k * slack - 2 * mean_num;
    assert!(centered_slack >= 0);
    assert!(centered_slack.pow(2) < 4 * (k - 1) * (k * projected - mean_num.pow(2)));

    assert_eq!(
        safe.certify_peak(Some(a.binding), Some(drift), cap),
        Some(())
    );
    assert_eq!(
        unsafe_to_clear.certify_peak(Some(b.binding), Some(drift), cap),
        None
    );
    let stale = Binding {
        first_tick: 1,
        ..a.binding
    };
    assert_eq!(safe.certify_peak(Some(stale), Some(drift), cap), None);
    assert_eq!(safe.certify_peak(None, Some(drift), cap), None);
    assert_eq!(safe.certify_peak(Some(a.binding), None, cap), None);
}

#[test]
fn a_scalar_success_does_not_depend_on_a_representable_direction() {
    let h = 1_i64 << 31;
    let pairs = [(0, 0), (h, 0), (2 * h, 0)];
    let ordered = ordered_track(pairs);
    let raw = direct_motion(&pairs);
    assert_eq!(ordered.motion.project(2 * h, 0), None); // The bill is 2¹²⁷.
    assert_eq!(
        ordered.certify_peak(Some(ordered.binding), Some((0, 0)), raw.peak.unwrap()),
        Some(())
    );

    let pairs = [(i64::MIN, 0); 3];
    let ordered = ordered_track(pairs);
    let drift = (1_i64 << 62, 0); // Corrected sum is 2⁶³, beyond i64::MAX.
    let peak = corrected_rows(pairs, drift)
        .windows(2)
        .map(|w| {
            (i128::from(w[1].0) - i128::from(w[0].0))
                .pow(2)
                .unsigned_abs()
        })
        .max()
        .unwrap();
    assert_eq!(
        ordered.certify_peak(Some(ordered.binding), Some(drift), peak),
        Some(())
    );
    assert_eq!(
        ordered.certify_peak(Some(ordered.binding), Some(drift), peak - 1),
        None
    );
}
