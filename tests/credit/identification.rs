//! Ordered, truthful payments. Each chosen increment advances the actual credit.
use super::{cell_width, grid_share};
use morph::credit::Credit;
use std::collections::VecDeque;

fn distance(n: usize, menu: &[usize]) -> Vec<usize> {
    let mut d = vec![usize::MAX; n];
    let mut queue = VecDeque::from([0]);
    d[0] = 0;
    while let Some(x) = queue.pop_front() {
        for &p in menu {
            let y = (x + p) % n;
            if d[y] == usize::MAX {
                d[y] = d[x] + 1;
                queue.push_back(y);
            }
        }
    }
    d
}

// Widths at the bottom and top, indexed by the number of payments left.
fn capacities(d: &[usize]) -> Vec<[usize; 2]> {
    let n = d.len();
    let mut table = vec![[1, 1]];
    for t in 1..n {
        let [mut low, mut high] = table[t - 1];
        for (s, &cost) in d.iter().enumerate().skip(1) {
            if cost > t {
                continue;
            }
            let [l, h] = table[t - cost];
            if h >= n - s {
                low = low.max((n - s + l).min(n));
            }
            if l >= s {
                high = high.max((s + h).min(n));
            }
        }
        table.push([low, high]);
    }
    table
}

// Independent oracle: split every possible live set by a single real winner,
// rotating *both* successors. Constant replies can still move the set.
fn check_tree(n: usize, menu: &[usize], table: &[[usize; 2]]) {
    let full = (1usize << n) - 1;
    let mut possible: Vec<_> = (0..=full).map(|m| m.count_ones() <= 1).collect();
    let mut next = vec![false; full + 1];
    for (t, &[low, high]) in table.iter().enumerate() {
        if t > 0 {
            for (set, solvable) in next.iter_mut().enumerate() {
                *solvable = menu.iter().any(|&p| {
                    let paid = set >> (n - p);
                    let missed = (set << p) & full;
                    possible[paid] && possible[missed]
                });
            }
            std::mem::swap(&mut possible, &mut next);
        }
        for w in 1..=n {
            let bottom = (1 << w) - 1;
            assert_eq!(
                [possible[bottom], possible[bottom << (n - w)]],
                [w <= low, w <= high],
                "{n} {menu:?} {t} {w}"
            );
        }
    }
}

#[test]
fn honest_menu_capacities_match_every_small_decision_tree() {
    for n in 2..=10 {
        for mask in 1..1usize << (n - 1) {
            let menu: Vec<_> = (1..n).filter(|&p| mask & (1 << (p - 1)) != 0).collect();
            let d = distance(n, &menu);
            let table = capacities(&d);
            check_tree(n, &menu, &table);
            assert_eq!(table[n - 1] == [n, n], !d.contains(&usize::MAX));
        }
    }
    for menu in [&[0, 6][..], &[0, 2, 4, 6], &[0, 2, 3, 6]] {
        check_tree(6, menu, &capacities(&distance(6, menu)));
    }
    assert_eq!(capacities(&distance(6, &[2, 4]))[5], [1, 1]);
    // Only displacement 1: the top pair separates now; the bottom pair
    // needs four uninformative payments before the useful one.
    assert_eq!(capacities(&distance(6, &[1]))[1], [1, 2]);
    assert_eq!(capacities(&distance(6, &[1]))[5], [6, 6]);
}

// For powers of two, run both edges of the same physical cell alongside
// the small integer machine. Other sizes represent an ideal divisible grid.
fn payer(n: usize, mut x: usize) -> impl FnMut(usize) -> bool {
    let width = cell_width(n);
    let tails = [0, width - 1];
    let mut words = tails.map(|tail| Credit::from_bits(width * x as u64 + tail));
    move |p| {
        let paid = x + p >= n;
        x = (x + p) % n;
        if n.is_power_of_two() {
            for (word, tail) in words.iter_mut().zip(tails) {
                let (winner, next) = word.grant(1, grid_share(n, p));
                assert_eq!(winner, u64::from(paid));
                assert_eq!(next.bits(), width * x as u64 + tail);
                *word = next;
            }
        }
        paid
    }
}

// Decode the original cell using winners only. In a top interval the first
// unit wrap counts down from its upper end; no wrap leaves its lowest cell.
fn identify(
    a: usize,
    b: usize,
    cutoff: usize,
    mut offer: impl FnMut(usize) -> bool,
) -> (usize, usize) {
    let n = a * b;
    let mut used = 0;
    let mut base = 0;
    let mut width = n - cutoff * a;
    for j in 1..=cutoff {
        used += 1;
        if offer(a) {
            base = n - j * a;
            width = a;
            for _ in 1..b {
                assert!(!offer(a));
                used += 1;
            }
            break;
        }
    }
    for i in 1..width {
        used += 1;
        if offer(1) {
            return (base + width - i, used);
        }
    }
    (base, used)
}

fn replay(a: usize, b: usize) -> [usize; 3] {
    let n = a * b;
    let d = distance(n, &[1, a]);
    for (s, &cost) in d.iter().enumerate() {
        assert_eq!(cost, s / a + s % a);
    }
    let pair = a + b - 2;
    assert_eq!(d[n - 1], pair);
    let cutoff = b - 1 - (b - 1) / a;
    let adaptive = pair + cutoff;
    assert_eq!(
        capacities(&d).iter().position(|&w| w == [n, n]),
        Some(adaptive)
    );
    for k in 0..b {
        let mut worst = 0;
        for x in 0..n {
            let (decoded, cost) = identify(a, b, k, payer(n, x));
            assert_eq!(decoded, x);
            worst = worst.max(cost);
        }
        assert_eq!(worst, (k + pair).max(n - 1 - k * (a - 1)));
        assert!(worst >= adaptive);
        if k == cutoff {
            assert_eq!(worst, adaptive);
        }
    }
    // A single fixed tape, then the worst specified pair on its shortest path.
    for x in 0..n {
        let mut pay = payer(n, x);
        for i in 1..n {
            assert_eq!(pay(1), i == n - x);
        }
    }
    let (mut left, mut right) = (payer(n, 0), payer(n, 1));
    for i in 1..=pair {
        let p = if i < b { a } else { 1 };
        assert_eq!(left(p) != right(p), i == pair);
    }
    [pair, adaptive, n - 1]
}

#[test]
fn honest_rectangles_separate_three_payment_deadlines() {
    for a in 2..=9 {
        for b in 2..=9 {
            let deadlines = replay(a, b);
            if a == b {
                assert_eq!(deadlines, [2 * a - 2, 3 * a - 3, a * a - 1]);
            }
        }
    }
    assert_eq!(replay(2, 4), [4, 6, 7]);
    // Interleaving reaches the hard pair four offers deep, not two.
    let (mut left, mut right) = (payer(8, 2), payer(8, 3));
    for (i, p) in [1, 2, 1, 2, 2, 2, 2, 1].into_iter().enumerate() {
        assert_eq!((left(p), right(p)), (i == 3, i == 3 || i == 7));
    }
    assert_eq!(distance(8, &[1, 2])[7], 4);
}
