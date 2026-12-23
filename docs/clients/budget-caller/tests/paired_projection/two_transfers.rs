use super::{close_sweep, lag_rows, signal_lag_two};
use crate::{Binding, Ordered, WINDOW, turn_captures};

#[derive(Clone, Copy, PartialEq)]
enum Prefix {
    Unpriced,
    NeverWorse,
}

#[derive(Clone, Copy, PartialEq)]
struct Plan {
    ring: Binding, // The host verifies the seam and the squared-signal law.
    gain: (i64, u64),
    prefix: Prefix,
}

struct Bills {
    plan: Plan,
    // All three bills use the common scale d^6.
    idle: Option<i128>,
    prefix: Option<i128>,
    terminal: Option<i128>,
}

impl Bills {
    fn terminal_improves(&self) -> Option<bool> {
        Some(self.terminal? < self.idle?)
    }

    fn improves(&self, current: Option<Plan>) -> Option<bool> {
        if current != Some(self.plan) {
            return None;
        }
        let prefix = match self.plan.prefix {
            Prefix::Unpriced => Some(true),
            Prefix::NeverWorse => self.prefix.zip(self.idle).map(|(p, idle)| p <= idle),
        };
        match (prefix, self.terminal_improves()) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        }
    }
}

fn neighbors(i: usize, n: usize) -> (usize, usize) {
    (if i == 0 { n - 1 } else { i - 1 }, (i + 1) % n)
}

fn squared_signal_edit(loads: &[i64], i: usize) -> i128 {
    let (left, right) = neighbors(i, loads.len());
    i128::from(loads[left]).pow(2) - i128::from(loads[right]).pow(2)
}

fn add_square(total: &mut Option<i128>, value: Option<i128>) {
    *total = total
        .zip(value)
        .and_then(|(sum, x)| sum.checked_add(x.checked_pow(2)?));
}

fn rehearse(loads: &[i64], plan: Plan, current_ring: Option<Binding>) -> Option<Bills> {
    let n = loads.len();
    let (p, d) = plan.gain;
    if n == 0 || n != plan.ring.count || current_ring != Some(plan.ring) || p == 0 || d == 0 {
        return None;
    }
    let (p, d) = (i128::from(p), i128::from(d));
    let first_at = |i| {
        d.checked_mul(i128::from(loads[i]))?
            .checked_add(p.checked_mul(squared_signal_edit(loads, i))?)
    };
    let d2 = d.checked_mul(d);
    let d3 = d2.and_then(|d2| d2.checked_mul(d));
    let (mut idle, mut prefix, mut terminal) = (Some(0), Some(0), Some(0));
    let first = first_at(0)?;
    let last = if n == 1 { first } else { first_at(n - 1)? };
    let (mut prev, mut mid) = (last, first);
    // A radius-two stencil on the original ring: retain three first edits,
    // never use a partly updated row, and reuse the seam values.
    let successors = (1..n - 1).map(first_at).chain([Some(last), Some(first)]);
    for (&x, next) in loads.iter().zip(successors) {
        let next = next?;
        let difference = prev.checked_sub(next);
        let second = d2.and_then(|d2| {
            let base = d2.checked_mul(mid)?;
            let difference = difference?;
            if difference == 0 {
                return Some(base);
            }
            let edit = difference.checked_mul(prev.checked_add(next)?)?;
            base.checked_sub(p.checked_mul(edit)?)
        });
        add_square(&mut idle, d3.and_then(|d3| d3.checked_mul(i128::from(x))));
        add_square(&mut prefix, d2.and_then(|d2| d2.checked_mul(mid)));
        add_square(&mut terminal, second);
        (prev, mid) = (mid, next);
    }
    Some(Bills {
        plan,
        idle,
        prefix,
        terminal,
    })
}

// D((D(x²))²) vanishes iff the absolute first edits repeat at lag two.
// Comparing magnitudes avoids squaring the first edits just to test equality.
fn same_endpoint(loads: &[i64]) -> bool {
    (0..loads.len()).all(|i| {
        let (left, right) = neighbors(i, loads.len());
        squared_signal_edit(loads, left).abs() == squared_signal_edit(loads, right).abs()
    })
}

struct LagSweep {
    ring: Binding,
    lag: usize,
    value: i128,
}

fn same_from_sweeps(
    binary_ring: Option<Binding>, // Verified x² ∈ {0,1} on this closed ring.
    current_ring: Option<Binding>,
    reads: [Option<LagSweep>; 2],
) -> Option<bool> {
    let ring = binary_ring?;
    if current_ring != Some(ring) || ring.count == 0 {
        return None;
    }
    let read = |lag| {
        let lag = lag % ring.count;
        reads
            .iter()
            .flatten()
            .find(|r| r.lag == lag && r.ring == ring)
            .map(|r| r.value)
    };
    // The same reading can serve both requests when the reduced lags coincide.
    Some(read(1)? == read(3)?.checked_neg()?)
}

