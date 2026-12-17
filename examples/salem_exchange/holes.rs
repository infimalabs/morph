//! A known clock with one bad value is not a clock with one dropped tick.
//!
//! Keep the origin and all timestamps, but not the primitive height. The
//! inputs are Shimada's 23 affine contact diagrams and the outside mirror J
//! meeting one mark-one node per component (arXiv:2311.18309, Table 3.1 and
//! §§4–5). From the null vector w write the orbit as w + sum(x_i r_i).
//! Each reflection replaces x_i by the adjacent sum minus x_i, plus one
//! only at J, since only that normal pairs to −1 with w. Thus the J register
//! gives the negative pairing with w even when the normals are dependent.
//!
//! Repeat J then each contact once in fixed order. In that order let L, U
//! be the strictly lower and upper parts of the adjacency matrix. Writing
//! X for the register series from lap one, the simultaneous equations are
//! (I−L−z(U−I)) X = e_J/(1−z). Thus the J series is the contact-only
//! determinant divided by (1−z) times the full determinant. Each determinant
//! is det(I−zT) for its homogeneous lap T=(I−L)^−1(U−I).
//! Cyclic moves preserve both full and contact-only determinants. On trees
//! these moves and commuting unrelated contacts cover all orders. On a cycle
//! retain the count q of forward edges: two orientations with equal counts
//! differ by a vertex potential (one across reversed edges, zero otherwise).
//! Normalize its minimum to zero. Flip a positive source and decrease its
//! potential until all agree. Reversal identifies q and m−q on m sites.
//!
//! Across distinct labels, the first, second and third differing ticks give
//! the clean, one-erasure and one-substitution deadlines. One erasure hides
//! at most one difference. A common tape within one change of both rows can
//! hide two by taking one differing value from each, but never three.
//! One last scalar by itself cannot tolerate either damage: an erased value
//! or one arbitrary replacement is consistent with every candidate.
#[path = "holes/clock.rs"]
mod clock;

use std::collections::BTreeSet;

const N: usize = 15;

struct Row {
    name: &'static str,
    q: Vec<usize>,
    u: [i128; N],
}

fn cases() -> Vec<Row> {
    let mut rows = Vec::new();
    clock::orders(|name, q| {
        rows.push(Row {
            name,
            q: q.to_vec(),
            u: clock::readings(name, q),
        });
    });
    rows
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Type,
    Order,
}

type Label<'a> = (&'static str, &'a [usize]);

impl Target {
    fn label(self, row: &Row) -> Label<'_> {
        (row.name, if self == Self::Order { &row.q } else { &[] })
    }

    fn survivors<'a>(
        self,
        rows: &'a [Row],
        tape: &[Option<i128>],
        errors: usize,
    ) -> BTreeSet<Label<'a>> {
        rows.iter()
            .filter(|row| {
                row.u
                    .iter()
                    .zip(tape)
                    .filter(|(x, y)| y.is_some_and(|v| v != **x))
                    .nth(errors)
                    .is_none()
            })
            .map(|row| self.label(row))
            .collect()
    }
}

#[test]
fn first_three_distinguishing_ticks_over_all_pairs() {
    let rows = cases();
    for (target, labels, first) in [(Target::Type, 23, 9), (Target::Order, 158, 13)] {
        assert_eq!(target.survivors(&rows, &[], 0).len(), labels);
        let mut worst = [0; 3];
        let mut alone = [true; N];
        for (i, a) in rows.iter().enumerate() {
            for b in &rows[..i] {
                if target.label(a) == target.label(b) {
                    continue;
                }
                let mut differences = 0;
                for (t, unique) in alone.iter_mut().enumerate() {
                    if a.u[t] == b.u[t] {
                        *unique = false;
                    } else if differences < 3 {
                        worst[differences] = worst[differences].max(t + 1);
                        differences += 1;
                    }
                }
                assert_eq!(
                    differences, 3,
                    "{} {:?} vs {} {:?}",
                    a.name, a.q, b.name, b.q
                );
            }
        }
        println!(
            "{target:?}: clean, erased, wrong {worst:?}; clean last reading alone {:?}",
            alone.iter().position(|&ok| ok).map(|t| t + 1)
        );
        assert_eq!(worst, [first, first + 1, first + 2]);
        assert!(alone[first - 1], "{target:?} needs more than lap {first}");
    }
}

