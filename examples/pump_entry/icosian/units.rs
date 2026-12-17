//! Exact witness for the finite icosian units. Each coordinate is (a+bφ)/2.
use morph::{
    experimental::icosian::{HalfShareError, Icosian},
    ring::Golden,
};
use std::collections::BTreeSet;

#[path = "metric.rs"]
mod metric;

#[test]
fn lattice_ladder_unit_norm_and_all_products() {
    let group: BTreeSet<_> = Icosian::units().collect();
    assert_eq!(group.len(), 120);
    for &u in &group {
        assert_eq!(Icosian::from_doubled(u.doubled()), Some(u));
        assert_eq!(u.norm(), Golden([1, 0]));
        assert_eq!(u.checked_mul(u.conjugate().unwrap()), Some(Icosian::ONE));
        for &v in &group {
            assert!(group.contains(&u.checked_mul(v).unwrap()));
        }
    }
}

#[test]
fn icosian_tick_returns_after_thirty_and_keeps_both_energies() {
    let (mut l, mut r, mut state) = (Icosian::ONE, Icosian::ONE, Icosian::ONE);
    let mut q = Icosian::from_doubled([[4, 2], [2, 0], [0, 0], [0, 0]]).unwrap();
    let initial = q;
    for n in 1..=30 {
        l = l.checked_mul(Icosian::LEFT).unwrap();
        r = r.checked_mul(Icosian::RIGHT).unwrap();
        state = state.tick().unwrap();
        assert_eq!(l == Icosian::ONE, n % 5 == 0);
        assert_eq!(r == Icosian::ONE, n % 6 == 0);
        assert_eq!(state, l.checked_mul(r).unwrap());
        assert_eq!(state == Icosian::ONE, n == 30);
        q = q.tick().unwrap();
        assert_eq!(q.norm(), Golden([6, 5]));
        assert_eq!(q.norm().galois(), Some(Golden([11, -5])));
        assert_eq!(
            q.port_energy_fifths(),
            [Golden([34, 42]), Golden([76, -42])]
        );
    }
    assert_eq!(q, initial);
}

#[test]
fn icosian_relative_turns_resolve_the_unit_up_to_sign() {
    // Unit inverses are conjugates. Compare actual endpoints, not the factorization.
    let turns = |q: Icosian, y: Icosian| {
        let inverse = q.conjugate().unwrap();
        (
            y.checked_mul(inverse).unwrap(),
            inverse.checked_mul(y).unwrap(),
        )
    };
    let mut orbits: Vec<_> = Icosian::units().map(|q| (q, q)).collect();
    let mut pairs = BTreeSet::new();
    for n in 1..=30 {
        pairs.clear();
        for (q, y) in &mut orbits {
            *y = y.tick().unwrap();
            pairs.insert(turns(*q, *y));
        }
        // 120 units in antipodal pairs; fewer outputs force a non-antipodal tie.
        assert_eq!(pairs.len() == 60, n % 3 != 0 && n % 5 != 0, "stride {n}");
        let read = |start| {
            let &(_, y) = orbits.iter().find(|&&(q, _)| q == start).unwrap();
            turns(start, y)
        };
        let (a, b) = read(Icosian::ONE);
        assert_eq!(a, read(Icosian::RIGHT).0);
        assert_eq!(b, read(Icosian::LEFT).1);
    }

    // Compare asynchronous captures to synchronous ones at the decoded phase.
    let mut mixed = BTreeSet::new();
    for (start, _) in orbits {
        let mut q = [start; 20];
        for j in 1..q.len() {
            q[j] = q[j - 1].tick().unwrap();
        }
        let a = |j: usize| turns(q[j], q[j + 5]).0;
        let b = |k: usize| turns(q[k], q[k + 3]).1;
        let mut phases = BTreeSet::new();
        for j in 0..5 {
            for k in 0..3 {
                let t = (6 * j + 10 * k) % 15;
                let pair = (a(j), b(k));
                assert_eq!(pair, (a(t), b(t)));
                assert!(phases.insert(pair));
            }
        }
        mixed.extend(phases);
    }
    assert_eq!(mixed.len(), 60);
}

