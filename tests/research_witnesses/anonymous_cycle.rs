//! Outcome bit one means minus. Count whole words in units of 4^-N.

// Local observable in order 00, 01, 10, 11. The two effects are (I ± M)/2.
const M: [[i32; 4]; 4] = [[0, 0, 0, 1], [0, 1, 0, 0], [0, 0, -1, 0], [1, 0, 0, 0]];

fn ports(edges: usize, site: usize, n: usize) -> usize {
    let left = (edges >> site) & 1;
    let right = (edges >> ((site + 1) % n)) & 1;
    2 * left + right
}

// Each N-bit edge word supplies one ket of amplitude ±2^(-N/2).
// A minus Bell pair on edge zero reverses the amplitude there for bit one.
fn measured(n: usize, minus_link: bool) -> Vec<i32> {
    let words = 1 << n;
    let mut counts = vec![0; words];
    for bra in 0..words {
        for ket in 0..words {
            let weight = if minus_link && (bra ^ ket) & 1 != 0 {
                -1
            } else {
                1
            };
            for (out, count) in counts.iter_mut().enumerate() {
                let mut term = weight;
                for i in 0..n {
                    let a = ports(bra, i, n);
                    let b = ports(ket, i, n);
                    let sign = if out & (1 << i) == 0 { 1 } else { -1 };
                    term *= i32::from(a == b) + sign * M[a][b];
                }
                *count += term;
            }
        }
    }
    counts
}

fn sampled(n: usize, shared_ties: bool) -> Vec<i32> {
    let mut counts = vec![0; 1 << n];
    for edges in 0..1 << n {
        for coins in 0..1 << n {
            let mut out = 0;
            for i in 0..n {
                let bit = match ports(edges, i, n) {
                    1 => 0,
                    2 => 1,
                    _ if shared_ties => usize::from(matches!(ports(coins, i, n), 1 | 2)),
                    _ => (coins >> i) & 1,
                };
                out |= bit << i;
            }
            counts[out] += 1;
        }
    }
    counts
}

fn moment(counts: &[i32], mask: usize) -> i32 {
    counts
        .iter()
        .enumerate()
        .map(|(out, &count)| {
            if (out & mask).count_ones().is_multiple_of(2) {
                count
            } else {
                -count
            }
        })
        .sum()
}

// Cut at an omitted site, then count consecutive selected sites along the path.
fn path_prediction(mask: usize, n: usize, total: i32) -> i32 {
    let gap = mask.trailing_ones() as usize;
    let mut odd = false;
    let mut value = total;
    for step in 1..=n {
        if mask & (1 << ((gap + step) % n)) != 0 {
            odd = !odd;
            if !odd {
                value /= -4;
            }
        } else if odd {
            return 0;
        }
    }
    value
}

// Two adjacent comparisons see three labels. Pay for both private tie coins.
fn rank_disagreements(labels: usize) -> i32 {
    let mut count = 0;
    for a in 0..labels {
        for b in 0..labels {
            for c in 0..labels {
                for coins in 0..4 {
                    let first = a < b || (a == b && coins & 1 != 0);
                    let second = b < c || (b == c && coins & 2 != 0);
                    count += i32::from(first != second);
                }
            }
        }
    }
    count
}

#[test]
fn anonymous_cycle_hides_one_product_but_not_from_two_link_bits() {
    assert_eq!(rank_disagreements(2), 20); // out of 32
    assert_eq!(rank_disagreements(4), 168); // out of 256
    for n in [4, 6] {
        let total = 1 << (2 * n);
        let full = (1 << n) - 1;
        let private = sampled(n, false);
        let plus = measured(n, false);
        let minus = measured(n, true);
        assert_eq!(plus, sampled(n, true));
        for mask in 0..full {
            let expected = path_prediction(mask, n, total);
            for counts in [&private, &plus, &minus] {
                assert_eq!(moment(counts, mask), expected, "n={n}, mask={mask:b}");
            }
        }
        let base = if n == 4 { total / 8 } else { -total / 32 };
        assert_eq!(moment(&private, full), base);
        assert_eq!(moment(&plus, full), base + 2 * (total >> n));
        assert_eq!(moment(&minus, full), base - 2 * (total >> n));
    }
}
