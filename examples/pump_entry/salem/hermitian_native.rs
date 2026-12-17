//! The native E8 step on four Hermitian cross-block entries over Q(ζ30).
use super::{Poly, ROOTS, apply, basis, cartan, coxeter_element, det, product};

#[path = "fold_cost.rs"]
mod fold_cost;

/// An element of Z[ζ], ζ = e^(2πi/30), on the power basis 1, ζ, …, ζ^7.
type Z = [i128; 8];
type H = [[Z; 4]; 4];
/// Φ30 = 1 + x − x³ − x⁴ − x⁵ + x⁷ + x⁸, lowest power first.
const PHI: [i128; 9] = [1, 1, 0, -1, -1, -1, 0, 1, 1];
const UNITS: [usize; 8] = [1, 7, 11, 13, 17, 19, 23, 29];
const SLOTS: [(usize, usize); 4] = [(0, 2), (0, 3), (1, 2), (1, 3)];
/// Diagonal exponents of the native unitary. The cross differences
/// 29, 23, 17, 11 meet each conjugate pair of primitive roots once.
const NATIVE: [usize; 4] = [29, 17, 0, 6];
/// Fifteen times the totally positive weight a with Tr(a·p·q̄) = g.
const WEIGHT: Z = [3, -3, 0, 1, -1, 1, 2, -2];

fn reduce(mut c: [i128; 30]) -> Z {
    for d in (8..30).rev() {
        let top = c[d];
        for (k, f) in PHI.into_iter().enumerate() {
            c[d - 8 + k] -= top * f;
        }
    }
    std::array::from_fn(|i| c[i])
}
fn power(e: usize) -> Z {
    let mut c = [0; 30];
    c[e % 30] = 1;
    reduce(c)
}
fn plus(a: Z, b: Z) -> Z {
    std::array::from_fn(|i| a[i] + b[i])
}
fn times(a: Z, b: Z) -> Z {
    let mut c = [0; 30];
    for (i, x) in a.into_iter().enumerate() {
        for (j, y) in b.into_iter().enumerate() {
            c[i + j] += x * y;
        }
    }
    reduce(c)
}
/// The Galois image ζ ↦ ζ^d; d = 29 is complex conjugation.
fn galois(a: Z, d: usize) -> Z {
    let mut c = [0; 30];
    for (i, x) in a.into_iter().enumerate() {
        c[i * d % 30] += x;
    }
    reduce(c)
}
fn bar(a: Z) -> Z {
    galois(a, 29)
}
fn rational(a: Z) -> i128 {
    assert_eq!(a[1..], [0; 7]);
    a[0]
}
fn norm(a: Z) -> i128 {
    rational(UNITS.iter().fold(power(0), |n, &d| times(n, galois(a, d))))
}
/// The exponent of ζ that conjugation by diag(ζ^e) puts on entry (i, j).
fn turn(e: [usize; 4], i: usize, j: usize) -> usize {
    (30 + e[i] - e[j]) % 30
}
/// Cross entry (i, j) holds the Galois image of p at that entry's turn.
fn chart(p: Z) -> H {
    let mut h = [[[0; 8]; 4]; 4];
    for (i, j) in SLOTS {
        h[i][j] = galois(p, turn(NATIVE, i, j));
        h[j][i] = bar(h[i][j]);
    }
    h
}
fn adjoint(h: H) -> H {
    std::array::from_fn(|i| std::array::from_fn(|j| times(power(turn(NATIVE, i, j)), h[i][j])))
}
/// Twice the Jordan product.
fn anti(a: &H, b: &H) -> H {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            (0..4).fold([0; 8], |z, k| {
                plus(z, plus(times(a[i][k], b[k][j]), times(b[i][k], a[k][j])))
            })
        })
    })
}
/// tr(XY), optionally weighting each cross entry by σ_d(15a) at its turn d.
fn pairing(x: &H, y: &H, weighted: bool) -> i128 {
    let mut sum = [0; 8];
    for i in 0..4 {
        for j in 0..4 {
            let weight = if weighted {
                galois(WEIGHT, turn(NATIVE, i, j))
            } else {
                power(0)
            };
            sum = plus(sum, times(weight, times(x[i][j], y[j][i])));
        }
    }
    rational(sum)
}
/// Inverse of a unimodular integer matrix, by cofactors.
fn inverse(m: &[Poly]) -> Vec<Poly> {
    let unit = det(m.to_vec());
    assert_eq!(unit.abs(), 1);
    let minor = |r: usize, c: usize| -> Vec<Poly> {
        m.iter()
            .enumerate()
            .filter(|&(i, _)| i != r)
            .map(|(_, row)| [&row[..c], &row[c + 1..]].concat())
            .collect()
    };
    (0..m.len())
        .map(|i| {
            (0..m.len())
                .map(|j| unit * [1, -1][(i + j) % 2] * det(minor(j, i)))
                .collect()
        })
        .collect()
}

