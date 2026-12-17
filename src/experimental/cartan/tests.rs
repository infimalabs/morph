use super::*;
use crate::experimental::{
    rank::cusp_pivots,
    reflections,
    star::{Regime, Star, StarLadder, multiply},
};

#[test]
fn tree_coxeter_laws_match_the_ordered_matrix_product() {
    let path = Cartan::star([0, 4, 3]).unwrap();
    let branch = Cartan::simply_laced(7, [(4, 1), (1, 3), (1, 0), (4, 2), (4, 5), (5, 6)]).unwrap();
    let cycle = Cartan::simply_laced(3, [(0, 1), (1, 2), (2, 0)]).unwrap();
    let separate = Cartan::e_series(3).unwrap();
    let weighted = Cartan::new(vec![vec![2, -1], vec![-3, 2]]).unwrap();
    for cartan in [path, branch.reversed(), branch, cycle, separate, weighted] {
        assert_eq!(
            cartan.coxeter_law().unwrap(),
            characteristic(&cartan.coxeter_element().unwrap()).unwrap()
        );
    }
    // (x+1)^78 times (x²−77x+1) cannot fit i64.
    let large_star = Cartan::simply_laced(80, (1..80).map(|v| (0, v))).unwrap();
    assert_eq!(large_star.coxeter_law(), None);
}

#[test]
fn orbit_span_stops_before_unneeded_laps_overflow() {
    // All leaves agree. The centre and common leaf move by
    // (a,b) -> (15a - 16b, a - b), spanning two dimensions from (1,0).
    let star = Cartan::simply_laced(17, (1..17).map(|i| (0, i))).unwrap();
    let mut w = [0; 17];
    w[0] = 1;
    for _ in 1..star.rank() {
        star.lap(&mut w).unwrap();
    }
    assert_eq!(star.lap(&mut w), None);
    assert_eq!(star.orbit_span(0), Some(2));

    // The shared wall still sees only ten directions with five ends.
    let ends = Cartan::affine_e8_ends(5).unwrap();
    let wall = ends.rank() - 1;
    let mut w = vec![0; ends.rank()];
    w[wall] = 1;
    assert!((1..ends.rank()).any(|_| ends.lap(&mut w).is_none()));
    assert_eq!(ends.orbit_span(wall), Some(10));

    // Refuse a required first lap, not an unused one after full rank.
    let bond = Cartan::new(vec![vec![2, i64::MIN], vec![-2, 2]]).unwrap();
    assert_eq!(bond.orbit_span(0), None);
    // From node 1 the first lap is (i64::MIN, -1), already enough.
    assert_eq!(bond.orbit_span(1), Some(2));
}

#[test]
fn forest_law_multiplies_components_before_narrowing() {
    // Two interleaved D4 trees plus an isolated A1.
    let forest = Cartan::simply_laced(9, [(0, 2), (0, 4), (0, 6), (1, 3), (1, 5), (1, 7)]).unwrap();
    let d4 = [1, 1, 0, 1, 1]; // (x+1)²(x²−x+1)
    let expected = multiply(&multiply(&d4, &d4), &[1, 1]);
    assert_eq!(forest.coxeter_law().unwrap(), expected);
    assert_eq!(Cartan::star([0; 3]).unwrap().coxeter_law().unwrap(), [1, 1]);
    // Unsupported component after an isolated first vertex.
    let cycle = Cartan::simply_laced(4, [(1, 2), (2, 3), (3, 1)]).unwrap();
    let weighted = Cartan::new(vec![vec![2, 0, 0], vec![0, 2, -3], vec![0, -1, 2]]).unwrap();
    for cartan in [forest, cycle, weighted] {
        assert_eq!(
            cartan.coxeter_law(),
            characteristic(&cartan.coxeter_element().unwrap())
        );
    }
    // Every component fits, but the middle coefficient of (x+1)^67 does not.
    assert_eq!(Cartan::simply_laced(67, []).unwrap().coxeter_law(), None);
}

