//! All quaternions use doubled coordinates (a,b) for (a+bφ)/2.
use super::super::{Poly, characteristic, coxeter_element, det, product as mm};
use morph::experimental::icosian::{Chart, Icosian};
use std::collections::BTreeSet;

type Quaternion = [[i32; 2]; 4];

// Multiplication by φ−1 sends a+bφ to (b−a)+aφ.
fn tau(q: Quaternion) -> Quaternion {
    q.map(|[a, b]| [b - a, a])
}

// Twice Tr((a+bφ)/√5 · ordinary quaternion dot product).
fn inner(x: Quaternion, y: Quaternion, a: i128, b: i128) -> i128 {
    let (mut real, mut golden) = (0, 0);
    for ([i, j], [k, l]) in x
        .map(|v| v.map(i128::from))
        .into_iter()
        .zip(y.map(|v| v.map(i128::from)))
    {
        real += i * k + j * l;
        golden += i * l + j * k + j * l;
    }
    let twice = b * real + (a + b) * golden;
    assert_eq!(twice % 2, 0);
    twice / 2
}

// H4 simple chain with quaternion dot products −φ/2, −1/2, −1/2.
const SIMPLE: [Quaternion; 4] = [
    [[2, 0], [0, 0], [0, 0], [0, 0]],
    [[0, -1], [-1, 0], [-1, 1], [0, 0]],
    [[0, 0], [0, 1], [1, -1], [-1, 0]],
    [[0, 0], [0, 0], [0, 0], [2, 0]],
];

// The ordered marked basis u₁, τu₁, …, u₄, τu₄.
fn marked_basis() -> Vec<Quaternion> {
    SIMPLE.into_iter().flat_map(|u| [u, tau(u)]).collect()
}

fn marked_gram(basis: &[Quaternion], a: i128, b: i128) -> Vec<Poly> {
    basis
        .iter()
        .map(|&u| basis.iter().map(|&v| inner(u, v, a, b)).collect())
        .collect()
}

#[test]
fn icosian_metric_is_the_marked_coxeter_split_on_all_eight_coordinates() {
    let basis = marked_basis();
    let gram = |a, b| marked_gram(&basis, a, b);
    let g = gram(0, 1);
    assert!(
        g.iter()
            .enumerate()
            .all(|(i, row)| row[i] == 2 && row.iter().all(|v| matches!(v, -1 | 0 | 2)))
    );
    assert_eq!(det(g.clone()), 1);
    // Test K in a simple-reflection sweep, not just its two eigenvalues.
    let c = coxeter_element(&g);
    // q = quaternion conjugate of this sheet's x. Compare actual tick images
    // in Cartesian coordinates against every reference simple-basis column.
    for (j, &v) in basis.iter().enumerate() {
        let q = Icosian::from_doubled(v).unwrap().conjugate().unwrap();
        let image = q.tick().unwrap().conjugate().unwrap().doubled();
        for i in 0..4 {
            for k in 0..2 {
                let expected: i128 = basis
                    .iter()
                    .zip(&c)
                    .map(|(b, row)| i128::from(b[i][k]) * row[j])
                    .sum();
                assert_eq!(i128::from(image[i][k]), expected);
            }
        }
    }
    assert_eq!(characteristic(&c), [1, 1, 0, -1, -1, -1, 0, 1, 1]); // Φ₃₀
    let c3 = mm(&mm(&c, &c), &c);
    let u = mm(&c3, &c3);
    let u2 = mm(&u, &u);
    let inv = mm(&u2, &u2);
    for j in 0..8 {
        for i in 0..8 {
            let identity = i128::from(i == (j ^ 1)) - i128::from(i == j && j % 2 == 1);
            assert_eq!(u[i][j] + inv[i][j], identity); // τ²=1−τ in every basis pair
        }
    }
    // A small *stated* weight scan, not a catalogue of arbitrary rank-eight lattices.
    let mut dets = Vec::new();
    for b in 1..=2 {
        for a in -3..=1 {
            let d: i128 = b * b - a * b - a * a;
            if d <= 0 {
                continue;
            }
            let g = gram(a, b);
            assert!(g.iter().enumerate().all(|(i, row)| row[i] % 2 == 0));
            assert_eq!(det(g), d.pow(4));
            dets.push(d.pow(4));
        }
    }
    assert_eq!(dets, [1, 1, 1, 256, 625, 256, 1]);
}

#[test]
fn icosian_metric_one_signed_coordinate_detects_the_mirrored_inverse() {
    let axes = [0, 1, 2, 3].map(|axis| {
        let mut q = [[0, 0]; 4];
        q[axis] = [2, 0];
        Icosian::from_doubled(q).unwrap()
    });
    let conjugate = |q: Icosian| q.conjugate().unwrap();
    let left = conjugate(Icosian::LEFT);
    let right = conjugate(Icosian::RIGHT);
    let mut forward = axes;
    let mut backward = axes.map(conjugate);
    for n in 1..=30 {
        forward = forward.map(|q| q.tick().unwrap());
        backward = backward.map(|q| left.checked_mul(q).unwrap().checked_mul(right).unwrap());
        let mirrored = backward.map(conjugate);
        let same = n % 15 == 0;
        assert_eq!(forward == mirrored, same, "whole map at lap {n}");
        assert_eq!(forward[0] == mirrored[0], n % 3 == 0 || n % 5 == 0);
        // Compare only the j coordinate after launching i, exactly in Q(φ).
        let read = |q: Icosian| q.doubled()[2];
        assert_eq!(read(forward[1]) == read(mirrored[1]), same, "lap {n}");
    }
}

