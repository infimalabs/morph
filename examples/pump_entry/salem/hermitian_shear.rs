//! A coordinate embedding over Q(i), not an identification of Jordan algebras.
use super::{NULL_ROOT, Poly, apply, cartan, characteristic, coxeter_element, det, dot, product};

#[path = "hermitian_four.rs"]
mod four;
#[path = "hermitian_native.rs"]
mod native;

// Representatives of four perpendicular Eisenstein lines; each pair is (r,C^10 r).
const ROOTS: [[i128; 8]; 4] = [
    [0, 0, 0, 0, 0, 0, 0, 1],
    [0, 1, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 1, 1, 0, 0, 0],
    [0, 1, 2, 2, 2, 2, 1, 1],
];

// Two traceless diagonals, then Re/Im for entries 01, 02, 12. The ninth
// coordinate multiplies I. Each pair below is a Gaussian integer [re, im].
type Hermitian = [[[i128; 2]; 3]; 3];
const OLD: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 8];
const LEAK: [i128; 8] = [2, 2, 2, -1, -1, -1, -1, -3];
fn matrix(a: [i128; 8], s: i128) -> Hermitian {
    let mut x = [[[0; 2]; 3]; 3];
    for (i, d) in [a[0], a[1] - a[0], -a[1]].into_iter().enumerate() {
        x[i][i][0] = s + d;
    }
    for (k, (i, j)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
        let [u, v] = [a[2 + 2 * k], a[3 + 2 * k]];
        x[i][j] = [u, v];
        x[j][i] = [u, -v];
    }
    x
}
fn form(a: &Hermitian, b: &Hermitian) -> i128 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(&[x, y], &[z, w])| x * z + y * w)
        .sum()
}
fn coordinates(v: &[i128], delta: &[i128]) -> ([i128; 8], i128) {
    let s = v[7];
    (OLD.map(|i| v[i] - s * delta[i]), s)
}
fn basis(n: usize, i: usize) -> Poly {
    (0..n).map(|j| i128::from(i == j)).collect()
}
#[test]
fn hermitian_shear_carries_the_affine_drift_but_not_its_metric_or_product() {
    let a = cartan(9);
    let c = coxeter_element(&a);
    let delta: Poly = (0..8).chain([9]).map(|i| NULL_ROOT[i]).collect();
    for j in 0..9 {
        let v = basis(9, j);
        let (b, s) = coordinates(&v, &delta);
        let end = (0..30).fold(v.clone(), |v, _| apply(&c, &v));
        let (next, t) = coordinates(&end, &delta);
        assert_eq!(next, b);
        assert_eq!(t, s + dot(&LEAK, &b));
        assert_eq!(matrix(next, t), matrix(b, s + dot(&LEAK, &b)));
        assert_eq!(dot(&v, &apply(&a, &v)), dot(&end, &apply(&a, &end)));
    }
    let zero = [0; 8];
    let id = matrix(zero, 1);
    assert_eq!(apply(&c, &delta), delta);
    assert_eq!(apply(&a, &delta), vec![0; 9]);
    assert_eq!(form(&id, &id), 3); // the assigned I is not a null direction
    let mut b = zero;
    b[0] = 1;
    let d = matrix(b, 0);
    let shifted = matrix(b, dot(&LEAK, &b));
    assert_eq!((form(&d, &d), form(&shifted, &shifted)), (2, 14));
    // 3D² = D0 + 2D1 + 2I. Squaring is the Jordan square even over O.
    let mut sq = b;
    sq[1] = 2;
    let dsq = matrix(sq, 2);
    for i in 0..3 {
        assert_eq!(dsq[i][i][0], 3 * d[i][i][0].pow(2));
    }
    let transported = matrix(sq, 2 + dot(&LEAK, &sq));
    assert_ne!(transported[0][0][0], 3 * shifted[0][0][0].pow(2));
    println!(
        "30 Coxeter laps: 9/9 basis images carry traceless coordinates unchanged; scalar displacement = {LEAK:?} · b. D0 norm 2 -> 14. First diagonal of S(3D0²) = {}, of 3S(D0)² = {}.",
        transported[0][0][0],
        3 * shifted[0][0][0].pow(2)
    );
}
#[test]
fn hermitian_shear_chart_is_not_the_eight_dimensional_integral_metric() {
    let hs: [_; 8] =
        std::array::from_fn(|j| matrix(std::array::from_fn(|i| i128::from(i == j)), 0));
    let gram: Vec<Poly> = hs
        .iter()
        .map(|x| hs.iter().map(|y| form(x, y)).collect())
        .collect();
    assert_eq!(det(gram), 192);
    assert_eq!(det(cartan(8)), 1);
    let c = coxeter_element(&cartan(8));
    let one_minus: Vec<Poly> = c
        .iter()
        .enumerate()
        .map(|(i, r)| {
            r.iter()
                .enumerate()
                .map(|(j, &x)| i128::from(i == j) - x)
                .collect()
        })
        .collect();
    assert_eq!(det(one_minus), 1); // no fixed vector; not unitary conjugation on traceless H3(C)
    assert_eq!(det(cartan(10)), -1);
}

