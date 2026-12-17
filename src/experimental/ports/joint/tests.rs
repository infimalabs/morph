use super::{Error, Joint, joint};
use crate::experimental::ports::{Limits, read};
use std::{vec, vec::Vec};

fn plastic() -> Vec<i64> {
    let mut x = vec![1, 0, 0];
    for t in 0..26 {
        x.push(x[t] + x[t + 1]);
    }
    x
}

fn tap(x: &[i64], [a, b, c]: [i64; 3]) -> Vec<i64> {
    x.windows(3)
        .take(25)
        .map(|s| a * s[0] + b * s[1] + c * s[2])
        .collect()
}

fn check(ports: &[&[i64]], stride: usize, expected: [i128; 3]) -> Joint {
    let result = joint(ports, 3, stride, 26).unwrap().unwrap();
    assert_eq!(result.image.factors(), expected);
    assert_eq!(result.image.image_gain(), expected[2]);
    assert_eq!(result.image.image_index(), Some(expected.iter().product()));
    let source = result.source.as_ref().unwrap();
    let limits = Limits {
        order: 3,
        delay: 0,
        stride: 1,
        readmit: false,
    };
    let reading = read(&[source], limits).unwrap();
    assert_eq!(reading.stretches[0][0].law, [-1, -1, 0, 1]);
    assert_eq!(reading.stretches[0][0].end, source.len());
    // The generator spans precisely the joint lattice, not merely one of
    // equal index. Adding it to the actual tapes must leave the index alone.
    let mut augmented: Vec<_> = ports.iter().map(|p| &p[..source.len()]).collect();
    augmented.push(source);
    for set in [&augmented[..], &augmented[ports.len()..]] {
        let again = joint(set, 3, stride, 0).unwrap().unwrap();
        assert_eq!(again.image.factors(), expected);
    }
    result
}

#[test]
fn rational_filter_relations_do_not_decide_integer_redundancy() {
    let x = plastic();
    let y = tap(&x, [-2, 1, 0]);
    let w = tap(&x, [3, 2, 1]);
    check(&[&y], 1, [1, 1, 5]);
    check(&[&w], 1, [1, 5, 5]);
    let both = check(&[&y, &w], 1, [1, 1, 1]);
    // Shift the unobserved source by a unit and undo it in both filters:
    // T^-1 = T² - 1 on this law.
    let other_y = tap(&x[1..], [3, 0, -2]);
    let other_w = tap(&x[1..], [-1, 1, 3]);
    assert_ne!(x[0], x[1]);
    assert_eq!((&y, &w), (&other_y, &other_w));
    assert_eq!(joint(&[&other_y, &other_w], 3, 1, 26), Ok(Some(both)));
    let scaled = check(&[&tap(&x, [-6, 3, 0]), &tap(&x, [9, 6, 3])], 1, [3, 3, 3]);
    let primitive: Vec<_> = scaled
        .source
        .unwrap()
        .into_iter()
        .map(|n| {
            assert_eq!(n % 3, 0);
            n / 3
        })
        .collect();
    check(&[&primitive], 1, [1, 1, 1]);
}

#[test]
fn stride_six_never_imports_a_missing_phase() {
    let x = plastic();
    let y = tap(&x, [-2, 1, 0]);
    let w = tap(&x, [3, 2, 1]);
    let result = check(&[&y[..15], &w[..15]], 6, [1, 1, 5]);
    assert_eq!(result, check(&[&y, &w], 6, [1, 1, 5]));
    // One congruence on actual windows; even a later scheduled start
    // respects it. A tap one tick later does not.
    let residue = |s: &[i64]| (-2 * s[0] - s[1] + s[2]).rem_euclid(5);
    for port in [&y, &w, result.source.as_ref().unwrap()] {
        assert!(port.windows(3).step_by(6).all(|s| residue(s) == 0));
    }
    assert_ne!(residue(&y[1..]), 0);
    assert_eq!(joint(&[&y[..14], &w[..14]], 3, 6, 26), Err(Error::Shape));
}

#[test]
fn lack_of_a_shared_law_differs_from_an_arithmetic_or_search_limit() {
    let x = plastic();
    assert_eq!(joint(&[&x[..7], &[1; 7]], 3, 1, 0), Ok(None));
    assert_eq!(joint(&[&x], 3, 0, 0), Err(Error::Shape));
    let high = [i64::MAX, 0, 0, i64::MAX, 0, 0, i64::MAX];
    assert_eq!(joint(&[&high], 3, 1, 0), Err(Error::Refused));
    let y = tap(&x, [-2, 1, 0]);
    let w = tap(&x, [3, 2, 1]);
    let limited = joint(&[&y, &w], 3, 1, 0).unwrap().unwrap();
    assert_eq!(limited.image.image_index(), Some(1));
    assert_eq!(limited.source, Err(Error::Refused));
}
