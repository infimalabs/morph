//! Run both sectors of the closed diagrams in `docs/math/plastic/reflections.md`.
use super::super::{Cartan, DUAL, FORWARD, Poly, mul};
use morph::experimental::{cartan, joining};

// A negative entry joins like signs, a positive one crosses the two sheets.
// With one copy the parallel bonds accumulate into a single weight.
fn bond(rows: &mut [Vec<i64>], d: usize, i: usize, j: usize, u: i64) {
    let width = u.unsigned_abs() as usize;
    assert!(d == 1 || width <= d);
    for side in 0..2 {
        let other = side ^ usize::from(u > 0);
        for k in 0..d {
            let x = (2 * i + side) * d + k;
            for shift in 0..width {
                let y = (2 * j + other) * d + (k + shift) % d;
                rows[x][y] -= 1;
                rows[y][x] -= 1;
            }
        }
    }
}

fn blank(rank: usize) -> Vec<Vec<i64>> {
    let mut rows = vec![vec![0; rank]; rank];
    for (i, row) in rows.iter_mut().enumerate() {
        row[i] = 2;
    }
    rows
}

fn lift<const N: usize>(a: [[i64; N]; N], b: [[i64; N]; N], d: usize) -> Cartan {
    let mut rows = blank(4 * N * d);
    put_lift(&mut rows, 0, a, b, d);
    connected(rows)
}

// Offset in signed pairs, before expanding simple copies.
fn put_lift<const N: usize>(
    rows: &mut [Vec<i64>],
    start: usize,
    a: [[i64; N]; N],
    b: [[i64; N]; N],
    d: usize,
) {
    for i in 0..N {
        for j in i..N {
            let (x, y) = (start + i, start + j);
            if i != j {
                bond(rows, d, x, y, a[i][j]);
                bond(rows, d, x + N, y + N, b[i][j]);
            }
            bond(rows, d, x, y + N, -a[i][j] - b[i][j]);
        }
    }
}

fn connected(rows: Vec<Vec<i64>>) -> Cartan {
    let rank = rows.len();
    let mut seen = vec![false; rank];
    let mut stack = vec![0];
    seen[0] = true;
    while let Some(i) = stack.pop() {
        for (j, &x) in rows[i].iter().enumerate() {
            if x != 0 && !seen[j] {
                stack.push(j);
                seen[j] = true;
            }
        }
    }
    assert!(seen.into_iter().all(|x| x));
    Cartan::new(rows).unwrap()
}

// Monic, constant first, leading one omitted. Keep degrees below N in p(1+y),
// then divide by 1+y to get the strict upper part of B's last column.
fn factors<const N: usize>(p: [i64; N]) -> ([[i64; N]; N], [[i64; N]; N]) {
    let mut v = [0; N];
    v[0] = 1;
    for c in p.into_iter().rev() {
        for j in (1..N).rev() {
            v[j] += v[j - 1];
        }
        v[0] += c;
    }
    let mut a = [[0; N]; N];
    let mut b = [[0; N]; N];
    for i in 0..N {
        a[i][i] = 1;
        b[i][i] = 1;
        if i + 1 < N {
            a[i][i + 1] = 1;
            b[i][N - 1] = v[i];
            v[i + 1] -= v[i];
        }
    }
    assert_eq!(v[N - 1], 0);
    (a, b)
}

fn synthesize<const N: usize>(p: [i64; N], d: usize) -> Cartan {
    let (a, b) = factors(p);
    lift(a, b, d)
}

fn dial(q: i64, d: usize) -> Cartan {
    synthesize([-1, -q, 0], d)
}

// Apply the actual lap to a basis, checking every copy before projecting.
fn sector(c: &Cartan, d: usize, sign: i64) -> Poly {
    let n = c.rank() / (2 * d);
    let mut columns = vec![vec![0; n]; n];
    let mut w = vec![0; c.rank()];
    for (i, column) in columns.iter_mut().enumerate() {
        w.fill(0);
        let pair = &mut w[2 * d * i..2 * d * (i + 1)];
        pair[..d].fill(1);
        pair[d..].fill(sign);
        c.lap(&mut w).unwrap();
        for (x, pair) in column.iter_mut().zip(w.chunks_exact(2 * d)) {
            *x = pair[0];
            assert!(pair[..d].iter().all(|&v| v == *x));
            assert!(pair[d..].iter().all(|&v| v == sign * *x));
        }
    }
    cartan::characteristic(&columns)
        .unwrap()
        .into_iter()
        .map(i128::from)
        .collect()
}

fn check_sectors(c: Cartan, d: usize, expected: &[i128]) {
    let difference = sector(&c, d, -1);
    assert_eq!(difference, expected);
    let equal = sector(&c, d, 1);
    assert!(equal.iter().rev().fold(0, |y, a| 10 * y + a) < 0);
    if d == 1 {
        let law = c.coxeter_law().unwrap();
        assert!(law.into_iter().map(i128::from).eq(mul(&difference, &equal)));
    }
}

