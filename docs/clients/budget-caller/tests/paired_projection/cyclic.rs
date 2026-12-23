use morph::moment::Transitions;

use super::{close_sweep, lag_rows};
use crate::{Binding, Ordered, Sealed, Stamp, WINDOW};

struct CyclicSweeps<const N: usize> {
    binding: Binding,
    sweeps: [Option<i128>; N],
}

impl<const N: usize> CyclicSweeps<N> {
    fn repeat_gap(&self, current: Option<Binding>, lag: usize) -> Option<i128> {
        if current != Some(self.binding) || lag >= N {
            return None;
        }
        let before = lag.checked_sub(1).unwrap_or(N - 1);
        let after = (lag + 1) % N;
        let c_zero = self.sweeps[1 % N]?.checked_mul(-2)?;
        let c_lag = self.sweeps[before]?.checked_sub(self.sweeps[after]?)?;
        c_zero.checked_sub(c_lag).filter(|&gap| gap >= 0)
    }

    fn repeats(
        &self,
        current: Option<Binding>,
        lag: usize,
        alternating_zero: Option<(Binding, bool)>,
    ) -> Option<bool> {
        if self.repeat_gap(current, lag)? > 0 {
            return Some(false);
        }
        if !N.is_multiple_of(2) || lag.is_multiple_of(2) {
            return Some(true);
        }
        let (binding, zero) = alternating_zero?;
        (binding == self.binding).then_some(zero)
    }

    fn within_from_gap(&self, current: Option<Binding>, lag: usize, cap: i128) -> Option<bool> {
        if cap < 0 {
            return None;
        }
        let gap = self.repeat_gap(current, lag)?;
        // gap > 2 * cap, without needing to represent 2 * cap.
        (gap.checked_sub(cap)? > cap).then_some(false)
    }

