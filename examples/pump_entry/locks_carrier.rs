//! Fixed-grid proof for nearby real period-three and period-four branches.
use super::{Forward, GRID, Law};
use morph::experimental::pump::carrier_append;

type Interval = [i128; 2];
const ONE: Interval = point(1);
const ZERO: Interval = point(0);

const fn point(n: i128) -> Interval {
    [n * GRID; 2]
}

fn ceil(n: i128, d: i128) -> i128 {
    -(-n).div_euclid(d)
}

fn add([a, b]: Interval, [c, d]: Interval) -> Interval {
    [a + c, b + d]
}

fn sub([a, b]: Interval, [c, d]: Interval) -> Interval {
    [a - d, b - c]
}

fn mul([a, b]: Interval, [c, d]: Interval) -> Interval {
    let p = [a * c, a * d, b * c, b * d];
    [
        p.into_iter().min().unwrap().div_euclid(GRID),
        ceil(p.into_iter().max().unwrap(), GRID),
    ]
}

fn square([a, b]: Interval) -> Interval {
    let lo = if a <= 0 && b >= 0 {
        0
    } else {
        (a * a).min(b * b)
    };
    [lo.div_euclid(GRID), ceil((a * a).max(b * b), GRID)]
}

fn hull([a, b]: Interval, [c, d]: Interval) -> Interval {
    [a.min(c), b.max(d)]
}

#[derive(Debug)]
struct Proof {
    clearance: i128,
    multiplier: Interval,
    trace: Interval,
}

fn prove<const N: usize>(n: Interval, d: i128, start: Interval) -> Option<Proof> {
    let [left, right] = n.map(|c| Law::new(Forward, c, d));
    let charge = [(n[0] * GRID).div_euclid(d), ceil(n[1] * GRID, d)];
    let mut y = start;
    let mut itinerary = [[0; 2]; N];
    let mut clearance = i128::MAX;
    let mut multiplier = ONE;
    let mut carrier = [ONE, ZERO, ZERO, ONE];
    for phase in &mut itinerary {
        *phase = y;
        let y2 = square(y);
        let slope = sub(mul(point(3), y2), charge);
        let gap = slope[0].max(-slope[1]);
        if gap <= 0 {
            return None;
        }
        clearance = clearance.min(gap);
        let residual = sub(mul(y, sub(y2, charge)), ONE);
        let top = mul(point(6), mul(y, residual));
        let [lo, hi] = square(slope);
        let reciprocal = [(GRID * GRID).div_euclid(hi), ceil(GRID * GRID, lo)];
        multiplier = mul(multiplier, mul(top, reciprocal));
        carrier = carrier_append(carrier, y, |y, v, old| sub(mul(y, v), old));
        // For fixed y and no intervening pole, the rational tick is monotone
        // (or constant) in q. The fixed-charge image routine already includes
        // the y extrema, so both charge faces bound the full strip.
        y = hull(left.image(y)?, right.image(y)?);
    }
    if y[0] <= start[0] || y[1] >= start[1] || multiplier[0] <= -GRID || multiplier[1] >= GRID {
        return None;
    }
    for (i, phase) in itinerary.iter().enumerate() {
        if itinerary[..i]
            .iter()
            .any(|p| p[0].max(phase[0]) <= p[1].min(phase[1]))
        {
            return None;
        }
    }
    Some(Proof {
        clearance,
        multiplier,
        trace: add(carrier[0], carrier[3]),
    })
}

fn encloses_center<const N: usize>(left: i128, right: i128, d: i128) {
    let [lo, hi] = [left, right].map(|n| {
        let law = Law::new(Forward, n, d);
        (0..N).try_fold(ZERO, |y, _| law.image(y)).unwrap()
    });
    assert!(lo[1] < 0 && hi[0] > 0, "{lo:?} {hi:?}");
}

#[test]
fn off_center_lock_proves_pump_and_carrier_separately() {
    // These rational charge bands straddle their analytic lock centers;
    // the dyadic initial box contains zero and all nearby fixed returns.
    let d = 100_000;
    let start = [-GRID / 512, GRID / 512];
    let q4 = [48_140, 48_143];
    let q3 = [76_594, 76_597];
    for (period, proof) in [(4, prove::<4>(q4, d, start)), (3, prove::<3>(q3, d, start))] {
        let Proof {
            clearance,
            multiplier,
            trace,
        } = proof.unwrap();
        let units = |v: i128| v as f64 / GRID as f64;
        println!(
            "{period}: slope gap ≥ {}, multiplier {:?}, trace {:?}",
            units(clearance),
            multiplier.map(units),
            trace.map(units)
        );
        assert!(clearance > GRID / 4);
        assert!(multiplier[0] > -GRID / 4 && multiplier[1] < GRID / 4);
        if period == 4 {
            assert!(trace[0] > -2 * GRID && trace[1] < 2 * GRID);
        } else {
            assert!(trace[0] > 2 * GRID);
        }
    }
    encloses_center::<4>(q4[0], q4[1], d);
    encloses_center::<3>(q3[0], q3[1], d);
    assert!(prove::<4>([47_000, 49_000], d, start).is_none());
}

#[test]
fn carrier_append_encloses_both_chronological_columns() {
    use crate::exact::{Q, int};

    let tape = [Q::new(-1, 3), Q::new(2, 5), Q::new(7, 4)];
    let mut exact = [int(1), int(0), int(0), int(1)];
    let mut bounds = [ONE, ZERO, ZERO, ONE];
    for y in tape {
        let (n, d) = y.parts();
        let band = [(n * GRID).div_euclid(d), ceil(n * GRID, d)];
        exact = carrier_append(exact, y, |y, v, old| y * v - old);
        bounds = carrier_append(bounds, band, |y, v, old| sub(mul(y, v), old));
    }
    let basis = [[int(1), int(0)], [int(0), int(1)]];
    for (column, start) in basis.into_iter().enumerate() {
        let state = tape.into_iter().fold(start, |[v, old], y| [y * v - old, v]);
        for (row, value) in state.into_iter().enumerate() {
            let i = 2 * row + column;
            let [lo, hi] = bounds[i];
            assert_eq!(exact[i], value);
            assert!(Q::new(lo, GRID) <= value && value <= Q::new(hi, GRID));
        }
    }
}