#[test]
fn squared_law_keeps_zero_modes_and_names_refusals() {
    // Two D4 components and a singleton: χ(z) = z⁵(z²−3)².
    let forest = Cartan::simply_laced(9, [(0, 2), (0, 4), (0, 6), (1, 3), (1, 5), (1, 7)]).unwrap();
    assert_eq!(forest.squared_law().unwrap(), [0, 0, 9, -6, 1]);
    assert_eq!(Cartan::star([0; 3]).unwrap().squared_law().unwrap(), [1]);
    for form in [
        Cartan::simply_laced(3, [(0, 1), (1, 2), (2, 0)]).unwrap(),
        Cartan::new(vec![vec![2, -3], vec![-1, 2]]).unwrap(),
    ] {
        assert_eq!(
            form.squared_law(),
            Err(SquaredLawError::NotSimplyLacedForest)
        );
    }
    // 132 disjoint edges: Q = (y−1)^132, whose middle term exceeds i128.
    let edges = Cartan::simply_laced(264, (0..132).map(|i| (2 * i, 2 * i + 1))).unwrap();
    assert_eq!(edges.squared_law(), Err(SquaredLawError::ArithmeticLimit));
}

#[test]
fn instantaneous_uniform_mixing_on_stars() {
    // For cos(√m t)=n/d, exponentiate using A³=mA. Square the real
    // and imaginary parts over the common denominator (md)²;
    // conjugating the unitary (reversing the sine) leaves both squares.
    for (m, n, d, uniform) in [(3_i64, -1, 2, true), (3, 1, 2, false), (2, 0, 1, false)] {
        let star = Cartan::star([1, 1, usize::from(m == 3)]).unwrap();
        let edge = |i: usize, j: usize| i64::from(star.rows()[i][j] == -1);
        let mut flat = true;
        for i in 0..star.rank() {
            for j in 0..star.rank() {
                let a2: i64 = (0..star.rank()).map(|k| edge(i, k) * edge(k, j)).sum();
                let re = m * d * i64::from(i == j) + (n - d) * a2;
                let im2 = m * (d * d - n * n) * edge(i, j).pow(2);
                let matches = (m + 1) * (re * re + im2) == (m * d).pow(2);
                if m == 3 && i == 0 {
                    assert!(matches); // the hub row cannot choose the cosine sign
                }
                flat &= matches;
            }
        }
        assert_eq!(flat, uniform);
    }

    // K₂ has A²=I. At t=π/4 mod π/2, √2 U=±I±iA.
    let edge = Cartan::star([1, 0, 0]).unwrap();
    for cos_sign in [-1_i64, 1] {
        for sin_sign in [-1_i64, 1] {
            for (i, row) in edge.rows().iter().enumerate() {
                for (j, &k) in row.iter().enumerate() {
                    let re = cos_sign * i64::from(i == j);
                    let im = sin_sign * i64::from(k == -1);
                    assert_eq!(re * re + im * im, 1);
                }
            }
        }
    }
}

#[test]
fn d4_hub_needs_synchronized_frames() {
    let star = Cartan::star([1, 1, 1]).unwrap();
    for source in 0..4 {
        let seed = core::array::from_fn(|i| i64::from(i == source));
        let mut state: [i64; 4] = seed;
        let mut traces = [[0; 6]; 4];
        for tick in 0..6 {
            for (trace, row) in traces.iter_mut().zip(star.rows()) {
                // Four times the squared alignment of two norm-√2 roots.
                trace[tick] = row
                    .iter()
                    .zip(state)
                    .map(|(a, b)| a * b)
                    .sum::<i64>()
                    .pow(2);
            }
            star.lap(&mut state).unwrap();
            if tick == 2 {
                assert_eq!(state, seed.map(|x| -x));
            }
        }
        assert_eq!(state, seed);
        for (target, trace) in traces.iter().enumerate() {
            let cycle = match (source, target) {
                (s, t) if s == t => [4, 1, 1],
                (0, _) => [1, 0, 1],
                (_, 0) => [1, 1, 0],
                _ => [0, 1, 1],
            };
            assert_eq!(*trace, core::array::from_fn(|i| cycle[i % 3]));
            assert_eq!(
                trace.iter().sum::<i64>(),
                if target == source { 12 } else { 4 }
            );
        }
        // With independently reset phases all off-source traces coincide;
        // even on a shared clock, the two launches can give one same frame.
        assert_eq!(traces.map(|t| t[if source == 0 { 2 } else { 1 }]), [1; 4]);
        for phase in 0..3 {
            let reads = traces.map(|t| [t[phase], t[phase + 1]]);
            // Equality of ordered pairs is invariant under relabeling.
            let mut unique = (0..4).filter(|&i| {
                i != source && (0..4).all(|j| j == source || i == j || reads[i] != reads[j])
            });
            assert_eq!(unique.next().unwrap_or(source), 0);
            assert_eq!(unique.next(), None);
        }
    }
}