#[test]
fn icosian_metric_root_charts_round_trip_signed_states_and_commute_with_the_tick() {
    let basis = marked_basis();
    let g = marked_gram(&basis, 0, 1);
    let c = coxeter_element(&g);
    let unit = |j: usize| -> [i32; 8] { std::array::from_fn(|i| i32::from(i == j)) };
    for (j, &b) in basis.iter().enumerate() {
        let x = Icosian::from_roots(unit(j), Chart::Root).unwrap();
        let q = Icosian::from_roots(unit(j), Chart::Tick).unwrap();
        assert_eq!(x.doubled(), b);
        assert_eq!(x.conjugate(), Some(q));
        assert_eq!(x.roots(Chart::Root), Some(unit(j)));
        assert_eq!(q.roots(Chart::Tick), Some(unit(j)));
    }
    // Reference simple-reflection product on coefficients, then convert.
    let lap = |v: [i32; 8]| -> [i32; 8] {
        std::array::from_fn(|i| {
            let s: i128 = c[i].iter().zip(v).map(|(&e, x)| e * i128::from(x)).sum();
            i32::try_from(s).unwrap()
        })
    };
    let signed = [3, -1, 0, 2, -5, 4, 1, -2];
    let (mut v, mut q) = (signed, Icosian::from_roots(signed, Chart::Tick).unwrap());
    for _ in 0..30 {
        let x = Icosian::from_roots(v, Chart::Root).unwrap();
        assert_eq!(
            (x.roots(Chart::Root), q.roots(Chart::Tick)),
            (Some(v), Some(v))
        );
        (v, q) = (lap(v), q.tick().unwrap());
        assert_eq!(Icosian::from_roots(v, Chart::Tick), Some(q));
    }
    assert_eq!(v, signed);
    // The 240 minimal states: unit length two in the marked Gram form, both charts.
    let mut seen = BTreeSet::new();
    for u in Icosian::units().map(Icosian::doubled) {
        for r in [u, tau(u)].map(|p| Icosian::from_doubled(p).unwrap()) {
            for chart in [Chart::Root, Chart::Tick] {
                let v = r.roots(chart).unwrap();
                let w: Vec<i128> = v.into_iter().map(i128::from).collect();
                let length: i128 = (0..8)
                    .map(|i| w[i] * (0..8).map(|j| g[i][j] * w[j]).sum::<i128>())
                    .sum();
                assert_eq!(length, 2);
                assert_eq!(Icosian::from_roots(v, chart), Some(r));
                seen.insert((chart == Chart::Tick, v));
            }
        }
    }
    assert_eq!(seen.len(), 480);
}

#[test]
fn icosian_metric_root_charts_refuse_only_the_stored_word() {
    // Per-root contributions reach 2^31 and cancel to a quarter of that.
    let m = 1 << 29;
    let cancel = [-3, -2, -3, -2, -3, -2, -2, -1].map(|v| v * m);
    let state = Icosian::from_roots(cancel, Chart::Root).unwrap();
    assert_eq!(state.doubled(), [[0, -m], [-m, -m], [0, 0], [-m, 0]]);
    assert_eq!(state.roots(Chart::Root), Some(cancel));
    // 2^30·φ needs the doubled coordinate 2^31.
    let half = 1 << 30;
    assert_eq!(
        Icosian::from_roots([half, half, 0, 0, 0, 0, 0, 0], Chart::Root),
        None
    );
    assert!(Icosian::from_roots([half - 1, half - 1, 0, 0, 0, 0, 0, 0], Chart::Root).is_some());
    // A stored state whose coefficient −2^31 − 2 does not fit; one step smaller does.
    let wide = |n: i32| Icosian::from_doubled([[0, 0], [-n, n], [-n, 0], [0, -n]]).unwrap();
    assert_eq!(wide(half + 1).roots(Chart::Root), None);
    assert_eq!(
        wide(half).roots(Chart::Root),
        Some([-2, -1, -2, -2, -1, -1, -1, -1].map(|v| v * half))
    );
    // 2^30·k is i32::MIN·k in the tick chart only; conversion never conjugates the word.
    let top = [0, 0, 0, 0, 0, 0, half, 0];
    let q = Icosian::from_roots(top, Chart::Tick).unwrap();
    assert_eq!(q.doubled(), [[0, 0], [0, 0], [0, 0], [i32::MIN, 0]]);
    assert_eq!(q.conjugate(), None);
    assert_eq!(Icosian::from_roots(top, Chart::Root), None);
    assert_eq!(q.roots(Chart::Tick), Some(top));
    assert_eq!(q.roots(Chart::Root), Some([0, 0, 0, 0, 0, 0, -half, 0]));
    // The chart is a convention, not a check: the other chart reads the conjugate state.
    let x = Icosian::from_roots([0, 0, 1, 0, 0, 0, 0, 0], Chart::Root).unwrap();
    assert_eq!(x.roots(Chart::Tick), Some([-1, -1, -1, 0, 0, 0, 0, 0]));
    // Another marking is refused before conversion: the Galois image of LEFT is not in this order.
    let galois = Icosian::LEFT
        .galois_doubled()
        .map(|g| g.0.map(|v| v as i32));
    assert_eq!(Icosian::from_doubled(galois), None);
}

