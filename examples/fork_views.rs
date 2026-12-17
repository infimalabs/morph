//! Stable, separately processed byte streams rejoined by rank and select.
//! `cargo run --release --example fork_views -- INPUT`
#[path = "fork_views/routing.rs"]
mod routing;

use routing::{Tape, View};
use std::{array, error::Error, path::Path};

// Leaf IDs: vowels, other ASCII letters, ASCII whitespace, everything else.
fn label(b: u8) -> usize {
    if b.is_ascii_alphabetic() {
        usize::from(!b"aeiouAEIOU".contains(&b))
    } else {
        2 + usize::from(!b.is_ascii_whitespace())
    }
}

type Forks<'a> = [View<'a>; 3]; // root, left, right

fn local(tree: Forks<'_>, row: usize) -> (usize, usize) {
    let (side, rank) = tree[0].down(row);
    let (branch, j) = tree[1 + side].down(rank);
    (2 * side + branch, j)
}

fn root(tree: Forks<'_>, leaf: usize, j: usize) -> Option<usize> {
    let side = leaf / 2;
    tree[0].up(side, tree[1 + side].up(leaf % 2, j)?)
}

fn prefix(tree: Forks<'_>, leaf: usize, end: usize) -> usize {
    tree[1 + leaf / 2].rank(leaf % 2, tree[0].rank(leaf / 2, end))
}

// A worker sees its bytes only. It tags immediate repeats within its stream,
// which need not be neighbors in the original. One returned byte per tag.
fn annotate(bytes: &[u8]) -> impl Iterator<Item = (u8, bool)> + '_ {
    bytes
        .iter()
        .enumerate()
        .map(|(i, &b)| (b, i != 0 && b == bytes[i - 1]))
}

fn log2_choices(n: usize, k: usize) -> f64 {
    let k = k.min(n - k);
    (1..=k)
        .map(|i| (((n - k + i) as f64) / i as f64).log2())
        .sum()
}

