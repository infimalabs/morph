//! Exhaust two records by isolating sixteen distinct complex dyad pairs each.
use super::{Even, Relation, dot as length_pair, from_fn, step, zorn, zorn_norm};

// Starting guesses in thousandths: real parts of (u,f), then imaginary parts.
// Only one of each nonreal conjugate pair is needed. No digits are trusted.
const PLASTIC: [[i32; 12]; 12] = [
    [0, 0, 0, 0, 0, 0, 19150, -1575, -11487, 4321, -3724, -14286],
    [0, 0, 0, 3014, 1140, 2117, 3866, -679, -3182, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 932, 7124, -11145, 5239, 9399, -2438],
    [0, 0, 0, 4412, 905, 155, 857, 1427, -5720, 0, 0, 0],
    [155, 2410, -1047, 158, -1320, -418, 0, 0, 0, 0, 0, 0],
    [1000, 2000, -1000, 1000, 1000, 1000, 0, 0, 0, 0, 0, 0],
    [2676, -6427, 9165, 19, -2415, 5115, 0, 0, 0, 0, 0, 0],
    [6784, 4895, -8357, 7448, 9322, -1461, 0, 0, 0, 0, 0, 0],
    [
        41875, -4284, -9773, 25659, 61522, 16352, 61300, -24388, 288, -6834, -36411, -9557,
    ],
    [
        2947, -4042, 780, 2739, 7689, 7814, 6566, -7442, 5673, -2262, -2627, -4700,
    ],
    [
        3761, -3245, -940, 141, -4598, -4034, 3885, -2876, 2564, 3046, 2422, 1601,
    ],
    [647, 2164, -906, 483, 806, 407, 87, 61, -149, 583, 356, -692],
];
const MIXED: [[i32; 12]; 14] = [
    [0, 0, 0, 5668, 13929, 14177, 12159, -16038, 6331, 0, 0, 0],
    [0, 0, 0, 23850, 8137, -3786, 7023, 7910, -21819, 0, 0, 0],
    [0, 0, 0, 366, 7257, 592, 6070, -11036, -1775, 0, 0, 0],
    [0, 0, 0, 3834, 3873, -367, 4968, -3331, -427, 0, 0, 0],
    [0, 0, 0, 6381, 2087, 2302, 2487, 1156, -7679, 0, 0, 0],
    [831, 2111, -962, 1509, 1075, -58, 0, 0, 0, 0, 0, 0],
    [1000, 2000, -1000, 1000, 1000, 1000, 0, 0, 0, 0, 0, 0],
    [1312, -4536, 1313, 0, 0, 0, 0, 0, 0, 313, -2523, -2685],
    [1342, 1789, -1342, 447, 1342, 447, 0, 0, 0, 0, 0, 0],
    [1742, 1447, -1305, 50, 1419, 1023, 0, 0, 0, 0, 0, 0],
    [3544, -3131, 4244, 0, 0, 0, 0, 0, 0, 2465, 5165, 2380],
    [4657, -5235, 4837, 0, 0, 0, 0, 0, 0, 2904, 6335, 5248],
    [
        1381, -660, 1216, 2160, 709, 1815, 2947, -1916, -2018, 281, -1351, -1294,
    ],
    [
        2614, -341, 472, 2822, 491, -1138, 1630, -752, -1070, -756, -1428, -132,
    ],
];

const S: i128 = 1_000_000_000_000;
const R: i128 = 10_000;
type Vector = [i128; 12];
type Matrix = [Vector; 12];

// For each reading, split F = (u,f)^t A (u,f) + c into real and imaginary
// parts. The Jacobian rows are linear; store their coefficient matrices.
fn system(rows: &[Relation]) -> ([Matrix; 12], Vector) {
    let mut h = [[[0; 12]; 12]; 12];
    let mut c = [0; 12];
    for (k, row) in rows[2..].iter().enumerate() {
        c[k] = row[64];
        for i in 0..6 {
            for j in 0..6 {
                let a = row[8 * (i + 1) + j + 1] + row[8 * (j + 1) + i + 1];
                h[k][i][j] = a;
                h[k][i + 6][j + 6] = -a;
                h[k + 6][i][j + 6] = a;
                h[k + 6][i + 6][j] = a;
            }
        }
    }
    (h, c)
}