// Independent small oracle: distribute the effect of each source site
// to its neighbors. Numerators have denominator d*q² if the input uses q.
fn literal_move<const N: usize>(xs: [i128; N], p: i128, d: i128, q: i128) -> [i128; N] {
    let mut edited = xs.map(|x| d * q * x);
    apply_literal_signal(&mut edited, xs, p);
    edited
}

fn apply_literal_signal<const N: usize>(edited: &mut [i128; N], xs: [i128; N], p: i128) {
    for (i, x) in xs.into_iter().enumerate() {
        let edit = p * x * x;
        edited[(i + 1) % N] += edit;
        edited[(i + N - 1) % N] -= edit;
    }
}

fn spend(xs: impl IntoIterator<Item = i128>) -> i128 {
    xs.into_iter().map(|x| x * x).sum()
}

fn lag_read<const N: usize>(signal: [i64; N], ring: Binding, lag: usize) -> LagSweep {
    let lag = lag % N;
    let capture = Ordered::capture(ring, &lag_rows(signal, lag)).unwrap();
    LagSweep {
        ring,
        lag,
        value: close_sweep(&capture.motion).unwrap(),
    }
}

fn plan(count: usize, gain: (i64, u64), prefix: Prefix) -> Plan {
    Plan {
        ring: Binding { count, ..WINDOW },
        gain,
        prefix,
    }
}

#[test]
fn terminal_saving_does_not_clear_a_prefix() {
    const IDLE_BILL: i128 = 1458;
    const PREFIX_BILL: i128 = 1620;
    const LOWER_TERMINAL: i128 = 1354;
    const HIGHER_TERMINAL: i128 = 1570;
    let rings = [[-1, 0, 0, 1, 0], [-1, 0, 1, 0, 0]];
    let paired = rings.map(|xs| xs.map(|x| (x, x * x)));
    let [(ga, a), (gb, b)] = paired.map(turn_captures);
    assert_eq!(ga.gram, gb.gram);
    assert_eq!(a.motion, b.motion);
    for (pairs, capture) in paired.into_iter().zip([a, b]) {
        assert_eq!(close_sweep(&capture.motion), Some(0));
        assert_eq!(
            signal_lag_two(pairs, capture.binding),
            Some((capture.binding, 2))
        );
    }

    let terminals = [
        [LOWER_TERMINAL, HIGHER_TERMINAL],
        [HIGHER_TERMINAL, LOWER_TERMINAL],
    ];
    for (xs, expected) in rings.into_iter().zip(terminals) {
        let start = xs.map(i128::from);
        for (p, bill) in [1, -1].into_iter().zip(expected) {
            let (gain, d) = (i128::from(p), 3);
            let first = literal_move(start, gain, d, 1);
            let last = literal_move(first, -gain, d, d);
            let mut frozen = first;
            apply_literal_signal(&mut frozen, start, -gain);
            assert_eq!(frozen, start.map(|x| d * x));
            assert_eq!(
                (spend(first.map(|x| d * d * x)), spend(last)),
                (PREFIX_BILL, bill)
            );
            for prefix in [Prefix::Unpriced, Prefix::NeverWorse] {
                let plan = plan(xs.len(), (p, 3), prefix);
                let saved = rehearse(&xs, plan, Some(plan.ring)).unwrap();
                assert_eq!(
                    (saved.idle, saved.prefix, saved.terminal),
                    (Some(IDLE_BILL), Some(PREFIX_BILL), Some(bill))
                );
                assert_eq!(saved.terminal_improves(), Some(bill < IDLE_BILL));
                assert_eq!(
                    saved.improves(Some(plan)),
                    Some(prefix == Prefix::Unpriced && bill < IDLE_BILL)
                );
            }
        }
    }
}

fn check_binary<const N: usize>(xs: [i64; N]) -> bool {
    let plan = plan(N, (1, 2), Prefix::Unpriced);
    let start = xs.map(i128::from);
    let positive = literal_move(literal_move(start, 1, 2, 1), -1, 2, 2);
    let negative = literal_move(literal_move(start, -1, 2, 1), 1, 2, 2);
    let same = positive == negative;
    assert_eq!(same_endpoint(&xs), same);
    let signal = xs.map(|x| x * x);
    let one = lag_read(signal, plan.ring, 1);
    let three = (1 % N != 3 % N).then(|| lag_read(signal, plan.ring, 3));
    assert_eq!(
        same_from_sweeps(Some(plan.ring), Some(plan.ring), [Some(one), three]),
        Some(same)
    );
    same
}