// Conjugation by diag(1, ω, ω²) on the three upper entries.
const UPPER_PHASE: [[i128; 2]; 3] = [[-1, -1], [0, 1], [-1, -1]];

#[test]
fn hermitian_third_turn_preserves_only_three_rotating_planes() {
    let g = cartan(8);
    let c = coxeter_element(&g);
    assert_eq!(characteristic(&c), [1, 1, 0, -1, -1, -1, 0, 1, 1]); // Φ₃₀

    let eye: Vec<_> = (0..8).map(|i| basis(8, i)).collect();
    let j = (0..10).fold(eye.clone(), |p, _| product(&c, &p));
    let j2 = product(&j, &j);
    for i in 0..8 {
        for k in 0..8 {
            assert_eq!(eye[i][k] + j[i][k] + j2[i][k], 0);
        }
    }

    // The fourth line supplies only the diagonal metric comparison at size three.
    let frame = ROOTS.map(|r| [r, apply(&j, &r).try_into().unwrap()]);
    let real_diagonals = [[1, -1, 0], [0, 1, -1]];
    let gram: Vec<Poly> = frame
        .iter()
        .flatten()
        .map(|x| {
            let gx = apply(&g, x);
            frame.iter().flatten().map(|y| dot(&gx, y)).collect()
        })
        .collect();
    for (slot, block) in frame.iter().enumerate() {
        // Use (1, multiplier) as each slot's Eisenstein basis.
        let phases = UPPER_PHASE.get(slot).map(|&p| [[1, 0], p]);
        let target_gram = |a: usize, b: usize| {
            let Some(phases) = phases else {
                return dot(&real_diagonals[a], &real_diagonals[b]);
            };
            let [x, y] = phases[a];
            let [z, w] = phases[b];
            2 * (x * z + y * w) - x * w - y * z // 2 Re(z₁ · conjugate(z₂))
        };
        for (a, v) in block.iter().enumerate() {
            let mut next = [0; 2];
            next[a] = 1;
            let [x, y] = next;
            assert_eq!(
                apply(&j, v),
                (0..8)
                    .map(|i| -y * block[0][i] + (x - y) * block[1][i])
                    .collect::<Poly>()
            );
            if let Some(phases) = phases {
                assert_eq!(
                    eisenstein_times(phases[1], phases[a]),
                    std::array::from_fn(|i| -y * phases[0][i] + (x - y) * phases[1][i])
                );
            }
            for (k, &entry) in gram[slot * 2 + a][..8].iter().enumerate() {
                assert_eq!(
                    entry,
                    if k / 2 == slot {
                        target_gram(a, k % 2)
                    } else {
                        0
                    }
                );
            }
        }
    }
    // Equal Gram forms on a rational frame, not equal integral lattices.
    assert_eq!(det(gram), 81);
    // The six-dimensional sector carries C¹⁰, not the native C (which mixes it).
    let complementary_read = apply(&g, &frame[3][0]);
    assert_eq!(det(g), 1);
    assert!(
        frame[..3]
            .iter()
            .flatten()
            .any(|r| dot(&complementary_read, &apply(&c, r)) != 0)
    );
}

// Coefficients on (1, ω) for the marked slots, using ω² = −1−ω.
fn eisenstein_times([a, b]: [i128; 2], [c, d]: [i128; 2]) -> [i128; 2] {
    [a * c - b * d, a * d + b * c - b * d]
}

#[test]
fn hermitian_third_turn_does_not_keep_products_in_the_rotating_sector() {
    let edge = matrix([0, 0, 1, 0, 0, 0, 0, 0], 0);
    let square_diagonal =
        edge.map(|row| row.iter().map(|[re, im]| re * re + im * im).sum::<i128>());
    assert_eq!(square_diagonal, [1, 1, 0]); // X₀₁(1)²; all off-diagonals vanish.
    assert_eq!(square_diagonal.map(|diagonal| 3 * diagonal - 2), [1, 1, -2]);

    // Compute the unrotated 02 entry of twice the Jordan product.
    let next_edge = matrix([0, 0, 0, 0, 0, 0, 1, 0], 0);
    let cross: i128 = (0..3)
        .map(|k| edge[0][k][0] * next_edge[k][2][0] + next_edge[0][k][0] * edge[k][2][0])
        .sum();
    assert_eq!(cross, 1);
    let [a, expected, b] = UPPER_PHASE;
    assert_eq!(eisenstein_times(a, b), expected.map(|x| cross * x));
    // Assigning ω to every upper entry breaks this cross product.
    assert_ne!(eisenstein_times([0, 1], [0, 1]), [0, 1]);
}
