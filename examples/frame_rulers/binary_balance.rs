//! Exact all-depth verdicts, checked separately against finite running extrema.
use super::{Prefixes, SCALE, Word, index};

const N: usize = 100_000;

// For theta = ±1, square the substitution. The integer discrepancy row then
// has eigenvalue +1. An occurrence is an edge with weight of its left prefix.
fn neutral_cycles(images: &[&[u8]; 2], row: [i128; 2]) -> (i128, i128) {
    let mut edges = [Vec::new(), Vec::new()];
    for (parent, out) in edges.iter_mut().enumerate() {
        let mut weight = 0;
        for &middle in images[parent] {
            for &child in images[index(middle)] {
                out.push((index(child), weight));
                weight += row[index(child)];
            }
        }
        assert_eq!(weight, row[parent]);
    }
    let mut largest = 0;
    let mut crossing = 0;
    for (parent, outgoing) in edges.iter().enumerate() {
        for &(child, cost) in outgoing {
            if child == parent {
                largest = largest.max(cost.abs());
            } else {
                crossing = cost.abs();
                for &(_, back) in edges[child].iter().filter(|&&(to, _)| to == parent) {
                    largest = largest.max((cost + back).abs());
                }
            }
        }
    }
    (largest, crossing)
}

#[test]
fn all_short_binary_rules_against_prefix_extrema() {
    // Strip a leading sentinel bit to enumerate each of the 30 nonempty words once.
    let words: Vec<Vec<u8>> = (2u32..32)
        .map(|mask| {
            (0..mask.ilog2())
                .rev()
                .map(|i| b'a' + ((mask >> i) & 1) as u8)
                .collect()
        })
        .collect();
    let mut classes = [0; 4]; // stable, bounded neutral, growing neutral, expanding
    for left in &words {
        for right in &words {
            let images = [left.as_slice(), right.as_slice()];
            let [a, b] = images.map(|w| w.iter().filter(|&&c| c == b'a').count() as i128);
            let c = left.len() as i128 - a;
            let d = right.len() as i128 - b;
            if b * c == 0 || a + d == 0 {
                continue;
            } // disconnected or period two
            let origin = if left[0] == b'a' || right[0] != b'b' {
                b'a'
            } else {
                b'b'
            };
            let stride = if images[index(origin)][0] == origin {
                1
            } else {
                2
            };
            let word = Word {
                name: "binary",
                images: &images,
                origin,
                stride,
            };
            let trace = a + d;
            let det = a * d - b * c;
            let chi = |x: i128| x * x - trace * x + det;
            let root = (((a - d).pow(2) + 4 * b * c) * SCALE * SCALE).isqrt();
            // f_a = u/(u+2c), u=a-d+sqrt(discriminant). Truncating the square
            // root and final division changes the scaled frequency by <2 units.
            let u = (a - d) * SCALE + root;
            let fa = u * SCALE / (u + 2 * c * SCALE);
            let mut freq = [0; super::LETTERS];
            freq[..2].copy_from_slice(&[fa, SCALE - fa]);
            let replay = Prefixes::with_frequency(&word, N, freq);
            let peak = replay.prefix(N).peak();
            let error = 2 * N as i128;
            let depth = replay
                .levels
                .iter()
                .take_while(|level| level[index(origin)].len <= N)
                .count()
                - 1;
            let class = if chi(1) == 0 || chi(-1) == 0 {
                let theta = if chi(1) == 0 { 1 } else { -1 };
                let row = [c, theta - a];
                let denom = row[0] - row[1]; // row(counts)/denom = count_a - n*f_a
                let (cycle, crossing) = neutral_cycles(&images, row);
                if cycle == 0 {
                    // Weights telescope; both endpoints occur in the first squared block.
                    assert!((peak * denom - crossing * SCALE).abs() <= error * denom);
                    1
                } else {
                    // Reach a nonzero cycle in at most one squared level, then repeat.
                    // Before/after are two prefixes of the fixed word; one has at least
                    // half the absolute accumulated discrepancy. This is a lower bound.
                    let laps = (depth / 2 - 1) / 2;
                    assert!(laps > 0 && 2 * (peak + error) * denom >= laps as i128 * cycle * SCALE);
                    2
                }
            } else if chi(1) > 0 || chi(-1) < 0 {
                // The projection on a complete seed block grows exactly by |theta| per level.
                let block = &replay.levels[depth - depth % stride][index(origin)];
                let lower = (block.counts[0] * SCALE - block.len as i128 * fa).abs();
                assert!(lower > if origin == b'a' { SCALE - fa } else { fa });
                assert!(peak >= lower);
                3
            } else {
                // Every ordered digit is at most three letters. Bound the geometric
                // sum using a lower enclosure of 2*SCALE*(1-|theta|).
                let gap = 2 * SCALE - (trace * SCALE - root).abs() - 1;
                assert!(gap > 0 && (peak - error) * gap <= 6 * SCALE * SCALE);
                0
            };
            classes[class] += 1;
        }
    }
    assert_eq!(classes.iter().sum::<usize>(), 26 * 26 - 4 * 4);
    assert!(classes.into_iter().all(|count| count != 0));
    println!(
        "primitive binary rules by class [stable, neutral bounded, neutral growing, expanding]: {classes:?}; prefix horizon {N}"
    );
}