// Floating point only proposes a centre and a preconditioner.
fn propose(h: &[Matrix; 12], c: Vector, seed: [i32; 12]) -> (Vector, Matrix) {
    let mut x = seed.map(|v| f64::from(v) / 1000.);
    let mut b = [[0.; 12]; 12];
    for _ in 0..5 {
        let mut j: [[f64; 12]; 12] =
            from_fn(|i| h[i].map(|row| (0..12).map(|k| row[k] as f64 * x[k]).sum()));
        let f: [f64; 12] =
            from_fn(|i| c[i] as f64 + (0..12).map(|k| j[i][k] * x[k]).sum::<f64>() / 2.);
        b = from_fn(|i| from_fn(|k| f64::from(i == k)));
        for i in 0..12 {
            let p = (i..12)
                .max_by(|&a, &b| j[a][i].abs().total_cmp(&j[b][i].abs()))
                .unwrap();
            j.swap(p, i);
            b.swap(p, i);
            let pivot = j[i][i];
            for k in 0..12 {
                j[i][k] /= pivot;
                b[i][k] /= pivot;
            }
            for r in 0..12 {
                if r != i {
                    let a = j[r][i];
                    for k in 0..12 {
                        j[r][k] -= a * j[i][k];
                        b[r][k] -= a * b[i][k];
                    }
                }
            }
        }
        for i in 0..12 {
            x[i] -= (0..12).map(|k| b[i][k] * f[k]).sum::<f64>();
        }
    }
    let grid = |a: f64| (a * S as f64).round() as i128;
    (x.map(grid), b.map(|row| row.map(grid)))
}

fn dot(a: &Vector, b: &Vector) -> i128 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// On the closed cube x/S ± R/S, bound each row sum of I - (B/S)J
// throughout, including the change of the Jacobian away from the centre.
fn isolate(h: &[Matrix; 12], c: Vector, seed: [i32; 12]) -> Vector {
    let (x, b) = propose(h, c, seed);
    let j: Matrix = from_fn(|i| h[i].map(|row| dot(&row, &x)));
    let twice_f = from_fn(|i| dot(&j[i], &x) + 2 * c[i] * S * S);
    for (k, row) in b.iter().enumerate() {
        let mut bound = 0;
        for i in 0..12 {
            let bj = (0..12).map(|l| row[l] * j[l][i]).sum::<i128>();
            bound += (i128::from(k == i) * S * S - bj).abs();
            bound += R * row[i].abs() * h[i].iter().flatten().map(|a| a.abs()).sum::<i128>();
        }
        // Each cumulative gain may move by 1/S. The marker has squared
        // length 14, so only the six real constants vary, by at most 14/S.
        let noise = 2 * 14 * S * row[..6].iter().map(|a| a.abs()).sum::<i128>();
        assert!(dot(row, &twice_f).abs() + noise + 2 * R * bound < 2 * R * S * S);
    }
    x
}

// Integer endpoints. Linear forms use scale S, squares use S².
#[derive(Clone, Copy)]
struct Span(i128, i128);

impl Span {
    fn around(x: i128) -> Self {
        Self(x - R, x + R)
    }
    fn add(self, Self(a, b): Self) -> Self {
        Self(self.0 + a, self.1 + b)
    }
    fn times(self, n: i128) -> Self {
        let (a, b) = (self.0 * n, self.1 * n);
        Self(a.min(b), a.max(b))
    }
    fn square(self) -> Self {
        let (a, b) = (self.0 * self.0, self.1 * self.1);
        Self(
            if self.0 <= 0 && self.1 >= 0 {
                0
            } else {
                a.min(b)
            },
            a.max(b),
        )
    }
}

fn markers(seeds: &[[i32; 12]], rows: &[Relation], expected_real: usize) -> Vec<[Span; 8]> {
    let (h, c) = system(rows);
    let mut first = Vec::new();
    let mut real = 0;
    let mut list = Vec::new();
    for &seed in seeds {
        let x = isolate(&h, c, seed);
        // Distinct real parts of u₁² across boxes. A nonreal value also
        // gives a different dyad at the conjugate root.
        let re = Span::around(x[0])
            .square()
            .add(Span::around(x[6]).square().times(-1));
        assert!(first.iter().all(|v: &Span| re.1 < v.0 || v.1 < re.0));
        first.push(re);
        if x[0].abs() > R && x[6].abs() > R {
            continue;
        }
        // Each triple's box is invariant under conjugation up to its own
        // sign. Uniqueness forces a real or purely imaginary factor.
        for i in [0, 3] {
            assert!(x[i..i + 3] == [0; 3] || x[i + 6..i + 9] == [0; 3]);
            assert!(x[i].abs().max(x[i + 6].abs()) > R);
        }
        real += 1;
        if x[0] == 0 || x[3] == 0 {
            continue; // negative diagonal
        }
        assert!(x[0] > R);
        let mut z = [Span(0, 0); 8];
        for i in 1..4 {
            z[i] = Span::around(x[i - 1]);
        }
        for sign in [1, -1] {
            for i in 4..7 {
                z[i] = Span::around(x[i - 1]).times(sign);
            }
            // Four times s² and t² are 14 - |u ∓ f|².
            let squares = [-1, 1].map(|e| {
                (1..4).fold(Span(14 * S * S, 14 * S * S), |a, i| {
                    a.add(z[i].add(z[i + 3].times(e)).square().times(-1))
                })
            });
            if squares.iter().any(|a| a.1 < 0) {
                continue;
            }
            let [s, t] = squares.map(|a| {
                assert!(a.0 > 0);
                Span(a.0.isqrt() / 2, a.1.isqrt() / 2 + 1)
            });
            for a in [1, -1] {
                for b in [1, -1] {
                    z[0] = s.times(a);
                    z[7] = t.times(b);
                    list.push(z);
                }
            }
        }
    }
    assert_eq!(real, expected_real);
    assert_eq!(2 * seeds.len() - real, 16);
    list
}

