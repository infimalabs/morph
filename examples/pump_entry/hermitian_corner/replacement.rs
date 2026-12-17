//! A replacement probe derived from the failed readings of the modified
//! triple. 24 rows pair to a Gram determinant equal to the index squared.
use super::{
    Oct, Probe, S, basis, check_shortest, conj, contains, pairing, pullback, times, walk_probes,
    wilson_basis,
};
use morph::experimental::{bridge::smith, integer_lift::saturate};

fn blocks(v: [i64; 24]) -> Probe {
    std::array::from_fn(|b| std::array::from_fn(|i| v[8 * b + i]))
}

fn gram_det(rows: &[[i64; 24]]) -> i128 {
    let mut gram: Vec<Vec<i128>> = rows
        .iter()
        .map(|x| rows.iter().map(|y| pairing(x, y)).collect())
        .collect();
    morph::determinant_in_place(&mut gram).unwrap()
}

/// Absolute determinant of 24 rows in a lattice basis; Λ is unimodular.
fn index(rows: &[[i64; 24]; 24]) -> i128 {
    let squared = gram_det(rows);
    let root = squared.isqrt();
    assert_eq!(root * root, squared);
    root
}

/// Odd parts of the Smith factors: doubled coordinates differ from a lattice
/// basis by a power of two.
fn odd_smith(rows: &[[i64; 24]]) -> Vec<i128> {
    let smith = smith(24, rows).unwrap();
    smith
        .factors()
        .iter()
        .map(|n| n >> n.trailing_zeros())
        .collect()
}

/// The modified triple `(p, q, u)`, with `u = (l s, l, l)` and `l = e_1 − e_0`.
fn triple() -> [Probe; 3] {
    let [p, q, _] = walk_probes();
    let l = [-2, 2, 0, 0, 0, 0, 0, 0];
    [p, q, [times(&l, &S), l, l]]
}

/// Row `3t + slot` reads the probe in that slot at instant `t`.
fn modified() -> [[i64; 24]; 24] {
    let probes = triple();
    std::array::from_fn(|r| pullback(probes[r % 3], r / 3))
}

/// The eight middle rows, where `q` is read.
fn middle(rows: &[[i64; 24]; 24]) -> [[i64; 24]; 8] {
    std::array::from_fn(|t| rows[3 * t + 1])
}

/// Whether a row is `(b, −b, 0)` with `b` in `B = L s̄`. On that eight-space
/// Wilson's tests reduce to exactly this.
fn across_b(row: [i64; 24]) -> bool {
    let b = basis().map(|x| times(&x, &conj(&S)));
    let [x, y, z] = blocks(row);
    (y, z) == (x.map(|n| -n), [0; 8]) && contains(&b, 2, &x)
}

/// `m_k = (2e_k, −2e_k, 0)`, doubled.
fn across(k: usize) -> Probe {
    let e: Oct = std::array::from_fn(|i| if i == k { 4 } else { 0 });
    [e, e.map(|x| -x), [0; 8]]
}

/// `z = (0, 0, 2(e_0 + e_1))`, doubled.
const Z: Probe = [[0; 8], [0; 8], [4, 4, 0, 0, 0, 0, 0, 0]];

/// Up to sign the prefix at instant `t` is the monomial with this address.
fn address(t: usize) -> usize {
    t ^ (t >> 1)
}

/// Index after reading `z` in the middle slots at two instants whose
/// addresses differ by `d`.
const PRICE: [i128; 8] = [0, 2, 1, 5, 17, 1, 2, 0];

/// The two ternary relations among the middle rows, in time order.
const RELATIONS: [[i64; 8]; 2] = [[-1, 1, 0, -1, 1, 1, 1, 0], [1, 1, 1, 0, 1, -1, 0, 1]];

/// Instants whose addresses differ by 7.
const MATES: [(usize, usize); 4] = [(0, 5), (1, 4), (2, 7), (3, 6)];

fn combine(coefficients: &[i64; 8], rows: &[[i64; 24]; 8]) -> [i64; 24] {
    std::array::from_fn(|i| coefficients.iter().zip(rows).map(|(c, r)| c * r[i]).sum())
}

fn centered(x: i64) -> i64 {
    (x + 1).rem_euclid(3) - 1
}

#[test]
fn three_shortest_probes_take_z_at_two_address_differences() {
    let rows = modified();
    for v in triple()
        .into_iter()
        .chain([Z, across(1), across(4), across(6)])
    {
        check_shortest(v);
    }
    assert_eq!(index(&rows), 9);
    let odd = odd_smith(&rows);
    assert_eq!(odd[..22], [1; 22]);
    assert_eq!(odd[22..], [3, 3]);

    let mut works = Vec::new();
    for i in 0..8 {
        for k in i + 1..8 {
            let d = address(i) ^ address(k);
            for (a, b) in (0..3).flat_map(|a| (0..3).map(move |b| (a, b))) {
                let mut changed = rows;
                changed[3 * i + a] = pullback(Z, i);
                changed[3 * k + b] = pullback(Z, k);
                let found = index(&changed);
                if (a, b) == (1, 1) {
                    assert_eq!(found, PRICE[d], "{i}, {k}");
                    if found == 1 {
                        works.push((i, k));
                    }
                } else {
                    // A kept middle row keeps a ternary relation alive.
                    assert_eq!(found % 3, 0, "{i}, {k}, {a}, {b}");
                }
            }
        }
    }
    let expected = [
        (0, 3),
        (0, 6),
        (1, 2),
        (1, 7),
        (2, 4),
        (3, 5),
        (4, 7),
        (5, 6),
    ];
    assert_eq!(works, expected);
}

