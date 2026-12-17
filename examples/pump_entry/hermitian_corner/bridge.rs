//! Wilson's doubled L coordinates to the icosian root chart, via the signed tape.
use super::{Oct, S, add, basis, conj, contains, dot, sublattices, times, unit};
use crate::hermitian_corner::mul;
use morph::experimental::icosian::Icosian;

pub(super) fn right(i: usize, x: Oct) -> Oct {
    mul(&x, &unit(i))
}

pub(super) fn gamma(i: usize, x: Oct) -> Oct {
    right(1, right(2, right(i, x)))
}

fn divide(x: Oct, d: i64) -> Oct {
    x.map(|v| {
        assert_eq!(v % d, 0);
        v / d
    })
}

pub(super) fn phi(x: Oct) -> Oct {
    divide((3..=7).fold(x, |a, i| add(&a, &gamma(i, x))), 2)
}

fn d(mut x: Oct) -> Oct {
    for i in (3..7).rev() {
        x = add(&right(i, x), &right(i + 1, x).map(|a| -a));
    }
    divide(x, 4)
}

fn v(x: Oct) -> Oct {
    let y = add(&x, &right(1, x).map(|a| -a));
    divide(add(&y, &right(2, y)), 2)
}

pub(super) fn tick(x: Oct) -> Oct {
    v(d(d(x)))
}

// M sends 1 to e₇−e₀. Recover M⁻¹ without storing either matrix.
pub(super) fn root(mut x: Oct) -> Icosian {
    let tape = std::array::from_fn(|_| {
        let pairing = x[7] - x[0];
        assert_eq!(pairing % 2, 0);
        x = tick(x);
        pairing / 2
    });
    Icosian::from_unit_readings(tape)
        .unwrap()
        .conjugate()
        .unwrap()
}

#[test]
fn signed_tape_identifies_the_metric_tick_and_five_labels() {
    let l = basis();
    let roots = l.map(root);
    let golden = Icosian::from_doubled([[0, 2], [0, 0], [0, 0], [0, 0]]).unwrap();
    for (x, q) in l.into_iter().zip(roots) {
        for (y, r) in l.into_iter().zip(roots) {
            let product = q.conjugate().unwrap().checked_mul(r).unwrap();
            assert_eq!(dot(&x, &y), 4 * product.unit_reading());
        }
        let sixth = d(d(x));
        assert_eq!(
            root(v(x)),
            Icosian::RIGHT.conjugate().unwrap().checked_mul(q).unwrap()
        );
        assert_eq!(
            root(sixth),
            q.checked_mul(Icosian::LEFT.conjugate().unwrap()).unwrap()
        );
        assert_eq!(root(tick(x)).conjugate(), q.conjugate().unwrap().tick());
        for i in 3..=7 {
            assert_eq!(tick(gamma(i, x)), gamma(3 + (i - 1) % 5, tick(x)));
        }
        let mut y = x;
        for _ in 0..6 {
            y = tick(y);
        }
        assert_eq!(y, sixth);
        assert_eq!(root(phi(x)), golden.checked_mul(q).unwrap());
        assert_eq!(phi(phi(x)), add(&x, &phi(x)));
        // C⁶ is orthogonal: compare with I+C⁶+C⁻⁶ by pairing against a basis.
        for z in l {
            assert_eq!(dot(&phi(x), &z), dot(&add(&x, &y), &z) + dot(&x, &d(d(z))));
        }
    }
}

#[test]
fn two_ideal_classes_balance_at_one_contact_without_opposite_steps() {
    let roots = super::wilson_roots();
    let [_, a, b] = sublattices();
    for ideal in [a, b] {
        // The dual tests in contains(), retaining the residue rather than just zero.
        let class = |x: &Oct| ideal.each_ref().map(|v| dot(v, x).rem_euclid(8));
        let mut frames = std::collections::BTreeMap::new();
        for r in &roots {
            frames.entry(class(r)).or_insert_with(Vec::new).push(r);
        }
        assert_eq!(frames.len(), 15);
        for r in &roots {
            let first = class(r);
            let own = &frames[&first];
            assert_eq!(own.len(), 16);
            assert_eq!(own.iter().filter(|s| dot(r, s) == 0).count(), 14);
            for (label, frame) in &frames {
                if *label == first {
                    continue;
                }
                // Doubled Wilson coordinates multiply pairings by four.
                let mut choices = frame.iter().copied().filter(|s| dot(r, s) == -4);
                let s = choices.next().unwrap();
                let t = choices.next().unwrap();
                assert_eq!(choices.count(), 2);
                let pair = add(r, s);
                let sum = std::array::from_fn(|i| (first[i] + label[i]) % 8);
                assert!(frames[&sum].contains(&&pair.map(|x| -x)));
                let fourth = add(&pair, t).map(|x| -x);
                assert!(own.contains(&&fourth));
                assert_eq!(dot(r, &fourth), 0);
                assert_eq!(dot(s, t), 0);
            }
        }
    }
}

