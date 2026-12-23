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

fn determinant((mx, my): Sum, (x, y): Pair) -> i128 {
    mx * i128::from(y) - my * i128::from(x)
}

// The oracle enumerates the fixed nine choices on small exact fixture values.
fn direct_move((x, y): Pair, memory: Sum) -> Pair {
    (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy)))
        .max_by_key(|&candidate| determinant(memory, candidate))
        .unwrap()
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
        assert_eq!(direct_move(last, replay.direct), expected);
        assert_eq!(granted_move(last, memory), Some(expected));
    }
}
