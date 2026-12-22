//! Count all price cells without iterating over all prices or storing trees.
use super::{Costs, bill, capacity, gcd, joint_cut, sparse, tried};

const LIMIT: u128 = u64::MAX as u128;
const SMALL: usize = 128;

// The strict triangle grows even at unreduced pairs. Only filter gcd later.
fn last_numerator(x: u128, q: u128) -> u128 {
    let (mut lo, mut hi) = (q, x - 1);
    while hi - lo > 1 {
        let p = lo + (hi - lo) / 2;
        if sparse::rank(p * q - 1, q, p, x - 1) <= x - 2 {
            lo = p;
        } else {
            hi = p;
        }
    }
    lo // q is the sentinel for no numerator above q
}

fn coprime(p: u128, q: u128) -> bool {
    gcd((p % q) as usize, q as usize) == 1
}

// Count from 1 through each requested upper price. The final column has no cap.
fn menu_sizes(x: u128, ceilings: &[u128]) -> Vec<u128> {
    let mut sizes = vec![1; ceilings.len() + 1];
    for q in 1..u128::from(x.ilog2()) {
        let last = last_numerator(x, q);
        let period = (1..=q).filter(|&p| coprime(p, q)).count() as u128;
        for (i, size) in sizes.iter_mut().enumerate() {
            let end = ceilings.get(i).map_or(last, |r| last.min(r * q - 1));
            let span = end - q;
            let tail = (1..=span % q).filter(|&p| coprime(p, q)).count() as u128;
            *size += span / q * period + tail;
        }
    }
    sizes
}

// Materialize only the boundaries of a bounded menu, by directly testing
// reduced fractions rather than searching for the last numerator in a row.
type Ratio = (usize, usize);

fn boundaries(x: u128, ceiling: usize) -> Vec<Ratio> {
    let mut ends = vec![(1, 1), (ceiling, 1)];
    for q in 1..x.ilog2() as usize {
        for p in q + 1..ceiling * q {
            if gcd(p, q) == 1 && conflict((p, q)) <= x {
                ends.push((p, q));
            }
        }
    }
    ends.sort_unstable_by(|&(p, q), &(r, s)| (p * s).cmp(&(q * r)));
    ends
}

fn conflict((p, q): Ratio) -> u128 {
    // Up to p=99 an uncapped triangle fits: all words have length < p.
    const EXACT: usize = 99;
    let cap = if p <= EXACT { 1 << EXACT } else { LIMIT };
    let (p, q) = (p as u128, q as u128);
    sparse::rank(p * q - 1, q, p, cap) + 2
}

fn surrogate([(a, b), (c, d)]: [Ratio; 2]) -> Costs {
    Costs {
        cheap: b + d,
        dear: a + c,
    }
}

#[test]
fn count_wide_menus_and_bound_the_integer_tables() {
    assert_eq!(
        menu_sizes(LIMIT, &[2, 5, 64]),
        [861, 2106, 8016, 18_446_744_079_793_555_114]
    );
    assert_eq!(conflict((24, 17)), 1_643_528);
    assert_eq!(conflict((58, 41)), 600_298_764_442_025);
    assert_eq!(conflict((77, 51)), 8_125_799_229_398_355_841);
    assert_eq!(conflict((99, 70)), 12_982_485_647_804_196_691_969_349);
    let ends = boundaries(LIMIT, 2);
    assert_eq!(ends.len() - 1, 861);
    assert_eq!(ends[1], (63, 62));
    let root = ends.partition_point(|&(p, q)| p * p < 2 * q * q);
    assert_eq!(ends[root - 1..=root], [(41, 29), (58, 41)]);
    let mut largest = (0, 0, 0);
    for pair in ends.windows(2) {
        let c = surrogate([pair[0], pair[1]]);
        largest.0 = largest.0.max(c.cheap);
        largest.1 = largest.1.max(c.dear);
        largest.2 = largest.2.max(capacity(c, LIMIT).len() - 1);
    }
    assert_eq!(largest, (123, 176, 8231));
}

fn check_prices(rank: Costs, (p, q): Ratio, top: usize) {
    let full = capacity(rank, top as u128);
    for (left, right) in [(q, p), (p, q)] {
        let actual = Costs {
            cheap: left,
            dear: right,
        };
        let exact = tried(actual, top);
        let paid = bill(actual, top, |n| {
            let k = joint_cut(rank, &full, n);
            if left > right { n - k } else { k }
        });
        assert_eq!(paid.worst, exact.worst);
        assert_eq!(paid.sum, exact.sum);
    }
}

fn forced(c: Costs, n: usize) -> usize {
    let best = tried(c, n);
    let mut roots = (1..n).filter(|&k| {
        best.sum[k] + best.sum[n - k] + (c.cheap * k + c.dear * (n - k)) as u64 == best.sum[n]
    });
    let k = roots.next().unwrap();
    assert_eq!(roots.next(), None);
    k
}

#[test]
fn both_endpoints_accept_each_policy_but_no_two_interiors_can_share() {
    let ends = boundaries(SMALL as u128, 6);
    assert_eq!(ends.len() - 1, 25);
    assert_eq!(menu_sizes(SMALL as u128, &[6])[0], 25);
    for pair in ends.windows(2) {
        let rank = surrogate([pair[0], pair[1]]);
        check_prices(rank, pair[0], SMALL);
        check_prices(rank, pair[1], SMALL);
    }
    for triple in ends.windows(3) {
        let [a, mark, b] = [triple[0], triple[1], triple[2]];
        let n = conflict(mark) as usize;
        let before = forced(surrogate([a, mark]), n);
        let after = forced(surrogate([mark, b]), n);
        assert_eq!(before + 1, after);
    }
}

#[test]
fn a_shared_policy_outlasts_every_shared_proportion() {
    const LAST: usize = 54;
    let rank = surrogate([(5, 3), (2, 1)]);
    assert_eq!(conflict((7, 4)), LAST as u128 + 1);
    check_prices(rank, (5, 3), LAST);
    check_prices(rank, (2, 1), LAST);
    assert_eq!((forced(rank, 16), forced(rank, 21)), (9, 13));
}
