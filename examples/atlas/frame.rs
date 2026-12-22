//! Checks for the frame mechanisms: the six-slot register and its blind
//! plane, the marked ball, volume under steps, the two-sided ruler rule, and
//! separating a moved reader from a moved state.

#[path = "deforming_cell.rs"]
mod deforming_cell;
#[cfg(test)]
#[path = "null_planes.rs"]
mod null_planes;
#[cfg(test)]
#[path = "plastic_layers.rs"]
mod plastic_layers;
#[cfg(test)]
#[path = "plastic_split.rs"]
mod plastic_split;
#[cfg(test)]
#[path = "split_factors.rs"]
mod split_factors;
#[path = "transport.rs"]
mod transport;
#[path = "volume_tape.rs"]
mod volume_tape;
#[path = "zorn_witness.rs"]
mod zorn_witness;

#[cfg(test)]
use morph::experimental::frame::FrameStep::{PaddedGolden, Plastic};
use morph::{
    LogScale, cut,
    experimental::{
        bridge::{Change, Order, Reading, Refusal, separate},
        frame::{BallRead, SixRegister},
        joining::{short_next, short_prev},
    },
};

use crate::{
    Card,
    ga::{Mv, add, close, det, euclid, grade, grade_trace, hyperbolic, near, plane, rotor, times},
    station_factor,
};
use transport::exterior_frame;
use zorn_witness::{
    integral_probes, plastic_stretches, sphere_spiral, split_probes, zorn_real_forms, zorn_split,
};
#[cfg(test)]
use zorn_witness::{wilson_products, zorn_automorphism};

pub const CARDS: &[Card] = &[
    Card {
        id: "FRAME.REG",
        arrow: "step; keeps",
        witness: register,
    },
    Card {
        id: "FRAME.NULL",
        arrow: "reading; forgets",
        witness: null,
    },
    Card {
        id: "FRAME.BALL",
        arrow: "ratio; keeps",
        witness: ball,
    },
    Card {
        id: "FRAME.DECIDE",
        arrow: "projection; forgets",
        witness: decide_card,
    },
    Card {
        id: "FRAME.EXT",
        arrow: "step; keeps",
        witness: exterior,
    },
    Card {
        id: "FRAME.TURN",
        arrow: "ratio + turn; keeps",
        witness: turn_card,
    },
    Card {
        id: "BRIDGE.SPLIT",
        arrow: "reading; buys; aligns",
        witness: bridge_split,
    },
    Card {
        id: "BRIDGE.PAIR",
        arrow: "reading; forgets; aligns",
        witness: bridge_pair,
    },
    Card {
        id: "BRIDGE.TAGS",
        arrow: "projection; forgets; aligns",
        witness: bridge_tags,
    },
];

const ONE: SixRegister = SixRegister([[1, 0, 0], [0, 0, 0]]);
// h = ρ(2φ − 1) and k = (3ρ² − 2)(2φ − 1) span the plane both stationary
// readers are blind to.
const H: SixRegister = SixRegister([[0, -1, 0], [0, 2, 0]]);
const K: SixRegister = SixRegister([[2, 0, -3], [-4, 0, 6]]);

fn sum(x: SixRegister, y: SixRegister) -> SixRegister {
    SixRegister(std::array::from_fn(|row| {
        std::array::from_fn(|j| x.0[row][j] + y.0[row][j])
    }))
}

fn register() -> String {
    let entry = sum(ONE, H);
    assert_eq!(entry, SixRegister([[1, -1, 0], [0, 2, 0]]));
    let stepped = entry.golden_step().unwrap();
    assert_eq!(stepped, SixRegister([[0, 2, 0], [1, 1, 0]]));
    assert_eq!(stepped.undo_golden(), Some(entry));
    let rho = SixRegister([[0, 1, 0], [0, 0, 0]]);
    let phi = SixRegister([[0, 0, 0], [1, 0, 0]]);
    assert_eq!(entry.checked_mul(phi), Some(stepped));
    // A plastic step leaves the tie intact. A golden step separates it.
    let before = entry.plastic_trace().unwrap();
    let after = stepped.plastic_trace().unwrap();
    assert_eq!((before, after), ([2, 0, 0], [1, 5, 0]));
    assert_eq!(ONE.plastic_trace(), Some(before));
    for x in [ONE, entry] {
        let moved = x.plastic_step().unwrap();
        assert_eq!(x.checked_mul(rho), Some(moved));
        assert_eq!(moved.plastic_trace(), Some([0, 2, 0]));
    }
    assert_eq!(phi.plastic_trace(), Some([1, 0, 0]));
    assert_eq!(SixRegister::from_plastic_pair(before, after), Some(entry));

    // Each reading is a row acting on the six coefficients by the scalar part.
    let e = euclid(6);
    let flat = |r: SixRegister| {
        let [a, b] = r.0;
        e.vector(&[a[0], a[1], a[2], b[0], b[1], b[2]].map(|c| c as f64))
    };
    for j in 0..3 {
        let row = add(&times(&e.blade(1 << j), 2.0), &e.blade(1 << (j + 3)));
        assert_eq!(e.dot(&row, &flat(entry)), before[j] as f64);
        assert_eq!(e.dot(&row, &flat(stepped)), after[j] as f64);
    }
    // The step keeps six-dimensional volume up to sign.
    let clock = |[a, b, c]: [i64; 3]| [a, c, b];
    let images: Vec<Vec<f64>> = (0..6)
        .map(|i| {
            let mut unit = [[0; 3]; 2];
            unit[i / 3][i % 3] = 1;
            let unit = SixRegister(unit);
            let ticked = unit.0.map(|row| short_next(clock(row)).unwrap());
            let moved = unit.plastic_step().unwrap();
            assert_eq!(unit.checked_mul(rho), Some(moved));
            assert_eq!(moved.0.map(clock), ticked);
            assert_eq!(moved.undo_plastic(), Some(unit));
            unit.golden_step()
                .unwrap()
                .0
                .into_iter()
                .flatten()
                .map(|c| c as f64)
                .collect()
        })
        .collect();
    assert_eq!(det(&images).abs(), 1.0);

    assert_eq!(SixRegister::from_plastic_pair([1, 0, 0], [0, 0, 0]), None);
    assert!(
        SixRegister([[i64::MAX, 0, 0], [1, 0, 0]])
            .golden_step()
            .is_none()
    );
    "1 and 1 − ρ + 2φρ both read (2, 0, 0) on the plastic port, then (0, 2, 0) after ×ρ. \
     With ×φ instead they read (1, 0, 0) and (1, 5, 0)."
        .into()
}

