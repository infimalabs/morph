use morph::credit::{Credit, Share};
use morph::moment::{CaptureError, Gram, Transitions};

use super::{Binding, Ordered, Pair, Refusal, Row, Sealed, WINDOW, row};

type Sum = (i128, i128);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

struct TimedAxis {
    binding: Binding,
    axis: Axis,
    motion: Transitions,
}

impl TimedAxis {
    fn capture(binding: Binding, axis: Axis, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        i64::try_from(binding.count.saturating_sub(1)).map_err(|_| CaptureError::Overflow)?;
        let motion = Transitions::capture(binding.pairs(rows)?.enumerate().map(|(i, pair)| {
            let (x, y) = pair?;
            let sample = match axis {
                Axis::X => x,
                Axis::Y => y,
            };
            Ok((sample, i as i64)) // The largest relative tick was checked above.
        }))?;
        Ok(Self {
            binding,
            axis,
            motion,
        })
    }

    fn resume(&self, current: Binding, axis: Axis, opening: i128) -> Option<(i128, i64)> {
        if current != self.binding || axis != self.axis {
            return None;
        }
        let ((first, _), (last, tick)) = self.motion.endpoints()?;
        let endpoint = (i128::from(tick) + 1).checked_mul(i128::from(last))?;
        let twice_increment = self
            .motion
            .signed_sweep()
            .checked_add(endpoint)?
            .checked_sub(i128::from(first))?;
        // Exact division: a complete timed sweep makes this twice the row sum.
        Some((opening.checked_add(twice_increment / 2)?, last))
    }
}

fn restore(
    current: Binding,
    (mx, my): Sum,
    [x, y]: [Option<&TimedAxis>; 2],
) -> Option<(Sum, Pair)> {
    let (mx, x) = x?.resume(current, Axis::X, mx)?;
    let (my, y) = y?.resume(current, Axis::Y, my)?;
    Some(((mx, my), (x, y)))
}

// Host policy: on a permit, maximize det(memory, next) over the unit integer box
// around the current sample. This comparison needs a unique move, so defer a tie.
fn granted_move((x, y): Pair, (mx, my): Sum) -> Option<Pair> {
    if mx == 0 || my == 0 {
        return None;
    }
    Some((
        x.checked_sub(my.signum() as i64)?,
        y.checked_add(mx.signum() as i64)?,
    ))
}

// After a full permit, only the signs of the updated sums matter for this move.
fn move_from_steps(saved: &Ordered, current: Option<Binding>, opening: Sum) -> Option<Pair> {
    let motion = saved.read(current)?;
    let (first, last) = motion.endpoints()?;
    let n = i128::try_from(saved.binding.count.checked_sub(1)?).ok()?;
    if n == 0 {
        return granted_move(last, opening);
    }
    let sign = |a: i64, b: i64, energy: i128, start: i128| {
        let (a, b) = (i128::from(a), i128::from(b));
        let center = start
            .checked_mul(2)?
            .checked_add((n - 1).checked_mul(a)?)?
            .checked_add((n + 1).checked_mul(b)?)?;
        let scatter = n
            .checked_mul(energy)?
            .checked_sub((b - a).checked_pow(2)?)?;
        if scatter != 0 {
            let bound = (n.checked_pow(2)? - 1).checked_mul(scatter)?;
            if center.checked_pow(2)? <= bound / 3 {
                return None;
            }
        }
        Some(center.signum())
    };
    let mx = sign(first.0, last.0, motion.project(1, 0)?, opening.0)?;
    let my = sign(first.1, last.1, motion.project(0, 1)?, opening.1)?;
    granted_move(last, (mx, my))
}

fn determinant((mx, my): Sum, (x, y): Pair) -> i128 {
    mx * i128::from(y) - my * i128::from(x)
}

// The oracle enumerates the fixed nine choices on small exact fixture values.
fn direct_move((x, y): Pair, memory: Sum) -> Option<Pair> {
    let mut best = None;
    let mut maximum = i128::MIN;
    for i in x - 1..=x + 1 {
        for j in y - 1..=y + 1 {
            let score = determinant(memory, (i, j));
            if score >= maximum {
                best = (score > maximum).then_some((i, j));
                maximum = score;
            }
        }
    }
    best
}

const OPENING: Sum = (36, 1);
const START: Pair = (-1, 1);
const TICKS: usize = 8;

fn run(offers: [Share; TICKS]) -> ([Row; TICKS + 1], Credit, u64) {
    let mut rows = [row(0, START); TICKS + 1];
    let (mut sample, mut memory, mut credit) = (START, OPENING, Credit::EVEN);
    let mut grants = 0;
    for (i, offer) in offers.into_iter().enumerate() {
        let (permit, next_credit) = credit.grant(1, offer);
        if permit != 0 {
            sample = granted_move(sample, memory).unwrap();
        }
        credit = next_credit;
        grants += permit;
        memory.0 += i128::from(sample.0);
        memory.1 += i128::from(sample.1);
        rows[i + 1] = row(i + 1, sample);
    }
    (rows, credit, grants)
}

struct Replay {
    gram: Gram,
    motion: Transitions,
    timed: [TimedAxis; 2],
    direct: Sum,
    credit: Credit,
    grants: u64,
}

