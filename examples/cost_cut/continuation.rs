//! A hidden quote is fixed for the whole tree. The reply does not reveal it.
use super::{Costs, gcd, tried};
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

const TOP: usize = 48;
const DENOMINATORS: usize = 9;
const SAMPLES: usize = 40;

struct Endpoint {
    price: Costs,
    threshold: [usize; TOP + 1],
    roots: [u64; TOP + 1], // bit k: keep k targets on the cheap side
}

fn endpoint(cheap: usize, dear: usize) -> Endpoint {
    let price = Costs { cheap, dear };
    let best = tried(price, TOP);
    let mut roots = [0; TOP + 1];
    let mut threshold = [0; TOP + 1];
    let mut prefixes = BinaryHeap::from([Reverse(0)]);
    for n in 2..=TOP {
        // Pop one word, not one distinct cost. Keep every tied word.
        let Reverse(cost) = prefixes.pop().unwrap();
        threshold[n] = cost;
        prefixes.extend([Reverse(cost + cheap), Reverse(cost + dear)]);
        for k in 1..n {
            let worst = (cheap as u32 + best.worst[k]).max(dear as u32 + best.worst[n - k]);
            let sum = best.sum[k] + best.sum[n - k] + (k * cheap + (n - k) * dear) as u64;
            if worst == best.worst[n] && sum == best.sum[n] {
                roots[n] |= 1 << k;
            }
        }
    }
    Endpoint {
        price,
        threshold,
        roots,
    }
}

// At an endpoint, count affordable i's for j dear letters, starting with i=0.
fn row(end: &Endpoint, n: usize, j: usize) -> (usize, usize) {
    let cost = j * end.price.dear;
    let budget = end.threshold[n];
    if cost > budget {
        return (0, 0);
    }
    let left = budget - cost;
    (left.div_ceil(end.price.cheap), 1 + left / end.price.cheap)
}

// Sum multiplicities for 0 <= i < width. Removing an initial cheap letter
// reduces width by one, including when that removes the empty word.
fn words(width: usize, j: usize) -> usize {
    let mut count = 1;
    for k in 1..=j + 1 {
        count = count * (width + k - 1) / k;
    }
    count
}

fn common_roots(low: &Endpoint, high: &Endpoint, n: usize) -> u64 {
    let (mut mandatory, mut optional) = (0, 0);
    let (mut cheap, mut extra) = (0, 0);
    for j in 0.. {
        let (l, u) = row(low, n, j);
        let (r, v) = row(high, n, j);
        let (must, may) = (l.max(r), u.min(v));
        if must > may {
            return 0;
        }
        if may == 0 {
            break;
        }
        let all = words(must, j);
        let starts = words(must.saturating_sub(1), j);
        mandatory += all;
        cheap += starts;
        optional += words(may, j) - all;
        extra += words(may - 1, j) - starts;
    }
    let Some(h) = (n - 1).checked_sub(mandatory) else {
        return 0;
    };
    if h > optional {
        return 0;
    }
    let first = 1 + cheap + h.saturating_sub(optional - extra);
    let last = 1 + cheap + h.min(extra);
    (first..=last).fold(0, |mask, k| mask | (1 << k))
}

fn check_pair(low: &Endpoint, high: &Endpoint) -> [u64; TOP + 1] {
    let mut shared = [0; TOP + 1];
    shared[1] = 1; // no cut needed
    for n in 2..=TOP {
        let both = low.roots[n] & high.roots[n];
        for k in 1..n {
            if shared[k] != 0 && shared[n - k] != 0 {
                shared[n] |= both & (1 << k);
            }
        }
        assert_eq!(shared[n], common_roots(low, high, n), "n={n}");
    }
    shared
}

#[test]
fn endpoint_words_match_recursive_continuations() {
    let mut prices = Vec::new();
    for q in 1..=DENOMINATORS {
        for p in q..=4 * q {
            if gcd(p, q) == 1 {
                prices.push((q, p));
            }
        }
    }
    prices.sort_unstable_by(|&(q, p), &(s, r)| (p * s).cmp(&(r * q)));
    let ends: Vec<_> = prices[..SAMPLES]
        .iter()
        .map(|&(q, p)| endpoint(q, p))
        .collect();
    for (i, low) in ends.iter().enumerate() {
        for high in &ends[i + 1..] {
            check_pair(low, high);
        }
    }
}

// Distinct total costs i + jR, built from all ordered tree shapes.
fn totals(n: usize) -> BTreeSet<(usize, usize)> {
    let mut rows = vec![BTreeSet::new(), BTreeSet::from([(0, 0)])];
    for size in 2..=n {
        let mut values = BTreeSet::new();
        for k in 1..size {
            for &(i, j) in &rows[k] {
                for &(h, l) in &rows[size - k] {
                    values.insert((i + h + k, j + l + size - k));
                }
            }
        }
        rows.push(values);
    }
    rows.pop().unwrap()
}

#[test]
fn the_four_target_branch_alone_needs_a_quote() {
    const UNIT: usize = 100;
    const LOW: usize = 199;
    const HIGH: usize = 201;
    let (low, high) = (endpoint(UNIT, LOW), endpoint(UNIT, HIGH));
    let shared = check_pair(&low, &high);
    assert_eq!((low.roots[4], high.roots[4]), (1 << 2, 1 << 3));
    assert_eq!(shared[5], 1 << 3);
    assert_eq!((low.roots[6], high.roots[6]), ((1 << 3) | (1 << 4), 1 << 4));
    assert_eq!((shared[4], shared[6], shared[8]), (0, 0, 1 << 5));

    let lines = totals(6);
    assert_eq!(lines.len(), 30);
    let costs = |&(i, j): &(usize, usize)| (UNIT * i + LOW * j, UNIT * i + HIGH * j);
    let left = lines.iter().map(costs).map(|x| x.0).min().unwrap();
    let right = lines.iter().map(costs).map(|x| x.1).min().unwrap();
    assert_eq!((left, right), (2293, 2306));
    let regrets = |line: &(usize, usize)| {
        let (a, b) = costs(line);
        (a - left, b - right)
    };
    let (mut balanced, mut fixed) = (usize::MAX, usize::MAX);
    for (a, b) in lines.iter().map(regrets) {
        balanced = balanced.min(a + b);
        fixed = fixed.min(a.max(b));
    }
    assert_eq!((balanced, fixed), (1, 1));
    for (line, expected) in [((9, 7), (0, 1)), ((11, 6), (1, 0))] {
        assert!(lines.contains(&line));
        assert_eq!(regrets(&line), expected);
    }

    // Sum over targets in thousandths. The two opposite regrets attain
    // the average-endpoint lower bound by mixing with equal probability.
    let mixture = 5 * balanced;
    let fixed = 10 * fixed;
    let branch = (low.roots[6] & high.roots[6]).trailing_zeros() as usize;
    assert!(mixture < branch * 2 && branch * 2 < fixed && fixed < 6 * 2);
    assert!(branch < mixture && mixture < 6);
}