#[test]
fn icosian_metric_has_two_distinct_norm_two_shells_in_one_embedding() {
    let roots: BTreeSet<_> = Icosian::units()
        .map(Icosian::doubled)
        .flat_map(|u| [u, tau(u)])
        .collect();
    assert_eq!(roots.len(), 240);
    for &u in &roots {
        assert_eq!(inner(u, u, 0, 1), 2);
        let mut bins = [0; 5];
        for &v in &roots {
            bins[(2 + inner(u, v, 0, 1)) as usize] += 1;
        }
        assert_eq!(bins, [1, 56, 126, 56, 1]);
    }
}

#[test]
fn icosian_metric_eight_signed_readings_recover_the_state() {
    let basis = marked_basis();
    let gram = marked_gram(&basis, 0, 1);
    let c = coxeter_element(&gram);
    let mut row = gram[0].clone(); // u₁ = 1
    let mut observer = Vec::new();
    for _ in 0..8 {
        let next = (0..8)
            .map(|j| (0..8).map(|i| row[i] * c[i][j]).sum())
            .collect();
        observer.push(row);
        row = next;
    }
    let tape = |mut q: Icosian| -> [i64; 8] {
        std::array::from_fn(|_| {
            let y = q.unit_reading();
            assert_eq!(
                i128::from(y),
                inner(Icosian::ONE.doubled(), q.doubled(), 0, 1)
            );
            q = q.tick().unwrap();
            y
        })
    };
    for (j, _) in observer[0].iter().enumerate() {
        let e = std::array::from_fn(|i| i32::from(i == j));
        let q = Icosian::from_roots(e, Chart::Tick).unwrap();
        let y = tape(q);
        assert_eq!(y.map(i128::from), std::array::from_fn(|k| observer[k][j]));
        assert_eq!(Icosian::from_unit_readings(y), Some(q));
    }
    assert_eq!(det(observer), -1);
    let v = [3, -1, 0, 2, -5, 4, 1, -2];
    let mut q = Icosian::from_roots(v, Chart::Tick).unwrap();
    let mut neg = Icosian::from_roots(v.map(|x| -x), Chart::Tick).unwrap();
    let y = tape(q);
    assert_eq!(y, [4, 0, 2, 6, -3, 7, -7, 6]);
    assert_eq!(Icosian::from_unit_readings(y), Some(q));
    assert_eq!(Icosian::from_unit_readings(y.map(|x| -x)), Some(neg));
    assert_ne!(q, neg);
    for _ in 0..30 {
        assert_eq!(q.port_energy_fifths(), neg.port_energy_fifths());
        assert_eq!(q.unit_reading(), -neg.unit_reading());
        (q, neg) = (q.tick().unwrap(), neg.tick().unwrap());
    }
    // Φ₃₀ predicts a ninth sample, but only tests the supplied window.
    let ninth = |s: [i64; 8]| -s[0] - s[1] + s[3] + s[4] + s[5] - s[7];
    let shifted = tape(q.tick().unwrap());
    assert_eq!(&shifted[..7], &y[1..]);
    assert_eq!(ninth(y), shifted[7]);
    let mut jumped = (0..8).fold(q, |s, _| s.tick().unwrap()).doubled();
    jumped[0][0] += 2; // add the reference 1 immediately before reading k=8
    assert_ne!(
        ninth(y),
        Icosian::from_doubled(jumped).unwrap().unit_reading()
    );

    let h = Icosian::from_roots([-1, -1, -1, -1, -1, 0, -1, 0], Chart::Tick).unwrap();
    let impulse = tape(h);
    assert_eq!(impulse, [0, 0, 0, 0, 0, 0, 0, 1]); // indistinguishable from zero through k=6
    assert_eq!(Icosian::from_unit_readings(impulse), Some(h));
    // The critical doubled component is +2 times the last reading.
    let read_last = |a| Icosian::from_unit_readings(impulse.map(|x| x * a));
    assert_eq!(read_last(-(1 << 30)).unwrap().doubled()[2][0], i32::MIN);
    assert_eq!(read_last(1 << 30), None);
    assert_eq!(read_last(i64::MIN), None);
}