#[test]
fn pooled_d4_roots_first_differ_at_degree_six() {
    use std::collections::BTreeSet;

    let star = Cartan::star([1, 1, 1]).unwrap();
    let mut roots = BTreeSet::new();
    for seed in 0..4 {
        let mut state = core::array::from_fn(|i| i64::from(i == seed));
        for _ in 0..6 {
            let [h, a, b, c] = state;
            assert!(roots.insert([a, h - a, b + c - h, c - b]));
            star.lap(&mut state).unwrap();
        }
    }
    for i in 0..4 {
        for j in i + 1..4 {
            for s in [-1, 1] {
                for t in [-1, 1] {
                    let mut v = [0; 4];
                    v[i] = s;
                    v[j] = t;
                    assert!(roots.contains(&v));
                }
            }
            assert_eq!(roots.iter().map(|r| (r[i] * r[j]).pow(2)).sum::<i64>(), 4);
        }
        for k in [2, 4] {
            assert_eq!(roots.iter().map(|r| r[i].pow(k)).sum::<i64>(), 12);
        }
    }
    // Axis denominator 24·(√2)^6; normalized-root denominator 24·2^6.
    assert_eq!(roots.iter().map(|r| r[0].pow(6)).sum::<i64>(), 12);
    assert_eq!(roots.iter().map(|r| (r[0] + r[1]).pow(6)).sum::<i64>(), 144);
}

#[test]
fn e_series_laws_are_the_ladder_rungs_and_match_the_labelled_reflections() {
    let ladder = StarLadder::new(1, 2).unwrap();
    for rank in 4..=24 {
        let cartan = Cartan::e_series(rank).unwrap();
        let law = cartan.coxeter_law().unwrap();
        // E9 is affine: its law has a double root at 1 and no rung.
        if let Some(rung) = ladder.rung(rank as u32 - 4) {
            assert_eq!(law, rung, "rank {rank}");
        }
        // A star needs three nonempty arms, so E4 = A4 has none.
        if let Some(star) = Star::new(1, 2, rank as u32 - 4) {
            assert_eq!(law, star.coxeter_law(), "rank {rank}");
            assert_eq!(cartan.determinant(), Some(star.determinant()));
        }
        // The element's columns are reflections of unit vectors in the
        // labelling the reflection primitive uses.
        let element = cartan.coxeter_element().unwrap();
        for k in 0..rank {
            let mut w: Vec<i64> = (0..rank).map(|i| i64::from(i == k)).collect();
            let labels: Vec<usize> = (0..rank).rev().collect();
            reflections::word(&mut w, &labels).unwrap();
            let column: Vec<i64> = element.iter().map(|row| row[k]).collect();
            assert_eq!(column, w, "rank {rank}, column {k}");
        }
    }
    // Rank 3 is A₂ × A₁: (x² + x + 1)(x + 1).
    let a2a1 = Cartan::e_series(3).unwrap().coxeter_law().unwrap();
    assert_eq!(a2a1, multiply(&[1, 1, 1], &[1, 1]));
}

