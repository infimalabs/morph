//! Same complete receipts for all copy distances. The permutation acts on
//! slot numbers, so equal counts never obscure which pair was compared.
use super::{HORIZON, shuffled};
use crate::scene::splitmix64;

const MAX: usize = 64;
const LIMITS: [usize; 3] = [8, 21, MAX];
const PANEL: u64 = 16;

fn uniform(n: usize, mut seed: u64) -> Vec<usize> {
    let mut slots: Vec<_> = (0..n).collect();
    for end in (1..n).rev() {
        // Fisher-Yates. Drop the incomplete residue cycle before taking
        // a remainder, so every remaining slot gets the same number of words.
        let width = end as u64 + 1;
        let excess = width.wrapping_neg() % width;
        loop {
            let word = splitmix64::draw(&mut seed);
            if word >= excess {
                slots.swap(end, (word % width) as usize);
                break;
            }
        }
    }
    slots
}

fn losses(data: &[i64], slots: &[usize], targets: std::ops::Range<usize>) -> [u128; MAX] {
    let mut loss = [0; MAX];
    for t in targets {
        let actual = data[slots[t]];
        for (cost, &from) in loss.iter_mut().zip(slots[t - MAX..t].iter().rev()) {
            *cost += u128::from(actual.abs_diff(data[from]));
        }
    }
    loss
}

fn winners(costs: &[u128; MAX]) -> [usize; LIMITS.len()] {
    LIMITS.map(|limit| (1..=limit).min_by_key(|&k| costs[k - 1]).unwrap())
}

// The panel sums the cost of each order's own frozen choice, not the cost
// of choosing one winner after pooling the orders.
#[derive(Default)]
struct Held {
    chosen: [u128; LIMITS.len()],
    last: u128,
    median: u128,
}

impl Held {
    fn run(&mut self, data: &[i64], slots: &[usize]) {
        let mid = slots.len() / 2;
        let mut full = losses(data, slots, MAX..mid);
        let train = winners(&full);
        let later = losses(data, slots, mid..slots.len());
        let paid = train.map(|k| later[k - 1]);
        for (total, cost) in self.chosen.iter_mut().zip(paid) {
            *total += cost;
        }
        self.last += later[0];
        let mut median = 0;
        for t in mid..slots.len() {
            let mut past: [i64; HORIZON] = std::array::from_fn(|i| data[slots[t - HORIZON + i]]);
            let (_, middle, _) = past.select_nth_unstable((HORIZON - 1) / 2);
            median += u128::from(data[slots[t]].abs_diff(*middle));
        }
        self.median += median;
        for (cost, error) in full.iter_mut().zip(later) {
            *cost += error;
        }
        println!(
            "whole {:?}, prefix {train:?}, later {paid:?} last {} median {median}",
            winners(&full),
            later[0]
        );
    }
}

fn distances(name: &str, orders: &[Vec<usize>]) {
    let n = orders[0].len();
    let pairs = (n - MAX) * orders.len();
    let mut hist = vec![0usize; n];
    for k in 1..=MAX {
        hist.fill(0);
        for slots in orders {
            for t in MAX..n {
                hist[slots[t].abs_diff(slots[t - k])] += 1;
            }
        }
        assert_eq!(hist[0], 0);
        assert_eq!(hist.iter().sum::<usize>(), pairs);
        let support = hist.iter().filter(|&&count| count > 0).count();
        let near = hist[..=128].iter().sum::<usize>();
        print!("{name} k={k}, {support} distances, {near}/{pairs} within 128");
        if support <= 16 {
            for (distance, &count) in hist.iter().enumerate() {
                if count != 0 {
                    print!(" {distance}:{count}");
                }
            }
        }
        println!();
    }
}

#[test]
fn counts_keep_the_shuffle_separate_from_a_source_rhythm() {
    let n = 10_080;
    let runs: Vec<_> = (0..n).map(|i| (i / 128) as i64).collect();
    let ordered: Vec<_> = (0..n).collect();
    let golden: Vec<_> = shuffled(&(0..n).map(Some).collect::<Vec<_>>())
        .into_iter()
        .flatten()
        .collect();
    let panel: Vec<_> = (0..PANEL).map(|seed| uniform(n, seed)).collect();
    for slots in std::iter::once(&golden).chain(&panel) {
        let mut sorted = slots.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, ordered);
    }
    distances("golden", std::slice::from_ref(&golden));
    distances("panel", &panel);
    let mut rotation = Held::default();
    rotation.run(&runs, &golden);
    let mut mixed = Held::default();
    for slots in &panel {
        mixed.run(&runs, slots);
    }
    assert!(rotation.chosen[2] < rotation.chosen[0]);
    assert!(rotation.chosen[2] * u128::from(PANEL) < mixed.chosen[2]);
}

#[test]
fn counts_keep_the_prefix_choice_when_the_rhythm_changes() {
    let mut data: Vec<_> = (0..128).map(|i| i % 2).collect();
    data.extend((0..128).map(|i| i % 3));
    let mut held = Held::default();
    held.run(&data, &(0..256).collect::<Vec<_>>());
    // All even delays fit the prefix. The shortest, two, matches twice
    // across the boundary and then pays 2,1,1 for each of 42 triples.
    // Choosing in hindsight would pay almost nothing at delay six.
    assert_eq!(held.chosen, [168; 3]);
    assert_eq!(held.last, 170);
}