    fn distance(
        &self,
        current: Option<Binding>,
        lag: usize,
        odd: Option<(Binding, usize, i128)>,
    ) -> Option<i128> {
        if current != Some(self.binding) || lag >= N {
            return None;
        }
        let (mut at, mut distance) = if N.is_multiple_of(2) && !lag.is_multiple_of(2) {
            let (binding, anchor, value) = odd?;
            if binding != self.binding || anchor >= N || anchor.is_multiple_of(2) || value < 0 {
                return None;
            }
            (anchor, value)
        } else {
            (0, 0)
        };
        while at != lag {
            let middle = (at + 1) % N;
            distance = distance.checked_sub(self.sweeps[middle]?.checked_mul(2)?)?;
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

fn lag_one(capture: &Transitions) -> Option<i128> {
    let ((first, _), (last, _)) = capture.endpoints()?;
    let seam = i128::from(first) - i128::from(last);
    capture.project(1, 0)?.checked_add(seam.checked_mul(seam)?)
}

// The host establishes the complete scalar cycle, closure, tick and channel
// binding before export. Agreement among the readings does not verify it.
fn export<const N: usize>(
    cycle: [i64; N],
    trace: u64,
    read: impl Fn(&Transitions) -> Option<i128>,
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

fn alternating_zero(cycle: &[i64]) -> Option<bool> {
    let sum = cycle.iter().enumerate().try_fold(0_i128, |sum, (i, &x)| {
        let x = i128::from(x);
        sum.checked_add(if i.is_multiple_of(2) { x } else { -x })
    })?;
    Some(sum == 0)
}

fn direct(cycle: &[i64], lag: usize) -> i128 {
    cycle
        .iter()
        .zip(cycle.iter().cycle().skip(lag))
        .map(|(&a, &b)| (i128::from(a) - i128::from(b)).pow(2))
        .sum()
}

#[test]
fn a_cyclic_sweep_table_can_lose_odd_lag_distances() {
    let odd = [0, 1, -1, 2, 3];
    let closed = export(odd, 1, close_sweep);
    for lag in 0..odd.len() {
        assert_eq!(
            closed.distance(Some(closed.binding), lag, None),
            Some(direct(&odd, lag)),
        );
    }
    let unclosed = export(odd, 1, |block| Some(block.signed_sweep()));
    assert_ne!(
        unclosed.distance(Some(unclosed.binding), 2, None),
        Some(direct(&odd, 2)),
    );

    let repeating = [2, 1, 0, 2, 1, 0];
    let other = [2, -1, 0, 0, 1, -2];
    let a = export(repeating, 2, close_sweep);
    let b = export(other, 3, close_sweep);
    let energy = |xs: [i64; 6]| xs.into_iter().map(|x| x * x).sum::<i64>();
    assert_eq!(energy(repeating), energy(other));
    assert_eq!(a.sweeps, b.sweeps);
    for lag in [0, 2, 4] {
        assert_eq!(direct(&repeating, lag), direct(&other, lag));
    }
    let mut saved = None;
    for (cycle, receipt, expected) in [(repeating, a, 0), (other, b, 24)] {
        let binding = receipt.binding;
        let current = Some(binding);
        let (left, right) = cycle.split_at(cycle.len() / 2);
        // Both fragments have nonzero alternating sums in both records.
        assert_eq!(alternating_zero(left), Some(false));
        assert_eq!(alternating_zero(right), Some(false));
        let bit = alternating_zero(&cycle).map(|zero| (binding, zero));
        assert_eq!(receipt.repeats(current, 1, None), Some(false));
        assert_eq!(receipt.repeats(current, 3, None), None);
        assert_eq!(receipt.repeats(current, 3, bit), Some(expected == 0));
        let stale = Binding {
            first_tick: 1,
            ..binding
        };
        let stale_bit = bit.map(|(_, zero)| (stale, zero));
        assert_eq!(receipt.repeats(current, 3, stale_bit), None);
        assert_eq!(receipt.repeats(current, 1, stale_bit), Some(false));
        assert_eq!(receipt.repeats(Some(stale), 3, bit), None);
        assert_eq!(receipt.repeats(None, 3, bit), None);
        assert_eq!(receipt.repeats(current, cycle.len(), bit), None);
        assert_eq!(receipt.within_from_gap(current, 3, 1), None);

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
                actual.filter(|_| lag.is_multiple_of(2)),
            );
        }
        assert_eq!(receipt.distance(current, 3, one), Some(expected));
        assert_eq!(receipt.within(current, 3, one, (1, 1)), Some(expected <= 1));
        assert_eq!(receipt.within(current, 3, None, (0, 0)), None);
        assert_eq!(receipt.distance(None, 3, one), None);
        if let Some(unbound) = saved {
            assert_eq!(receipt.distance(current, 3, Some(unbound)), None);
            assert_eq!(receipt.within(current, 3, one, (23, 24)), None);
        }
        saved = one;
    }
}

fn check_repeat_family<const N: usize>() {
    for mut digits in 0..3_usize.pow(N as u32) {
        let cycle: [i64; N] = core::array::from_fn(|_| {
            let x = (digits % 3) as i64 - 1;
            digits /= 3;
            x
        });
        let receipt = export(cycle, 1, close_sweep);
        let current = Some(receipt.binding);
        let bit = alternating_zero(&cycle).map(|zero| (receipt.binding, zero));
        for lag in 0..N {
            let shifted = cycle.iter().cycle().skip(lag).take(N);
            let expected = cycle.iter().eq(shifted);
            assert_eq!(receipt.repeats(current, lag, bit), Some(expected));
            if !N.is_multiple_of(2) || lag.is_multiple_of(2) {
                assert_eq!(receipt.repeats(current, lag, None), Some(expected));
            }
        }
    }
}

#[test]
fn three_closed_sweeps_and_one_bit_match_shifted_equality() {
    check_repeat_family::<1>();
    check_repeat_family::<2>();
    check_repeat_family::<3>();
    check_repeat_family::<4>();
    check_repeat_family::<5>();
    check_repeat_family::<6>();
}

#[test]
fn cyclic_gap_rejects_strictly_and_withholds_without_evidence() {
    let cycle = [1, 0, -1, 0];
    let receipt = export(cycle, 1, close_sweep);
    let current = Some(receipt.binding);
    let lag = 2;
    let distance = direct(&cycle, lag);
    assert_eq!(distance, 8);
    assert_eq!(receipt.repeat_gap(current, lag), Some(2 * distance));
    assert_eq!(
        receipt.within_from_gap(current, lag, distance - 1),
        Some(false)
    );
    assert_eq!(receipt.within_from_gap(current, lag, distance), None);
    assert_eq!(
        receipt.within(current, lag, None, (distance, distance)),
        Some(true),
    );
    assert_eq!(receipt.within_from_gap(current, lag, i128::MAX), None);
    assert_eq!(receipt.within_from_gap(current, lag, -1), None);

    let mut missing = export([2, 1, 0, 2, 1, 0], 2, close_sweep);
    let current = Some(missing.binding);
    let bit = Some((missing.binding, true));
    for index in [1, 2, 4] {
        let closed = missing.sweeps[index].take();
        assert_eq!(missing.repeats(current, 3, bit), None);
        missing.sweeps[index] = closed;
    }
    let empty = CyclicSweeps {
        binding: Binding { count: 0, ..WINDOW },
        sweeps: [],
    };
    assert_eq!(empty.repeats(Some(empty.binding), 0, None), None);
    for sweep in [i128::MIN, 1] {
        // The first table overflows C_0; the second makes C_0 - C_2 negative.
        let invalid = CyclicSweeps {
            binding: Binding { count: 3, ..WINDOW },
            sweeps: [Some(0), Some(sweep), Some(0)],
        };
        let current = Some(invalid.binding);
        assert_eq!(invalid.repeats(current, 2, None), None);
        assert_eq!(invalid.within_from_gap(current, 2, 1), None);
    }
}