#[test]
fn affine_e8_ends_on_one_wall_stretch_beyond_every_star() {
    assert_eq!(Cartan::affine_e8_ends(0), None);
    let affine = Cartan::star([1, 2, 5]).unwrap().coxeter_law().unwrap();
    let e10 = Cartan::e_series(10).unwrap().coxeter_law().unwrap();
    let reach = multiply(&[1, 1], &affine);
    let mut joined = vec![];
    // The affine diagram's one radical vector is its null root, the marks.
    let [null] = &Cartan::star([1, 2, 5]).unwrap().radical().unwrap()[..] else {
        panic!()
    };
    let marks = [6, 3, 4, 2, 5, 4, 3, 2, 1];
    assert!(*null == marks || null.iter().zip(marks).all(|(&a, b)| a == -b));
    for k in 1..=3 {
        // P_k = k·E10 − (k−1)(1 + x)·Ẽ8; each further lap adds one Ẽ8.
        let p: Vec<i64> = e10
            .iter()
            .zip(&reach)
            .map(|(&e, &r)| k * e - (k - 1) * r)
            .collect();
        let law = (1..k).fold(p.clone(), |law, _| multiply(&law, &affine));
        let ends = Cartan::affine_e8_ends(k as usize).unwrap();
        assert_eq!(ends.coxeter_law().unwrap(), law);
        // Of 9k + 1 nodes, k − 1 null-root differences are radical; the
        // shared wall's orbit spans ten.
        assert_eq!(ends.form_rank(), Some(8 * k as usize + 2));
        assert_eq!(ends.orbit_span(9 * k as usize), Some(10));
        assert_eq!(ends.orbit_span(9 * k as usize + 1), None);
        assert_eq!(ends.radical().unwrap().len(), k as usize - 1);
        // The ten are the cusp's null pair and eight positive directions,
        // read from the scalar returns of the first block's null root.
        let mut delta = vec![0; 9 * k as usize + 1];
        delta[..9].copy_from_slice(null);
        let pivots = cusp_pivots(&ends.returns(&delta, 16).unwrap()).unwrap();
        let positive = pivots.iter().take_while(|p| p.square.0 > 0).count();
        assert_eq!((positive, pivots[8].square), (8, (0, 1)));
        joined.push(p);
    }
    assert_eq!(joined[0], StarLadder::new(1, 2).unwrap().rung(6).unwrap()); // Lehmer
    let shared = [1, 0, -1, -1, -1, 0, 1];
    assert_eq!(joined[1], multiply(&shared, &[1, 0, 0, 0, 1]));
    assert_eq!(
        StarLadder::new(1, 4).unwrap().rung(4).unwrap(),
        multiply(&shared, &[1; 5])
    );
    assert_eq!(joined[2], [1, -1, -2, -1, 1, 1, 1, -1, -2, -1, 1]);
    // Exact sign change: the stretch lies in (2.044, 2.045), past 2.
    let at = |n: i128| {
        let (mut value, mut scale) = (0, 1);
        for &c in joined[2].iter().rev() {
            value = n * value + scale * i128::from(c);
            scale *= 1000;
        }
        value
    };
    assert!(at(2044) < 0 && at(2045) > 0);
    let three = Cartan::affine_e8_ends(3).unwrap();
    let Lap::Grows(stretch) = Mirrors::of(&three).unwrap().lap() else {
        panic!()
    };
    assert!((2.044..2.045).contains(&stretch));

    // Relabelling the three blocks commutes with the lap, so the shared
    // node's orbit stays symmetric: 9 + 1 diagonal dimensions.
    let unit = |k: usize| -> Vec<i64> { (0..28).map(|i| i64::from(i == k)).collect() };
    let lap = |mut w: Vec<i64>| {
        three.lap(&mut w).unwrap();
        w
    };
    let relabel = |w: &[i64], to: [usize; 3]| {
        let mut out = w.to_vec();
        for (b, &c) in to.iter().enumerate() {
            out[9 * c..9 * c + 9].copy_from_slice(&w[9 * b..9 * b + 9]);
        }
        out
    };
    for to in [[1, 0, 2], [1, 2, 0]] {
        for k in 0..28 {
            assert_eq!(lap(relabel(&unit(k), to)), relabel(&lap(unit(k)), to));
        }
    }
    let pairing = |u: &[i64], v: &[i64]| -> i64 {
        let rows = three.rows();
        (0..28)
            .map(|i| (0..28).map(|j| u[i] * rows[i][j] * v[j]).sum::<i64>())
            .sum()
    };
    let mut diagonal: Vec<_> = (0..9)
        .map(|i| {
            (0..28)
                .map(|j| i64::from(j < 27 && j % 9 == i))
                .collect::<Vec<_>>()
        })
        .collect();
    diagonal.push(unit(27));
    // The 18 block differences pair to zero with the diagonal, and thirty
    // laps return each one up to the two relations among the null roots.
    for (a, b) in [(0, 1), (1, 2)] {
        for i in 0..9 {
            let mut v = unit(9 * a + i);
            v[9 * b + i] = -1;
            assert!(diagonal.iter().all(|s| pairing(&v, s) == 0));
            let back = (0..30).fold(v.clone(), |w, _| lap(w));
            let drift: Vec<i64> = back.iter().zip(&v).map(|(x, y)| x - y).collect();
            assert!((0..28).all(|k| pairing(&unit(k), &drift) == 0));
        }
    }
}

#[test]
fn reversing_the_order_reverses_the_law() {
    let rows = vec![
        vec![2, -1, -3, 0, -3],
        vec![-1, 2, 0, -1, -2],
        vec![-1, 0, 2, -3, 0],
        vec![0, -1, -3, 2, 0],
        vec![-1, -1, 0, 0, 2],
    ];
    let a = Cartan::new(rows).unwrap();
    let law = a.coxeter_law().unwrap();
    assert_eq!(law, multiply(&[1, -1, 0, 1], &[1, -16, 1]));
    let mut reversed = law.clone();
    reversed.reverse();
    assert_eq!(a.reversed().coxeter_law().unwrap(), reversed);
    assert_ne!(reversed, law);
    // The determinant is order-free; the law at 1 is det(U + L) = det A.
    assert_eq!(a.reversed().determinant(), a.determinant());
    assert_eq!(Some(law.iter().sum::<i64>()), a.determinant());
}

