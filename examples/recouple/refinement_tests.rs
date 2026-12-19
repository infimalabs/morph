use super::*;
use crate::check::encode;
use crate::staged_phase::{MASS, WITNESS};
use std::collections::BTreeSet;

// Directly normalize the actual fine moments by the primitive fine mass
// shift. No rounded prediction or decoding of the old chart is needed.
fn check_direct<const N: usize>(fine: &Fine, masses: [i64; N], moments: [i64; N], g: i64) {
    let lift = moments
        .iter()
        .sum::<i64>()
        .div_euclid(masses.iter().sum::<i64>() / g);
    assert_eq!(fine.masses, masses);
    assert_eq!(
        fine.moments,
        std::array::from_fn::<_, N, _>(|i| moments[i] - lift * (masses[i] / g))
    );
}

#[test]
fn local_label_recovers_signed_chart_and_a_new_detail() {
    let stamp = 42;
    let [(c0, s0, first), (c1, s1, second)] = WITNESS.map(|moments @ [a, b, c, d]| {
        let coarse = Coarse::freeze(stamp, [28, 20, 16], [a, b, c + d]);
        let split = Split::read(stamp, 2, coarse.scale(), [10, 6], [c, d]);
        let fine = coarse.refine(&[split]).unwrap();
        assert_eq!(fine.stamp, stamp);
        check_direct(&fine, MASS, moments, 2);
        let shape = crate::check::OTHERS[1];
        let details = encode(MASS, moments, shape);
        assert_eq!(
            encode(MASS, fine.moments.try_into().unwrap(), shape),
            details
        );
        assert!(
            coarse
                .refine(&[Split {
                    bucket: None,
                    ..split
                }])
                .is_none()
        );
        assert!(
            coarse
                .refine(&[Split {
                    stamp: stamp + 1,
                    ..split
                }])
                .is_none()
        );
        (coarse, split, details[1])
    });
    assert_eq!((c0, s0.detail, s0.bucket), (c1, s1.detail, Some(0)));
    assert_eq!(s1.bucket, Some(1));
    assert_eq!((first, second), (0, 1));
}

#[test]
fn every_fine_relative_phase_needs_a_symbol_unless_order_is_one() {
    for a in 1..12 {
        let mut labels = BTreeSet::new();
        let mut totals = BTreeSet::new();
        let coarse = Coarse::freeze(1, [12; 3], [-5, 1, -1]);
        let q = 12 / gcd(12, a);
        for k in -q..0 {
            let c = -1 + k;
            let left = predict(c, a, 12) - 2;
            let same_chart = Coarse::freeze(1, [12; 3], [-5 + k, 1 + k, c]);
            assert_eq!(same_chart, coarse);
            let split = Split::read(1, 2, 12, [a, 12 - a], [left, c - left]);
            assert_eq!(split.detail, -2);
            let fine = coarse.refine(&[split]).unwrap();
            check_direct(
                &fine,
                [12, 12, a, 12 - a],
                [-5 + k, 1 + k, left, c - left],
                12 / q,
            );
            assert!(labels.insert(split.bucket));
            assert!(totals.insert(fine.moments.iter().sum::<i64>()));
        }
        assert_eq!(labels.len(), q as usize);
    }

    let coarse = Coarse::freeze(1, [8, 12, 16], [1, -3, -10]);
    let split = Split::read(1, 2, 4, [4, 12], [0, -10]);
    assert_eq!(split.bucket, None);
    check_direct(
        &coarse.refine(&[split]).unwrap(),
        [8, 12, 4, 12],
        [1, -3, 0, -10],
        4,
    );
}

#[test]
fn complementary_splits_compose_but_repeated_orders_do_not() {
    let coarse = Coarse::freeze(1, [12; 3], [0; 3]);
    for k in -6..0 {
        let locals = [6, 4, 6].map(|a| {
            let left = predict(k, a, 12);
            [left, k - left]
        });
        let [s0, s1, s2] =
            std::array::from_fn(|i| Split::read(1, i, 12, [[6, 6], [4, 8], [6, 6]][i], locals[i]));
        let [[a, b], [c, d], [e, f]] = locals;
        let complement = coarse.refine(&[s1, s0]).unwrap();
        check_direct(&complement, [6, 6, 4, 8, 12], [a, b, c, d, k], 2);
        assert_eq!(complement.phase.order, 6);
        let redundant = coarse.refine(&[s0, s2]).unwrap();
        check_direct(&redundant, [6, 6, 12, 6, 6], [a, b, k, e, f], 6);
        assert_eq!(redundant.phase.order, 2);
        let all = coarse.refine(&[s0, s1, s2]).unwrap();
        check_direct(&all, [6, 6, 4, 8, 6, 6], [a, b, c, d, e, f], 2);
        assert_eq!(all.phase.order, complement.phase.order);
        assert!(
            coarse
                .refine(&[s0, Split { bucket: None, ..s1 }, s2])
                .is_none()
        );
        assert!(
            coarse
                .refine(&[
                    s0,
                    s1,
                    Split {
                        bucket: s2.bucket.map(|b| 1 - b),
                        ..s2
                    }
                ])
                .is_none()
        );
    }
}
