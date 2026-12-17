//! Decode ten fixed gains without choosing a nonzero entry in either dyad.
use super::fixed::{PRIME, rank, rows};
use super::{Row, from_fn, minor_terms, step};

// Each pivot variable is minus the rest of its row. Keep a free variable
// as its own coefficient vector, so the same lookup works for products.
fn reduce<const N: usize>(equations: &mut [[i128; N]]) -> [[i128; N]; N] {
    let mut expressions = from_fn(|i| from_fn(|j| i128::from(i == j)));
    let count = rank(equations);
    for row in &equations[..count] {
        let pivot = row.iter().position(|&x| x != 0).unwrap();
        expressions[pivot] = row.map(|x| -x);
        expressions[pivot][pivot] = 0;
    }
    expressions
}

// Columns: s³, s²t, st², t³, s², st, t², s, t, 1. Rows below multiply
// (s,t,1) by s,t,1 respectively, giving indices in that column order.
const PRODUCT: [[usize; 3]; 3] = [[4, 5, 7], [5, 6, 8], [7, 8, 9]];

fn coordinates(entries: &[[i128; 3]; 12]) -> [i128; 2] {
    let mut equations = [[0; 10]; 38];
    minor_terms(entries, |n, i, j, v| {
        equations[n][PRODUCT[i][j]] += v;
    });
    for n in 0..12 {
        for (j, k) in [0, 1, 2, 4, 5, 7].into_iter().enumerate() {
            equations[n + 12][k] = equations[n][4 + j];
            equations[n + 24][k + 1] = equations[n][4 + j];
        }
    }
    let mut table = reduce(&mut equations);
    assert!((0..7).all(|i| table[i][i] == 0)); // all cubics and quadratics pivot
    if table[7][7] + table[8][8] == 1 {
        // One linear relation. Substitute it into the quadratics as well.
        let pivot = if table[7][7] == 0 { 7 } else { 8 };
        for i in 0..2 {
            for j in 0..3 {
                equations[36 + i][PRODUCT[i][j]] = equations[7][7 + j];
            }
        }
        assert_eq!(equations[7][pivot], 1);
        table = reduce(&mut equations);
    }
    let dimension = (7..10).map(|i| table[i][i]).sum::<i128>();
    let inv = (1..PRIME).find(|k| k * dimension % PRIME == 1).unwrap();
    from_fn(|i| {
        let trace: i128 = (0..3).map(|j| table[PRODUCT[i][j]][7 + j]).sum();
        (trace * inv).rem_euclid(PRIME)
    })
}

fn read(row: Row, x: Row) -> i128 {
    row.into_iter().zip(x).map(|(r, v)| r * v).sum()
}

// Use the initial squared marker length as the common denominator. For these
// examples the integer dyads fit in the centered residue interval. Verify the
// lift over Z, not just in the field: uniqueness then certifies it exactly.
pub(super) fn decode(ten: &[Row; 10], changes: [i128; 10]) -> Row {
    let mut augmented: [[i128; 13]; 10] = from_fn(|i| {
        let mut row = [0; 13];
        row[..12].copy_from_slice(&ten[i]);
        row[12] = -changes[i];
        row
    });
    let solved = reduce(&mut augmented);
    let mut free = (0..12).filter(|&i| solved[i][i] == 1);
    let (s, t) = (free.next().unwrap(), free.next().unwrap());
    let entries = from_fn(|i| [solved[i][s], solved[i][t], solved[i][12]]);
    let [u, v] = coordinates(&entries);
    let pair =
        entries.map(|[a, b, c]| (a * u + b * v + c + PRIME / 2).rem_euclid(PRIME) - PRIME / 2);
    assert_eq!(ten.map(|r| read(r, pair)), changes);
    minor_terms(&pair.map(|x| [x]), |_, _, _, value| assert_eq!(value, 0));
    pair
}

#[test]
fn fixed_gains_decode_before_a_withheld_switch_even_on_singular_cells() {
    for (word, ticks) in [
        (b"TTTTTTTTTTGTT", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        (b"TTGTGGTTGTGGT", [0, 1, 2, 3, 4, 5, 7, 8, 9, 10]),
    ] {
        let tape = rows(word);
        let ten = ticks.map(|i| tape[i]);
        for mut z in [
            [1, 1, 2, -1, 1, 1, 1, 2],
            [1, 1, 2, -1, 0, 0, 0, 0],
            [1, 0, 0, 0, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 0, 0],
        ] {
            let squared = |x: [i64; 8]| x.map(|v| i128::from(v).pow(2)).iter().sum::<i128>();
            let start = squared(z);
            let changes = word.map(|letter| {
                z = step(letter == b'T', z);
                squared(z) - start
            });
            let pair = decode(&ten, ticks.map(|i| changes[i]));
            for i in ticks[9] + 1..word.len() {
                assert_eq!(read(tape[i], pair), changes[i]);
            }
        }
    }
}