#[test]
fn tied_terminal_bills_can_hide_different_endpoints() {
    const IDLE_BILL: i128 = 384;
    const PREFIX_BILL: i128 = 448;
    const TERMINAL_AND_GAP: [(i128, i128); 2] = [(324, 16), (256, 0)];
    let rings = [[-1, 0, -1, 1, 0, 1, -1, 1], [-1, 0, 1, -1, 1, 0, -1, 1]];
    let paired = rings.map(|xs| xs.map(|x| (x, x * x)));
    let [(ga, a), (gb, b)] = paired.map(turn_captures);
    assert_eq!(ga.gram, gb.gram);
    assert_eq!(a.motion, b.motion);
    for (xs, (bill, gap)) in rings.into_iter().zip(TERMINAL_AND_GAP) {
        let start = xs.map(i128::from);
        let positive = literal_move(literal_move(start, 1, 2, 1), -1, 2, 2);
        let negative = literal_move(literal_move(start, -1, 2, 1), 1, 2, 2);
        assert_eq!(
            spend(positive.into_iter().zip(negative).map(|(x, y)| x - y)),
            gap
        );
        for p in [1, -1] {
            let plan = plan(xs.len(), (p, 2), Prefix::Unpriced);
            let saved = rehearse(&xs, plan, Some(plan.ring)).unwrap();
            assert_eq!(
                (saved.idle, saved.prefix, saved.terminal),
                (Some(IDLE_BILL), Some(PREFIX_BILL), Some(bill))
            );
            assert_eq!(saved.improves(Some(plan)), Some(true));
        }
        assert_eq!(check_binary(xs), gap == 0);
    }
    assert!(check_binary([1]));
    assert!(check_binary([-1, 0]));
    assert!(check_binary([1, -1, 1]));
    assert!(!check_binary([1, 0, 0, -1, 0]));

    const NONBINARY_RING: [i64; 8] = [7, 2, 13, 2, 17, 2, 13, 2];
    const NONBINARY_LAG_FOUR_DISTANCE: i128 = 115200;
    let xs = NONBINARY_RING;
    let start = xs.map(i128::from);
    assert_eq!(
        literal_move(literal_move(start, 1, 2, 1), -1, 2, 2),
        literal_move(literal_move(start, -1, 2, 1), 1, 2, 2)
    );
    assert!(same_endpoint(&xs));
    let y = start.map(|x| x * x);
    assert_eq!(
        spend(
            y.into_iter()
                .zip(y.into_iter().cycle().skip(4))
                .map(|(x, y)| x - y)
        ),
        NONBINARY_LAG_FOUR_DISTANCE
    );
    let ring = plan(xs.len(), (1, 2), Prefix::Unpriced).ring;
    let signal = xs.map(|x| x * x);
    let reads = [
        Some(lag_read(signal, ring, 1)),
        Some(lag_read(signal, ring, 3)),
    ];
    assert_eq!(same_from_sweeps(None, Some(ring), reads), None);
}

#[test]
fn a_plan_and_its_saved_signal_need_verified_evidence() {
    let xs = [-1, 0, 0, 1, 0];
    let plan = plan(xs.len(), (1, 3), Prefix::Unpriced);
    let mut stale = plan.ring;
    stale.stamp.calibration += 1;
    assert!(rehearse(&xs, plan, Some(stale)).is_none());
    let saved = rehearse(&xs, plan, Some(plan.ring)).unwrap();
    assert_eq!(saved.improves(None), None);
    assert_eq!(
        saved.improves(Some(Plan {
            gain: (-1, 3),
            ..plan
        })),
        None
    );
    assert_eq!(
        saved.improves(Some(Plan {
            prefix: Prefix::NeverWorse,
            ..plan
        })),
        None
    );

    let signal = xs.map(|x| x * x);
    let stale_reads = [
        Some(lag_read(signal, plan.ring, 1)),
        Some(lag_read(signal, stale, 3)),
    ];
    let bound = Some(plan.ring);
    assert_eq!(same_from_sweeps(bound, bound, [None, None]), None);
    assert_eq!(same_from_sweeps(bound, bound, stale_reads), None);
    let reads = [
        Some(lag_read(signal, plan.ring, 1)),
        Some(lag_read(signal, plan.ring, 3)),
    ];
    assert_eq!(same_from_sweeps(bound, None, reads), None);

    const BILL_OVERFLOW_LOAD: i64 = 1 << 62;
    const TERMINAL_OVERFLOW_LOAD: i64 = 1 << 20;
    let large = [0, BILL_OVERFLOW_LOAD, 0, 0, 0];
    let big = Plan {
        gain: (1, 1),
        ..plan
    };
    let overflow = rehearse(&large, big, bound).unwrap();
    assert_eq!(overflow.improves(Some(big)), None);
    let prefix_only = Plan {
        prefix: Prefix::NeverWorse,
        ..big
    };
    let large_prefix = [0, TERMINAL_OVERFLOW_LOAD, 0, 0, 0];
    let saved = rehearse(&large_prefix, prefix_only, bound).unwrap();
    assert_eq!(saved.terminal_improves(), None);
    assert_eq!(saved.improves(Some(prefix_only)), Some(false));
    // Endpoint equality can still be rejected without forming those bills.
    assert!(!same_endpoint(&large));
}