#[test]
fn both_signs_occur_below_a_faster_mode() {
    let positive = mul(&FORWARD, &DUAL);
    for d in [1, 4] {
        check_sectors(dial(1, d), d, &positive);
    }
    let a = [[1, -1, -1, -1], [0, 1, 0, 0], [0, 0, 1, -1], [0, 0, 0, 1]];
    let b = [[1, -1, 0, -1], [0, 1, -1, 0], [0, 0, 1, -1], [0, 0, 0, 1]];
    let negative = mul(&[1, 2, 1], &mul(&[1, -1, 0, 1], &[1, 0, -1, 1]));
    // (x+1)(x³−x+1) also works by synthesis, with larger bonds.
    assert_eq!(sector(&synthesize([1, 0, -1, 1], 1), 1, -1), negative);
    for d in [1, 2] {
        check_sectors(lift(a, b, d), d, &negative);
    }
}

const AXES: [[i64; 3]; 3] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const CHARGES: [i64; 6] = [1, 2, 0, -1, -2, 1];

fn edge([a, b, c]: [i64; 3]) -> [i64; 6] {
    [a + b + c, b - a, a, a + b + c, b - a, a]
}

fn signed(v: &[i64], d: usize) -> Vec<i64> {
    v.iter()
        .flat_map(|&x| [x, -x])
        .flat_map(|x| std::iter::repeat_n(x, d))
        .collect()
}

#[test]
fn the_dial_changes_charge_without_reencoding() {
    for d in [1, 4] {
        let mut triples = AXES;
        let mut states = triples.map(|s| signed(&edge(s), d));
        for q in CHARGES {
            let diagram = dial(q, d);
            for (s, w) in triples.iter_mut().zip(&mut states) {
                let [a, b, c] = *s;
                *s = if q == 1 {
                    joining::short_next(*s).unwrap()
                } else {
                    [b, c, a + q * b]
                };
                diagram.lap(w).unwrap();
                assert_eq!(*w, signed(&edge(*s), d));
            }
        }
    }
}

#[test]
fn a_shear_and_a_swap_share_the_same_signed_columns() {
    let shear = [[1, 1], [0, 1]];
    let back = [[1, -1], [0, 1]];
    let swap = [[0, 1], [1, 0]];
    for (d, connector) in [(1, false), (1, true), (2, true)] {
        let end = 12 * d;
        let rank = if connector { end + d } else { end };
        let encode = |[a, b]: [i64; 2]| {
            let mut w = signed(&[a, b, a, b, a, b], d);
            w.resize(rank, 0);
            w
        };
        let mut basis = [[1, 0], [0, 1]];
        let mut states = basis.map(encode);
        for (m, n) in [(shear, back), (swap, swap), (shear, back)] {
            let mut rows = blank(rank);
            for i in 0..2 {
                for j in 0..2 {
                    let e = i64::from(i == j);
                    bond(&mut rows, d, i, j + 2, m[j][i] - 2 * e);
                    bond(&mut rows, d, i, j + 4, e - n[i][j] - m[j][i]);
                    bond(&mut rows, d, i + 2, j + 4, n[i][j] - 2 * e);
                }
            }
            let diagram = if connector {
                let (core, arms) = rows.split_at_mut(end);
                for (i, core_row) in core.iter_mut().enumerate() {
                    for (j, arm_row) in arms.iter_mut().enumerate() {
                        core_row[end + j] = -1;
                        arm_row[i] = -1;
                    }
                }
                connected(rows)
            } else {
                Cartan::new(rows).unwrap()
            };
            if d > 1 {
                assert!(diagram.rows().iter().flatten().all(|&a| a >= -1));
            }
            for (v, state) in basis.iter_mut().zip(&mut states) {
                let [a, b] = *v;
                *v = m.map(|[x, y]| x * a + y * b);
                diagram.lap(state).unwrap();
                assert_eq!(*state, encode(*v));
            }
        }
    }
}

// q² times the normalized graph column. First form q w, then (q Z)(q w).
fn face(q: i64, [a, b, c]: [i64; 3]) -> [i64; 6] {
    let [x, y, z] = [-a - b - c, -q * c, q * (c - b)];
    let r = (3 - q - q * q) * x + (4 * q + 3) * y + z;
    let s = 4 * q * x - 13 * y + q * z;
    let t = x + (q + 1) * y - (q + 4) * z;
    [r, s, t, r + q * x, s + q * y, t + q * z]
}

fn quotient(state: &[i64], d: usize) -> [i64; 3] {
    face_reading(std::array::from_fn(|i| {
        state[2 * d * (i + 3)] - state[2 * d * i]
    }))
}