#[test]
fn the_lap_in_place_is_the_coxeter_element_and_refuses_without_a_trace() {
    for arms in [
        [1, 2, 4],
        [1, 2, 5],
        [1, 2, 6],
        [2, 2, 2],
        [2, 3, 7],
        [0, 0, 3],
    ] {
        let cartan = Cartan::star(arms).unwrap();
        let element = cartan.coxeter_element().unwrap();
        let n = cartan.rank();
        let mut w: Vec<i64> = (0..n as i64).map(|i| 3 * i * i - 7 * i - 2).collect();
        for _ in 0..12 {
            let wanted: Vec<i64> = element
                .iter()
                .map(|row| row.iter().zip(&w).map(|(a, x)| a * x).sum())
                .collect();
            cartan.lap(&mut w).unwrap();
            assert_eq!(w, wanted, "{arms:?}");
        }
    }
    // E8 returns each simple root after thirty laps and no sooner.
    let e8 = Cartan::star([1, 2, 4]).unwrap();
    for k in 0..8 {
        let root: Vec<i64> = (0..8).map(|i| i64::from(i == k)).collect();
        let mut w = root.clone();
        for lap in 1..=30 {
            e8.lap(&mut w).unwrap();
            assert_eq!(w == root, lap == 30, "root {k}, lap {lap}");
        }
    }
    // On the E series a reflection is the matrix-free one.
    for rank in 3..=12 {
        let cartan = Cartan::e_series(rank).unwrap();
        let start: Vec<i64> = (0..rank as i64).map(|i| 5 * i * i - 11 * i + 3).collect();
        for node in 0..rank {
            let (mut ours, mut theirs) = (start.clone(), start.clone());
            assert_eq!(
                cartan.reflect(&mut ours, node),
                crate::experimental::reflections::reflect(&mut theirs, node)
            );
            assert_eq!(ours, theirs, "rank {rank}, node {node}");
        }
    }
    // The hub, reflected last, overflows after its three neighbours each
    // took its value; the refusal puts them back.
    let e10 = Cartan::star([1, 2, 6]).unwrap();
    let start: Vec<i64> = (0..10)
        .map(|i| if i == 0 { -i64::MAX } else { 0 })
        .collect();
    let mut w = start.clone();
    assert_eq!(e10.lap(&mut w), None);
    assert_eq!(w, start);
    let mut edge = [i64::MAX, i64::MIN];
    let pair = Cartan::new(vec![vec![2, -1], vec![-1, 2]]).unwrap();
    assert_eq!(pair.lap(&mut edge), None);
    assert_eq!(edge, [i64::MAX, i64::MIN]);
    assert_eq!(pair.lap(&mut [1, 2, 3]), None);
}

