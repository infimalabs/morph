//! Fold labelled D4 and E6 by diagram permutations, not spectral factors.
use morph::experimental::cartan::Cartan;
use std::collections::BTreeSet;

fn dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn reflect(rows: &[Vec<i64>], at: usize, x: &mut [i64]) {
    x[at] -= dot(&rows[at], x);
}

fn is_automorphism(rows: &[Vec<i64>], turn: &[usize]) -> bool {
    turn.iter().enumerate().all(|(i, &p)| {
        turn.iter()
            .enumerate()
            .all(|(j, &q)| rows[i][j] == rows[p][q])
    })
}

fn check(
    star: Cartan,
    turn: &[usize],
    expected: &[&[i64]],
    lengths: [(i64, usize); 2],
    order: usize,
    cosets: usize,
) {
    let a = star.rows();
    let n = star.rank();
    assert!(is_automorphism(a, turn));
    let (orbits, orbit_of) = orthogonal_orbits(a, turn);
    let (g, c) = folded_form(a, &orbits);
    assert!(
        c.iter().map(Vec::as_slice).eq(expected.iter().copied()),
        "{c:?}"
    );
    let lift = |x: &[i64]| orbit_of.iter().map(|&i| x[i]).collect::<Vec<_>>();
    let d = c.len();
    let basis: Vec<Vec<_>> = (0..d)
        .map(|j| (0..d).map(|k| i64::from(j == k)).collect())
        .collect();
    for (i, orbit) in orbits.iter().enumerate() {
        for b in &basis {
            let mut original = lift(b);
            for &j in orbit {
                reflect(a, j, &mut original);
            }
            let mut restricted = b.clone();
            reflect(&c, i, &mut restricted);
            assert_eq!(original, lift(&restricted));
        }
    }
    check_roots(c, &g, basis, order, lengths);
    check_cosets(a, &orbits, lift, cosets);

    // Attach a new tip to one moving original vertex, keeping its rotated
    // partners unchanged. The old marked fold cannot extend to this graph.
    let marked = turn.iter().enumerate().find(|&(i, &j)| i != j).unwrap().0;
    let mut broken = a.to_vec();
    for (i, row) in broken.iter_mut().enumerate() {
        row.push(-i64::from(i == marked));
    }
    let mut tip = vec![0; n + 1];
    tip[marked] = -1;
    tip[n] = 2;
    broken.push(tip);
    let extended: Vec<_> = turn.iter().copied().chain([n]).collect();
    assert!(!is_automorphism(&broken, &extended));
}

fn orthogonal_orbits(a: &[Vec<i64>], turn: &[usize]) -> (Vec<Vec<usize>>, Vec<usize>) {
    let n = a.len();
    let mut orbits = Vec::new();
    let mut orbit_of = vec![usize::MAX; n];
    for start in 0..n {
        if orbit_of[start] != usize::MAX {
            continue;
        }
        let mut orbit = Vec::new();
        let mut at = start;
        loop {
            assert_eq!(orbit_of[at], usize::MAX);
            orbit_of[at] = orbits.len();
            orbit.push(at);
            at = turn[at];
            if at == start {
                break;
            }
        }
        assert!(
            orbit
                .iter()
                .all(|&i| orbit.iter().all(|&j| i == j || a[i][j] == 0))
        );
        orbits.push(orbit);
    }
    (orbits, orbit_of)
}

type Matrix = Vec<Vec<i64>>;

fn folded_form(a: &[Vec<i64>], orbits: &[Vec<usize>]) -> (Matrix, Matrix) {
    let g: Vec<Vec<_>> = orbits
        .iter()
        .map(|left| {
            orbits
                .iter()
                .map(|right| {
                    left.iter()
                        .flat_map(|&i| right.iter().map(move |&j| a[i][j]))
                        .sum::<i64>()
                })
                .collect()
        })
        .collect();
    let c: Vec<Vec<_>> = g
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .map(|&v| {
                    assert_eq!(2 * v % row[i], 0);
                    2 * v / row[i]
                })
                .collect()
        })
        .collect();
    (g, c)
}

