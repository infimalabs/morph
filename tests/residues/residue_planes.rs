use morph::experimental::{leech, rank32};
use std::collections::HashSet;

/// Row-reduce every translate, keeping the parity coordinate at position p.
fn basis(p: usize) -> Vec<u128> {
    let mut pivots = [0_u128; 72];
    for shift in 0..p {
        let mut row = 1_u128 << p;
        for k in 1..=p / 2 {
            row |= 1 << ((k * k + shift) % p);
        }
        while row != 0 {
            let slot = &mut pivots[row.trailing_zeros() as usize];
            if *slot == 0 {
                *slot = row;
                break;
            }
            row ^= *slot;
        }
    }
    pivots.into_iter().filter(|&r| r != 0).collect()
}

fn orthogonal(rows: &[u128], word: u128) -> bool {
    rows.iter()
        .all(|r| (r & word).count_ones().is_multiple_of(2))
}

#[test]
fn residue_planes_codes_are_doubly_even_and_self_dual() {
    for p in [7, 23, 31, 47, 71] {
        let rows = basis(p);
        assert_eq!(2 * rows.len(), p + 1);
        assert!(
            rows.iter()
                .all(|&r| r.count_ones().is_multiple_of(4) && orthogonal(&rows, r))
        );
        assert!(orthogonal(&rows, (1 << (p + 1)) - 1));
        if p == 31 {
            assert!(rows.iter().all(|&r| rank32::contains_word(r as u32)));
        }
        if p == 23 {
            // The other choice of cyclic Golay generator reverses the 23-cycle.
            let reversed: Vec<_> = rows
                .iter()
                .map(|&r| {
                    let mut w = r & (1 << 23);
                    for i in 0..23 {
                        w |= ((r >> i) & 1) << ((23 - i) % 23);
                    }
                    w
                })
                .collect();
            assert!(
                [&rows, &reversed].into_iter().any(|basis| {
                    leech::golay_words().all(|w| orthogonal(basis, u128::from(w)))
                })
            );
        }
    }
}

/// Read an arbitrary integer numerator against L or K ∪ (g+K), not the plane.
fn member(rows: &[u128], x: &[i32], glue: Option<i32>) -> bool {
    let mut bits = 0;
    let mut dot = 0;
    let coset = if glue.is_some() { x[0] & 1 } else { 0 };
    for (i, &v) in x.iter().enumerate() {
        let g = if i + 1 == x.len() {
            glue.unwrap_or(1)
        } else {
            1
        };
        let y = v - coset * g;
        if y % 2 != 0 {
            return false;
        }
        bits |= (((y / 2) & 1) as u128) << i;
        dot += g * y;
    }
    orthogonal(rows, bits) && (glue.is_none() || dot % 8 == 0)
}

#[test]
fn residue_planes_match_fixed_vectors_on_both_sides() {
    for (p, g, u, v, form) in [
        (47, 1, (1, 1), (0, 8), [3, 1, 4]),
        (71, -3, (0, -8), (1, -3), [4, 3, 5]),
    ] {
        let rows = basis(p);
        for (glue, (a1, b1), (a2, b2), [h, k, l]) in [
            (None, (0, 4), (2, 2), [1, 1, (p as i32 + 1) / 4]),
            (Some(g), u, v, form),
        ] {
            let det = a1 * b2 - a2 * b1;
            for a in -16..=16 {
                let mut x = vec![a; p + 1];
                for b in -80..=80 {
                    x[p] = b;
                    let (s, t) = (b2 * a - a2 * b, a1 * b - b1 * a);
                    let in_plane = s % det == 0 && t % det == 0;
                    assert_eq!(member(&rows, &x, glue), in_plane, "{p}, {glue:?}, {a}, {b}");
                    if in_plane {
                        let (s, t) = (s / det, t / det);
                        assert_eq!(
                            p as i32 * a * a + b * b,
                            16 * (h * s * s + k * s * t + l * t * t)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn residue_planes_rank_48_short_shells() {
    let rows = basis(47);
    // Equal syndromes on distinct four-sets would give a word of weight ≤8.
    // Conversely, any weight 4 or 8 is a symmetric difference of two four-sets.
    let cols: Vec<_> = (0..48)
        .map(|i| {
            rows.iter()
                .enumerate()
                .fold(0_u32, |s, (j, r)| s | ((((r >> i) & 1) as u32) << j))
        })
        .collect();
    let mut seen = HashSet::new();
    for a in 0..48 {
        for b in 0..a {
            for c in 0..b {
                for d in 0..c {
                    assert!(seen.insert(cols[a] ^ cols[b] ^ cols[c] ^ cols[d]));
                }
            }
        }
    }
    let mut counts = [[0; 2]; 2];
    let mut x = [0; 48];
    for (side, glue) in [None, Some(1)].into_iter().enumerate() {
        for i in 0..48 {
            for vi in [-4, 4] {
                x[i] = vi;
                counts[side][0] += i32::from(member(&rows, &x, glue));
                for j in 0..i {
                    for vj in [-4, 4] {
                        x[j] = vj;
                        counts[side][1] += i32::from(member(&rows, &x, glue));
                    }
                    x[j] = 0;
                }
            }
            x[i] = 0;
        }
    }
    assert_eq!(counts, [[96, 4512], [0, 4512]]);
}
