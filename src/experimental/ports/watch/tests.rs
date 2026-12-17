use super::{Error, Residual::*, Watch};
use crate::experimental::ports::{Limits, read};
use std::vec::Vec;

const LIMITS: Limits = Limits {
    order: 2,
    delay: 0,
    stride: 1,
    readmit: false,
};

fn residuals<const N: usize>(watch: &mut Watch<'_>, row: [i64; N]) -> Vec<super::Residual> {
    watch
        .push(&row.map(Some))
        .unwrap()
        .iter()
        .map(|check| check.residual)
        .collect()
}

#[test]
fn one_beat_can_keep_the_sum_or_be_invisible() {
    let x = [0, 1, 4, 9, 16, 25];
    let y = [2, -3, 1, 1, 0, 7];
    let sum: [i64; 6] = std::array::from_fn(|i| x[i] + y[i]);
    let prefix = [&x[..], &y, &x, &y, &sum];
    let reading = read(&prefix, LIMITS).unwrap();
    let mut watch = reading.watch(&prefix).unwrap();
    // Two copies and four sums, not one check per listing port.
    let event = [13, 17, 10, 20, 30];
    let signature = |w: &mut Watch<'_>| {
        let checks = w.push(&event.map(Some)).unwrap();
        assert_eq!(checks.len(), 6);
        let value = |ports: &[usize]| {
            checks
                .iter()
                .find(|c| c.fresh().map(|t| t.port).eq(ports.iter().copied()))
                .unwrap()
                .residual
        };
        assert_eq!(value(&[0, 2]), Miss(3));
        assert_eq!(value(&[1, 3]), Miss(-3));
        assert_eq!(value(&[0, 1, 4]), Held);
        assert_eq!(value(&[2, 3, 4]), Held);
        checks.iter().map(|c| c.residual).collect::<Vec<_>>()
    };
    let first = signature(&mut watch);
    let mut changed = reading.watch(&prefix).unwrap();
    assert_eq!(signature(&mut changed), first);
    // Faster than four aligned samples for a fresh two-port fit.
    for _ in 0..8 {
        let back = residuals(&mut watch, [10, 20, 10, 20, 30]);
        assert_eq!(back.iter().filter(|&&r| r == Returned).count(), 4);
        assert_eq!(signature(&mut watch), first);
        assert_eq!(residuals(&mut changed, event), first);
    }
    let mut invisible = reading.watch(&prefix).unwrap();
    // Both originals and copies gain three, the sum gains six.
    assert_eq!(residuals(&mut invisible, [13, 23, 13, 23, 36]), [Held; 6]);
    let isolated = residuals(&mut invisible, [10, 20, 10, 20, 31]);
    assert_eq!(isolated.iter().filter(|&&r| r == Miss(-1)).count(), 4);
}

#[test]
fn a_miss_echoes_through_the_other_tied_alignment() {
    let cycle: Vec<_> = (0..30).map(|t| [3, 1, 4][t % 3]).collect();
    let late: Vec<_> = (0..30).map(|t| [3, 1, 4][(t + 1) % 3]).collect();
    let prefix = [&cycle[..], &late[..]];
    let reading = read(&prefix, Limits { delay: 2, ..LIMITS }).unwrap();
    let mut watch = reading.watch(&prefix).unwrap();
    assert!(matches!(watch.push(&[None]), Err(Error::Shape)));
    let first = watch.push(&[Some(3), Some(9)]).unwrap();
    assert_eq!(
        first[0]
            .fresh()
            .map(|t| (t.port, t.offset))
            .collect::<Vec<_>>(),
        [(1, 2)]
    );
    assert_eq!((first[0].residual, first[1].residual), (Miss(-8), Held));
    assert_eq!(residuals(&mut watch, [1, 4]), [Returned, Miss(-8)]);
    assert_eq!(residuals(&mut watch, [4, 3]), [Held, Returned]);
}

#[test]
fn a_missing_total_affects_only_the_checks_that_need_it() {
    let prefix = [&[3, 1, 4, 1, 5, 9, 2, 6][..], &[3, 4, 8, 9, 14, 23, 25, 31]];
    let reading = read(&prefix, Limits { delay: 1, ..LIMITS }).unwrap();
    let mut watch = reading.watch(&prefix).unwrap();
    assert_eq!(residuals(&mut watch, [5, 37]), [Miss(-1)]);
    assert_eq!(residuals(&mut watch, [3, 39]), [Miss(1)]);
    assert_eq!(watch.push(&[Some(2), None]).unwrap()[0].residual, Missing);
    assert_eq!(residuals(&mut watch, [1, 42]), [Missing]);
    assert_eq!(residuals(&mut watch, [4, 46]), [Returned]);
    let mut cold = reading.watch(&[&[], &[]]).unwrap();
    assert_eq!(residuals(&mut cold, [4, 46]), [Missing]);
}

#[test]
fn a_large_product_is_not_evidence_of_a_miss() {
    // x - m*y + m²*z = 0. All three weights fit but m²*z can overflow.
    let m = 1 << 40;
    let x = [0, m, 0, 0, 0, 0];
    let y = [0, 1, m, 0, 0, 0];
    let z = [0, 0, 1, 0, 0, 0];
    let prefix = [&x[..], &y, &z];
    let reading = read(&prefix, LIMITS).unwrap();
    let mut watch = reading.watch(&prefix).unwrap();
    assert_eq!(residuals(&mut watch, [0, 0, i64::MAX]), [Refused]);
    assert_eq!(residuals(&mut watch, [0, m, 1]), [Held]);
}