#[test]
fn hermitian_native_step_reads_one_galois_image_per_cross_entry() {
    let g = cartan(8);
    let c = coxeter_element(&g);
    // Columns v, Cv, …, C^7v from the first simple root: an integral basis.
    let mut krylov: Vec<Poly> = (0..8).map(|_| Vec::with_capacity(8)).collect();
    let mut column = basis(8, 0);
    for _ in 0..8 {
        krylov
            .iter_mut()
            .zip(&column)
            .for_each(|(row, &x)| row.push(x));
        column = apply(&c, &column);
    }
    let coordinates = inverse(&krylov);
    let read = |w: &[i128]| -> Z { apply(&coordinates, w).try_into().unwrap() };
    let roots: Vec<Z> = (0..8).map(|i| read(&basis(8, i))).collect();
    for (i, &p) in roots.iter().enumerate() {
        assert_eq!(apply(&krylov, &p), basis(8, i));
        // One native tick is conjugation by diag(ζ^29, ζ^17, 1, ζ^6).
        assert_eq!(chart(read(&apply(&c, &basis(8, i)))), adjoint(chart(p)));
        for (j, &q) in roots.iter().enumerate() {
            assert_eq!(pairing(&chart(p), &chart(q), true), 15 * g[i][j]);
        }
    }
    // The plain trace is not a multiple of g: four roots of norm 2 read
    // 14, 8, 16, 22. Every rescaling of the entries by c_d with
    // |c_d|² = λσ_d(a) inside Q(ζ30) would need c·c̄ = λa, hence
    // N(c) = λ⁴·3⁻²·5⁻³; but 3 has one prime above it, of residue degree four.
    let frame = ROOTS.map(|r| read(&r));
    assert_eq!(
        frame.map(|p| pairing(&chart(p), &chart(p), false)),
        [14, 8, 16, 22]
    );
    assert_eq!(norm(WEIGHT), 3i128.pow(4) * 5i128.pow(2)); // 15⁸·3⁻⁴·5⁻⁶
    assert_eq!((1..=4).find(|&k| 3i128.pow(k) % 5 == 1), Some(4));

    // The tenth power turns every cross entry by ζ^20 = ω̄, as on the marked
    // Eisenstein frame; (7, 17 | 0, 6) would turn two entries by ω instead.
    assert_eq!(SLOTS.map(|(i, j)| turn(NATIVE, i, j) * 10 % 30), [20; 4]);
    assert_eq!(
        SLOTS.map(|(i, j)| turn([7, 17, 0, 6], i, j) * 10 % 30),
        [10, 10, 20, 20]
    );
    let identity: Vec<_> = (0..8).map(|i| basis(8, i)).collect();
    let j = (0..10).fold(identity, |p, _| product(&c, &p));
    for (k, (&root, &p)) in ROOTS.iter().zip(&frame).enumerate() {
        let x = chart(p);
        let y = chart(read(&apply(&j, &root)));
        for (a, b) in SLOTS {
            assert_eq!(y[a][b], times(power(20), x[a][b]));
            assert_ne!(x[a][b], [0; 8]); // each marked line meets every slot
        }
        // The weighted Hermitian product of the native rows is the old
        // plain one: the basis change is unitary between the two weights.
        for (l, &q) in frame.iter().enumerate() {
            let h = SLOTS.iter().fold([0; 8], |h, &(a, b)| {
                let weight = galois(WEIGHT, turn(NATIVE, a, b));
                plus(h, times(weight, times(x[a][b], bar(chart(q)[a][b]))))
            });
            assert_eq!(h, power(0).map(|z| 15 * z * i128::from(k == l)));
        }
    }

    // Lattices: the native image is Z[ζ] itself (|det| of the Krylov basis
    // is one), and a single entry already determines the root coordinates.
    // An Eisenstein entry lattice has rank two per entry, so it is not
    // commensurable here; the old frame has index nine in E8.
    let entry: Vec<Poly> = roots.iter().map(|&p| galois(p, 29).to_vec()).collect();
    assert_eq!(det(entry).abs(), 1);

    // Products leave the cross sector, where the tick turns entries 01 and
    // 23 by ζ^12 and ζ^24: fifth roots that no native coordinate has.
    assert_eq!([turn(NATIVE, 0, 1), turn(NATIVE, 2, 3)], [12, 24]);
    let square = anti(&chart(roots[0]), &chart(roots[0]));
    assert_eq!(square[0][1], [4, 0, 0, 0, 0, 0, 0, 0]);
    for &p in &roots {
        for &q in &roots {
            let next = anti(&chart(times(power(1), p)), &chart(times(power(1), q)));
            assert_eq!(next, adjoint(anti(&chart(p), &chart(q))));
        }
    }
}

