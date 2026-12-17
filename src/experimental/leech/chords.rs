use super::{contains_golay_coordinates, golay_words};
use core::array::from_fn;

// The generator octad in the extended cyclic frame. Compare the unscaled
// integer part of E8 with its scaled image on exactly these eight axes.
const OCTAD: [usize; 8] = [0, 1, 5, 6, 7, 9, 11, 23];

fn root(i: usize, j: usize, sign: i32) -> [i32; 8] {
    let mut u = [0; 8];
    u[i] = 1;
    u[j] = sign;
    assert_eq!(u.iter().sum::<i32>() % 2, 0);
    assert_eq!(square(u), 2);
    u
}

fn minimum(u: [i32; 8]) -> [i32; 24] {
    let mut x = [0; 24];
    for (axis, value) in OCTAD.into_iter().zip(u) {
        x[axis] = 4 * value;
    }
    assert!(contains_golay_coordinates(&x));
    assert_eq!(square(x), 4 * 8);
    x
}

fn square<const N: usize>(x: [i32; N]) -> i32 {
    x.iter().map(|v| v * v).sum()
}

fn chord<const N: usize>(x: [i32; N], y: [i32; N]) -> i32 {
    square::<N>(from_fn(|i| x[i] - y[i]))
}

#[test]
fn equal_chords_have_different_midpoints() {
    let u = root(0, 1, -1);
    let v = root(1, 0, -1);
    let x = minimum(root(0, 1, 1));
    let y = minimum(u);
    assert_eq!(chord(u, v), 8);
    assert_eq!(chord(x, y), 8 * 8);
    assert_eq!(square::<8>(from_fn(|i| u[i] + v[i])), 0);
    let midpoint = from_fn(|i| (x[i] + y[i]) / 2);
    assert_eq!(square(midpoint), 2 * 8);
    assert!(!contains_golay_coordinates(&midpoint));
}

#[test]
fn balanced_cycles_have_two_or_six_independent_directions() {
    for n in [3, 7] {
        let mut sum = [0; 8];
        let mut orthogonal = 0;
        for i in 0..n {
            let u = root(i, (i + 1) % n, -1);
            let x = minimum(u);
            for (slot, value) in sum.iter_mut().zip(u) {
                *slot += value;
            }
            // The first n-1 columns restricted to the first n-1 rows
            // are triangular with unit diagonal, certifying the rank.
            if i < n - 1 {
                assert!(u[..i].iter().all(|&v| v == 0));
                assert_eq!(u[i], 1);
            }
            for j in 0..i {
                let v = root(j, (j + 1) % n, -1);
                let adjacent = i - j == 1 || i - j == n - 1;
                let expected = if adjacent { 6 } else { 4 };
                assert_eq!(chord(u, v), expected);
                assert_eq!(chord(x, minimum(v)), 2 * 8 * expected);
                orthogonal += usize::from(!adjacent);
            }
        }
        assert_eq!(sum, [0; 8]);
        assert_eq!(orthogonal, if n == 7 { 14 } else { 0 });
    }
}

#[test]
fn seven_chords_need_shared_endpoints_to_distinguish_the_cycles() {
    for (next, rank, triangles) in [([1, 2, 3, 4, 5, 6, 0], 6, 0), ([1, 2, 0, 4, 5, 6, 3], 5, 1)] {
        let roots: [_; 7] = from_fn(|i| root(i, next[i], -1));
        let minima = roots.map(minimum);
        // Each closing edge completes a separate zero sum. The remaining
        // columns have distinct leading ones, even after deleting those edges.
        let mut sum = [0; 8];
        let mut independent = 0;
        let mut long = [[false; 7]; 7];
        let mut pairs = [0; 2];
        let mut closed = 0;
        for (i, u) in roots.into_iter().enumerate() {
            for (slot, value) in sum.iter_mut().zip(u) {
                *slot += value;
            }
            if next[i] < i {
                assert_eq!(sum, [0; 8]);
            } else {
                assert_eq!(u.iter().position(|&v| v != 0), Some(i));
                independent += 1;
            }
            for j in 0..i {
                let d = chord(u, roots[j]);
                assert!(matches!(d, 4 | 6));
                assert_eq!(chord(minima[i], minima[j]), 2 * 8 * d);
                long[i][j] = d == 6;
                pairs[usize::from(long[i][j])] += 1;
                if long[i][j] {
                    closed += (0..j).filter(|&k| long[i][k] && long[j][k]).count();
                }
            }
        }
        assert_eq!(pairs, [14, 7]);
        assert_eq!((independent, closed), (rank, triangles));
    }
}

#[test]
fn the_seven_cycle_needs_a_matching_turn_outside_the_octad() {
    let mut turn: [usize; 24] = from_fn(|i| i);
    let cycle = |turn: &mut [usize; 24], axes: &[usize]| {
        for (i, &axis) in axes.iter().enumerate() {
            turn[axis] = axes[(i + 1) % axes.len()];
        }
    };
    cycle(&mut turn, &OCTAD[..7]);
    let alone = turn;
    cycle(&mut turn, &[3, 18, 20, 10, 14, 4, 19]);
    cycle(&mut turn, &[8, 15, 22, 16, 21, 13, 17]);
    // A support filled with twos passes parity and sum for every Golay
    // weight. Membership thus checks exactly the permuted support word.
    let preserves = |word: u32, permutation: [usize; 24]| {
        let mut x = [0; 24];
        for (i, j) in permutation.into_iter().enumerate() {
            x[j] = 2 * ((word >> i) & 1) as i32;
        }
        contains_golay_coordinates(&x)
    };
    assert_eq!(
        golay_words().nth(1),
        Some(OCTAD.iter().map(|&i| 1 << i).sum())
    );
    assert!(golay_words().any(|word| !preserves(word, alone)));
    assert!(golay_words().all(|word| preserves(word, turn)));
}