fn run(bytes: &[u8]) {
    let mut tapes: [Tape; 3] = array::from_fn(|_| Tape::default());
    let mut payload: [Vec<u8>; 4] = array::from_fn(|_| Vec::new());
    let mut offsets: [Vec<u64>; 4] = array::from_fn(|_| Vec::new()); // comparison only
    for (i, &b) in bytes.iter().enumerate() {
        let leaf = label(b);
        tapes[0].push(leaf / 2);
        tapes[1 + leaf / 2].push(leaf % 2);
        payload[leaf].push(b);
        offsets[leaf].push(i as u64);
    }
    let indices = tapes.map(Tape::seal);
    let tree = indices.each_ref().map(|i| i.view());
    let counts = payload.each_ref().map(Vec::len);
    let mut joined = vec![(0, false); bytes.len()];
    for leaf in [3, 1, 0, 2] {
        // not the dispatch order
        for (j, item) in annotate(&payload[leaf]).enumerate() {
            let i = root(tree, leaf, j).unwrap();
            assert_eq!(i as u64, offsets[leaf][j]);
            joined[i] = item;
        }
        assert_eq!(root(tree, leaf, counts[leaf]), None);
    }
    let mut seen = [0; 4];
    let mut previous = [None; 4];
    for (i, &b) in bytes.iter().enumerate() {
        let leaf = label(b);
        assert_eq!(local(tree, i), (leaf, seen[leaf]));
        assert_eq!(joined[i], (b, previous[leaf] == Some(b)));
        assert_eq!(array::from_fn(|l| prefix(tree, l, i)), seen);
        previous[leaf] = Some(b);
        seen[leaf] += 1;
    }
    assert_eq!(array::from_fn(|l| prefix(tree, l, bytes.len())), counts);
    let words = tree.map(View::words);
    let flags = 8 * words.iter().sum::<usize>();
    let dirs = 16 * words.iter().map(|n| n.div_ceil(8)).sum::<usize>();
    let headers = 3 * 8; // one u64 length per fork; fixed tree shape is shared
    let n = bytes.len();
    let width = usize::BITS - n.saturating_sub(1).leading_zeros();
    let left = counts[0] + counts[1];
    let entropy =
        log2_choices(n, left) + log2_choices(left, counts[0]) + log2_choices(n - left, counts[2]);
    println!(
        "{n} source bytes, leaves {counts:?}, completion order [3, 1, 0, 2]: all bytes and {} repeat tags agree with source order",
        joined.iter().filter(|x| x.1).count()
    );
    let (a, b) = (n / 3, n / 2);
    let windows: [_; 4] = array::from_fn(|l| prefix(tree, l, a)..prefix(tree, l, b));
    println!("root range {a}..{b} projects to {windows:?}");
    println!(
        "retained fields: {flags} route + {dirs} directory + {headers} length = {} bytes; same payload both ways: {n} bytes and {n} byte tags",
        flags + dirs + headers
    );
    let packed = (n as u128 * u128::from(width)).div_ceil(8);
    println!(
        "per-item offsets including four u64 leaf lengths: {} bytes as u64; {} bytes at {width} packed bits each. Order lower bound for these counts: {entropy:.2} bits",
        32 + 8 * n as u128,
        32 + packed
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().ok_or("usage: fork_views INPUT")?;
    if args.next().is_some() {
        return Err("usage: fork_views INPUT".into());
    }
    let path = Path::new(&path);
    let bytes =
        std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    run(&bytes);
    let groups = |word: &[u8]| -> [Vec<u8>; 4] {
        array::from_fn(|l| word.iter().copied().filter(|&b| label(b) == l).collect())
    };
    assert_eq!(groups(b"a!"), groups(b"!a"));
    println!(
        "counts-only collision: a! and !a give identical worker streams and shares; their first route bits differ"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_children_and_an_empty_block_do_not_steal_ranks() {
        run(b"");
        let mut data = [b'a'; 514];
        data[512] = b' ';
        data[513] = b'b';
        run(&data);
    }

    // Reverse the high k-1 bits, complementing them at even addresses.
    // The low bit survives, so the same operation undoes the lookup.
    fn folded(x: usize, k: u32) -> usize {
        if k == 0 {
            return 0;
        }
        let high = (x >> 1).reverse_bits() >> (usize::BITS - k);
        high ^ if x & 1 == 0 { (1 << k) - 2 } else { 1 }
    }

    fn packet(k: u32, commands: usize) -> Vec<usize> {
        let n = 1 << k;
        let mut columns: Vec<_> = (0..n).collect();
        let mut next = Vec::with_capacity(n);
        for step in 0..k {
            let (left, right) = columns.split_at_mut(n / 2);
            let (over, under) = if commands & (n >> (step + 1)) == 0 {
                (left, right)
            } else {
                (right, left)
            };
            // Top first within each column. Turning a half over reverses
            // both its column order and the layers in every column.
            over.reverse();
            let height = 1 << step;
            for (a, b) in over.chunks_exact(height).zip(under.chunks_exact(height)) {
                next.extend_from_slice(a);
                next.extend_from_slice(b);
            }
            std::mem::swap(&mut columns, &mut next);
            next.clear();
        }
        columns
    }

    #[test]
    fn folded_packet_has_one_address_key_at_every_depth() {
        for k in 0..=9 {
            for commands in 0..1 << k {
                for (depth, label) in packet(k, commands).into_iter().enumerate() {
                    assert_eq!(label ^ folded(depth, k), commands);
                    assert_eq!(folded(label ^ commands, k), depth);
                }
            }
        }
    }

    #[test]
    fn folded_packet_can_pass_every_local_hinge_check_without_halving() {
        let hinges = |stack: [usize; 4]| {
            let mut depth = [0; 4];
            for (i, label) in stack.into_iter().enumerate() {
                depth[label] = i;
            }
            // Only hinges 0–1 and 2–3 lie on the same side.
            let between = |z| depth[0].min(depth[1]) < z && z < depth[0].max(depth[1]);
            (between(depth[2]) == between(depth[3]))
                .then(|| array::from_fn::<_, 3, _>(|i| depth[i] < depth[i + 1]))
        };
        assert_eq!(hinges([0, 2, 1, 3]), None);
        let other = [2, 3, 1, 0];
        let regular = packet(2, other[0] ^ folded(0, 2));
        assert_eq!(regular, [2, 1, 0, 3]);
        assert_eq!(hinges(other), Some([false, false, true]));
        assert_eq!(hinges(regular.try_into().unwrap()), hinges(other));
    }
}