fn face_reading([x, y, z]: [i64; 3]) -> [i64; 3] {
    [-x, -x - 2 * y - z, -x - y]
}

#[test]
fn switching_carries_the_face_quotient_but_not_the_plastic_complement() {
    for d in [1, 4] {
        let mut states = AXES.map(|f| signed(&face(1, f), d));
        let mut readings = states.each_ref().map(|z| quotient(z, d));
        for (tick, q) in CHARGES.into_iter().enumerate() {
            let diagram = dial(q, d);
            for (state, reading) in states.iter_mut().zip(&mut readings) {
                let [a, b, c] = *reading;
                *reading = [b - q * a, c, a];
                diagram.lap(state).unwrap();
                assert_eq!(quotient(state, d), *reading);
            }
            if tick == 0 {
                assert_eq!(states[1], signed(&face(1, AXES[0]), d));
            } else if tick == 1 {
                let reused = face(1, [-2, 0, 1]);
                assert_eq!((states[1][0], reused[0]), (-15, -5));
            }
        }
    }
}

fn paired_dial(q: i64, d: usize, complete: bool) -> Cartan {
    let (a, b) = factors([-1, -q, 0]);
    let mut rows = blank(24 * d);
    put_lift(&mut rows, 0, a, b, d);
    put_lift(&mut rows, 6, b, a, d);
    // Like and unlike links together read only the sum of each signed pair.
    bond(&mut rows, d, 0, 6, -1);
    if complete {
        bond(&mut rows, d, 0, 6, 1);
    }
    connected(rows)
}

fn paired_state(v: [i64; 3], [a, b, c]: [i64; 3], d: usize) -> Vec<i64> {
    let [x, y, z] = [-a, a - c, 2 * c - a - b];
    let [r, s, t, ..] = edge(v);
    signed(&[r, s, t, r, s, t, x, y, z, x, y, z], d)
}

#[test]
fn swapped_blocks_carry_independent_edges_and_faces_through_zero() {
    for d in [1, 4] {
        let diagrams = CHARGES.map(|q| paired_dial(q, d, true));
        let mut broken = paired_state(AXES[0], AXES[1], d);
        paired_dial(1, d, false).lap(&mut broken).unwrap();
        assert_ne!(broken, paired_state(AXES[2], AXES[0], d));

        // Include the zero edge so these starts span all six coordinates.
        for (i, start) in AXES.into_iter().chain([[0; 3]]).enumerate() {
            for (j, mut f) in AXES.into_iter().enumerate() {
                let mut v = start;
                let mut state = paired_state(v, f, d);
                for (q, diagram) in CHARGES.into_iter().zip(&diagrams) {
                    diagram.lap(&mut state).unwrap();
                    v = [v[1], v[2], v[0] + q * v[1]];
                    f = [f[1] - q * f[0], f[2], f[0]];
                    assert_eq!(state, paired_state(v, f, d));
                    let [r, s, t] = std::array::from_fn(|k| state[2 * k * d]);
                    let edge = [t, s + t, r - s - 2 * t];
                    let face = face_reading(std::array::from_fn(|k| state[2 * (6 + k) * d]));
                    assert_eq!((edge, face), (v, f));
                    assert_eq!(
                        edge.iter().zip(face).map(|(a, b)| a * b).sum::<i64>(),
                        i64::from(i == j)
                    );
                }
            }
        }
    }
}

#[test]
fn plastic_edges_pair_integrally_with_their_moving_faces() {
    for q in [-2, -1, 1, 2] {
        let [u, v, w] = AXES.map(|f| face(q, f));
        let frame: Vec<_> = AXES
            .map(edge)
            .into_iter()
            .chain([u, v, w])
            .map(Vec::from)
            .collect();
        assert_eq!(cartan::determinant(&frame), Some(-q.pow(5)));
        for d in [1, 4] {
            let c = dial(q, d);
            let lifted: Vec<_> = frame.iter().map(|x| signed(x, d)).collect();
            for (i, x) in lifted.iter().enumerate() {
                for (j, y) in lifted.iter().enumerate() {
                    let pairing: i64 = c
                        .rows()
                        .iter()
                        .zip(x)
                        .map(|(row, a)| a * row.iter().zip(y).map(|(b, c)| b * c).sum::<i64>())
                        .sum();
                    let scale = 2 * d as i64 * q * q;
                    assert_eq!(pairing, if i.abs_diff(j) == 3 { scale } else { 0 });
                }
            }
            let next = [std::array::from_fn(|i| w[i] - q * u[i]), u, v];
            for (mut face, target) in lifted.into_iter().skip(3).zip(next) {
                c.lap(&mut face).unwrap();
                assert_eq!(face, signed(&target, d));
            }
        }
    }
}