fn null() -> String {
    let hh = H.checked_mul(H).unwrap();
    let hk = H.checked_mul(K).unwrap();
    let kk = K.checked_mul(K).unwrap();
    assert_eq!(hh, SixRegister([[0, 0, 5], [0, 0, 0]]));
    assert_eq!(hk, SixRegister([[15, 5, 0], [0, 0, 0]]));
    assert_eq!(kk, SixRegister([[20, 45, -15], [0, 0, 0]]));
    let [a, b, c] = [hh, hk, kk].map(SixRegister::total_trace);
    assert_eq!([a, b, c], [20, 90, 60]);
    assert_eq!(a * c - b * b, -6900);
    // Both stationary readers are blind to h and k.
    for blind in [H, K] {
        assert_eq!(blind.golden_trace(), Some([0, 0]));
        assert_eq!(blind.plastic_trace(), Some([0, 0, 0]));
    }

    // A real chart of the trace form: h and k as vectors of signature (1,1).
    let s = hyperbolic();
    let h = s.vector(&[20.0_f64.sqrt(), 0.0]);
    let k = s.vector(&[90.0 / 20.0_f64.sqrt(), 345.0_f64.sqrt()]);
    assert!(near(s.dot(&h, &h), 20.0, 1e-9) && near(s.dot(&h, &k), 90.0, 1e-9));
    assert!(near(s.dot(&k, &k), 60.0, 1e-9));
    let slope = |sign: f64| (-9.0 + sign * 69.0_f64.sqrt()) / 6.0;
    let (plus, minus) = (
        add(&h, &times(&k, slope(1.0))),
        add(&h, &times(&k, slope(-1.0))),
    );
    assert!(near(s.dot(&plus, &plus), 0.0, 1e-9) && near(s.dot(&minus, &minus), 0.0, 1e-9));
    assert!(near(s.dot(&plus, &minus), -230.0, 1e-9));
    // 69 is not a square, so neither null slope is a ratio of whole numbers.
    assert!((1..=9_i64).all(|root| root * root != 69));
    "on the plane both stationary readers miss, the trace form of h and k is 20, 90, 60 with \
     determinant −6900; the null vectors h + rk for r = (−9 ± √69)/6 pair to −230. Since 69 is \
     not a square, no nonzero rational vector on the plane is null"
        .into()
}

fn ball() -> String {
    let read = BallRead::from_disk(0.75).unwrap();
    assert_eq!((read.disk, read.skin, read.bulk), (0.75, 0.5, 0.875));
    let tighter = BallRead::from_disk(15.0 / 16.0).unwrap();
    assert_eq!((tighter.skin, tighter.bulk), (0.75, 0.984375));
    assert_eq!(BallRead::from_skin_bulk(0.5, 0.875, 1e-13), Some(read));
    // The three measures are one cut seen through three powers.
    let power = |p: f64| LogScale::from_ln(p.ln()).unwrap();
    assert!(near(
        cut::transport(0.75, power(0.5)).unwrap(),
        read.skin,
        1e-12
    ));
    assert!(near(
        cut::transport(0.75, power(1.5)).unwrap(),
        read.bulk,
        1e-12
    ));
    // Powers 3, 1/2 and 2/3 multiply to one: the loop closes.
    let around = [3.0, 0.5, 2.0 / 3.0]
        .iter()
        .try_fold(0.36, |share, &p| cut::transport(share, power(p)));
    assert!(near(around.unwrap(), 0.36, 1e-12));

    // The cylinder is selected by the squared length of the part of a position
    // off the marked axis.
    let e = euclid(3);
    let axis = e.vector(&[0.0, 0.0, 1.0]);
    let off_axis = |p: &Mv, axis: &Mv| {
        let planar = add(p, &times(axis, -e.dot(p, axis)));
        e.dot(&planar, &planar)
    };
    let stored = e.vector(&[0.0, 0.0, 0.9]);
    assert!(off_axis(&stored, &axis) < 0.75);
    assert!(off_axis(&stored, &e.vector(&[1.0, 0.0, 0.0])) > 0.75);

    assert_eq!(BallRead::from_skin_bulk(0.5, 0.5, 1e-13), None);
    assert_eq!(BallRead::from_disk(1.5), None);
    "a cut at disk fraction 3/4 reads skin 1/2 and bulk 7/8, and 15/16 reads 3/4 and 63/64; \
     the three are one cut under powers 1, 1/2 and 3/2; skin 1/2 with bulk 1/2 belongs to no \
     cut and is refused"
        .into()
}

#[test]
fn ball_reader_pure_separation() {
    let at = |a| BallRead::from_disk(1.0 - a * a).unwrap();
    let min_gap = |r: BallRead| (r.disk - r.skin).min(r.bulk - r.disk).min(r.bulk - r.skin);
    let best = at(2.0 / 3.0);
    for (got, expected) in [
        (best.skin, 1.0 / 3.0),
        (best.disk, 5.0 / 9.0),
        (best.bulk, 19.0 / 27.0),
    ] {
        assert!(near(got, expected, 1e-14));
    }
    for (a, expected) in [(3.0 / 5.0, 18.0 / 125.0), (3.0 / 4.0, 9.0 / 64.0)] {
        assert!(near(min_gap(at(a)), expected, 1e-14));
        assert!(min_gap(at(a)) < min_gap(best));
    }
    let e = 2.0 / 27.0;
    assert!(near(best.disk + e, 17.0 / 27.0, 1e-14));
    assert!(near(best.bulk - e, 17.0 / 27.0, 1e-14));
    assert!(near(min_gap(best), 2.0 * e, 1e-14));
    for (a, common) in [(0.0, 1.0), (1.0, 0.0)] {
        let r = at(a);
        assert_eq!((r.skin, r.disk, r.bulk), (common, common, common));
    }
}

