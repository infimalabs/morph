//! Certify a probe on a whole six-reading fibre, without guessing its real roots.
use super::super::dot;
use super::{Even, fixed::reduce, from_fn, step, zorn, zorn_norm};
use std::ops::Range;

#[path = "census.rs"]
mod census;

const P: i128 = 1_000_000_007;
// Indices of new monomials in the even and odd lists respectively, by degree.
const LAYER: [Range<usize>; 10] = [
    0..1,
    0..8,
    1..29,
    8..64,
    29..99,
    64..120,
    99..127,
    120..128,
    127..128,
    128..128,
];
type Coeff = [i128; 128];
// times[parity][monomial][variable] gives coefficients on the opposite list.
type Tables = [Vec<[Coeff; 8]>; 2];
// At most 8 * 70 new products plus 64 old terms (degree five).
type Relation = [i128; 624];

fn add(out: &mut [i128], scale: i128, v: &[i128]) {
    if scale != 0 {
        for (x, y) in out.iter_mut().zip(v) {
            *x += scale * y;
        }
    }
}

fn marker_axes() -> [Even; 8] {
    // The first and last variables are s,t, not the scalar slots s+t,s−t.
    let mut axes: [Even; 8] = from_fn(|j| from_fn(|i| i64::from(i == j)));
    axes[0][7] = 1;
    axes[7][0] = 1;
    axes[7][7] = -1;
    axes
}

// At degree two column 8*i+j stands for x_i x_j and column 64 for 1.
fn record(word: &[u8; 6], lengths: [i128; 6]) -> (Vec<Relation>, [Even; 8]) {
    let mut axes = marker_axes();
    let mut equations = vec![[0; 624]; 8];
    equations[0][0] = 1;
    equations[0][63] = -1;
    for i in 1..=3 {
        equations[0][8 * i + i + 3] = -1;
    }
    for (i, x) in axes.iter().enumerate() {
        equations[1][9 * i] = dot(x, x);
    }
    equations[1][64] = -14;
    let pairs = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)];
    for (k, row) in super::fixed::rows(word).iter().enumerate() {
        for (block, entries) in row.chunks_exact(6).enumerate() {
            let base = 1 + 3 * block;
            for ((i, j), &c) in pairs.into_iter().zip(entries) {
                equations[k + 2][8 * (base + i) + base + j] = c;
            }
        }
        equations[k + 2][64] = 14 - lengths[k];
        axes = axes.map(|v| step(word[k] == b'T', v));
    }
    (equations, axes)
}

// Reduce x_i (x_j m) - x_j (x_i m) for each m added two degrees ago.
// Products of the preceding layer are unknowns, older products already known.
fn commute(times: &Tables, d: usize, rows: &mut Vec<Relation>) {
    let prev = LAYER[d - 1].clone();
    let width = 8 * prev.len();
    for m in LAYER[d - 2].clone() {
        let inner = &times[d % 2][m];
        for i in 0..8 {
            for j in 0..i {
                let mut r = [0; 624];
                for (a, b, sign) in [(i, j, 1), (j, i, -1)] {
                    add(&mut r[a * prev.len()..], sign, &inner[b][prev.clone()]);
                    for (k, &c) in inner[b][..prev.start].iter().enumerate() {
                        let old = &times[1 - d % 2][k][a];
                        add(&mut r[width..], sign * c, &old[..LAYER[d].start]);
                    }
                }
                rows.push(r);
            }
        }
    }
}

fn products(mut rows: Vec<Relation>) -> Tables {
    let mut times = from_fn(|_| vec![[[0; 128]; 8]; 128]);
    for (i, unit) in times[0][0].iter_mut().enumerate() {
        unit[i] = 1;
    }
    for d in 2..=9 {
        commute(&times, d, &mut rows);
        let prev = LAYER[d - 1].clone();
        let new = LAYER[d].clone();
        let width = 8 * prev.len();
        let rank = reduce::<P, _>(&mut rows);
        assert_eq!(rank + new.len(), width, "degree {d}");
        let mut pivots = vec![None; width];
        for r in &rows[..rank] {
            pivots[r[..width].iter().position(|&x| x != 0).unwrap()] = Some(r);
        }
        let free: Vec<_> = (0..width).filter(|&j| pivots[j].is_none()).collect();
        for (j, value) in pivots.iter().enumerate() {
            let v = &mut times[1 - d % 2][prev.start + j % prev.len()][j / prev.len()];
            if let Some(r) = value {
                add(&mut v[..new.start], -1, &r[width..]);
                for (k, &f) in new.clone().zip(&free) {
                    v[k] = -r[f];
                }
            } else {
                v[new.start + free.binary_search(&j).unwrap()] = 1;
            }
        }
        rows.clear();
    }
    times
}

// Multiplication by ||p z||² or ||z p||² on the even list: two coordinate
// multiplications weighted by the Gram matrix of the probed, transported axes.
fn score(times: &Tables, images: &[Even; 8]) -> Vec<Coeff> {
    let mut matrix = vec![[0; 128]; 128];
    for (i, x) in images.iter().enumerate() {
        let gram = images.map(|y| dot(x, &y));
        for (k, odd) in times[1].iter().enumerate() {
            let mut v = [0; 128];
            for (w, c) in odd.iter().zip(gram) {
                add(&mut v, c, w);
            }
            for (out, even) in matrix.iter_mut().zip(&times[0]) {
                add(out, even[i][k], &v);
            }
        }
    }
    matrix
}