fn assert_perron_mirrors(cartan: &Cartan) {
    let mirrors = Mirrors::of(cartan).unwrap();
    let (n, mu) = (cartan.rank(), mirrors.value());
    assert!(mirrors.weights().iter().all(|&p| p > 0.0), "{cartan:?}");
    assert!((mirrors.weights().iter().sum::<f64>() - 1.0).abs() < 1e-12);
    for (i, row) in cartan.rows().iter().enumerate() {
        for (j, &a) in row.iter().enumerate() {
            assert!(i == j || a == 0 || mirrors.black()[i] != mirrors.black()[j]);
        }
    }
    // Each half-lap is the mirror the reading law states, and both
    // keep b² + c² − μbc.
    let mut w: Vec<i64> = (0..n as i64).map(|i| 3 * i * i - 7 * i - 2).collect();
    for step in 0..12 {
        let black = step % 2 == 0;
        let [b, c] = mirrors.read(&w).unwrap();
        mirrors.half(&mut w, black).unwrap();
        let wanted = if black {
            [mu * c - b, c]
        } else {
            [b, mu * b - c]
        };
        let got = mirrors.read(&w).unwrap();
        let scale = 1.0 + b.abs() + c.abs();
        assert!(
            (got[0] - wanted[0]).abs() < 1e-9 * scale,
            "{cartan:?} {step}"
        );
        assert!(
            (got[1] - wanted[1]).abs() < 1e-9 * scale,
            "{cartan:?} {step}"
        );
        let form = |[b, c]: [f64; 2]| b * b + c * c - mu * b * c;
        assert!((form(got) - form([b, c])).abs() < 1e-8 * scale * scale);
        // A half-lap undoes itself.
        let mut twice = w.clone();
        mirrors.half(&mut twice, black).unwrap();
        mirrors.half(&mut twice, black).unwrap();
        assert_eq!(twice, w);
    }
    // White then black is the Coxeter element of the order that lists
    // the black nodes first. Among these diagrams it shares the lap's
    // law exactly on the trees.
    let mut matrix = vec![vec![0; n]; n];
    for k in 0..n {
        let mut column: Vec<i64> = (0..n).map(|i| i64::from(i == k)).collect();
        mirrors.half(&mut column, false).unwrap();
        mirrors.half(&mut column, true).unwrap();
        for (row, value) in matrix.iter_mut().zip(column) {
            row[k] = value;
        }
    }
    let law = characteristic(&matrix);
    let order: Vec<usize> = (0..n)
        .filter(|&i| mirrors.black()[i])
        .chain((0..n).filter(|&i| !mirrors.black()[i]))
        .collect();
    let sorted = order
        .iter()
        .map(|&i| order.iter().map(|&j| cartan.rows()[i][j]).collect())
        .collect();
    assert_eq!(
        law,
        Cartan::new(sorted).unwrap().coxeter_law(),
        "{cartan:?}"
    );
    let edges = (0..n)
        .flat_map(|i| (0..i).map(move |j| (i, j)))
        .filter(|&(i, j)| cartan.rows()[i][j] != 0)
        .count();
    assert_eq!(law == cartan.coxeter_law(), edges == n - 1, "{cartan:?}");
}

fn assert_star_ladder_planes() {
    // The value: 2cos(π/30) on E8, two on a balanced star, and on E10
    // the one whose square less two is the stretch plus its inverse.
    let of = |arms| {
        let cartan = Cartan::star(arms).unwrap();
        let mirrors = Mirrors::of(&cartan).unwrap();
        (mirrors.value(), mirrors.lap())
    };
    let (e8, e8_lap) = of([1, 2, 4]);
    assert!((e8 - 2.0 * (core::f64::consts::PI / 30.0).cos()).abs() < 1e-10);
    for balanced in [[1, 2, 5], [2, 2, 2]] {
        let (mu, lap) = of(balanced);
        assert!((mu - 2.0).abs() < 1e-10);
        // So the lap slides these planes.
        assert_eq!(lap, Lap::Balances, "{balanced:?}");
    }
    let stretch = StarLadder::new(1, 2).unwrap().stretch(6).unwrap();
    let (mu, e10_lap) = of([1, 2, 6]);
    assert!((mu * mu - 2.0 - stretch - 1.0 / stretch).abs() < 1e-9);
    // So E8's lap turns its plane once in 30 laps and E10's stretches it
    // by the ladder's stretch.
    let Lap::Rotates(angle) = e8_lap else {
        panic!("E8 rotates")
    };
    assert!((core::f64::consts::TAU / angle - 30.0).abs() < 1e-8);
    let Lap::Grows(lambda) = e10_lap else {
        panic!("E10 grows")
    };
    assert!((lambda - stretch).abs() < 1e-9);
    // The top plane reads each star as its ladder does.
    for a in 1..=2 {
        for b in a.max(2)..=4 {
            let ladder = StarLadder::new(a, b).unwrap();
            for c in b..=12 {
                let cartan = Cartan::star([a as usize, b as usize, c as usize]).unwrap();
                let top = Mirrors::planes(&cartan).unwrap()[0].lap();
                match (ladder.regime(c), top) {
                    (Regime::Rotates, Lap::Rotates(_)) | (Regime::Balances, Lap::Balances) => {}
                    (Regime::Grows, Lap::Grows(lambda)) => {
                        let stretch = ladder.stretch(c).unwrap();
                        assert!((lambda - stretch).abs() < 1e-9, "({a}, {b}, {c})");
                    }
                    other => panic!("({a}, {b}, {c}): {other:?}"),
                }
            }
        }
    }
}

