//! Read the orientation of an affine E8 block difference in two Hopf samples.
use morph::experimental::cartan::{Cartan, characteristic};
use morph::experimental::icosian::Icosian;
use morph::ring::Golden;

#[test]
fn affine_direction_uses_the_quotient_not_the_finite_coxeter_clock() {
    let star = Cartan::star([1, 2, 5]).unwrap();
    let lap = star.coxeter_element().unwrap();
    let radical = star.radical().unwrap();
    let [null] = radical.as_slice() else { panic!() };
    for (row, &x) in lap.iter().zip(null) {
        assert_eq!(row.iter().zip(null).map(|(a, b)| a * b).sum::<i64>(), x);
    }
    // Remove this one fixed line: (x²−1) Φ₃ Φ₅ remains on the positive quotient.
    assert_eq!(
        characteristic(&lap).unwrap(),
        [1, 1, 0, -1, -1, -1, -1, 0, 1, 1]
    );
}

// Use only the order-five unit as a complex root ζ, never the icosian tick.
fn fifth(k: i32) -> Icosian {
    (0..k.rem_euclid(5)).fold(Icosian::ONE, |v, _| v.checked_mul(Icosian::LEFT).unwrap())
}

type Wide = [Golden; 4];
fn wide(x: Icosian) -> Wide {
    x.doubled().map(|pair| Golden(pair.map(i128::from)))
}

#[test]
fn affine_direction_detects_both_signs_at_equal_gram_area() {
    // The real and signed components of y are convex combinations of these
    // endpoints. The last Cartesian axis points against Im ζ (LEFT[3] < 0).
    for (hand, lag, sign) in [(1, 6, 1), (-1, 12, -1)] {
        for plane in [2, hand] {
            let k = plane * (lag / 6);
            let forward = wide(fifth(-k));
            let backward = wide(fifth(k));
            assert_eq!(forward[0], backward[0]);
            assert_eq!(forward[3].signum(), sign);
            assert_eq!(backward[3].signum(), -sign);
        }
    }
}

// Start p=q=z+u j, so H₀=(1,0) after normalization. Return the two complex
// components of the second tap before division by 2(r+s), factoring √(rs)
// out of the j component. r=|z|², s=|u|², phase=zu/√(rs).
fn second(a: i32, b: i32, r: Golden, s: Golden, phase: Icosian) -> (Wide, Wide) {
    let x = wide(fifth(-a));
    let y = wide(fifth(-b));
    let c = std::array::from_fn(|i| {
        let left = r.checked_mul(x[i]).unwrap();
        left.checked_add(s.checked_mul(y[i]).unwrap()).unwrap()
    });
    let v = wide(phase.checked_mul(fifth(a)).unwrap());
    let w = wide(phase.checked_mul(fifth(b)).unwrap());
    (c, std::array::from_fn(|i| v[i].checked_sub(w[i]).unwrap()))
}

#[test]
fn affine_direction_wrong_lag_loses_even_the_full_second_tap() {
    let one = Golden([1, 0]);
    let phi = Golden([0, 1]);
    for (a, b, r, s) in [(2, -1, phi, one), (4, 2, one, phi)] {
        let forward = second(a, b, r, s, Icosian::ONE);
        let phase = fifth(a + b).doubled().map(|pair| pair.map(|v| -v));
        let backward = second(-a, -b, r, s, Icosian::from_doubled(phase).unwrap());
        assert_ne!(forward.1, [Golden::default(); 4]);
        assert_eq!(forward, backward);
    }
}

#[test]
fn affine_direction_poles_never_move_on_the_sphere() {
    let zero = Icosian::from_doubled([[0; 2]; 4]).unwrap();
    let tap = |p: Icosian, q: Icosian| {
        let norm = |v: Icosian| wide(v.checked_mul(v.conjugate().unwrap()).unwrap())[0];
        let cross = p.checked_mul(q.conjugate().unwrap()).unwrap();
        (cross, norm(p).checked_sub(norm(q)).unwrap())
    };
    for k in -4..=4 {
        assert_eq!(tap(zero, fifth(k)), (zero, Golden([-2, 0])));
        assert_eq!(tap(fifth(k), zero), (zero, Golden([2, 0])));
    }
}
