//! Conjugate Coxeter words on the same six labeled, directed-weight nodes.
use super::{BOX, Cartan, Edges, MAX, exact, positive};
use std::{hint::black_box, time::Instant};

const N: usize = 6;
const ORDERS: usize = 720;
const CIRCLES: usize = ORDERS / N;
const FACT: [usize; N] = [120, 24, 6, 2, 1, 1];
type Word = [usize; N];
type Law = Vec<i128>;

fn unrank(mut rank: usize) -> Word {
    let mut avail = (1u8 << N) - 1;
    FACT.map(|f| {
        let mut least = avail;
        for _ in 0..rank / f {
            least &= least - 1;
        }
        rank %= f;
        let v = least.trailing_zeros() as usize;
        avail ^= 1 << v;
        v
    })
}

fn rank(word: Word) -> usize {
    let mut avail = (1u8 << N) - 1;
    word.into_iter()
        .zip(FACT)
        .map(|(v, f)| {
            let digit = (avail & ((1 << v) - 1)).count_ones() as usize;
            avail ^= 1 << v;
            digit * f
        })
        .sum()
}

fn circle(mut word: Word) -> usize {
    let z = word.iter().position(|&v| v == 0).unwrap();
    word.rotate_left(z);
    rank(word)
}

// Ordinary adjacent swaps on every rotation are precisely circular adjacent
// swaps. Include both pairs touching node zero, and the closing seam.
fn classes(edges: Edges) -> ([usize; CIRCLES], usize) {
    let mut adjacent = [0u8; N];
    for &(a, b) in edges {
        adjacent[a] |= 1 << b;
        adjacent[b] |= 1 << a;
    }
    let mut group = [usize::MAX; CIRCLES];
    let mut pending = Vec::new();
    let mut count = 0;
    for rep in 0..CIRCLES {
        if group[rep] != usize::MAX {
            continue;
        }
        count += 1;
        group[rep] = rep;
        pending.push(rep);
        while let Some(i) = pending.pop() {
            let word = unrank(i);
            for a in 0..N {
                let b = (a + 1) % N;
                if adjacent[word[a]] & (1 << word[b]) != 0 {
                    continue;
                }
                let mut swap = word;
                swap.swap(a, b);
                let j = circle(swap);
                if group[j] == usize::MAX {
                    group[j] = rep;
                    pending.push(j);
                }
            }
        }
    }
    (group, count)
}

fn law(edges: Edges, word: Word) -> Law {
    let mut pos = [0; N];
    for (i, v) in word.into_iter().enumerate() {
        pos[v] = i;
    }
    let mut a: Cartan = [[0; MAX]; MAX];
    for (i, row) in a[..N].iter_mut().enumerate() {
        row[i] = 2;
    }
    for (k, &(u, v)) in edges.iter().enumerate() {
        let (i, j) = (pos[u], pos[v]);
        // The same marked directed entries as the prior screen, all set to 2.
        a[i][j] = -1 - i64::from(k < 2);
        a[j][i] = -1 - i64::from(k == 2);
    }
    exact(N, &a)
}

fn plain(edges: Edges) -> Vec<Law> {
    (0..ORDERS).map(|i| law(edges, unrank(i))).collect()
}

fn grouped(edges: Edges) -> ([usize; CIRCLES], [Option<Law>; CIRCLES], usize) {
    let (group, count) = classes(edges);
    let laws = std::array::from_fn(|i| (group[i] == i).then(|| law(edges, unrank(i))));
    (group, laws, count)
}

#[test]
fn cyclic_order_classes_preserve_each_exact_factor_check() {
    for (name, edges, want) in [("cycle", BOX[2], 5), ("chorded", BOX[3], 8)] {
        let mut samples = [[0u128; 7]; 2];
        for round in 0..7 {
            let mut full = Vec::new();
            let mut grouped_factor = [false; ORDERS];
            let mut count = 0;
            let mut group_laws = None;
            for arm in [round % 2, 1 - round % 2] {
                let start = Instant::now();
                if arm == 0 {
                    full = plain(black_box(edges));
                    black_box(std::array::from_fn::<_, ORDERS, _>(|i| positive(&full[i])));
                } else {
                    let (class, laws, n) = grouped(black_box(edges));
                    let answers = laws
                        .each_ref()
                        .map(|law| law.as_ref().is_some_and(|p| positive(p)));
                    grouped_factor = std::array::from_fn(|i| answers[class[circle(unrank(i))]]);
                    black_box(&grouped_factor);
                    count = n;
                    group_laws = Some((class, laws));
                }
                samples[arm][round] = start.elapsed().as_nanos();
            }
            assert_eq!(count, want, "{name}");
            let (class, laws) = group_laws.unwrap();
            for (i, law) in full.iter().enumerate() {
                let rep = class[circle(unrank(i))];
                assert_eq!(laws[rep].as_ref(), Some(law));
                assert_eq!(grouped_factor[i], positive(law));
            }
            let reverse = full.last().unwrap();
            assert!(full[0].iter().rev().eq(reverse));
            assert_ne!(&full[0], reverse);
            if round == 6 {
                for arm in &mut samples {
                    arm.sort_unstable();
                }
                let distinct = laws
                    .iter()
                    .flatten()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len();
                println!(
                    "{name}: {ORDERS} orders → {count} exact class representatives; {distinct} distinct laws; paired median ns plain/grouped {}/{}",
                    samples[0][3], samples[1][3]
                );
            }
        }
    }
}
