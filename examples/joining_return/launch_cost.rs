//! Bounded common-launch schedules, not arbitrary equal-read arrival tapes.
use morph::polynomial::{FactorOrder, factor_order};

const D: [i128; 4] = [1, 0, -1, -1];
const SHORT: [usize; 2] = [2, 3];
const LONG: [usize; 2] = [1, 5];

fn parity(a: &[i64]) -> i64 {
    a.iter().rev().fold(0, |sum, &x| x - sum)
}

fn cost(a: &[i64]) -> i64 {
    a.iter().map(|x| x.abs()).sum()
}

fn shift_add(a: &mut [i64], b: &[i64], scale: i64) {
    for (x, &y) in a.iter_mut().zip(b) {
        *x += scale * y;
    }
}

fn power(k: usize) -> Vec<i64> {
    let mut p = vec![1];
    for _ in 0..k {
        let mut next = vec![0; p.len() + 3];
        shift_add(&mut next, &p, 1);
        shift_add(&mut next[2..], &p, -1);
        shift_add(&mut next[3..], &p, -1);
        p = next;
    }
    p
}

// Search Q = p R within the arrival budget, from the constant end. Because
// p[0] = 1, choosing the next coefficient of R fixes the next digit of Q.
fn within_budget(p: &[i64], span: usize, budget: i64) -> Option<Vec<i64>> {
    let last = (span + 1).checked_sub(p.len())?;
    fn visit(p: &[i64], a: &mut [i64], last: usize, i: usize, budget: i64, target: i64) -> bool {
        let carry = a[i];
        let sign = if i.is_multiple_of(2) { 1 } else { -1 };
        if i == last {
            // p(-1) = 1. The last coefficient must supply the remaining parity.
            let r = sign * target;
            shift_add(&mut a[i..], p, r);
            if cost(&a[i..]) <= budget {
                return true;
            }
            shift_add(&mut a[i..], p, -r);
            return false;
        }
        for fixed in -budget..=budget {
            let r = fixed - carry;
            shift_add(&mut a[i..], p, r);
            if visit(p, a, last, i + 1, budget - fixed.abs(), target - sign * r) {
                return true;
            }
            shift_add(&mut a[i..], p, -r);
        }
        false
    }
    let mut a = vec![0; span + 1];
    visit(p, &mut a, last, 0, budget, 1).then_some(a)
}

// Independent enumeration over routings, not quotient coefficients. The late
// nonnegative route counts uniquely force the early signed counts: Q mod p = 0.
fn route_exists(p: &[i64], span: usize, budget: i64) -> bool {
    let degree = p.len() - 1;
    let forced: Vec<_> = (degree..=span)
        .map(|tick| {
            let mut monomial = vec![0; tick + 1];
            monomial[tick] = 1;
            for i in (degree..=tick).rev() {
                let scale = monomial[i] * p[degree];
                shift_add(&mut monomial[i - degree..], p, -scale);
            }
            monomial.truncate(degree);
            for c in &mut monomial {
                *c = -*c;
            }
            monomial
        })
        .collect();
    fn visit(forced: &[Vec<i64>], early: &mut [i64], sign: i64, budget: i64, late: i64) -> bool {
        let Some((column, rest)) = forced.split_first() else {
            return late + parity(early) == 1 && cost(early) <= budget;
        };
        for count in 0..=budget {
            // Identical routes may be deleted. At a tick all remaining pairs
            // therefore put L on one side and S on the other, or have count zero.
            for &route in if count == 0 { &[1][..] } else { &[1, -1] } {
                let digit = route * count;
                shift_add(early, column, digit);
                if visit(rest, early, -sign, budget - count, late + sign * digit) {
                    return true;
                }
                shift_add(early, column, -digit);
            }
        }
        false
    }
    let sign = if degree.is_multiple_of(2) { 1 } else { -1 };
    visit(&forced, &mut vec![0; degree], sign, budget, 0)
}

