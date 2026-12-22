use super::{Bill, Costs, best, bill, capacity, joint_cut, sparse::rank, tried};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Quote {
    dear: u64,
    cheap: u64,
}

impl Quote {
    const fn new(dear: u32, cheap: u32) -> Self {
        Self {
            dear: dear as u64,
            cheap: cheap as u64,
        }
    }

    fn cmp(self, other: Self) -> Ordering {
        (u128::from(self.dear) * u128::from(other.cheap))
            .cmp(&(u128::from(other.dear) * u128::from(self.cheap)))
    }

    fn advance(self, toward: Self, steps: u64) -> Self {
        Self {
            dear: self.dear + steps * toward.dear,
            cheap: self.cheap + steps * toward.cheap,
        }
    }

    fn costs(self) -> Costs {
        Costs {
            cheap: usize::try_from(self.cheap).unwrap(),
            dear: usize::try_from(self.dear).unwrap(),
        }
    }
}

// Positive cross-difference for ordered quotes.
fn gap(high: Quote, low: Quote) -> u64 {
    let positive = u128::from(high.dear) * u128::from(low.cheap);
    let negative = u128::from(low.dear) * u128::from(high.cheap);
    // Against a Farey bound this is an endpoint coordinate in the bracket
    // basis, no larger than the endpoint numerator.
    u64::try_from(positive - negative).unwrap()
}

fn interior(low: Quote, high: Quote) -> Option<Quote> {
    if low.cmp(high) == Ordering::Equal {
        return None;
    }
    let (mut left, mut right) = (Quote::new(1, 1), Quote::new(1, 0));
    loop {
        let mid = left.advance(right, 1);
        if mid.cmp(low) != Ordering::Greater {
            left = left.advance(right, gap(low, left) / gap(right, low));
        } else if mid.cmp(high) != Ordering::Less {
            right = right.advance(left, gap(right, high) / gap(high, left));
        } else {
            return Some(mid);
        }
    }
}

// Return the first conflict and its lower/upper endpoint cuts if it fits the horizon.
fn conflict(crossing: Quote, horizon: usize) -> Option<(usize, [usize; 2])> {
    let cap = horizon.saturating_sub(1) as u128;
    if cap == 0 {
        return None;
    }
    let (a, b) = (u128::from(crossing.cheap), u128::from(crossing.dear));
    let threshold = a * b - 1;
    let strict = rank(threshold, a, b, cap);
    if strict == cap {
        return None;
    }
    let cheap = 1 + threshold.checked_sub(a).map_or(0, |t| rank(t, a, b, cap));
    Some((strict as usize + 2, [cheap as usize, cheap as usize + 1]))
}

fn at_root(c: Costs, sub: &Bill, n: usize, k: usize) -> (u32, u64) {
    let rest = n - k;
    (
        (c.cheap as u32 + sub.worst[k]).max(c.dear as u32 + sub.worst[rest]),
        (k * c.cheap + rest * c.dear) as u64 + sub.sum[k] + sub.sum[rest],
    )
}

fn cuts_matching(c: Costs, opt: &Bill, n: usize, for_mean: bool) -> impl Iterator<Item = usize> {
    (1..n).filter(move |&k| {
        let (worst, sum) = at_root(c, opt, n, k);
        if for_mean {
            sum == opt.sum[n]
        } else {
            worst == opt.worst[n]
        }
    })
}