#[test]
fn timed_sweeps_restore_a_sum_that_untimed_motion_cannot() {
    let all = Share::ALL;
    let hold = Share::NOTHING;
    let windows = [1, 2].map(|trace| Binding {
        stamp: super::Stamp {
            trace,
            ..WINDOW.stamp
        },
        count: TICKS + 1,
        ..WINDOW
    });
    let [a, b] = {
        let offers = [
            [hold, all, all, all, all, all, all, hold],
            [all, all, all, all, hold, hold, all, all],
        ];
        [0, 1].map(|i| {
            let current = windows[i];
            let (mut rows, credit, grants) = run(offers[i]);
            let pairs = current.pairs(&rows).unwrap().map(Result::unwrap);
            let levels: [_; TICKS + 1] = core::array::from_fn(|t| rows[t].1.unwrap().1);
            assert_eq!(
                levels,
                [[1, 1, 2, 3, 4, 5, 6, 7, 7], [1, 2, 3, 4, 5, 5, 5, 6, 7]][i]
            );
            let direct = pairs.skip(1).fold(OPENING, |(mx, my), (x, y)| {
                (mx + i128::from(x), my + i128::from(y))
            });
            let gram = Sealed::capture(current, &rows).unwrap().gram;
            let motion = Ordered::capture(current, &rows).unwrap().motion;
            let timed =
                [Axis::X, Axis::Y].map(|axis| TimedAxis::capture(current, axis, &rows).unwrap());
            assert!(TimedAxis::capture(current, Axis::X, &rows[..TICKS]).is_err());
            // An intact row count and endpoints do not attest the interior ticks.
            rows[2] = rows[1];
            assert!(TimedAxis::capture(current, Axis::X, &rows).is_err());
            rows[2].1 = Some((2, levels[2]));
            assert!(TimedAxis::capture(current, Axis::Y, &rows).is_err());
            Replay {
                gram,
                motion,
                timed,
                direct,
                credit,
                grants,
            }
        })
    };
    assert_eq!(a.gram, b.gram);
    assert_eq!(a.motion, b.motion);
    assert_eq!((a.credit, a.grants), (b.credit, b.grants));
    assert_eq!((a.credit, a.grants), (Credit::EVEN, 6));
    assert_eq!(a.motion.endpoints(), Some((START, (-7, 7))));
    assert_eq!(restore(windows[0], OPENING, [None, None]), None);
    assert_eq!(
        restore(windows[0], OPENING, [Some(&a.timed[0]), Some(&b.timed[1])]),
        None
    );

    for ((window, replay), (sweep, expected)) in windows
        .into_iter()
        .zip([a, b])
        .zip([(-8, (-8, 8)), (-12, (-8, 6))])
    {
        let [x, y] = &replay.timed;
        let timed = [Some(x), Some(y)];
        assert_eq!(
            (x.motion.signed_sweep(), y.motion.signed_sweep()),
            (sweep, -sweep)
        );
        assert_eq!(restore(window, (i128::MIN, OPENING.1), timed), None);
        let (memory, last) = restore(window, OPENING, timed).unwrap();
        assert_eq!(memory, replay.direct);
        assert_eq!(determinant(replay.direct, last), 259);
        assert_eq!(replay.credit.grant(1, all).0, 1);
        assert_eq!(direct_move(last, replay.direct), Some(expected));
        assert_eq!(granted_move(last, memory), Some(expected));
    }
}

#[test]
fn untimed_steps_can_settle_one_move_without_restoring_the_sum() {
    let window = Binding { count: 4, ..WINDOW };
    let [early, late] = [[0, 2, 3, 3], [0, 0, 1, 3]].map(|xs| {
        let mut rows: [_; 4] = core::array::from_fn(|i| row(i, (xs[i], 1)));
        let saved = Ordered::capture(window, &rows).unwrap();
        let mut increment = (0, 0);
        for (x, y) in window.pairs(&rows).unwrap().skip(1).map(Result::unwrap) {
            increment.0 += i128::from(x);
            increment.1 += i128::from(y);
        }
        rows[2] = rows[1];
        assert!(Ordered::capture(window, &rows).is_err());
        (saved, increment)
    });
    assert_eq!(early.0.motion, late.0.motion);
    assert_eq!((early.1, late.1), ((8, 3), (4, 3)));
    for (mx, expected, certified) in [
        (-3, [Some((2, 2)); 2], Some((2, 2))),
        (-4, [Some((2, 2)), None], None),
        (-5, [Some((2, 2)), Some((2, 0))], None),
        (-9, [Some((2, 0)); 2], Some((2, 0))),
    ] {
        for ((saved, (dx, dy)), want) in [&early, &late].into_iter().zip(expected) {
            assert_eq!(direct_move((3, 1), (mx + dx, 1 + dy)), want);
            assert_eq!(move_from_steps(saved, Some(window), (mx, 1)), certified);
        }
    }
    assert_eq!(move_from_steps(&early.0, Some(WINDOW), (-3, 1)), None);
    assert_eq!(
        move_from_steps(&early.0, Some(window), (i128::MAX, 1)),
        None
    );

    // One step has zero scatter, even when its two coordinates move oppositely.
    let one = Ordered::capture(WINDOW, &[row(0, (0, 1)), row(1, (1, -2))]).unwrap();
    assert_eq!(move_from_steps(&one, Some(WINDOW), (0, 1)), Some((2, -1)));
    assert_eq!(move_from_steps(&one, Some(WINDOW), (-1, 1)), None);
}
