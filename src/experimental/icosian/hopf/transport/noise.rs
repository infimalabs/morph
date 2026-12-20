use super::{Axis, Carry, I, J, ONE, Q, Reading, norm, plus, scale};

// Each pair is a nonnegative squared quantity: numerator, denominator.
type Square = (i128, i128);

fn distinguish((num, den): Square, (error, error_den): Square) -> bool {
    num * error_den > 4 * error * den
}

fn tagged_gap((gain, den): Square, (gap, gap_den): Square) -> Square {
    (gain * gap, den * gap_den)
}

fn direct_gap(a: [Q; 2], b: [Q; 2], pair_den: i128, [x, y]: [i128; 2]) -> Square {
    let a_tap = Reading::from_pair(a);
    let b_tap = Reading::from_pair(b);
    assert_eq!(a_tap, b_tap);
    // Independent coordinate calculation: all five H coordinates cancel.
    let first: i128 = a
        .into_iter()
        .zip(b)
        .map(|(p, q)| norm(scale(plus(p, scale(q, -1)), y)))
        .sum();
    (first, pair_den.pow(2) * (x.pow(2) + y.pow(2)))
}

#[test]
fn hopf_transport_tagged_observation_refuses_touching_balls() {
    let pair = [scale(ONE, 3), scale(ONE, 4)];
    let opposite_axis = [scale(J, 3), scale(J, 4)];
    for coefficients @ [x, y] in [[1_i128, 0], [4, 3], [3, 4], [0, 1], [64, 1]] {
        let gain = (y.pow(2), x.pow(2) + y.pow(2));
        let (gap, den) = tagged_gap(gain, (2, 1));
        let (direct, direct_den) = direct_gap(pair, opposite_axis, 5, coefficients);
        assert_eq!(gap * direct_den, direct * den);
        assert_eq!(distinguish((gap, den), (0, 1)), y != 0);
        assert!(!distinguish((gap, den), (gap, 4 * den))); // Exact midpoint.
        assert_eq!(distinguish((gap, den), (gap, 8 * den)), y != 0);
        assert_eq!(
            distinguish((gap, den), (1, 64)),
            matches!(coefficients, [4, 3] | [3, 4] | [0, 1])
        );
    }
    // Retaining the full representative also distinguishes signs that all
    // commands in the proposed tap interface, even late ones, identify.
    assert_eq!(
        direct_gap(pair, pair.map(|q| scale(q, -1)), 5, [0, 1]),
        (100, 25)
    );
    assert_eq!(
        Reading::from_pair(pair),
        Reading::from_pair(pair.map(|q| scale(q, -1)))
    );
}

fn sign(value: i128, den: i128, (error, error_den): (i128, i128)) -> Option<bool> {
    (value.abs() * error_den > error * den).then_some(value > 0)
}

#[test]
fn hopf_transport_prediction_margin_shrinks_for_the_same_axis_separation() {
    const ERROR: (i128, i128) = (1, 8);
    for (a, b, expected) in [(3, 4, Some(true)), (1, 64, None)] {
        let turns = [I, ONE];
        for (gauge, wanted) in [(ONE, expected), (J, expected.map(|e| !e))] {
            let full = [scale(gauge, a), scale(gauge, b)];
            let current = Reading::from_pair(full);
            let axis = Axis::measured(1, gauge);
            assert_eq!(axis.den, 1);
            assert_eq!(axis.image, if gauge == ONE { I } else { scale(I, -1) });
            let carry = Carry::restore(current, 1, (1, axis));
            let far_or_near = carry.chart().forecast(turns, carry.axis).unwrap();
            assert_eq!(far_or_near, Reading::from_pair(super::right(full, turns)));
            let v = far_or_near.cross[1];
            let den = far_or_near.den;
            assert_eq!(v.abs() * (a * a + b * b), 2 * a * b * den);
            assert_eq!(sign(v, den, ERROR), wanted);
            assert_eq!(sign(v, den, (v.abs(), den)), None);
            // An actually available finer reading can restore the decision.
            assert_eq!(sign(v, den, (1, 64)), Some(gauge == ONE));
        }
    }
}

#[test]
fn hopf_transport_read_cost_depends_on_reuse_and_precision() {
    const READ_PRICE: usize = 2;
    const BYTE_PRICE: usize = 1;
    let full_bytes = size_of::<[[i8; 4]; 2]>(); // Common denominator 5 is supplied.
    let stored_bill = |queries_at_save: usize| READ_PRICE * queries_at_save + BYTE_PRICE;
    // Price a query and execute its separated sign on the four-world family.
    for u in [ONE, I, J, super::K] {
        let full = [scale(u, 3), scale(u, 4)];
        let current = Reading::from_pair(full);
        let fresh = |axis, index| {
            let reading = Reading::from_pair(super::right(full, [axis, ONE]));
            sign(reading.cross[index], reading.den, (1, 8)).unwrap()
        };
        let saved = [I, J].map(|a| fresh(a, if a == I { 1 } else { 2 }));
        let mut after_restart = 0;
        for (query, axis) in [(0, I), (1, J), (0, I)] {
            let residual = Axis::measured(query + 1, u);
            let decoded = Carry::restore(current, 1, (1, residual))
                .advance([axis, ONE])
                .unwrap();
            assert_eq!(saved[query], decoded.reading.cross[query + 1] > 0);
            assert_eq!(saved[query], fresh(axis, query + 1));
            after_restart += READ_PRICE;
        }
        assert!(READ_PRICE < stored_bill(1));
        assert!(stored_bill(2) < after_restart);
        assert!(after_restart < full_bytes * BYTE_PRICE);
    }
}