#[test]
fn three_shortest_probes_lose_a_tetracode_of_middle_reads() {
    let q = middle(&modified());
    for s in 0..8 {
        for t in 0..8 {
            let expected = match (s.min(t), s.max(t)) {
                _ if s == t => 4,
                (0, 5) | (3, 6) => -2,
                (1, 4) | (2, 7) => 2,
                _ => 0,
            };
            assert_eq!(pairing(&q[s], &q[t]), expected, "{s}, {t}");
        }
    }
    assert_eq!(gram_det(&q), 12_i128.pow(4));
    assert!(q.iter().all(|&row| across_b(row)));
    let b = basis().map(|x| times(&x, &conj(&S)));
    let saturated = b.map(|beta| {
        let row: [i64; 24] = std::array::from_fn(|i| match i / 8 {
            0 => beta[i],
            1 => -beta[i - 8],
            _ => 0,
        });
        row
    });
    assert_eq!(gram_det(&saturated), 2_i128.pow(8)); // index √(12⁴/2⁸) = 9
    assert_eq!(odd_smith(&q), [1, 1, 1, 1, 1, 1, 3, 3]);
    for relation in RELATIONS {
        let sum = combine(&relation, &q);
        assert!(sum.iter().all(|x| x % 3 == 0));
        assert!(across_b(sum.map(|x| x / 3)));
    }
    // Mates carry the same column up to sign, and one column per pair
    // visits the four points of the projective line over F_3.
    let column = |t: usize| RELATIONS.map(|r| r[t]);
    for (s, t) in MATES {
        let [x, y] = [column(s), column(t)];
        assert!(
            [1, -1]
                .iter()
                .any(|g| (0..2).all(|i| (x[i] - g * y[i]) % 3 == 0))
        );
    }
    for s in 0..4 {
        for t in s + 1..4 {
            let [[a, b], [c, d]] = [column(s), column(t)];
            assert_ne!((a * d - b * c) % 3, 0);
        }
    }
    // The second relation and minus the sum, on instants 0..4, are the
    // tetracode generators of ladder/lattice.md.
    let [first, second] = RELATIONS;
    let code: [[i64; 4]; 2] = [second, std::array::from_fn(|t| -first[t] - second[t])]
        .map(|r| std::array::from_fn(|t| centered(r[t])));
    assert_eq!(code, [[1, 1, 1, 0], [0, 1, -1, 1]]);
    for x in -1..=1 {
        for y in -1..=1 {
            let word: [i64; 4] = std::array::from_fn(|t| centered(x * code[0][t] + y * code[1][t]));
            let weight = word.iter().filter(|&&c| c != 0).count();
            assert_eq!(weight, if (x, y) == (0, 0) { 0 } else { 3 });
        }
    }
}

#[test]
fn three_shortest_probes_repair_every_non_mate_pair_by_ternary_reduction() {
    let rows = modified();
    let q = middle(&rows);
    let mut counts = [0; 8];
    for i in 0..8 {
        for k in i + 1..8 {
            let d = address(i) ^ address(k);
            let [[a, b], [c, e]] = RELATIONS.map(|r| [r[i], r[k]]);
            let det = (a * e - b * c).rem_euclid(3);
            assert_eq!(det != 0, d != 7, "{i}, {k}");
            if d == 7 {
                continue;
            }
            // Over F_3 a nonzero determinant is its own inverse.
            let inverse = [[e, -b], [-c, a]].map(|r| r.map(|x| x * det));
            let reduced: [[i64; 8]; 2] = inverse.map(|r| {
                std::array::from_fn(|t| centered(r[0] * RELATIONS[0][t] + r[1] * RELATIONS[1][t]))
            });
            assert_eq!(reduced.map(|r| [r[i], r[k]]), [[1, 0], [0, 1]]);
            let probe = across(match d {
                1 | 6 => 6,
                3 | 4 => 4,
                _ => 1,
            });
            let mut repaired = rows;
            for (row, t) in reduced.iter().zip([i, k]) {
                let sum = combine(row, &q);
                assert!(sum.iter().all(|x| x % 3 == 0));
                assert_eq!(sum.map(|x| x / 3), pullback(probe, t), "{i}, {k}");
                repaired[3 * t + 1] = pullback(probe, t);
            }
            assert_eq!(index(&repaired), 1);
            counts[d] += 1;
        }
    }
    assert_eq!(counts, [0, 4, 4, 4, 4, 4, 4, 0]);
    // Read causally, the prefix rule replaces Q_6 and then Q_7, each with divisor 3.
    let lattice = wilson_basis();
    let reads = rows.map(|row| lattice.each_ref().map(|w| pairing(&row, w)));
    assert_eq!(saturate(&reads).unwrap().replaced, [(19, 3), (22, 3)]);
}