#[test]
fn ball_reader_fixed_mixture() {
    let at = |a| BallRead::from_disk(1.0 - a * a).unwrap();
    let coefficients = |a| {
        let r = at(a);
        (r.skin - r.disk, r.bulk - r.disk)
    };
    let determinant = |a1, a2| {
        let (s1, b1) = coefficients(a1);
        let (s2, b2) = coefficients(a2);
        (s1 * b2 - s2 * b1).abs()
    };
    let gap = 1.0 / 5.0_f64.sqrt();
    let best = determinant((1.0 - gap) / 2.0, (1.0 + gap) / 2.0);
    let competing = determinant(0.25, 0.75);
    assert!(near(best, 1.0 / (25.0 * 5.0_f64.sqrt()), 1e-14));
    assert_eq!(competing, 9.0 / 512.0);
    assert!(best > competing);
    for (a1, a2) in [(0.0, 0.5), (0.5, 1.0), (0.5, 0.5)] {
        assert_eq!(determinant(a1, a2), 0.0);
    }

    let mix = |a| {
        let r = at(a);
        r.disk / 4.0 + r.skin / 4.0 + r.bulk / 2.0
    };
    let normalized = |a, y| (y - at(a).disk) / (a * (1.0 - a));
    let (a1, a2, a3) = (0.5, 0.25, 0.75);
    let (y1, y2, y3) = (mix(a1), mix(a2), mix(a3));
    assert_eq!(y1, at(a1).disk);
    assert_eq!((y2, y3), (117.0 / 128.0, 59.0 / 128.0));
    let inverse = |y1, y2| {
        let (r1, r2) = (normalized(a1, y1), normalized(a2, y2));
        let b = (r2 - r1) / (a2 - a1);
        let s = a1 * b - r1;
        (1.0 - s - b, s, b)
    };
    let (disk, skin, bulk) = inverse(y1, y2);
    assert_eq!((disk, skin, bulk), (0.25, 0.25, 0.5));
    let predicted = -skin + a3 * bulk;
    assert_eq!(normalized(a3, y3), predicted);
    assert_ne!(normalized(a3, at(a3).disk), predicted);

    // Both readings lie within the respective pure ranges, but their joint fit is not convex.
    let (_, skin, _) = inverse(25.0 / 32.0, 123.0 / 128.0);
    assert_eq!(skin, -1.0 / 8.0);
}

fn decide_card() -> String {
    let (plain, hidden) = (ONE, sum(ONE, H));
    // Both stationary readings agree on the two entries.
    assert_eq!(plain.golden_trace(), hidden.golden_trace());
    assert_eq!(plain.plastic_trace(), hidden.plastic_trace());
    // "Is the first plastic reading positive" is constant on the pair: answer it now.
    assert!(plain.plastic_trace().unwrap()[0] > 0 && hidden.plastic_trace().unwrap()[0] > 0);
    // "Is the ρ coefficient negative" differs on the pair: it needs the probe.
    assert_ne!(plain.0[0][1] < 0, hidden.0[0][1] < 0);
    let probe = |entry: SixRegister| {
        let before = entry.plastic_trace().unwrap();
        let after = entry
            .golden_step()
            .and_then(SixRegister::plastic_trace)
            .unwrap();
        SixRegister::from_plastic_pair(before, after).unwrap()
    };
    assert_eq!((probe(plain), probe(hidden)), (plain, hidden));

    // The two entries differ by a vector every stationary row annihilates.
    let e = euclid(6);
    let difference = e.vector(&[0.0, -1.0, 0.0, 0.0, 2.0, 0.0]);
    for j in 0..3 {
        let row = add(&times(&e.blade(1 << j), 2.0), &e.blade(1 << (j + 3)));
        assert_eq!(e.dot(&row, &difference), 0.0);
    }
    "1 and 1 − ρ + 2φρ agree on both stationary readings. A golden step and another \
     plastic reading reveal which entry has a negative ρ coefficient."
        .into()
}

// Bounded integer replay; cross is the face bivector in oriented normal coordinates.
fn moving_simplex() {
    type V = [i64; 3];
    let step = |v| short_next(v).unwrap();
    let four = |v| step(step(step(step(v))));
    let sub = |a: V, b: V| std::array::from_fn(|i| a[i] - b[i]);
    let cross = |[a, b, c]: V, [x, y, z]: V| [b * z - c * y, c * x - a * z, a * y - b * x];
    let dot = |a: V, b: V| a.into_iter().zip(b).map(|(x, y)| x * y).sum::<i64>();
    let face_volume = |a, b, c, d| {
        let face = cross(sub(b, a), sub(c, a));
        (face, dot(face, sub(d, a)))
    };
    let lift = |face @ [x, y, z]: V| {
        let w = cross(face, [z, x + z, y]);
        (w, -dot(face, step(step(w))))
    };
    assert_eq!(lift([0, -2, 0]), ([4, 0, 0], 8));
    assert_eq!(cross([1, -3, 0], step([1, -3, 0])), [6, 2, -9]);
    // A nonzero triangle need not lift to a tetrahedron of nonzero volume.
    assert_eq!(
        face_volume([0; 3], [1, 0, 0], [0, 1, 0], [1, 1, 0]),
        ([0, 0, 1], 0)
    );
    for sign in [-1, 0, 1] {
        let mut past = [sign, 0, 0];
        let mut a = four(past);
        for n in 0..24 {
            let b = step(a);
            let c = step(b);
            let d = step(c);
            let edge = sub(b, a);
            assert_eq!((edge, four(edge)), (past, a));
            let (face, volume) = face_volume(a, b, c, d);
            assert_eq!(face, cross(past, step(past)));
            assert_eq!(volume, dot(cross(a, b), c));
            assert_eq!(volume, -sign);
            let [x, y, z] = face;
            assert_eq!(face_volume(b, c, d, step(d)).0, [y - x, z, x]);
            // Negating every vertex keeps the signed face and reverses the bulk.
            let [ma, mb, mc, md] = [a, b, c, d].map(|v| v.map(|x| -x));
            assert_eq!(face_volume(ma, mb, mc, md), (face, -volume));
            assert_eq!(lift(face), (edge.map(|x| -volume * x), volume * volume));
            if sign != 0 && n < 4 {
                let (p, q) = (dot(edge, edge), dot(face, face));
                assert_eq!((p, q), [(1, 1), (1, 1), (1, 2), (2, 3)][n]);
                // Remove the first edge from the second, clearing the denominator p.
                let second = sub(c, a);
                let along = dot(edge, second);
                let transverse = sub(second.map(|x| p * x), edge.map(|x| along * x));
                assert_eq!(dot(transverse, transverse), p * q);
                // √p and √q are independent iff p, q and pq are all nonsquares.
                let degree = match [p, q, p * q].map(|x| x.isqrt().pow(2) == x) {
                    [true, true, true] => 1,
                    [false, false, false] => 4,
                    _ => 2,
                };
                assert_eq!(degree, [1, 1, 2, 4][n]);
            }
            past = step(past);
            a = b;
        }
    }
}