#[test]
fn both_right_ideals_need_the_same_golden_branch() {
    let [l, a, b] = sublattices();
    let h = Icosian::from_doubled([[-1, 0], [-1, 2], [1, 0], [1, 0]]).unwrap();
    assert_eq!(h.norm().0, [2, 0]);
    for (s, factor, ideal) in [(S, h, a), (conj(&S), h.conjugate().unwrap(), b)] {
        for x in l {
            let y = times(&x, &s);
            assert_eq!(root(y), factor.checked_mul(root(x)).unwrap());
            for step in [tick, phi] {
                assert!(contains(&l, 1, &step(x)));
                assert!(contains(&ideal, 2, &step(y)));
            }
        }
    }

    // No common invariant line over F₄: the commutator is invertible mod 2.
    let i = Icosian::from_doubled([[0, 0], [2, 0], [0, 0], [0, 0]]).unwrap();
    let q = Icosian::from_doubled([[0, 0], [1, 0], [0, 1], [-1, 1]]).unwrap();
    let iq = i.checked_mul(q).unwrap().doubled();
    let qi = q.checked_mul(i).unwrap().doubled();
    let bracket = Icosian::from_doubled(std::array::from_fn(|j| {
        std::array::from_fn(|k| iq[j][k] - qi[j][k])
    }))
    .unwrap();
    assert_eq!(
        bracket.checked_mul(bracket).unwrap().doubled(),
        [[-6, 0], [0, 0], [0, 0], [0, 0]]
    );

    // (x,−x,0) passes. A different unit on the second block spoils only the total.
    let x = b[0];
    let y = phi(x);
    let z = add(&y, &x.map(|a| -a));
    assert!(contains(&b, 2, &z));
    assert!(!contains(&a, 2, &add(&y, &z)));
}

// X = u e + v + w f. Only v uses doubled coordinates.
type Lift = (i64, Oct, i64);

fn reflect((u, v, w): Lift, c: Oct) -> Lift {
    let k = dot(&c, &c) / 8 - 1;
    let a = u + w * k - dot(&v, &c) / 4;
    (u + k * a, add(&v, &c.map(|x| a * x)), w + a)
}

// Test the whole center coset, not just the mirrors used to make the word.
fn last_center((_, v, w): Lift, offset: Oct) -> Option<Oct> {
    let l = basis();
    let x = add(&v, &offset.map(|a| -w * a));
    for parity in [0, 2] {
        // Coordinates are doubled: neighboring entries of one parity differ by four.
        let nearest = x.map(|a| parity + 4 * (a + (2 - parity) * w).div_euclid(4 * w));
        for i in 0..=8 {
            let mut c = nearest;
            if i < 8 {
                c[i] += if x[i] < w * c[i] { -4 } else { 4 };
            }
            let d = add(&x, &c.map(|a| -w * a));
            if dot(&d, &d) < 8 * w * w && contains(&l, 2, &c) {
                return Some(add(&c, &offset));
            }
        }
    }
    None
}

fn descend(mut state: Lift, offset: Oct, suffix: &[Oct]) -> Lift {
    let mut expected = suffix.iter().rev();
    while state.2 > 0 {
        let Some(c) = last_center(state, offset) else {
            break;
        };
        assert_eq!(expected.next(), Some(&c));
        let previous = reflect(state, c);
        assert!(previous.2 < state.2);
        state = previous;
    }
    assert_eq!(expected.next(), None);
    state
}