/// Multiply one power-basis coordinate by y modulo its monic law.
fn inner_tick(a: &mut [i128], law: &[i128]) {
    a.rotate_right(1);
    let carry = a[0];
    a[0] = 0;
    for (slot, &coefficient) in a.iter_mut().zip(law) {
        *slot -= carry * coefficient;
    }
}

#[test]
fn hermitian_native_folds_at_every_power_of_the_coxeter_ladder() {
    use morph::polynomial::{FactorOrder, factor_order, stride};

    let c = coxeter_element(&cartan(8));
    let orbit: Vec<_> = std::iter::successors(Some(basis(8, 0)), |v| Some(apply(&c, v)))
        .take(30)
        .collect();
    // y = C^k has order 30/gcd(k,30). Its minimal law is the
    // cyclotomic polynomial of that order, irreducible over Q.
    for (k, m, expected_rank) in [
        (1, &PHI[..], 1),
        (2, &[1, -1, 0, 1, -1, 1, 0, -1, 1], 1),
        (3, &[1, -1, 1, -1, 1], 2),
        (5, &[1, -1, 1], 4),
        (6, &[1, 1, 1, 1, 1], 2),
        (10, &[1, 1, 1], 4),
        (15, &[1, 1], 8),
    ] {
        let law = stride(&PHI, k).unwrap();
        let FactorOrder::Finite { order: r, cofactor } = factor_order(&law, m).unwrap() else {
            panic!("stride {k} has zero law");
        };
        assert_eq!((r, &cofactor[..]), (expected_rank, &[1][..]));
        let d = m.len() - 1;
        assert_eq!(r * d, 8);
        // One contiguous inner list per generator C^l v. Column l*d+i
        // is y^i C^l v; its inverse reads all inner lists from a root.
        let unfold: Vec<Poly> = (0..8)
            .map(|row| (0..8).map(|j| orbit[k * (j % d) + j / d][row]).collect())
            .collect();
        let fold = inverse(&unfold);
        // C^r v = Σ_l wrap_l(y) C^l v. These are the negated lower
        // coefficients of the monic relative law of C over Z[y].
        let wrap = apply(&fold, &orbit[r]);
        for axis in 0..8 {
            let root = basis(8, axis);
            let coords = apply(&fold, &root);
            assert_eq!(apply(&unfold, &coords), root);
            let mut inner = coords.clone();
            for slot in inner.chunks_exact_mut(d) {
                inner_tick(slot, m);
            }
            let physical = (0..k).fold(root.clone(), |v, _| apply(&c, &v));
            assert_eq!(apply(&unfold, &inner), physical, "inner tick {k}/{axis}");

            let mut outer = [0; 8];
            outer[d..].copy_from_slice(&coords[..8 - d]);
            for (dest, coefficient) in outer.chunks_exact_mut(d).zip(wrap.chunks_exact(d)) {
                let mut term = coefficient.to_vec();
                for &a in &coords[8 - d..] {
                    for (out, &b) in dest.iter_mut().zip(&term) {
                        *out += a * b;
                    }
                    inner_tick(&mut term, m);
                }
            }
            assert_eq!(
                apply(&unfold, &outer),
                apply(&c, &root),
                "native tick {k}/{axis}"
            );
        }
    }
    let lines: Vec<_> = ROOTS
        .iter()
        .flat_map(|r| {
            let v = r.to_vec();
            let jv = (0..10).fold(v.clone(), |p, _| apply(&c, &p));
            [v, jv]
        })
        .collect();
    assert_eq!(det(lines).abs(), 9);
}