/// The eight even coordinates (a, u, f, b): scalar, the faces e₀∧V, their
/// complements and the four-volume, under Zorn's vector-matrix product.
type Even = [i64; 8];

fn cross([p, q, r]: [i64; 3], [x, y, z]: [i64; 3]) -> [i64; 3] {
    [q * z - r * y, r * x - p * z, p * y - q * x]
}

fn zorn(x: &Even, y: &Even) -> Even {
    let triple = |x: &Even, at: usize| [x[at], x[at + 1], x[at + 2]];
    let dot = |p: [i64; 3], q: [i64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let (a, u, f, b) = (x[0], triple(x, 1), triple(x, 4), x[7]);
    let (c, v, g, d) = (y[0], triple(y, 1), triple(y, 4), y[7]);
    let (uv, fg) = (cross(u, v), cross(f, g));
    let mut z = [0; 8];
    z[0] = a * c + dot(u, g);
    for i in 0..3 {
        z[1 + i] = a * v[i] + d * u[i] - fg[i];
        z[4 + i] = c * f[i] + b * g[i] + uv[i];
    }
    z[7] = b * d + dot(f, v);
    z
}

fn dot(x: &Even, y: &Even) -> i128 {
    x.iter()
        .zip(y)
        .map(|(&a, &b)| i128::from(a) * i128::from(b))
        .sum()
}

fn volume_sq(edges: &[Even; 4]) -> i128 {
    let mut gram: [[i128; 4]; 4] =
        std::array::from_fn(|i| std::array::from_fn(|j| dot(&edges[i], &edges[j])));
    morph::determinant_in_place(&mut gram).unwrap()
}

/// Zorn's norm is minus half the kept form 2f(u) − 2ab.
fn zorn_norm(x: &Even) -> i64 {
    x[0] * x[7] - (1..4).map(|i| x[i] * x[i + 3]).sum::<i64>()
}

#[cfg(test)]
fn generated_zorn_axes(basis: &[Even; 8], seeds: [usize; 3]) -> [bool; 8] {
    let mut have = std::array::from_fn(|i| seeds.contains(&i));
    loop {
        let mut next = have;
        for (x, _) in basis.iter().zip(have).filter(|&(_, marked)| marked) {
            for (y, _) in basis.iter().zip(have).filter(|&(_, marked)| marked) {
                let product = zorn(x, y);
                if let Some(slot) = product.iter().position(|&n| n != 0) {
                    let sign = product[slot];
                    assert_eq!(sign.abs(), 1);
                    assert_eq!(product, basis[slot].map(|n| sign * n));
                    next[slot] = true;
                }
            }
        }
        if next == have {
            return have;
        }
        have = next;
    }
}

#[test]
fn imaginary_triple_generation_does_not_identify_the_step() {
    let basis = std::array::from_fn(|i| std::array::from_fn(|j| i64::from(i == j)));
    let [e, u1, u2, u3, _, _, v3, f] = basis;
    let associator = |z| {
        let left = zorn(&zorn(&u1, &u2), &z);
        let right = zorn(&u1, &zorn(&u2, &z));
        std::array::from_fn(|i| left[i] - right[i])
    };
    for z in [u3, v3] {
        for x in [u1, u2, z] {
            assert_eq!(zorn_norm(&x), 0);
            for y in [u1, u2, z] {
                assert_eq!(zorn_norm(&std::array::from_fn(|i| x[i] + y[i])), 0);
            }
        }
    }
    assert_eq!(associator(u3), std::array::from_fn(|i| f[i] - e[i]));
    assert_eq!(associator(v3), [0; 8]);
    assert_eq!(generated_zorn_axes(&basis, [1, 2, 3]), [true; 8]);
    assert_eq!(
        generated_zorn_axes(&basis, [1, 2, 6]),
        [false, true, true, false, false, false, true, false]
    );

    let dot3 = |x: [i64; 3], y: [i64; 3]| x.into_iter().zip(y).map(|(a, b)| a * b).sum::<i64>();
    for (q, later) in [(0, 0), (1, -1)] {
        let [a, b, c] = [[0, 1, 0], [0, q, 1], [1, 1, 0]];
        assert_eq!(dot3(a, cross(b, c)), 1);
        let step = |x| [dot3(a, x), dot3(b, x), dot3(c, x)];
        let x0 = [1, 0, 0];
        let x1 = step(x0);
        let x2 = step(x1);
        let x3 = step(x2);
        let prior_face = cross(x1, x2);
        assert_eq!((x1, x2, x3), ([0, 0, 1], [0, 1, 0], [1, q, 1]));
        assert_eq!(cross(x2, x3), [1, 0, -1]);
        assert_eq!(dot3(prior_face, x3), -1);
        assert_eq!(dot3(prior_face, step(x3)), later);
    }
}

#[test]
fn hankel_face_carries_the_cubic_through_both_zorn_bracketings() {
    type Triple = [i64; 3];
    let upper = |[x, y, z]: Triple| [0, x, y, z, 0, 0, 0, 0];
    let lower = |[x, y, z]: Triple| [0, 0, 0, 0, x, y, z, 0];
    let diagonal = |x, y| [x, 0, 0, 0, 0, 0, 0, y];

    // Plastic and supergolden. Seven nodes per variable suffice even for
    // the degree-six dual volume. Include the zero seed and both signs.
    for (p, q) in [(1, 0), (0, 1)] {
        let step = |[a, b, c]: Triple| [b, c, a + p * b + q * c];
        let back = |[a, b, c]: Triple| [c - p * a - q * b, a, b];
        let dual = |[x, y, z]: Triple| [y - p * x, z - q * x, x];
        let face = |s| {
            let t = step(s);
            zorn(&upper(t), &upper(step(t)))
        };
        for a in -3_i64..=3 {
            for b in -3..=3 {
                for c in -3..=3 {
                    let s = [a, b, c];
                    let t = step(s);
                    let u = step(t);
                    let [_, d, e] = u;
                    let h = a * (c * e - d * d) - b * (b * e - c * d) + c * (b * d - c * c);
                    let [first, second, third] = [s, t, u].map(upper);
                    let f = zorn(&second, &third);
                    let left = zorn(&zorn(&first, &second), &third);
                    let right = zorn(&first, &f);
                    assert_eq!(left, diagonal(0, h));
                    assert_eq!(right, diagonal(h, 0));
                    if h == 1 {
                        let difference = std::array::from_fn(|i| left[i] - right[i]);
                        assert_eq!(zorn(&difference, &difference), diagonal(1, 1));
                    }
                    assert_eq!(zorn_norm(&std::array::from_fn(|i| first[i] + f[i])), -h);
                    assert_eq!(face(s.map(|n| -n)), f);
                    let v = [f[4], f[5], f[6]];
                    if p == 1 {
                        assert_eq!(v, [c * e - d * d, a * c - b * b, b * d - c * c]);
                    }
                    assert_eq!(face(t), lower(dual(v)));
                    // Lower times lower contributes the negative cross product.
                    let pair = zorn(&f, &lower(dual(v)));
                    assert_eq!(pair, upper(u.map(|n| -h * n)));
                    assert_eq!(zorn(&pair, &lower(dual(dual(v)))), diagonal(-h * h, 0));
                    if h != 0 {
                        let scaled = back(back([pair[1], pair[2], pair[3]]));
                        assert_eq!(scaled.map(|n| n / -h), s);
                    }
                }
            }
        }
        if p == 1 {
            // The same final edge, with its carried face or a fresh plastic face.
            let golden = |s| PaddedGolden.vector(s).unwrap();
            let s = [0, 0, 1];
            let t = step(s);
            let [_, _, _, _, a, b, c, _] = face(s);
            let carried = lower(PaddedGolden.reader([a, b, c]).unwrap());
            assert_eq!(carried, lower(cross(golden(t), golden(step(t)))));
            let edge = upper(golden(s));
            assert_eq!(zorn(&edge, &carried), diagonal(-1, 0));
            assert_eq!(zorn(&edge, &face(golden(s))), diagonal(1, 0));
        }
        // Reversing orientation with -T negates the inverse transpose.
        // The cross of two negated columns, however, keeps its sign.
        let reverse = |s| step(s).map(|n| -n);
        let x = reverse([1, 0, 0]);
        let y = reverse(x);
        let z = reverse(y);
        let [_, _, _, _, a, b, c, _] = zorn(&upper(x), &upper(y));
        let transported = lower(dual([a, b, c])).map(|n| -n);
        let recomputed = zorn(&upper(y), &upper(z));
        assert_ne!(recomputed, transported);
        assert_eq!(recomputed, transported.map(|n| -n));
    }
}

#[test]
fn hankel_face_needs_the_quadratic_term_at_the_double_root() {
    let basis = [[1, 10, 8], [0, 1, 20], [1, 3, 9]];
    let [a, b, c] = basis;
    let step = |x| short_next(x).unwrap();
    let reduce = |x: [i64; 3]| x.map(|n| n.rem_euclid(23));
    // Coefficients of w × Tw for w = a + t b + t² c, in dual coordinates.
    let leading = |[a, b, c]: [[i64; 3]; 3], quadratic: bool| {
        let [x, y, z] = [a, b, c].map(step);
        assert_eq!(reduce(cross(a, x)), [0; 3]);
        let sum = |terms: [[i64; 3]; 3]| {
            reduce(std::array::from_fn(|i| terms.iter().map(|t| t[i]).sum()))
        };
        let linear = sum([cross(a, y), cross(b, x), [0; 3]]);
        let first = if quadratic {
            assert_eq!(linear, [0; 3]);
            sum([cross(a, z), cross(b, y), cross(c, x)])
        } else {
            linear
        };
        reduce(basis.map(|r| (0..3).map(|i| first[i] * r[i]).sum()))
    };
    // Same tangent for every finite k. The transverse line gives infinity.
    for k in 0..23 {
        let path = [a, b, c.map(|n| k * n)];
        // 7 is the inverse of 10 modulo 23.
        for (w, ratio) in [(path, k), (path.map(step), 3 * 7 * k)] {
            let [x, y, z] = leading(w, true);
            assert_ne!(z, 0);
            assert_eq!([x, (y + 7 * ratio * z).rem_euclid(23)], [0, 0]);
        }
    }
    let line = [a, c, [0; 3]];
    for w in [line, line.map(step)] {
        let [x, y, z] = leading(w, false);
        assert_ne!(y, 0);
        assert_eq!([x, z], [0, 0]);
    }
}

#[test]
fn hankel_face_keeps_one_direction_over_each_pure_mode() {
    type Triple = [i64; 3];
    let reduce = |x: Triple| x.map(|n| n.rem_euclid(59));
    let step = |x| short_next(x).unwrap();
    let face = |x| {
        let t = step(x);
        cross(t, step(t))
    };
    // Linear term of the actual face at a pure mode a in direction d.
    let tangent = |a: Triple, d: Triple| {
        let (a, d) = (step(a), step(d));
        let left = cross(a, step(d));
        let right = cross(d, step(a));
        reduce(std::array::from_fn(|i| left[i] + right[i]))
    };
    for roots in [[4, 13, 42], [13, 42, 4], [42, 4, 13]] {
        let [a, b, c] = roots.map(|r| reduce([1, r, r * r]));
        assert_eq!(reduce(face(a)), [0; 3]);
        let normal = cross(b, c);
        for (u, v) in (0..59).map(|v| (1, v)).chain([(0, 1)]) {
            let d = reduce(std::array::from_fn(|i| u * b[i] + v * c[i]));
            // Every genuine mixture collapses to the same projective face.
            let f = reduce(face(d));
            assert_eq!(reduce(cross(f, normal)), [0; 3]);
            assert_eq!(f == [0; 3], u * v == 0);

            let h = tangent(a, d);
            let read = |x: Triple| (0..3).map(|i| h[i] * x[i]).sum::<i64>();
            assert_eq!(read(a).rem_euclid(59), 0);
            // Undo the two mode factors, leaving one common scale.
            let [i, j, k] = roots;
            let pair = [read(c) * k * (i - k), read(b) * j * (j - i)];
            assert_ne!(pair.map(|n| n.rem_euclid(59)), [0; 2]);
            assert_eq!((pair[0] * v - pair[1] * u).rem_euclid(59), 0);
            let [x, y, z] = h;
            assert_eq!(tangent(step(a), step(d)), reduce([y - x, z, x]));
        }
    }
}

fn exterior() -> String {
    moving_simplex();
    plastic_stretches();
    zorn_split();
    zorn_real_forms();
    sphere_spiral();
    split_probes();
    integral_probes();
    let [start, switched, continued] = exterior_frame();
    let states = [[1, 0, 0], [0, 1, 0], [2, 1, 3]];
    let volume = |s: &[[i64; 3]; 3]| det(&s.map(|v| v.map(|c| c as f64).to_vec()));
    let stepped = states.map(|s| short_next(s).unwrap());
    assert_eq!((volume(&states), volume(&stepped)), (3.0, 3.0));

    // The step's action on areas has the trace of the inverse step: grade two
    // is the same step read backward, not a second free control.
    let images = |step: fn([i64; 3]) -> Option<[i64; 3]>| -> Vec<Vec<f64>> {
        [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
            .iter()
            .map(|&unit| step(unit).unwrap().iter().map(|&c| c as f64).collect())
            .collect()
    };
    let (forward, backward) = (images(short_next), images(short_prev));
    let diagonal = |m: &[Vec<f64>]| m.iter().enumerate().map(|(i, v)| v[i]).sum::<f64>();
    assert_eq!(
        (grade_trace(&forward, 2), diagonal(&backward)),
        (-1.0, -1.0)
    );
    assert_eq!((grade_trace(&backward, 2), diagonal(&forward)), (0.0, 0.0));

    // A turn keeps every length; a stretch keeps area but not length.
    let p = plane();
    let v = p.vector(&[3.0, 4.0]);
    let turned = p.sandwich(&rotor(&p, 1.0), &v);
    assert!(near(p.dot(&turned, &turned), 25.0, 1e-12));
    assert_eq!(det(&[vec![2.0, 0.0], vec![0.0, 0.5]]), 1.0);
    assert_eq!(grade(&p.wedge(&v, &v), 0.0), None);
    format!(
        "three states of volume 3 still span volume 3 after one short step each; the step acts on \
         areas with trace −1, the trace of its own inverse; a turn keeps the length 5 of (3, 4); \
         a moving plastic edge recovers the state four ticks back, while opposite histories share \
         a face but carry opposite signed tetrahedron volumes. On the eight even slots plastic and \
         padded golden keep Zorn's split octonion product on all 64 basis pairs; bare golden keeps \
         its (4,4) norm and breaks 12; 1 + 01 + 23 + 0123 is null and kills its conjugate. \
         Three left steps send z to 2iz; in four rounds from 1 the squared chordal distance \
         to infinity falls from 1/2 to 1/257.\n\
         After 12 plastic ticks, the predicted Euclidean four-volume relative to the start is \
         {switched}/{start} for padded golden then plastic versus {continued}/{start} for two \
         more plastic ticks. Both match the moved edges.\n{}",
        deforming_cell::witness()
    )
}

/// Compare the trace blade of each winning line with the split mixed-plane
/// reading. Coordinates are the real and imaginary parts of two complex slots.
fn sphere_distance() -> (i64, i64) {
    let e = euclid(4);
    let blade = |w: [i64; 4]| {
        let [d, z, x, y] = w;
        let v = e.vector(&w.map(|c| c as f64));
        let jv = e.vector(&[-z, d, -y, x].map(|c| c as f64));
        e.wedge(&v, &jv)
    };
    let right = |w: [i64; 4]| {
        let [d, z, x, y] = w;
        ([0, x, y, 0, 0, 0, z, d], blade(w))
    };
    let left = |k: [i64; 4]| {
        // Hermitian matrix |k|² I − k k*, with kernel the first line.
        let [d, z, x, y] = k;
        let (h, p) = (-d * x - z * y, z * x - d * y);
        let a = [d * d + z * z, h, p, 0, h, p, 0, x * x + y * y];
        assert_eq!(zorn_norm(&a), 0);
        (a, blade(k))
    };
    let check = |(a, u): &(Even, Mv), (b, v): &(Even, Mv)| {
        let norm2 = |x: &Even| x.iter().map(|c| c * c).sum::<i64>();
        let dk = a[0] + a[7];
        let dw = norm2(b);
        let product = norm2(&zorn(a, b));
        let overlap = u.iter().zip(v).map(|(x, y)| x * y).sum::<f64>();
        // No rounding or divisions: even the largest integers here fit binary64.
        assert_eq!(product as f64, dk as f64 * ((dk * dw) as f64 - overlap));
        (product / dk, dk * dw)
    };

    // Homogeneous degrees (4,2): interpolate each free coordinate on the
    // chart d=1, then extend by homogeneity. Build each blade only once.
    let grid = |i: i64, n: i64| [1, i % n - n / 2, i / n % n - n / 2, i / n / n - n / 2];
    let probes: [_; 27] = std::array::from_fn(|i| right(grid(i as i64, 3)));
    for i in 0..125 {
        let a = left(grid(i, 5));
        for b in &probes {
            check(&a, b);
        }
    }
    let k = left([1, 0, 1, 0]);
    assert_eq!(check(&k, &right([0, 1, 0, 1])), (0, 4)); // same line, times i
    assert_eq!(check(&k, &right([1, 0, -1, 0])), (4, 4)); // orthogonal
    check(&k, &right([1, 0, 1, 1]))
}

fn turn_card() -> String {
    let (golden, plastic) = (station_factor(2.0), station_factor(1.0));
    // One above and one below both land on the number's own ruler of powers.
    let rung = |x: f64, y: f64| y.ln() / x.ln();
    assert!(near(rung(golden, golden + 1.0), 2.0, 1e-12));
    assert!(near(rung(golden, golden - 1.0), -1.0, 1e-12));
    assert!(near(rung(plastic, plastic + 1.0), 3.0, 1e-12));
    assert!(near(rung(plastic, plastic - 1.0), -4.0, 1e-12));
    // The number with x³ = x² + 1 lands below (x − 1 = x⁻²) but not above.
    let other = 1.465_571_231_876_768_f64;
    assert!(near(rung(other, other - 1.0), -2.0, 1e-12));
    assert!((rung(other, other + 1.0) - 2.36).abs() < 0.01);

    // Half turns about an axis set by r and one set by −1/r are at right
    // angles for every r; two such pairs bring every vector home, and the
    // versor itself needs four.
    let e = euclid(3);
    for r in [golden, plastic, 1.7] {
        let unit = |x: f64, y: f64| times(&e.vector(&[x, y]), 1.0 / x.hypot(y));
        let (a, b) = (unit(1.0, r), unit(1.0, -1.0 / r));
        assert!(near(e.dot(&a, &b), 0.0, 1e-12));
        let pair = e.gp(&b, &a);
        let twice = e.gp(&pair, &pair);
        assert!(close(&twice, &e.scalar(-1.0), 1e-12));
        let v = e.vector(&[0.3, -1.1, 2.0]);
        assert!(close(&e.sandwich(&twice, &v), &v, 1e-12));
        assert!(close(&e.gp(&twice, &twice), &e.scalar(1.0), 1e-12));
    }
    // Changing sign, taking the reciprocal and swapping labels are three moves.
    let (negate, invert, swap) = (
        |v: [f64; 2]| [-v[0], -v[1]],
        |v: [f64; 2]| [1.0 / v[0], 1.0 / v[1]],
        |v: [f64; 2]| [v[1], v[0]],
    );
    assert_eq!(invert([2.0, 0.5]), swap([2.0, 0.5]));
    assert_ne!(invert([2.0, 4.0]), swap([2.0, 4.0]));
    assert_ne!(negate([2.0, 0.5]), swap([2.0, 0.5]));
    let (n, d) = sphere_distance();
    format!(
        "1.618 plus one and minus one are its powers 2 and −1; 1.3247 plus one and minus one are \
     its powers 3 and −4; 1.4656 lands on its ruler below but not above; two half turns about \
     axes set by r and −1/r are always at right angles and return every vector after two pairs. \
     For [1:1] and [1:1+i], the squared chordal distance from the two tied blades and the \
     squared middle sine of the split planes agree at {n}/{d}."
    )
}

const OLD: Reading = Reading {
    state: 0,
    reader: 0,
    unit: 1,
    ticks: 1,
};
const NEW: Reading = Reading {
    state: 1,
    reader: 1,
    unit: 1,
    ticks: 1,
};

fn corner(ticks: i64) -> Option<Reading> {
    Some(Reading {
        state: 0,
        reader: 1,
        unit: 1,
        ticks,
    })
}

fn bridge_split() -> String {
    // Both histories read 1 before and 1 after; only the cross-reading differs.
    let moved = separate(OLD, NEW, corner(0), Order::ReaderFirst);
    let still = separate(OLD, NEW, corner(1), Order::ReaderFirst);
    assert_eq!(
        moved,
        Ok(Change {
            state: 1,
            reader: -1
        })
    );
    assert_eq!(
        still,
        Ok(Change {
            state: 0,
            reader: 0
        })
    );
    assert_eq!(
        separate(OLD, NEW, None, Order::ReaderFirst),
        Err(Refusal::Ambiguous)
    );

    // Readers as covectors on states: the two conventions differ by
    // (new reader − old reader) · (new state − old state).
    let e = euclid(2);
    let (x0, x1) = (e.vector(&[1.0, 0.0]), e.vector(&[1.0, 1.0]));
    let (r0, r1) = (e.vector(&[1.0, 0.0]), e.vector(&[0.0, 1.0]));
    let minus = |a: &Mv, b: &Mv| add(a, &times(b, -1.0));
    let reader_first = e.dot(&r1, &x1) - e.dot(&r1, &x0);
    let state_first = e.dot(&r0, &x1) - e.dot(&r0, &x0);
    assert_eq!((reader_first, state_first), (1.0, 0.0));
    assert_eq!(
        reader_first - state_first,
        e.dot(&minus(&r1, &r0), &minus(&x1, &x0))
    );
    "two histories read 1 before and 1 after; with the new reader's value on the old state \
     the change splits as state +1, reader −1 in one history and 0, 0 in the other; without \
     that one extra reading the split is refused as ambiguous"
        .into()
}

fn bridge_pair() -> String {
    // A held reader needs no extra reading: the corner is an endpoint.
    let old = Reading { ticks: 1, ..OLD };
    let new = Reading {
        state: 1,
        reader: 0,
        unit: 1,
        ticks: 4,
    };
    assert_eq!(
        separate(old, new, None, Order::ReaderFirst),
        Ok(Change {
            state: 3,
            reader: 0
        })
    );

    // Moving state and reader together to a new frame keeps every reading.
    let e = euclid(2);
    let frame = [e.vector(&[2.0, 1.0]), e.vector(&[1.0, 1.0])];
    let area = e.top(&e.wedge(&frame[0], &frame[1]));
    assert_eq!(area, 1.0);
    let reciprocal = [e.vector(&[1.0, -1.0]), e.vector(&[-1.0, 2.0])];
    for (i, up) in reciprocal.iter().enumerate() {
        for (j, down) in frame.iter().enumerate() {
            assert_eq!(e.dot(up, down), f64::from(u8::from(i == j)));
        }
    }
    let combine =
        |basis: &[Mv; 2], c: [f64; 2]| add(&times(&basis[0], c[0]), &times(&basis[1], c[1]));
    let (state, reader) = (
        combine(&frame, [3.0, 4.0]),
        combine(&reciprocal, [5.0, 6.0]),
    );
    assert_eq!(e.dot(&reader, &state), 5.0 * 3.0 + 6.0 * 4.0);
    // Moving only the state does not.
    assert_ne!(e.dot(&e.vector(&[5.0, 6.0]), &state), 39.0);
    // A collapsed frame has no reciprocal.
    let flat = e.wedge(&e.vector(&[1.0, 2.0]), &e.vector(&[2.0, 4.0]));
    assert_eq!(grade(&flat, 0.0), None);
    "with the reader held, a reading that goes from 1 to 4 is all state change, no extra \
     reading needed; a state (3, 4) and a reader (5, 6) moved together to a new frame still \
     read 39; a frame whose two axes coincide has no reciprocal"
        .into()
}

fn bridge_tags() -> String {
    let wrong = Some(Reading {
        state: 1,
        reader: 0,
        unit: 1,
        ticks: 0,
    });
    assert_eq!(
        separate(OLD, NEW, wrong, Order::ReaderFirst),
        Err(Refusal::WrongCorner)
    );
    let other_unit = Reading { unit: 2, ..NEW };
    assert_eq!(
        separate(OLD, other_unit, corner(0), Order::ReaderFirst),
        Err(Refusal::DifferentUnits)
    );
    let same_tag = Reading { ticks: 2, ..OLD };
    assert_eq!(
        separate(OLD, same_tag, None, Order::ReaderFirst),
        Err(Refusal::Inconsistent)
    );
    assert_eq!(
        Reading::from_f64_ticks(0, 0, 1, 0.5),
        Err(Refusal::Precision)
    );
    assert_eq!(
        Reading::from_f64_ticks(0, 0, 1, 2.0_f64.powi(53)),
        Err(Refusal::Precision)
    );
    // The widest whole-number change is still exact.
    let low = Reading {
        ticks: i64::MIN,
        ..OLD
    };
    let high = Reading {
        state: 1,
        reader: 0,
        unit: 1,
        ticks: i64::MAX,
    };
    let widest = separate(low, high, None, Order::ReaderFirst).unwrap();
    assert_eq!(widest.state, i128::from(u64::MAX));

    // A tag check is a projection onto "same versions, same unit": it can
    // reject, and it cannot supply the missing coordinate.
    assert_eq!(det(&[vec![1.0, 0.0], vec![0.0, 0.0]]), 0.0);
    "a reading from the wrong corner, in another unit, disagreeing under the same tags, or \
     not a whole count below 2⁵³ is refused, each with its own reason; the widest whole-number \
     change, 2⁶⁴ − 1, is exact"
        .into()
}

// Right multiplication by 1 + V_i. Keep the factors in time order.
fn scalar_step(x: Even, label: usize) -> Even {
    let mut factor = [1, 0, 0, 0, 0, 0, 0, 1];
    factor[3 + label] = 1;
    zorn(&x, &factor)
}

// SENSE.ALIAS reads the top slot. The two possible eighth steps are
// alternatives: predict a fresh label 3, or close the scan.
pub(super) fn scalar_scan(start: Even) -> (Even, i64, Even) {
    let recover = |tape: Even| {
        let [d1, d2, d3, d4, d5, d6, d7] = std::array::from_fn(|i| tape[i + 1] - tape[i]);
        let f3 = d3 - d1;
        let f2 = d1 + 2 * f3 - d7;
        let b = d7 - d5 - f3;
        let u2 = d2 + f3;
        let f1 = d6 - u2 + 3 * f3 - b;
        let u3 = d4 + f1 - 2 * f2;
        [tape[0], d1, u2, u3, f1, f2, f3, b]
    };
    let word = [1, 2, 1, 3, 1, 2, 1];
    let mut x = start;
    let mut tape = [0; 8];
    tape[0] = x[0];
    for (port, label) in tape[1..].iter_mut().zip(word) {
        x = scalar_step(x, label);
        *port = x[0];
    }
    let decoded = recover(tape);
    assert_eq!(decoded, start);
    let next = tape[7] + 2 * (tape[4] - tape[3]) - decoded[3];
    assert_eq!(next, scalar_step(x, 3)[0]);
    assert_eq!(x, zorn(&start, &[1, 0, 0, 0, 4, 2, 1, 1]));
    let closed = zorn(&x, &[1, 0, 0, 0, -4, -2, -1, 1]);
    assert_eq!(closed, decoded);
    (tape, next, closed)
}

#[test]
fn one_scalar_reads_the_split_state_without_a_reset() {
    let axis = |j| -> Even { std::array::from_fn(|i| i64::from(i == j)) };
    let mixed = [1, 2, 3, 4, 5, 6, 7, 8];
    for start in (0..8).map(axis).chain([mixed]) {
        let (tape, next, _) = scalar_scan(start);
        if start == axis(7) {
            assert_eq!(tape, [0, 0, 0, 0, 0, -1, 0, 0]);
        }
        if start == mixed {
            assert_eq!(tape, [1, 3, -1, 8, 19, 14, 9, 19]);
            assert_eq!(next, 37);
        }
    }
    // Every repetition of the first direction fixes both upper axes.
    for j in [2, 3] {
        assert_eq!(scalar_step(axis(j), 1), axis(j));
        assert_eq!(scalar_step(axis(j), 3)[0], i64::from(j == 3));
    }
}