fn check_roots(c: Matrix, g: &[Vec<i64>], basis: Matrix, order: usize, lengths: [(i64, usize); 2]) {
    let folded = Cartan::new(c).unwrap();
    let d = folded.rank();
    let lap = folded.coxeter_element().unwrap();
    let c = folded.rows();
    let mut states = basis.clone();
    for t in 1..=order {
        for x in &mut states {
            *x = lap.iter().map(|row| dot(row, x)).collect();
        }
        assert_eq!(states == basis, t == order);
    }
    // Orbit closure over exact root coordinates; verify each reflection
    // preserves the induced squared length, not just the finite orbit size.
    let norm = |x: &[i64]| {
        x.iter()
            .zip(g)
            .map(|(&xi, row)| xi * dot(row, x))
            .sum::<i64>()
    };
    let mut roots: BTreeSet<_> = basis.iter().cloned().collect();
    let mut frontier = basis;
    while let Some(x) = frontier.pop() {
        for i in 0..d {
            let mut y = x.clone();
            reflect(c, i, &mut y);
            assert_eq!(norm(&x), norm(&y));
            if roots.insert(y.clone()) {
                frontier.push(y);
            }
        }
    }
    assert_eq!(
        roots.len(),
        lengths.iter().map(|&(_, count)| count).sum::<usize>()
    );
    for (length, count) in lengths {
        assert_eq!(roots.iter().filter(|x| norm(x) == length).count(), count);
    }
}

fn check_cosets(
    a: &[Vec<i64>],
    orbits: &[Vec<usize>],
    lift: impl Fn(&[i64]) -> Vec<i64>,
    cosets: usize,
) {
    let n = a.len();
    // Bit vectors attain every residue of each orbit sum independently.
    // Multiplying the average by the common denominator lets us test exact
    // orthogonality of the difference from the original coefficients.
    let scale = orbits.iter().map(Vec::len).max().unwrap() as i64;
    let mut residues = BTreeSet::new();
    for mask in 0..1 << n {
        let x: Vec<_> = (0..n).map(|i| i64::from((mask >> i) & 1)).collect();
        let sums: Vec<_> = orbits
            .iter()
            .map(|o| o.iter().map(|&i| x[i]).sum::<i64>())
            .collect();
        let divisors = orbits.iter().map(|o| o.len() as i64);
        let averaged: Vec<_> = sums
            .iter()
            .zip(divisors.clone())
            .map(|(&s, m)| s * (scale / m))
            .collect();
        let delta: Vec<_> = x
            .iter()
            .zip(lift(&averaged))
            .map(|(&v, p)| scale * v - p)
            .collect();
        assert!(
            orbits
                .iter()
                .all(|o| o.iter().map(|&i| dot(&a[i], &delta)).sum::<i64>() == 0)
        );
        let residue: Vec<_> = sums.iter().zip(divisors).map(|(&s, m)| s % m).collect();
        assert_eq!(
            residue.iter().all(|&r| r == 0),
            averaged.iter().all(|&v| v % scale == 0),
        );
        residues.insert(residue);
    }
    assert_eq!(residues.len(), cosets);
    // Multiplying the input's class by the period of the orbit kills it.
    // In E6 the two length-two orbit coordinates are independent, not Z/4.
    assert!(residues.iter().all(|r| {
        r.iter()
            .zip(orbits)
            .all(|(&v, o)| scale * v % o.len() as i64 == 0)
    }));
}

#[test]
fn exceptional_folds_d4_triality_produces_g2() {
    check(
        Cartan::star([1, 1, 1]).unwrap(),
        &[0, 2, 3, 1],
        &[&[2, -3], &[-1, 2]],
        [(2, 6), (6, 6)],
        6,
        3,
    );
}

#[test]
fn exceptional_folds_e6_arm_exchange_produces_f4() {
    check(
        Cartan::star([2, 2, 1]).unwrap(),
        &[0, 3, 4, 1, 2, 5],
        &[
            &[2, -2, 0, -1],
            &[-1, 2, -1, 0],
            &[0, -1, 2, 0],
            &[-1, 0, 0, 2],
        ],
        [(2, 24), (4, 24)],
        12,
        4,
    );
}
