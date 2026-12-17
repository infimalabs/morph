//! Perpendicular contacts that read the whole state of affine `E_8` ends
//! joined on one shared wall.
//!
//! A contact reading pairs one wall with the lapped state before any
//! squaring. On root coordinates it is `row_a · Tᵗ`, which vanishes on the
//! radical, so it is a function on the lattice `E_8^k ⊕ U` that the walls
//! generate. Every wall except the tips of the later ends is a basis of that
//! lattice, so `8k + 2` readings restricted to those root coordinates have,
//! up to sign, the determinant of the readings on the lattice. The schedule
//! reads the state integrally exactly when that determinant is a unit.
use super::{Cartan, determinant};
use std::{vec, vec::Vec};

/// The highest root of the finite `E_8`: the affine marks without the tip.
const THETA: [i64; 8] = [6, 3, 4, 2, 5, 4, 3, 2];

/// The finite `E_8` edges in the constructor's labels; the tip is node 8.
const FINITE: [(usize, usize); 7] = [(0, 1), (0, 2), (2, 3), (0, 4), (4, 5), (5, 6), (6, 7)];

fn times(row: &[i64], m: &[Vec<i64>]) -> Vec<i64> {
    (0..m[0].len())
        .map(|j| row.iter().zip(m).map(|(&a, r)| a * r[j]).sum())
        .collect()
}

/// `row_a · Tᵗ` for each `(t, a)` of `schedule`, on root coordinates.
fn readings(ends: &Cartan, schedule: &[(usize, usize)]) -> Vec<Vec<i64>> {
    let lap = ends.coxeter_element().unwrap();
    schedule
        .iter()
        .map(|&(t, a)| (0..t).fold(ends.rows()[a].clone(), |row, _| times(&row, &lap)))
        .collect()
}

/// Root coordinates whose walls are a basis of the lattice: all but the
/// tips of ends after the first.
fn basis(c: usize) -> bool {
    c % 9 != 8 || c == 8
}

/// Whether `schedule` reads every state of `k` joined ends integrally.
fn reads_integrally(k: usize, schedule: &[(usize, usize)]) -> bool {
    let ends = Cartan::affine_e8_ends(k).unwrap();
    let square: Vec<Vec<i64>> = readings(&ends, schedule)
        .iter()
        .map(|row| {
            (0..row.len())
                .filter(|&c| basis(c))
                .map(|c| row[c])
                .collect()
        })
        .collect();
    square.len() == 8 * k + 2 && determinant(&square).unwrap().abs() == 1
}

/// Local labels `pair` on every end at `t < 4`, then the first end's at `t = 4`.
fn two_per_end(k: usize, pair: [usize; 2]) -> Vec<(usize, usize)> {
    let mut schedule: Vec<_> = (0..4)
        .flat_map(|t| (0..k).flat_map(move |h| pair.map(|a| (t, 9 * h + a))))
        .collect();
    schedule.extend(pair.map(|a| (4, a)));
    schedule
}

/// The walls of `k` ends as vectors of `E_8^k ⊕ U`, and that lattice's Gram.
/// Coordinates are each end's finite simple roots, then `f` and `w` with
/// `f² = w² = 0` and `(f, w) = −1`. Each tip is `w − θ`; the shared wall is
/// `f − w`.
fn lattice(k: usize) -> (Vec<Vec<i64>>, Vec<Vec<i64>>) {
    let n = 8 * k + 2;
    let (f, w) = (n - 2, n - 1);
    let mut gram = vec![vec![0; n]; n];
    let mut walls = vec![];
    for h in 0..k {
        for i in 0..8 {
            gram[8 * h + i][8 * h + i] = 2;
            let mut root = vec![0; n];
            root[8 * h + i] = 1;
            walls.push(root);
        }
        for (i, j) in FINITE {
            (gram[8 * h + i][8 * h + j], gram[8 * h + j][8 * h + i]) = (-1, -1);
        }
        let mut tip = vec![0; n];
        tip[w] = 1;
        for (i, m) in THETA.iter().enumerate() {
            tip[8 * h + i] = -m;
        }
        walls.push(tip);
    }
    (gram[f][w], gram[w][f]) = (-1, -1);
    let mut shared = vec![0; n];
    (shared[f], shared[w]) = (1, -1);
    walls.push(shared);
    (walls, gram)
}