#[test]
fn half_laps_mirror_the_perron_plane_and_compose_to_a_lap() {
    let stars = [
        [1, 2, 4],
        [1, 2, 5],
        [1, 2, 6],
        [2, 2, 2],
        [2, 3, 7],
        [0, 0, 3],
    ]
    .map(|arms| Cartan::star(arms).unwrap());
    // Where A is not symmetric the reading needs the left vector of N:
    // G₂, and a four-cycle that is not even symmetrizable.
    let skew = [
        vec![vec![2, -1], vec![-3, 2]],
        vec![
            vec![2, -1, 0, -1],
            vec![-2, 2, -1, 0],
            vec![0, -1, 2, -1],
            vec![-1, 0, -1, 2],
        ],
    ]
    .map(|rows| Cartan::new(rows).unwrap());
    for cartan in stars.iter().chain(&skew) {
        assert_perron_mirrors(cartan);
    }
    assert_star_ladder_planes();
    // An odd cycle and a split diagram have no two mirrors.
    let triangle = vec![vec![2, -1, -1], vec![-1, 2, -1], vec![-1, -1, 2]];
    assert!(Mirrors::of(&Cartan::new(triangle).unwrap()).is_none());
    assert!(Mirrors::of(&Cartan::new(vec![vec![2, 0], vec![0, 2]]).unwrap()).is_none());
    // The singleton's empty white half is the identity on rank-one
    // states, not permission to pass a state of another rank.
    let singleton = Cartan::new(vec![vec![2]]).unwrap();
    let mirrors = Mirrors::of(&singleton).unwrap();
    let mut one = [7];
    assert_eq!(mirrors.half(&mut one, false), Some(()));
    assert_eq!(one, [7]);
    assert_eq!(mirrors.half(&mut [], false), None);
    // The hub, last of its class, overflows after the others moved; the
    // refusal puts them back.
    let e10 = Cartan::star([1, 2, 6]).unwrap();
    let mirrors = Mirrors::of(&e10).unwrap();
    let mut w: Vec<i64> = (0..10)
        .map(|i| if i == 0 { -i64::MAX } else { 0 })
        .collect();
    mirrors.half(&mut w, false).unwrap();
    let held = w.clone();
    assert_eq!(mirrors.half(&mut w, true), None);
    assert_eq!(w, held);
    assert_eq!(mirrors.read(&[1, 2, 3]), None);
}

#[test]
fn adjacency_planes_carry_their_own_half_laps() {
    let e8 = Cartan::star([1, 2, 4]).unwrap();
    let e10 = Cartan::star([1, 2, 6]).unwrap();
    let equal = Cartan::star([2, 2, 2]).unwrap();
    let planes = Mirrors::planes(&e8).unwrap();
    assert_eq!(planes.len(), 4);
    for (p, turn) in planes.iter().zip([1.0, 7.0, 11.0, 13.0]) {
        let expected = 2.0 * (core::f64::consts::PI * turn / 30.0).cos();
        assert!((p.value() - expected).abs() < 1e-12);
    }
    let repeated = Mirrors::planes(&equal).unwrap();
    let ones: Vec<_> = repeated
        .iter()
        .filter(|p| (p.value() - 1.0).abs() < 1e-12)
        .collect();
    assert_eq!(ones.len(), 2);
    let dot: f64 = ones[0]
        .weights()
        .iter()
        .zip(ones[1].weights())
        .map(|(a, b)| a * b)
        .sum();
    assert!(dot.abs() < 1e-12);
    for cartan in [&e8, &e10, &equal] {
        let top = Mirrors::of(cartan).unwrap();
        let planes = Mirrors::planes(cartan).unwrap();
        assert!(
            planes
                .windows(2)
                .all(|pair| pair[0].value() >= pair[1].value())
        );
        assert!((planes[0].value() - top.value()).abs() < 1e-10);
        for (got, expected) in planes[0].weights().iter().zip(top.weights()) {
            assert!((got - expected).abs() < 1e-10);
        }
        for plane in planes {
            assert!((plane.weights().iter().map(|x| x.abs()).sum::<f64>() - 1.0).abs() < 1e-12);
            for start in 0..cartan.rank() {
                let mut w = vec![0; cartan.rank()];
                w[start] = 1;
                let [b, c] = plane.read(&w).unwrap();
                plane.half(&mut w, true).unwrap();
                let [b1, c1] = plane.read(&w).unwrap();
                assert!((b1 - (plane.value() * c - b)).abs() < 1e-12);
                assert_eq!(c1, c);
                plane.half(&mut w, false).unwrap();
                let [b2, c2] = plane.read(&w).unwrap();
                assert_eq!(b2, b1);
                assert!((c2 - (plane.value() * b1 - c1)).abs() < 1e-12);
            }
        }
    }
    let singleton = Cartan::new(vec![vec![2]]).unwrap();
    assert!(Mirrors::planes(&singleton).unwrap().is_empty());
    for rows in [
        vec![vec![2, -2], vec![-1, 2]],
        vec![vec![2, 0], vec![0, 2]],
        vec![vec![2, -1, -1], vec![-1, 2, -1], vec![-1, -1, 2]],
    ] {
        assert!(Mirrors::planes(&Cartan::new(rows).unwrap()).is_none());
    }
}

