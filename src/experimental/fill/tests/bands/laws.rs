//! The law map: feedback in ascending powers, discriminant, real readings.

use crate::{determinant_in_place, polynomial};
use std::{println, vec::Vec};

pub(super) const LAWS: [(&str, &[i128], i128, usize); 18] = [
    ("golden", &[1, 1], 5, 2),
    ("sixth", &[-1, 1], -3, 0),
    ("plastic", &[1, 1, 0], -23, 1),
    ("square", &[1, -1, 2], -23, 1),
    ("supergolden", &[1, 0, 1], -31, 1),
    ("supersilver", &[1, 0, 2], -59, 1),
    ("seven", &[1, 2, -1], 49, 3),
    ("fourteen", &[-1, 2, 1], 49, 3),
    ("third", &[1, 4, 3], 49, 3),
    ("two pairs", &[-1, -1, 1, 1], 117, 0),
    ("small Salem", &[-1, 1, 1, 1], -507, 2),
    ("golden Salem", &[-1, 3, -3, 3], -275, 2),
    ("delay", &[1, 1, 0, 0], -283, 2),
    ("four real", &[-1, -1, 3, 1], 725, 4),
    ("four rests", &[-1, 1, 4, 0], 1957, 4),
    ("join", &[1, 2, -7, -2, 7, 1], 300125, 6),
    ("21", &[-1, 8, -8, -6, 6, 1], 453789, 6),
    ("28", &[7, 0, -14, 0, 7, 0], 1075648, 6),
];

fn monic(q: &[i128]) -> Vec<i128> {
    q.iter().map(|a| -a).chain([1]).collect()
}

#[test]
fn the_trace_form_counts_the_real_readings() {
    for (name, q, disc, real) in LAWS {
        let d = q.len();
        let sums = polynomial::power_sums(&monic(q), 2 * d - 2).unwrap();
        let mut minor = 1_i128;
        let mut pairs = 0;
        let mut zero = false;
        for n in 1..=d {
            let mut rows: Vec<_> = sums.windows(n).take(n).map(<[_]>::to_vec).collect();
            let next = determinant_in_place(&mut rows).unwrap();
            // A zero pivot needs a two-by-two block of negative determinant.
            let change = next != 0 && next.signum() != minor.signum();
            assert!(!zero || change, "{name}: singular pivot at {n}");
            zero = next == 0;
            if !zero {
                pairs += usize::from(change);
                minor = next;
            }
        }
        assert!(!zero);
        assert_eq!((minor, d - 2 * pairs), (disc, real), "{name}");
        println!("{name}: {minor}, {real} real, {pairs} pairs");
    }
}

pub(super) fn law(name: &str) -> &'static [i128] {
    LAWS.iter().find(|row| row.0 == name).unwrap().1
}

// Evaluate p(y) in the power basis of the quotient by g.
fn substitute(p: &[i128], y: &[i128], g: &[i128]) -> Vec<i128> {
    let mut value = Vec::new();
    for &c in p.iter().rev() {
        value = polynomial::multiply_mod(&value, y, g).unwrap();
        if let Some(a) = value.first_mut() {
            *a = a.checked_add(c).unwrap();
        } else if c != 0 {
            value.push(c);
        }
    }
    polynomial::trim(&mut value);
    value
}

fn fold(name: &str, y: &[i128], target: &[i128], inverse: &[i128]) {
    let g = monic(law(name));
    let h = monic(target);
    assert!(substitute(&h, y, &g).is_empty(), "{name}: {y:?}");
    if !inverse.is_empty() {
        assert_eq!(substitute(inverse, y, &g), [0, 1]);
        assert!(substitute(&g, inverse, &h).is_empty());
        assert_eq!(substitute(y, inverse, &h), [0, 1]);
    }
    println!("{name}: {y:?} satisfies {h:?}");
}

#[test]
fn the_folds_satisfy_the_smaller_laws() {
    fold("plastic", &[0, 0, 1], law("square"), &[0, -1, 1]);
    fold("fourteen", &[0, -1], law("seven"), &[0, -1]);
    fold("seven", &[-1, -1, 1], law("third"), &[-2, -4, 1]);
    fold("two pairs", &[0, 0, 1, -1], law("sixth"), &[]);
    fold("small Salem", &[1, 2, 1, -1], &[3, 1], &[]);
    fold("golden Salem", &[2, -2, 3, -1], law("golden"), &[]);
    fold("four real", &[0, 2, 1, -1], law("golden"), &[]);
    fold("join", &[-5, -10, 10, 15, 0, -2], law("seven"), &[]);
    fold("join", &[-4, -19, 13, 29, 1, -4], law("golden"), &[]);
    fold("21", &[0, -3, 0, 1], law("seven"), &[]);
    fold("21", &[-1, -6, 4, 5, -1, -1], &[5, 1], &[]);
    fold("28", &[2, 0, -1], law("seven"), &[]);
    fold("28", &[0, 7, 0, -6, 0, 1], &[7, 0], &[]);
}