fn scores(list: &[[Span; 8]], axes: &[Even; 8], last: i128, p: Even, out: &mut Vec<Span>) {
    out.clear();
    for images in [axes.map(|x| zorn(&p, &x)), axes.map(|x| zorn(&x, &p))] {
        for z in list {
            let mut image = [Span(0, 0); 8];
            for (axis, &factor) in images.iter().zip(z) {
                for (v, &a) in image.iter_mut().zip(axis) {
                    *v = v.add(factor.times(a.into()));
                }
            }
            let Span(lo, hi) = image.into_iter().fold(Span(0, 0), |a, x| a.add(x.square()));
            // Local gain at scale S. Allow the sixth reading to move
            // even in the divisor; round both endpoints outwards.
            out.push(Span(lo / (last * S + 14), hi / (last * S - 14) + 1));
        }
    }
    out.sort_unstable_by_key(|v| v.0);
}

// TTGTGG alone supplies both the exact ties and the ceiling on the common gap.
fn price_uniform_probes(list: &[[Span; 8]], axes: &[Even; 8], last: i128, buf: &mut Vec<Span>) {
    let length = |z: Even| length_pair(&z, &z);
    let advance = |mut z: Even| {
        assert_eq!(zorn_norm(&z), 0);
        let scale = length(z) / 14;
        for (tick, n) in b"TTGTGG".iter().zip([21, 18, 20, 36, 34, 36]) {
            z = step(*tick == b'T', z);
            assert_eq!(length(z), n * scale);
        }
        z
    };
    let a = advance([2, 1, 2, -1, 1, 1, 1, 1]);
    let b = advance([1, 1, 2, -1, -1, -1, -1, -2]);
    let c = advance([4, 3, 4, -3, 1, 3, 1, 3]);
    let d = advance([4, 3, 4, -3, -1, -3, -1, -3]);
    let mut counts = [0, 0];
    // Modulo global sign, p = 1 mod 4 and ab = 1 mod 16.
    for (x, y) in [(1, 1), (5, -3), (-3, 5)] {
        for mut code in 0..5_i64.pow(6) {
            let mut p = [0; 8];
            p[0] = x;
            p[7] = y;
            for v in &mut p[1..7] {
                *v = 4 * (code % 5 - 2);
                code /= 5;
            }
            if length(p) > 82 || zorn_norm(&p) != 1 {
                continue;
            }
            if length(p) < 82 {
                counts[0] += 1;
                // Compare at common denominator 180, not by overlapping boxes.
                let score = 5 * length(zorn(&p, &a));
                assert!(
                    score == 5 * length(zorn(&b, &p))
                        || score == length(zorn(&p, &c))
                        || score == length(zorn(&p, &d)),
                    "{p:?}"
                );
            } else {
                counts[1] += 1;
                scores(list, axes, last, p, buf);
                assert!(buf.windows(2).any(|w| {
                    let width = w[0].1.max(w[1].1) - w[0].0;
                    1000 * width < 35 * S
                }));
            }
        }
    }
    assert_eq!(counts, [173, 288]);
}

pub(super) fn check(
    plastic: bool,
    rows: &[Relation],
    axes: &[Even; 8],
    last: i128,
    probes: [Even; 3],
) {
    let (list, gaps) = if plastic {
        (markers(&PLASTIC, rows, 8), [14, 117, 117])
    } else {
        (markers(&MIXED, rows, 12), [5, 3, 34])
    };
    assert_eq!(list.len(), if plastic { 8 } else { 24 });
    let mut buf = Vec::with_capacity(2 * list.len());
    if !plastic {
        price_uniform_probes(&list, axes, last, &mut buf);
    }
    for (p, gap) in probes.into_iter().zip(gaps) {
        assert_eq!(zorn_norm(&p), 1);
        scores(&list, axes, last, p, &mut buf);
        for pair in buf.windows(2) {
            assert!(1000 * (pair[1].0 - pair[0].1) > gap * S, "{p:?}");
        }
        // A seventh reading between branches can miss every candidate,
        // even with absolute reading error 0.001. Never force a nearest fit.
        let refused = (buf[0].1 + buf[1].0) / 2;
        assert!(
            buf.iter()
                .all(|&Span(lo, hi)| refused + S / 1000 < lo || refused - S / 1000 > hi)
        );
    }
}