#[test]
fn first_conflict_agrees_with_all_ordered_cut_choices() {
    const HORIZON: usize = 32;
    let quotes = [
        Quote::new(1, 1),
        Quote::new(7, 5),
        Quote::new(3, 2),
        Quote::new(8, 5),
        Quote::new(199, 100),
        Quote::new(2, 1),
        Quote::new(201, 100),
        Quote::new(3, 1),
    ];
    for (i, &low) in quotes.iter().enumerate() {
        for &high in &quotes[i..] {
            let prices = [low.costs(), high.costs()];
            let exact = prices.map(|c| tried(c, HORIZON));
            let cross = interior(low, high);
            let predicted = cross.and_then(|r| conflict(r, HORIZON));
            let mut common = [false; HORIZON + 1];
            common[1] = true;
            for n in 2..=HORIZON {
                common[n] = cuts_matching(prices[0], &exact[0], n, true).any(|k| {
                    common[k]
                        && common[n - k]
                        && at_root(prices[1], &exact[1], n, k).1 == exact[1].sum[n]
                });
            }
            assert_eq!(
                predicted.map(|(n, _)| n),
                (2..=HORIZON).find(|&n| !common[n])
            );
            if let Some((n, forced)) = predicted {
                for ((c, opt), k) in prices.into_iter().zip(&exact).zip(forced) {
                    for for_mean in [false, true] {
                        assert!(cuts_matching(c, opt, n, for_mean).eq([k]));
                    }
                }
            }
            let prefix = predicted.map_or(HORIZON, |(n, _)| n - 1);
            let order = cross.unwrap_or(low).costs();
            let full = capacity(order, prefix as u128);
            for (c, opt) in prices.into_iter().zip(&exact) {
                let replay = bill(c, prefix, |n| joint_cut(order, &full, n));
                assert_eq!(replay.worst, opt.worst[..=prefix]);
                assert_eq!(replay.sum, opt.sum[..=prefix]);
            }
        }
    }
    let (low, high) = (Quote::new(199, 100), Quote::new(201, 100));
    let two = interior(low, high).unwrap();
    assert_eq!(conflict(two, 3), None);
    assert_eq!(conflict(two, 4), Some((4, [2, 3])));
    let prices = two.costs();
    let at_two = tried(prices, 4);
    assert!(cuts_matching(prices, &at_two, 4, true).eq([2, 3]));
    assert_eq!(
        conflict(interior(quotes[1], quotes[3]).unwrap(), 8),
        Some((8, [4, 5]))
    );
}

#[test]
fn mediant_respects_open_bounds_and_batches_large_quotients() {
    let (low, high) = (Quote::new(150, 100), Quote::new(151, 100));
    assert_eq!(interior(low, high), Some(Quote::new(77, 51)));
    assert_eq!(interior(low, Quote::new(3, 2)), None);
    assert_eq!(conflict(interior(low, high).unwrap(), 28_000), None);
    let max = u32::MAX;
    let wide = interior(Quote::new(max - 1, 1), Quote::new(max, 1)).unwrap();
    assert_eq!((wide.dear, wide.cheap), (2 * u64::from(max) - 1, 2));
}

#[test]
fn twenty_seven_thousand_candidates_can_disagree_for_four_hundredths() {
    let bounds = [Quote::new(141, 100), Quote::new(142, 100)];
    let crossing = interior(bounds[0], bounds[1]).unwrap();
    assert_eq!(crossing, Quote::new(17, 12));
    let (n, forced) = conflict(crossing, 28_000).unwrap();
    assert_eq!((n, forced), (27_992, [15_517, 15_518]));
    let order = crossing.costs();
    let full = capacity(order, (n - 1) as u128);
    let common = joint_cut(order, &full, n - 1);
    assert_eq!(common, 15_517);
    let gaps = [gap(crossing, bounds[0]), gap(bounds[1], crossing)];
    for (i, endpoint) in bounds.into_iter().enumerate() {
        let c = endpoint.costs();
        let full_here = capacity(c, n as u128);
        let optimum = best(c, n);
        let replay = bill(c, n - 1, |size| joint_cut(order, &full, size));
        assert_eq!(replay.worst, optimum.worst[..n]);
        assert_eq!(replay.sum, optimum.sum[..n]);
        let t = optimum.worst[n] as usize;
        assert_eq!(full_here[t], n as u128);
        assert_eq!(full_here[t - c.cheap], forced[i] as u128);
        assert_eq!(joint_cut(c, &full_here, n), forced[i]);
        let (worst, sum) = at_root(c, &replay, n, forced[1 - i]);
        assert_eq!(u64::from(worst - optimum.worst[n]), gaps[i]);
        assert_eq!(sum - optimum.sum[n], gaps[i]);
    }
    println!(
        "ratio 17/12; size {} common cut {common}; size {n} cuts {forced:?}",
        n - 1
    );
    println!(
        "wrong pure word: worst and total regret {}/100 or {}/100",
        gaps[0], gaps[1]
    );
}
