//! One trace reading of the plastic chord, from whole words to the ball.

use super::{PLASTIC, ball, cover, steps};
use crate::experimental::quasicrystal::plastic_disk;
use core::array::from_fn;

fn advance(mut address: [i64; 3], ticks: usize) -> [i64; 3] {
    for _ in 0..ticks {
        let [a, b, c] = address;
        address = [c, a + c, b];
    }
    address
}

fn chord(seed: [i64; 3]) -> [[i64; 3]; 3] {
    [0, 5, 7].map(|j| advance(seed, j))
}

fn trace([a, _, c]: [i64; 3]) -> i64 {
    3 * a + 2 * c
}

#[test]
fn the_disk_keeps_the_half_but_its_ranks_are_not_trace_labels() {
    let disk = plastic_disk(32).unwrap();
    let addresses = chord([1, 0, 0]);
    let ranks = addresses.map(|[a, b, c]| {
        disk.iter()
            .position(|dot| dot.coefficients == [a, b, c, 0])
            .unwrap()
    });
    assert_eq!(ranks, [1, 6, 9]);
    let [a, b, c] = ranks.map(|i| disk[i].place);
    for k in 0..2 {
        assert!((a[k] + c[k] - 2. * b[k]).abs() < 1e-14);
    }
    assert_eq!(addresses.map(trace), [3, 5, 7]);
    let collapsed = chord([0, -1, 1]);
    assert_ne!(collapsed[0], collapsed[2]);
    assert_eq!(collapsed.map(trace), [2; 3]);
    assert_eq!(chord([-1, 0, 0]).map(trace), [-3, -5, -7]);
}

#[test]
fn the_ball_loses_even_a_midpoint_exact_in_all_three_shares() {
    use super::super::squared;

    let residual = |[a, b, c]: [i128; 3]| a + c - 2 * b;
    let grid = 1_i128 << 53;
    let turns = steps(PLASTIC);
    // Seed exponent, trace labels, [whole turns, last places] per turn,
    // then the two lengths and distance from the true midpoint in ball radii.
    for (j, labels, carries, lengths) in [
        (0, [3, 5, 7], [[-1, 0], [0, 1]], [0.8527, 0.5690, 0.6794]),
        (3, [3, 10, 17], [[0, -1], [0, 1]], [0.8437, 1.0868, 0.7766]),
        (5, [5, 17, 29], [[0, 0], [0, 0]], [0.4206, 0.4586, 0.1802]),
    ] {
        let indices = chord(advance([1, 0, 0], j)).map(trace);
        assert_eq!(indices, labels);
        assert_eq!(residual(indices.map(i128::from)), 0);
        let indices = indices.map(|i| u64::try_from(i).unwrap());
        let shares = indices.map(|i| cover::plastic(i, 32));
        assert_eq!(
            shares.map(|p| p[2] * 64.),
            indices.map(|i| (2 * i + 1) as f64)
        );
        for (k, step) in turns.into_iter().enumerate() {
            let words = indices.map(|i| i128::from(i.wrapping_mul(step)));
            let whole = residual(words) >> 64;
            assert_eq!(residual(words), whole << 64);
            let low = residual(words.map(|w| w & 2047));
            assert_eq!([whole, -low / 2048], carries[k]);
            let shown = shares.map(|p| (p[k] * grid as f64) as i128);
            assert_eq!(residual(shown) * 2048, (whole << 64) - low);
        }
        let points = ball(&shares);
        let [a, b, c] = [points[0], points[1], points[2]];
        let middle = from_fn(|k| (a[k] + c[k]) / 2.);
        for (p, expected) in [a, c, middle].into_iter().zip(lengths) {
            assert!((squared(p, b).sqrt() - expected).abs() < 5e-5);
        }
    }
}