fn pair(gram: &[Vec<i64>], a: &[i64], b: &[i64]) -> i64 {
    times(a, gram).iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The lap on lattice columns, the last wall reflected first.
fn lattice_lap(walls: &[Vec<i64>], gram: &[Vec<i64>]) -> Vec<Vec<i64>> {
    let n = gram.len();
    let images: Vec<Vec<i64>> = (0..n)
        .map(|c| {
            let mut x: Vec<i64> = (0..n).map(|i| i64::from(i == c)).collect();
            for a in walls.iter().rev() {
                let p = pair(gram, a, &x);
                x.iter_mut().zip(a).for_each(|(x, &a)| *x -= p * a);
            }
            x
        })
        .collect();
    (0..n)
        .map(|i| images.iter().map(|x| x[i]).collect())
        .collect()
}

/// The lap of `k` ends on states equal in every end, in coordinates
/// `(p, u, v)`: only `v' = u + kv + k·c·p` depends on `k`.
fn diagonal(k: i64) -> Vec<Vec<i64>> {
    let (walls, gram) = lattice(1);
    let mut lap = lattice_lap(&walls, &gram);
    (lap[9][7], lap[9][9]) = (k, k);
    lap
}

/// `det` of the rows `c · Aʲ` for `j < h` and each contact row `c`.
fn observability(contacts: &[Vec<i64>], a: &[Vec<i64>], h: usize) -> i64 {
    let mut rows = vec![];
    let mut current = contacts.to_vec();
    for _ in 0..h {
        rows.extend(current.iter().cloned());
        current = current.iter().map(|c| times(c, a)).collect();
    }
    determinant(&rows).unwrap()
}

/// The two determinants that decide a pair of local labels for `k` ends.
/// After subtracting the first end, every difference of two ends runs on
/// the positive quotient alone and four snapshots must fix it; with the
/// differences known, five snapshots of the first end must fix the diagonal.
fn reduced(labels: [usize; 2], k: i64) -> (i64, i64) {
    let (walls, gram) = lattice(1);
    let contacts = labels.map(|a| times(&walls[a], &gram));
    let lap = diagonal(k);
    let quotient: Vec<Vec<i64>> = lap[..8].iter().map(|r| r[..8].to_vec()).collect();
    let positive = contacts.clone().map(|c| c[..8].to_vec());
    (
        observability(&positive, &quotient, 4),
        observability(&contacts, &lap, 5),
    )
}

#[test]
fn the_lattice_model_is_the_native_lap_and_its_diagonal() {
    for k in 1..=3 {
        let (walls, gram) = lattice(k);
        let ends = Cartan::affine_e8_ends(k).unwrap();
        let wall_gram: Vec<Vec<i64>> = walls
            .iter()
            .map(|a| walls.iter().map(|b| pair(&gram, a, b)).collect())
            .collect();
        assert_eq!(wall_gram, ends.rows());
        let kept: Vec<Vec<i64>> = (0..walls.len())
            .filter(|&c| basis(c))
            .map(|c| walls[c].clone())
            .collect();
        assert_eq!(determinant(&kept).unwrap().abs(), 1);
        // Mapping root coordinates onto the lattice carries one lap to the other.
        let lap = lattice_lap(&walls, &gram);
        let native = ends.coxeter_element().unwrap();
        for (c, wall) in walls.iter().enumerate() {
            let pushed: Vec<i64> = (0..wall.len())
                .map(|i| walls.iter().zip(&native).map(|(a, r)| r[c] * a[i]).sum())
                .collect();
            assert_eq!(pushed, times(wall, &transpose(&lap)));
        }
        // A state equal in every end stays so and follows the diagonal lap.
        let short = diagonal(k as i64);
        for c in 0..10 {
            let mut state = vec![0; 8 * k + 2];
            for h in 0..k {
                state[8 * h..8 * h + 8].copy_from_slice(&short_column(c)[..8]);
            }
            state[8 * k..].copy_from_slice(&short_column(c)[8..]);
            let image = times(&state, &transpose(&lap));
            let expected: Vec<i64> = short.iter().map(|r| r[c]).collect();
            for h in 0..k {
                assert_eq!(image[8 * h..8 * h + 8], expected[..8]);
            }
            assert_eq!(image[8 * k..], expected[8..]);
        }
    }
}

fn short_column(c: usize) -> Vec<i64> {
    (0..10).map(|i| i64::from(i == c)).collect()
}

fn transpose(m: &[Vec<i64>]) -> Vec<Vec<i64>> {
    (0..m[0].len())
        .map(|j| m.iter().map(|r| r[j]).collect())
        .collect()
}

#[test]
fn two_contacts_on_every_end_read_the_whole_state() {
    for k in 1..=4 {
        assert!(reads_integrally(k, &two_per_end(k, [1, 5])), "{k} ends");
    }
    // The schedule's determinant is O₄^(k−1)·O₅(k). Rows of O₅ at power j
    // have degree at most j in k, so O₅ has degree at most 20 and 21 values
    // fix it for every k.
    for k in 0..=20 {
        assert_eq!(reduced([1, 5], k), (-1, -1), "{k} ends");
    }
}

#[test]
fn no_other_perpendicular_pair_works_for_every_count() {
    let star = Cartan::star([1, 2, 5]).unwrap();
    let mut working = vec![];
    for i in 0..9 {
        for j in i + 1..9 {
            let unit = |k| {
                let (o4, o5) = reduced([i, j], k);
                o4.abs() == 1 && o5.abs() == 1
            };
            if star.rows()[i][j] == 0 && (1..=20).all(unit) {
                working.push([i, j]);
            }
        }
    }
    assert_eq!(working, [[1, 5]]);
    // Example: (0, 6) reads differences exactly, but the diagonal only up to index k.
    for k in 0..=20 {
        assert_eq!(reduced([0, 6], k), (1, k), "{k} ends");
    }
}

#[test]
fn one_contact_per_end_reads_the_whole_state_in_nine_snapshots() {
    let (walls, gram) = lattice(2);
    let contacts = [0, 9 + 4].map(|i| times(&walls[i], &gram));
    let mut lap = lattice_lap(&walls, &gram);

    // Subtract the second end from its peers. Each difference runs on M alone.
    let four = contacts[1][8..16].to_vec();
    let quotient: Vec<_> = lap[8..16].iter().map(|r| r[8..16].to_vec()).collect();
    assert_eq!(observability(&[four], &quotient, 8), 1);

    // With differences zero, each extra end adds p₂[7] + v to v′.
    // Eight rank-one feedback steps give degree at most eight (lattice.md).
    for k in 2..=10 {
        (lap[17][15], lap[17][17]) = (k - 1, k);
        assert_eq!(observability(&contacts, &lap, 9), -1, "{k} ends");
    }

    // Check the unreduced schedule on the native walls, including no peers.
    for k in 2..=5 {
        let label = |h| if h == 0 { 0 } else { 9 * h + 4 };
        let mut schedule: Vec<_> = (0..8)
            .flat_map(|t| (0..k).map(move |h| (t, label(h))))
            .collect();
        schedule.extend([(8, 0), (8, 13)]);
        assert!(reads_integrally(k, &schedule), "{k} ends");
    }
}