fn check_routing(q: &[i64], m: usize, contrast: i64) {
    let mut a = vec![0; q.len() + 5];
    let mut b = vec![0; q.len() + 5];
    for (tick, &digit) in q.iter().enumerate() {
        let (first, second) = if digit < 0 {
            (SHORT, LONG)
        } else {
            (LONG, SHORT)
        };
        for (i, j) in first.into_iter().zip(second) {
            a[tick + i] += digit.abs();
            b[tick + j] += digit.abs();
        }
    }
    let arrivals = 2 * cost(q);
    assert_eq!([a.iter().sum::<i64>(), b.iter().sum()], [arrivals; 2]);
    assert_eq!(parity(&a) - parity(&b), contrast);
    let difference: Vec<_> = a.iter().zip(b).map(|(&x, y)| i128::from(x - y)).collect();
    assert!(
        matches!(factor_order(&difference, &D), Ok(FactorOrder::Finite { order, .. }) if order == m)
    );
}

// Folding modulo z^3 + 1 is a necessary test independent of launch span.
// Do not route a surviving bucket vector: its original ticks are gone.
fn folded_minimum(divisor: [i64; 2], budget: i64) -> Option<i64> {
    let [h, k] = divisor; // h + k*w, w^2 = w - 1
    let norm = h * h + h * k + k * k;
    let mut best = None;
    for a in -budget..=budget {
        let left = budget - a.abs();
        for b in -left..=left {
            let c = 1 - a + b; // a - b + c = Q(-1) = 1
            let used = cost(&[a, b, c]);
            if used > budget {
                continue;
            }
            let (x, y) = (a - c, b + c); // a + b*w + c*w^2
            // Multiply by the conjugate h+k-k*w before dividing by the norm.
            if ((h + k) * x + k * y) % norm == 0 && (h * y - k * x) % norm == 0 {
                best = Some(best.unwrap_or(used).min(used));
            }
        }
    }
    best
}

fn four_read_register(q: &[i64]) -> [i64; 9] {
    let p = power(3);
    let mut state = [0; 9];
    for &digit in q.iter().rev() {
        // Horner update z*s + digit mod D^3, whose leading coefficient is -1.
        let top = state[8];
        state.rotate_right(1);
        state[0] = digit;
        shift_add(&mut state, &p, top);
    }
    state
}

#[cfg_attr(test, test)]
pub(super) fn report() {
    for (m, minimum) in [(2, 3), (4, 25)] {
        let p = power(m - 1);
        let span = p.len() - 1;
        assert_eq!(cost(&p), minimum);
        assert_eq!(within_budget(&p, span - 1, minimum), None);
        assert!(!route_exists(&p, span - 1, minimum));
        check_routing(&p, m, -2);

        let mut parity_null = vec![0; p.len() + 1];
        shift_add(&mut parity_null, &p, 1);
        shift_add(&mut parity_null[1..], &p, 1);
        check_routing(&parity_null, m, 0);

        for window in span..=span + 3 {
            assert_eq!(within_budget(&p, window, minimum - 1), None);
            assert!(!route_exists(&p, window, minimum - 1));
            let q = within_budget(&p, window, minimum).unwrap();
            assert_eq!(cost(&q), minimum);
            assert!(route_exists(&p, window, minimum));
            check_routing(&q, m, -2);
            println!(
                "{m} matched reads, span at most {window}: {minimum} changed launches, {} arrivals per tape",
                2 * minimum
            );
        }
        let divisor = if m == 2 { [3, -1] } else { [19, -18] };
        assert_eq!(folded_minimum(divisor, minimum - 1), None);
        assert_eq!(folded_minimum(divisor, minimum), Some(minimum));
        if m == 4 {
            assert_eq!(four_read_register(&p), [0; 9]);
            let mut fold = [0; 3];
            for (i, &digit) in p.iter().enumerate() {
                fold[i % 3] += if i % 6 < 3 { digit } else { -digit };
            }
            assert_eq!(fold, [7, -6, -12]);
            assert_ne!(four_read_register(&fold), [0; 9]);
            println!("D^3 folds to {fold:?}; the fold fails the native match");
        }
        println!("{m} matched reads, any span: minimum {minimum} changed launches");
    }
}
