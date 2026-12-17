use crate::polynomial::{Error, alias, cadence, div_rem};
use std::vec;

#[test]
fn least_scalar_return_agrees_with_consecutive_powers() {
    for degree in 1..=4 {
        for mut digits in 0..5usize.pow(degree) {
            let mut law = (0..degree)
                .map(|_| {
                    let c = (digits % 5) as i128 - 2;
                    digits /= 5;
                    c
                })
                .collect::<std::vec::Vec<_>>();
            law.push(1);
            for _ in 0..2 {
                let mut power = vec![1];
                let mut first = None;
                assert_eq!(cadence(&law, 0), Ok(None));
                for k in 1..=24 {
                    if first.is_none() {
                        power.insert(0, 0);
                        let Ok((_, next)) = div_rem(&power, &law) else {
                            break;
                        };
                        power = next;
                        if let [scale] = power[..] {
                            first = Some((k, scale));
                        }
                    }
                    assert_eq!(cadence(&law, k), Ok(first), "g={law:?} limit={k}");
                }
                for c in &mut law {
                    *c = -*c;
                }
            }
        }
    }
}

#[test]
fn horizon_does_not_create_a_return_or_require_a_larger_scale() {
    assert_eq!(cadence(&[-1, -1, 1], 1_000_000), Ok(None));
    assert_eq!(cadence(&[-1, -1, 0, 1], 1_000_000), Ok(None));
    // Some, but not all, roots collide. Repeating a root does not add pairs.
    assert_eq!(cadence(&[-1, 0, 0, 0, -1, 1], usize::MAX), Ok(None));
    assert_eq!(cadence(&[1, 0, -2, 0, 1], usize::MAX), Ok(None));
    let huge = [1i128 << 100, -(1i128 << 50), 1];
    assert_eq!(cadence(&huge, 2), Ok(None));
    assert_eq!(cadence(&huge, 12), Err(Error::ArithmeticLimit));
    assert_eq!(cadence(&[i128::MIN, -1], 1), Ok(Some((1, i128::MIN))));
    assert_eq!(cadence(&[i128::MIN, 1], 1), Err(Error::ArithmeticLimit));
    // Both ratios ±i occur, but not at a common scalar before tick four.
    assert_eq!(cadence(&[-1, 1, -1, 1], 3), Ok(None));
    assert_eq!(cadence(&[-1, 1, -1, 1], 4), Ok(Some((4, 1))));
}

#[test]
fn first_scalar_return_includes_ratios_between_distinct_factors() {
    // Φ₅ Φ₈ = (1 + x + x² + x³ + x⁴)(1 + x⁴). A root of each gives a
    // ratio of order 40, attaining φ(40) = 16 = 8²/4.
    let law = [1, 1, 1, 1, 2, 1, 1, 1, 1];
    assert_eq!(cadence(&law, 39), Ok(None));
    assert_eq!(cadence(&law, 40), Ok(Some((40, 1))));
    assert_eq!(alias(&law, 40), Ok(Some(vec![-1, 1])));
}
