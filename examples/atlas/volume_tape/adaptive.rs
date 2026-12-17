//! Bound the list before choosing the seventh measurement. Only the leading
//! forms of the minor equations matter, so the proof covers every right side.
use super::fixed::{PRIME, kernel, rank, rows};

// Number monomials by largest variable, recursively within each group.
fn quadratic(i: usize, j: usize) -> usize {
    let b = i.max(j);
    b * (b + 1) / 2 + i.min(j)
}

fn cubic(i: usize, j: usize, k: usize) -> usize {
    let mut indices = [i, j, k];
    indices.sort_unstable();
    let [a, b, c] = indices;
    c * (c + 1) * (c + 2) / 6 + quadratic(a, b)
}

#[test]
fn moving_plane_six_gains_leave_at_most_sixteen_dyad_pairs() {
    for word in [b"TTTTTT", b"TTGTGG"] {
        let basis = kernel::<6>(&rows(word));
        let mut minors = [[0; 21]; 12];
        let mut multiples = [[0; 56]; 72];
        super::minor_terms(&basis, |n, i, j, v| {
            minors[n][quadratic(i, j)] += v;
            for k in 0..6 {
                multiples[6 * n + k][cubic(i, j, k)] += v;
            }
        });
        assert_eq!(rank(&mut minors), 12, "{word:?} modulo {PRIME}");
        assert_eq!(rank(&mut multiples), 56, "{word:?} modulo {PRIME}");
    }
}
