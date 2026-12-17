//! A joint φρ tick needs five binary sums, even with two spare slots.
//! Count additions and subtractions, allowing free signs, copies, arbitrary
//! fan-out and reuse. Require the same exact linear update M every tick,
//! not a time-varying code, modular arithmetic or a batched final read.
//!
//! Why a change of lattice cannot help: det(I − tM) must contain CLOCK,
//! the reciprocal minimal polynomial of φρ (six conjugates, FRAME.CLOCK).
//! This holds in any rational basis, even on a larger register with the
//! mixed clock as an invariant subspace or quotient. On e.g. a basis of
//! E₈ we can always act on six coefficients and copy two. This preserves
//! the lattice, not its metric: φρ > 1 rules out a positive-definite isometry.
//!
//! Feed each output back through a one-tick delay t. In the resulting
//! linear equations, eliminating the sums in computation order has unit
//! pivots and leaves I − tM. Instead factor the determinant into strongly
//! connected components. CLOCK is irreducible so one component contains
//! it, times an integer factor of degree ≤ 2 with constant 1 (there are
//! ≤ 8 delay rows, and no zero-delay cycles). Ignore all other components.
//!
//! Contract every vertex with just one incoming wire in this component:
//! substitute its signed, delayed source, another unit pivot. A cycle of
//! copies alone gives 1 ± t^k, impossible. What remains is a strongly
//! connected graph of g binary sums, with 2g edges labelled ±t^k.
//! Modulo t^n − 1 these labels are units. Rescale the vertices along a
//! rooted spanning tree to set its g−1 labels to 1 (diagonal similarity).
//! Try all signs and delays on the remaining g+1 edges. Even allowing
//! impossible wirings, periods through four can be fooled; eight excludes
//! every g ≤ 4. The upper bound is the actual SixRegister::mixed_step.

use super::{basis, step};

// det(I − tM) for multiplication by φρ.
const CLOCK: [i32; 7] = [1, 0, -3, -4, 1, 1, -1];

// An expanded determinant term: which free edges it uses and its sign
// before assigning the wire signs. The first edge of each non-root gate
// belongs to the spanning tree and has been normalized to +1.
type Term = (u32, i32);

fn determinant(rows: &[[usize; 2]], terms: &mut Vec<Term>) {
    terms.clear();
    'product: for mut choices in 0..3_usize.pow(rows.len() as u32) {
        let (mut columns, mut mask, mut sign) = (0_u32, 0, 1);
        for (i, &[a, b]) in rows.iter().enumerate() {
            let (column, edge) = match choices % 3 {
                0 => (i, None), // identity
                1 => (a, Some(if i == 0 { 1 } else { 0 })),
                _ => (b, Some(2 << i)),
            };
            choices /= 3;
            if columns & (1 << column) != 0 {
                continue 'product;
            }
            if let Some(bit) = edge {
                mask |= bit;
                sign = -sign;
            }
            if (columns >> (column + 1)).count_ones() % 2 == 1 {
                sign = -sign; // permutation inversion
            }
            columns |= 1 << column;
        }
        terms.push((mask, sign));
    }
}

// First choose signs (period 1), then lift each delay by one bit at a
// time. Reducing a match modulo t^(2n)−1 must give a match modulo t^n−1.
fn longest_match(
    terms: &[Term],
    gates: usize,
    goal: &[i32; 9],
    mut bits: [u32; 4],
    level: usize,
) -> usize {
    let mut best = 0;
    let period = 1 << level;
    let mut wanted = [0; 8];
    for (i, &v) in goal.iter().enumerate() {
        wanted[i % period] += v;
    }
    for choice in 0..(2 << gates) {
        bits[level] = choice;
        let mut got = [0; 8];
        for &(mask, sign) in terms {
            let [negative, a, b, c] = bits.map(|word| (mask & word).count_ones());
            let degree = (a + 2 * b + 4 * c) as usize;
            got[degree % period] += if negative % 2 == 0 { sign } else { -sign };
        }
        if got == wanted {
            if level == 3 {
                return period;
            }
            best = best
                .max(period)
                .max(longest_match(terms, gates, goal, bits, level + 1));
        }
    }
    best
}

#[test]
fn four_sums_cannot_advance_the_mixed_clock_even_with_two_spares() {
    // Verify the polynomial on the actual step. The first six powers are
    // independent by the six distinct conjugates in FRAME.CLOCK.
    let mut x = basis(0);
    let mut residual = [0; 6];
    for coefficient in CLOCK.into_iter().rev() {
        for (r, v) in residual.iter_mut().zip(x.0.into_iter().flatten()) {
            *r += i64::from(coefficient) * v;
        }
        x = step(x, true, true, true).unwrap();
    }
    assert_eq!(residual, [0; 6]);

    // Any extra factor is 1 + at + bt². Its a and −b are themselves
    // coefficients of the product. Each term contributes just one unit.
    let mut goals = Vec::new();
    for a in -17..=17 {
        for b in -17..=17 {
            let mut p = [0; 9];
            for (i, v) in CLOCK.into_iter().enumerate() {
                p[i] += v;
                p[i + 1] += a * v;
                p[i + 2] += b * v;
            }
            let weight = p.iter().map(|v| v.abs()).sum::<i32>();
            if weight <= 17 {
                goals.push((weight as usize, p));
            }
        }
    }
    let mut terms = Vec::with_capacity(17);
    let mut longest = 0;
    for g in 1..=4_usize {
        let mut rows = [[0; 2]; 4];
        let rows = &mut rows[..g];
        'graph: for mut code in 0..g.pow(2 * g as u32) {
            // Order vertices from the root outward. Sort incoming edges:
            // each non-root vertex must have a smaller predecessor.
            for (i, row) in rows.iter_mut().enumerate() {
                *row = [code % g, code / g % g];
                code /= g * g;
                if row[0] > row[1] || (i != 0 && row[0] >= i) {
                    continue 'graph;
                }
            }
            // Can every vertex also reach the root?
            let mut seen = 1;
            for _ in 1..g {
                for (i, &[a, b]) in rows.iter().enumerate() {
                    if seen & (1 << i) != 0 {
                        seen |= (1 << a) | (1 << b);
                    }
                }
            }
            if seen != (1 << g) - 1 {
                continue;
            }
            determinant(rows, &mut terms);
            let n = terms.len();
            assert!(n <= 17);
            for &(weight, goal) in &goals {
                if n >= weight && (n - weight) % 2 == 0 {
                    let period = longest_match(&terms, g, &goal, [0; 4], 0);
                    assert!(period < 8, "{rows:?} {goal:?}");
                    if goal[1] == 0 && goal[8] == 0 {
                        longest = longest.max(period);
                    }
                }
            }
        }
    }
    assert_eq!(longest, 4, "period four alone misses a false match");
}