#[test]
fn wide_characteristic_continues_a_diagonal_observation() {
    let scale = 1i128 << 63;
    let matrix = [vec![scale, 0], vec![0, 1]];
    let law = characteristic_wide(&matrix).unwrap();
    assert_eq!(law, [scale, -(scale + 1), 1]);

    // Observe the sum of both coordinates starting from (1, 1).
    let readings = [2, scale + 1];
    assert_eq!(
        crate::experimental::rank::next_word_wide(&law, &readings),
        Some(scale * scale + 1)
    );
}

#[test]
fn characteristic_checks_the_intermediates_and_the_requested_width() {
    assert_eq!(characteristic_wide(&[]), Some(vec![1]));
    assert_eq!(
        characteristic_wide(&[vec![2, 4], vec![1, 2]]),
        Some(vec![0, -4, 1])
    );
    assert_eq!(characteristic_wide(&[vec![1, 2], vec![3]]), None);
    assert_eq!(characteristic_wide(&[vec![i128::MIN]]), None);
    assert_eq!(characteristic_wide(&[vec![i128::MAX, 0], vec![0, 1]]), None);
    assert_eq!(characteristic_wide(&[vec![0, i128::MAX], vec![2, 0]]), None);

    // The rows fit either way, but the constant coefficient exceeds i64.
    let a = 1i64 << 32;
    let matrix = [vec![a, 0], vec![0, a]];
    assert_eq!(characteristic(&matrix), None);
    assert_eq!(
        characteristic_wide(&widen(&matrix).unwrap()),
        Some(vec![1 << 64, -(1 << 33), 1])
    );
}

#[test]
fn malformed_and_overflowing_input_is_refused() {
    assert_eq!(Cartan::new(vec![]), None);
    assert_eq!(Cartan::new(vec![vec![2, -1], vec![-1]]), None);
    assert_eq!(Cartan::new(vec![vec![1, -1], vec![-1, 2]]), None);
    assert_eq!(Cartan::new(vec![vec![2, 1], vec![1, 2]]), None);
    assert_eq!(Cartan::new(vec![vec![2, -1], vec![0, 2]]), None);
    assert_eq!(Cartan::e_series(2), None);
    assert_eq!(Cartan::star([usize::MAX, 1, 0]), None);
    assert_eq!(Cartan::e_series(usize::MAX), None);
    assert_eq!(Cartan::star([usize::MAX - 1, 0, 0]), None);
    assert_eq!(determinant(&[vec![1, 2]]), None);
    assert_eq!(characteristic(&[vec![1], vec![2]]), None);
    assert_eq!(determinant(&[]), Some(1));
    assert_eq!(characteristic(&[]), Some(vec![1]));
    // Huge entries overflow the reflection pairing and the determinant.
    let huge = Cartan::new(vec![vec![2, i64::MIN], vec![i64::MIN, 2]]).unwrap();
    assert_eq!(huge.determinant(), None);
    assert_eq!(huge.coxeter_element(), None);
    assert_eq!(huge.coxeter_law(), None);
    // A rank-two pair a·b = 4 + 2^62 stays in range: law x² + (2 − ab)x + 1.
    let wide = Cartan::new(vec![vec![2, -(1 << 31)], vec![-(1 << 31) - 2, 2]]).unwrap();
    let ab = (1i64 << 31) * ((1 << 31) + 2);
    assert_eq!(wide.coxeter_law(), Some(vec![1, 2 - ab, 1]));
}

#[test]
fn bareiss_refuses_signed_minimum_overflows_and_keeps_swap_sign() {
    let h = 1_i64 << 62;
    // The last exact division would be i128::MIN / -1.
    assert_eq!(
        determinant(&[vec![-1, 0, h], vec![0, i64::MIN, 0], vec![4, 0, 0]]),
        None
    );
    // A pivot row swap would negate i128::MIN at the final sign correction.
    assert_eq!(
        determinant(&[vec![0, i64::MIN, 0], vec![1, 0, -h], vec![4, 0, 0]]),
        None
    );
    assert_eq!(
        determinant(&[vec![0, -2, 0], vec![1, 0, -3], vec![4, 0, 0]]),
        Some(24)
    );
}