type Dyad = [[i128; 8]; 8];

// The columns in axes send the variables (s,u,f,t) to actual marker slots.
fn image(y: &Dyad, axes: &[Even; 8]) -> Dyad {
    let left: Dyad = from_fn(|i| {
        let mut row = [0; 8];
        for (x, v) in axes.iter().zip(y) {
            add(&mut row, x[i].into(), v);
        }
        row
    });
    left.map(|row| {
        from_fn(|j| {
            (0..8)
                .map(|i| row[i] * i128::from(axes[i][j]))
                .sum::<i128>()
                .rem_euclid(P)
        })
    })
}

fn trace(m: &Dyad) -> i128 {
    (0..8).map(|i| m[i][i]).sum::<i128>() % P
}

fn separates(times: &Tables, axes: &[Even; 8], p: Even, word: &[u8; 6], lengths: [i128; 6]) {
    assert_eq!(zorn_norm(&p), 1);
    // Invert on three right sides in the same elimination: a known marker
    // on each hand, then a proposed unit local gain.
    let z = [1, 1, 2, -1, 1, 1, 1, 2];
    let moved = word.iter().fold(z, |x, &l| step(l == b'T', x));
    let [left, right] = [zorn(&p, &moved), zorn(&moved, &p)].map(|x| dot(&x, &x));
    if word == b"TTTTTT" && p[0] == 1 {
        assert_eq!(moved, [1, 4, 3, 6, -1, 0, 1, 2]);
        assert_eq!([left, right], [122, 81]);
    }
    let scores = [left, right, lengths[5]];
    let mut powers = vec![[0; 259]; 256];
    for (start, images) in [
        (0, axes.map(|x| zorn(&p, &x))),
        (128, axes.map(|x| zorn(&x, &p))),
    ] {
        let matrix = score(times, &images);
        let mut v = [0; 128];
        v[0] = 1;
        for row in &mut powers {
            row[start..start + 128].copy_from_slice(&v);
            let mut next = [0; 128];
            for (c, w) in v.into_iter().zip(&matrix) {
                add(&mut next, c, w);
            }
            v = next.map(|x| x % P);
        }
    }
    let mut rhs = [1; 3];
    for row in &mut powers {
        row[256..].copy_from_slice(&rhs);
        rhs = from_fn(|i| rhs[i] * scores[i] % P);
    }
    assert_eq!(reduce::<P, _>(&mut powers), 256, "probe {p:?}");
    assert_eq!(powers[255][255], 1); // last pivot still in the score matrix

    let decode = |col: usize| {
        let hand = match (powers[0][col], powers[128][col]) {
            (1, 0) => 0,
            (0, 1) => 1,
            _ => return None,
        };
        let y: Dyad = from_fn(|i| {
            from_fn(|j| {
                times[1][i][j]
                    .iter()
                    .zip(&powers[128 * hand..])
                    .map(|(c, row)| c * row[col])
                    .sum::<i128>()
                    .rem_euclid(P)
            })
        });
        let mut basis = marker_axes();
        let initial = image(&y, &basis);
        let k = (0..8).find(|&i| initial[i][i] != 0)?;
        if trace(&initial) != 14
            || initial[0][7] != (1..4).map(|i| initial[i][i + 3]).sum::<i128>() % P
            || !(0..8).all(|i| {
                (0..8)
                    .all(|j| initial[i][j] * initial[k][k] % P == initial[i][k] * initial[j][k] % P)
            })
        {
            return None;
        }
        let mut current = initial;
        for (&letter, length) in word.iter().zip(lengths) {
            basis = basis.map(|x| step(letter == b'T', x));
            current = image(&y, &basis);
            if trace(&current) != length {
                return None;
            }
        }
        let probed = basis.map(|x| {
            if hand == 0 {
                zorn(&p, &x)
            } else {
                zorn(&x, &p)
            }
        });
        (trace(&image(&y, &probed)) == scores[col - 256]).then_some((hand, initial, current))
    };
    let dyad = |x: Even| x.map(|a| x.map(|b| i128::from(a * b).rem_euclid(P)));
    for hand in 0..2 {
        assert_eq!(decode(256 + hand), Some((hand, dyad(z), dyad(moved))));
    }
    assert_eq!(decode(258), None);
}

#[test]
fn moving_plane_probes_separate_every_survivor_on_both_hands() {
    for (word, lengths, small) in [
        (
            b"TTTTTT",
            [21, 18, 20, 27, 35, 68],
            [1, -1, 0, 0, 1, 0, 0, 0],
        ),
        (
            b"TTGTGG",
            [21, 18, 20, 36, 34, 36],
            [1, 1, 1, 0, -1, 0, -1, 0],
        ),
    ] {
        let (equations, axes) = record(word, lengths);
        let home = [0, 4, 3, 2, 4, -3, -4, 2];
        let uniform = [5, 4, 4, 0, 0, -4, 0, -3];
        census::check(
            word == b"TTTTTT",
            &equations,
            &axes,
            lengths[5],
            [small, home, uniform],
        );
        let times = products(equations);
        for p in [small, home, uniform] {
            separates(&times, &axes, p, word, lengths);
        }
    }
}