#[test]
fn one_unit_can_change_the_label_until_two_more_readings_arrive() {
    let rows = cases();
    let find = |name: &str, q: &[usize]| rows.iter().find(|r| r.name == name && r.q == q).unwrap();
    for (target, a, b, split, values) in [
        (
            Target::Type,
            find("A15D9", &[1]),
            find("2A12", &[2, 2]),
            9,
            [1950, 1949],
        ),
        (
            Target::Order,
            find("A24", &[11]),
            find("A24", &[12]),
            13,
            [234, 233],
        ),
    ] {
        let i = split - 1;
        assert_eq!(a.u[..i], b.u[..i]);
        assert_eq!([a.u[i], b.u[i]], values);
        let mut tape = a.u.map(Some);
        let both = BTreeSet::from([target.label(a), target.label(b)]);
        let original = BTreeSet::from([target.label(a)]);
        for (value, errors, deadline) in [(None, 0, split + 1), (Some(b.u[i]), 1, split + 2)] {
            tape[i] = value;
            let before = target.survivors(&rows, &tape[..deadline - 1], errors);
            assert!(both.is_subset(&before));
            assert_eq!(target.survivors(&rows, &tape[..deadline], errors), original);
        }
    }
}

#[cfg(feature = "experimental")]
#[test]
fn cusp_pivots_on_hole_clocks_change_the_square_not_the_decision() {
    use morph::experimental::rank::cusp_pivots;

    for (name, q, lag, reading, square, rank, determinant) in [
        ("A24", &[11][..], 11, 234, (3, 2), 24, 25),
        ("A24", &[12], 11, 233, (2, 1), 24, 25),
        ("A24", &[10], 10, 145, (3, 2), 20, 3125),
        ("A15D9", &[1], 7, 1950, (21, 10), 22, 508),
        ("2A12", &[2, 2], 7, 1949, (5, 2), 12, 53248),
    ] {
        let u = clock::readings::<28>(name, q);
        assert_eq!(u[lag + 1], reading);
        let rows = cusp_pivots(&u).unwrap();
        assert_eq!(rows[lag].square, square);
        assert_eq!(rows.iter().position(|r| r.square.0 == 0), Some(rank));
        assert!(rows[rank..].iter().all(|r| r.square == (0, 1)));
        let volume = rows[..rank]
            .iter()
            .fold(1, |d, row| d * row.square.0 / row.square.1);
        assert_eq!(volume, determinant);
        if name == "A24" {
            for (j, row) in rows.iter().enumerate() {
                let returns = |len| i128::from(j % len == 0);
                assert_eq!(row.correlation, returns(q[0]) + returns(25 - q[0]));
            }
        }
    }
}

#[test]
fn leech_contact_orders_hide_drift_until_the_next_sweep() {
    // Golay numerators: u_i = 4e_i / sqrt(8), c = u_0. The centers
    // c ± u_i are zero, twice c, or a signed pair of fours.
    // Store Ae + Bf + sum x_i u_i and reflect in N(c + s u_i) - e.
    type Lift = (i64, i64, [i64; 24]);
    let sweep = |(mut a, mut b, mut x): Lift, keep: usize| {
        for side in [-1, 1] {
            for i in 0..24 {
                let s = if i < keep { side } else { -side };
                let h = if i == 0 { 1 + 2 * s } else { 1 };
                let pairing = 2 * (x[0] + s * x[i]) - a - b * h;
                a -= pairing * h;
                b -= pairing;
                x[0] -= pairing;
                x[i] -= pairing * s;
            }
        }
        (a, b, x)
    };

    let start = (1, 0, [0; 24]);
    let mut contact = (2, 2, [0; 24]);
    contact.2[0] = 2;
    let first = sweep(start, 24);
    for keep in 0..=24 {
        assert_eq!(sweep(contact, keep), contact);
        let mut v = start;
        for n in 1..=3 {
            v = sweep(v, keep);
            assert_eq!(v.1, 96 * n * n);
        }
        // Same continuation, different first orders. Recover the actual
        // signed displacement, not only its square.
        let (a, b, mut x) = sweep(sweep(start, keep), 24);
        assert_eq!(b, 16 * keep as i64);
        x[0] -= b;
        assert_eq!(x, std::array::from_fn(|i| if i < keep { 4 } else { 0 }));
        assert_eq!(a, 1 + b + 2 * x[0]);
    }
    assert_eq!(sweep(first, 0), start);
}