#[test]
fn icosian_half_parities_conjugate_order_and_word_limits() {
    assert!(Icosian::from_doubled([[1, 0], [0, 0], [0, 0], [0, 0]]).is_none());
    let bar = Icosian::LEFT
        .galois_doubled()
        .map(|v| v.0.map(|n| i32::try_from(n).unwrap()));
    assert!(Icosian::from_doubled(bar).is_none());
    let limit = Icosian::from_doubled([[0, 0], [i32::MIN, 0], [0, 0], [0, 0]]).unwrap();
    assert_eq!(limit.conjugate(), None);
    assert_eq!(limit.checked_mul(limit), None);
    assert_eq!(limit.checked_mul(Icosian::ONE), Some(limit));
    assert_eq!(limit.norm().0, [1i128 << 60, 0]);
}

#[test]
fn matched_icosian_pairs_split_in_half_without_rounding() {
    let one = Icosian::ONE;
    let zero = Icosian::from_doubled([[0; 2]; 4]).unwrap();
    let make = |x, i| Icosian::from_doubled([[2 * x, 0], [2 * i, 0], [0; 2], [0; 2]]).unwrap();
    let d = make(1, 1);
    let neg_i = make(0, -1);
    assert_eq!(d.norm(), Golden([2, 0]));
    assert_eq!(d.checked_mul(d), Some(make(0, 2)));

    let balance = Icosian::half_share;
    let undo = Icosian::undo_half_share;
    // Representatives of L/2L: each of four order-basis coefficients is
    // one of 0, 1, φ, 1+φ. Count the classes belonging to DL.
    let basis = [
        one.doubled(),
        make(0, 1).doubled(),
        [[1, 0]; 4],
        [[0, 0], [1, 0], [0, 1], [-1, 1]],
    ];
    let mut divisible = 0;
    for bits in 0..256 {
        let mut p = [[0; 2]; 4];
        for (j, v) in basis.iter().enumerate() {
            let a = (bits >> (2 * j)) & 1;
            let b = (bits >> (2 * j + 1)) & 1;
            for (dst, &[u, v]) in p.iter_mut().zip(v) {
                dst[0] += a * u + b * v;
                dst[1] += a * v + b * (u + v);
            }
        }
        let r = Icosian::from_doubled(p).unwrap();
        divisible += usize::from(balance([r, zero]).is_ok());
    }
    assert_eq!(divisible, 16); // [L:DL] = 256/16
    assert_eq!(balance([one, zero]), Err(HalfShareError::Unmatched));
    assert_eq!(undo([one, zero]), Err(HalfShareError::Unmatched));
    assert_eq!(balance([d, zero]), Ok([one, one]));
    assert_eq!(balance([zero, d]), Ok([one, make(-1, 0)]));
    assert_eq!(balance([one, one]), Ok([make(1, -1), zero]));
    assert_eq!(balance([one, make(-1, 0)]), Ok([zero, make(1, -1)]));
    let q = Icosian::LEFT;
    let adjacent = d.checked_mul(q).unwrap();
    for input in [
        [adjacent, zero],
        [one, one],
        [one, make(-1, 0)],
        [q, q],
        [d, adjacent],
    ] {
        let out = balance(input).unwrap();
        assert_eq!(undo(out), Ok(input));
        assert_eq!(balance(undo(input).unwrap()), Ok(input));
        assert_eq!(
            balance(out).unwrap(),
            input.map(|v| neg_i.checked_mul(v).unwrap())
        );
        let [a, b, y, z] = [input[0], input[1], out[0], out[1]].map(|v| v.norm().0);
        for j in 0..2 {
            assert_eq!(a[j] + b[j], y[j] + z[j]);
        }
    }
    let input = [one, one];
    let tick = |v: Icosian| v.tick().unwrap();
    assert_ne!(
        balance(input.map(tick)).unwrap(),
        balance(input).unwrap().map(tick)
    );
    let m = i32::MAX / 2;
    let high = make(m, 0);
    // The sum of the doubled inputs exceeds i32; both signed outputs still fit.
    assert_eq!(balance([high, high]), Ok([make(m, -m), zero]));
    assert_eq!(undo([make(m, -m), zero]), Ok([high, high]));
    // Only the difference port overflows. Neither direction returns the sum port alone.
    let opposite = [make(m, m), make(-m, -m)];
    assert_eq!(balance(opposite), Err(HalfShareError::OutOfRange));
    assert_eq!(undo(opposite), Err(HalfShareError::OutOfRange));
}
