const MAX_VERTICES: usize = 5;
const EDGES: [(usize, usize); 10] = [
    (0, 1),
    (1, 2),
    (2, 0),
    (0, 3),
    (1, 3),
    (2, 3),
    (0, 4),
    (1, 4),
    (2, 4),
    (3, 4),
];
type Gram = [[i64; MAX_VERTICES]; MAX_VERTICES];

fn bit(word: usize, i: usize) -> usize {
    (word >> i) & 1
}

fn gram(switches: usize, off: i64, scale: i64) -> Gram {
    let sign = |i| if bit(switches, i) == 0 { 1 } else { -1 };
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i == j {
                scale
            } else {
                off * sign(i) * sign(j)
            }
        })
    })
}

fn rival(n: usize, magnitude: i64, scale: i64, switches: usize) -> Gram {
    let off = if magnitude * (n as i64 - 1) < scale {
        -magnitude
    } else {
        magnitude
    };
    gram(switches, off, scale)
}

// Cofactor expansion on selected rows and columns of the scaled matrix.
// No eigensystem or equicorrelation formula is used to check feasibility.
fn determinant(g: &Gram, rows: usize, cols: usize) -> i64 {
    if rows == 0 {
        return 1;
    }
    let row = rows.trailing_zeros() as usize;
    let mut sum = 0;
    let mut sign = 1;
    let mut pending = cols;
    while pending != 0 {
        let col = pending.trailing_zeros() as usize;
        pending &= pending - 1;
        sum += sign * g[row][col] * determinant(g, rows & (rows - 1), cols ^ (1 << col));
        sign = -sign;
    }
    sum
}

fn psd_rank(g: &Gram, n: usize) -> Option<usize> {
    let mut rank = 0;
    for subset in 1_usize..(1 << n) {
        match determinant(g, subset, subset) {
            d if d < 0 => return None,
            0 => (),
            _ => rank = rank.max(subset.count_ones() as usize),
        }
    }
    Some(rank)
}

#[test]
fn exact_principal_minors_locate_the_negative_branch_boundary() {
    for n in 3..=MAX_VERTICES {
        let d = n as i64 - 1;
        let cases = [
            (0, d, n, Some(n)),
            (1, 2 * d, n, Some(n)),
            (1, d, n, Some(n - 1)),
            (2, d + 1, n, None),
            (1, 1, 1, None),
        ];
        for (magnitude, scale, positive_rank, negative_rank) in cases {
            for switches in 0..1 << n {
                let positive = gram(switches, magnitude, scale);
                assert_eq!(psd_rank(&positive, n), Some(positive_rank));
                assert_eq!(
                    psd_rank(&gram(switches, -magnitude, scale), n),
                    negative_rank
                );
                let selected = rival(n, magnitude, scale, switches);
                assert_eq!(psd_rank(&selected, n), Some(positive_rank));
                if magnitude != 0 {
                    assert_eq!(selected == positive, negative_rank != Some(n));
                }
            }
        }
    }
}

type Counts = [u8; 1 << EDGES.len()];

fn sign_word(g: &Gram, edges: &[(usize, usize)]) -> usize {
    edges.iter().enumerate().fold(0, |word, (k, &(i, j))| {
        word | (usize::from(g[i][j] < 0) << k)
    })
}

#[test]
fn every_bipartite_read_ties_but_every_odd_cycle_separates() {
    for n in 3..=MAX_VERTICES {
        let edges = &EDGES[..n * (n - 1) / 2];
        let scale = 2 * (n as i64 - 1);
        let rows: [(usize, usize); 1 << MAX_VERTICES] = std::array::from_fn(|s| {
            (
                sign_word(&gram(s, 1, scale), edges),
                sign_word(&rival(n, 1, scale, s), edges),
            )
        });
        for read in 0..1 << edges.len() {
            let bipartite = (0..1 << n).any(|s| {
                edges
                    .iter()
                    .enumerate()
                    .all(|(k, &(i, j))| bit(read, k) == 0 || bit(s, i) != bit(s, j))
            });
            let mut a: Counts = [0; 1 << EDGES.len()];
            let mut b = a;
            for &(left, right) in &rows[..1 << n] {
                a[left & read] += 1;
                b[right & read] += 1;
            }
            if bipartite {
                assert_eq!(a, b, "population {n}, edge mask {read:b}");
            } else {
                assert!(!a.iter().zip(b).any(|(&x, y)| x != 0 && y != 0));
            }
        }
    }
}

fn triangle_sign(overlaps: [i64; 3], error: i64) -> Option<i64> {
    overlaps.into_iter().try_fold(1, |parity, x| {
        (x.abs() > error).then_some(parity * x.signum())
    })
}

#[test]
fn a_closing_read_must_keep_the_preparation_and_resolve_its_sign() {
    const N: usize = 3;
    const SCALE: i64 = 4;
    let read = |g: &Gram| [g[0][1], g[1][2], g[2][0]];
    let a: [[i64; 3]; 1 << N] = std::array::from_fn(|s| read(&gram(s, 1, SCALE)));
    let b: [[i64; 3]; 1 << N] = std::array::from_fn(|s| read(&rival(N, 1, SCALE, s)));
    let opening_counts = |rows: &[[i64; 3]; 1 << N]| {
        let mut counts = [0; 4];
        for &[x, y, _] in rows {
            counts[usize::from(x < 0) + 2 * usize::from(y < 0)] += 1;
        }
        counts
    };
    assert_eq!(opening_counts(&a), [2; 4]);
    assert_eq!(opening_counts(&a), opening_counts(&b));
    for (rows, parity) in [(a, 1), (b, -1)] {
        let mut unaligned = [0; 2];
        for [x, y, z] in rows {
            assert_eq!(triangle_sign([x, y, z], 0), Some(parity));
            assert_eq!(triangle_sign([x, y, 0], 0), None);
            assert_eq!(triangle_sign([x, y, z], 1), None);
            for [_, _, fresh] in rows {
                let sign = triangle_sign([x, y, fresh], 0).unwrap();
                unaligned[usize::from(sign < 0)] += 1;
            }
        }
        assert_eq!(unaligned, [32, 32]);
    }
    // The rival also emits a positive product at large magnitudes.
    assert_eq!(triangle_sign(read(&rival(N, 3, SCALE, 0)), 0), Some(1));
}