#[test]
fn ideal_inversions_recover_the_reduced_word_from_the_moving_null_line() {
    let zero = [0; 8];
    let launch = (1, zero, 0);
    let one = [-2, 0, 0, 0, 0, 0, 0, 2];
    let h = times(&one, &S);
    let [_, right, other] = sublattices();
    assert!(contains(&right, 2, &h));
    assert!(!contains(&other, 2, &h));
    assert_eq!([zero, h, zero, h].into_iter().fold(launch, reflect), launch);

    // Three mutually tangent spheres and a fourth opposite the second.
    let l = basis();
    let a = l[1].map(|x| 2 * x);
    let centers = [zero, a, l[2].map(|x| -2 * x), a.map(|x| -x)];
    for c in centers {
        assert!(contains(&right, 2, &c) && contains(&other, 2, &c));
    }
    let contact = (1, l[1], 1);
    for c in [zero, a] {
        assert_eq!(reflect(contact, c), contact);
    }
    for (word, tangent_prefix) in [
        ([0, 1, 0, 1, 0, 1], 6),
        ([0, 1, 2, 0, 1, 2], 2),
        ([1, 3, 1, 3, 1, 3], 1),
    ] {
        let mut state = launch;
        for (step, i) in word.into_iter().enumerate() {
            state = reflect(state, centers[i]);
            let (u, v, w) = state;
            assert_eq!(dot(&v, &v), 8 * u * w);
            let bound = (step as i64 + 1).pow(2);
            assert!(w >= bound);
            assert_eq!(w == bound, step < tangent_prefix);
        }
        assert_eq!(descend(state, zero, &word.map(|i| centers[i])), launch);
    }
}

#[test]
fn ideal_inversions_reject_a_false_history_after_the_same_first_descent() {
    let zero = [0; 8];
    let launch = (1, zero, 0);
    assert_eq!(descend(launch, zero, &[]), launch);
    let r = [2, 0, 2, 0, 0, 0, 0, 0];
    let contact = (1, r, 1);
    assert_eq!(descend(contact, zero, &[]), contact);
    // The same point is a center under a different residue marking.
    assert_eq!(descend(contact, r, &[r]), launch);
    let odd = S.map(|a| 2 * a);
    assert_eq!(descend(reflect(launch, odd), zero, &[odd]), launch);
    // At 4e₀/3 the nearest even tuple 2e₀ is illegal. Zero still fits.
    let off_axis = (8, [24, 0, 0, 0, 0, 0, 0, 0], 9);
    assert_eq!(descend(off_axis, zero, &[zero]), reflect(off_axis, zero));

    let two_r = r.map(|a| 2 * a);
    let two_q = [4, -4, 0, 0, 0, 0, 0, 0];
    let good = (1, two_r, 4);
    let bad = (5, [12, 4, 0, 0, 0, 0, 0, 0], 4);
    let [valid, invalid] = [good, bad].map(|x| reflect(x, two_q));
    for (u, v, w) in [valid, invalid] {
        assert_eq!(w, 13);
        assert_eq!(dot(&v, &v), 8 * u * w);
        assert!(contains(&basis(), 2, &v));
    }
    let word = [two_r, zero, two_q];
    assert_eq!(descend(valid, zero, &word), launch);
    assert_eq!(descend(invalid, zero, &[two_q]), bad);
}

#[test]
fn ideal_inversions_allow_nine_independent_toggles_but_three_contacts_escape() {
    let [l, right, _] = sublattices();
    let centers: [Oct; 9] = std::array::from_fn(|i| {
        let x = match i {
            0 => [0; 8],
            8 => S,
            _ => std::array::from_fn(|j| 2 * (i64::from(i == j) - i64::from(j == 0))),
        };
        assert!(contains(&l, 1, &x));
        let c = times(&x, &S);
        assert!(contains(&right, 2, &c));
        c
    });
    let launch = (1, [0; 8], 0);
    let state = |mask: usize| {
        let mut x = launch;
        for (i, &c) in centers.iter().enumerate() {
            if mask & (1 << i) != 0 {
                x = reflect(x, c);
            }
        }
        x
    };
    for mask in 0..1_usize << centers.len() {
        let x = state(mask);
        assert_eq!(x.2, i64::from(mask.count_ones()));
        for (i, &c) in centers.iter().enumerate() {
            assert_eq!(reflect(x, c), state(mask ^ (1 << i)));
        }
    }

    let tangent = [[0; 8], l[1].map(|x| 2 * x), l[2].map(|x| -2 * x)];
    let mut x = launch;
    let gains: [_; 12] = std::array::from_fn(|i| {
        let height = x.2;
        x = reflect(x, tangent[i % 3]);
        x.2 - height
    });
    assert_eq!(gains[..3], [1, 3, 9]);
    for w in gains.windows(4) {
        assert_eq!(w[3], 2 * (w[2] + w[1]) - w[0]);
    }
}
