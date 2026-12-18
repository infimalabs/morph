//! Small integer indicator matrices, separate from the shared-digit formula.

const CLOCK: usize = 12;
const TAPS: [usize; 4] = [1, 2, 3, 6];
const DIGITS: [(usize, usize); 3] = [(2, 1), (2, 2), (3, 1)]; // (radix, one-based depth)
const EPS: f64 = 1e-12;

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn tapes<const K: usize>(
    m: usize,
    taps: [usize; K],
    states: impl Iterator<Item = usize>,
) -> Vec<[usize; K]> {
    states.map(|x| taps.map(|j| j * x % m)).collect()
}

fn project(row: &[usize], cut: usize) -> Vec<usize> {
    row.iter()
        .enumerate()
        .filter_map(|(i, &v)| (cut & (1 << i) != 0).then_some(v))
        .collect()
}

fn direct_cut<const K: usize>(words: &[[usize; K]], left: usize) -> (usize, usize, usize) {
    let mut rows = Vec::new();
    let mut cols = Vec::new();
    let mut matrix = [[0_i64; CLOCK]; CLOCK];
    fn index(alphabet: &mut Vec<Vec<usize>>, label: Vec<usize>) -> usize {
        if let Some(i) = alphabet.iter().position(|r| *r == label) {
            i
        } else {
            alphabet.push(label);
            alphabet.len() - 1
        }
    }
    for word in words {
        let i = index(&mut rows, project(word, left));
        let j = index(&mut cols, project(word, !left));
        matrix[i][j] = 1; // repeated openings do not change the indicator
    }
    // Apply exact row operations over Q on these tiny matrices, retaining
    // integer rows by multiplying through the pivot. Zero rows need no work.
    let mut rank = 0;
    for j in 0..cols.len() {
        let Some(pivot) = (rank..rows.len()).find(|&i| matrix[i][j] != 0) else {
            continue;
        };
        matrix.swap(rank, pivot);
        let (head, rest) = matrix[..rows.len()].split_at_mut(rank + 1);
        let basis = &head[rank];
        for row in rest.iter_mut().filter(|r| r[j] != 0) {
            let coefficient = row[j];
            for (entry, &pivot) in row[j..cols.len()].iter_mut().zip(&basis[j..cols.len()]) {
                *entry = basis[j] * *entry - coefficient * pivot;
            }
        }
        rank += 1;
    }
    (rows.len(), cols.len(), rank)
}

fn closed_cut(modulus: usize, taps: &[usize], mask: usize) -> usize {
    let projected_gcd = |mask| {
        taps.iter()
            .enumerate()
            .filter_map(|(i, &j)| (mask & (1 << i) != 0).then_some(j))
            .fold(modulus, gcd)
    };
    modulus * projected_gcd(usize::MAX) / (projected_gcd(mask) * projected_gcd(!mask))
}

fn readers(taps: &[usize], radix: usize, depth: usize) -> usize {
    let required = radix.pow(depth as u32);
    taps.iter().enumerate().fold(0, |mask, (i, &j)| {
        let order = CLOCK / gcd(CLOCK, j);
        mask | (usize::from(order.is_multiple_of(required)) << i)
    })
}

fn digit_readers(taps: &[usize]) -> [(usize, usize); DIGITS.len()] {
    DIGITS.map(|(radix, depth)| (radix, readers(taps, radix, depth)))
}

#[test]
fn cyclic_placement_exact_cuts_and_missing_opening() {
    let words = tapes(CLOCK, TAPS, 0..CLOCK);
    let digit_sites = digit_readers(&TAPS);
    for left in 1..(1 << TAPS.len()) - 1 {
        let (_, _, rank) = direct_cut(&words, left);
        assert_eq!(rank, closed_cut(CLOCK, &TAPS, left));
        assert_eq!(
            rank,
            digit_sites
                .iter()
                .filter(|(_, sites)| sites & left != 0 && sites & !left != 0)
                .map(|(p, _)| p)
                .product()
        );
    }
    // Check the local relabelings on every pair of literal openings.
    for (x, word) in words.iter().enumerate() {
        for (y, other) in words.iter().enumerate() {
            for (site, (&a, &b)) in word.iter().zip(other).enumerate() {
                let same_digits =
                    DIGITS
                        .into_iter()
                        .zip(digit_sites)
                        .all(|((p, depth), (_, sites))| {
                            let place = p.pow((depth - 1) as u32);
                            sites & (1 << site) == 0 || x / place % p == y / place % p
                        });
                assert_eq!(a == b, same_digits);
            }
        }
    }
    let gaps = [1, 2, 1]; // sites at 0, 1, 3, 4
    let ranks = std::array::from_fn::<_, 3, _>(|i| direct_cut(&words, (2 << i) - 1).2);
    assert_eq!(ranks, [12, 4, 2]);
    let price: f64 = gaps
        .into_iter()
        .zip(ranks)
        .map(|(w, r)| f64::from(w) * (r as f64).log2())
        .sum();
    assert!((price - (7.0 + 3_f64.log2())).abs() < EPS);

    let reduced = [2, 6]; // both taps forget the same order-2 subgroup
    assert_eq!(
        direct_cut(&tapes(CLOCK, reduced, 0..CLOCK), 1).2,
        closed_cut(CLOCK, &reduced, 1)
    );
    let crt = [2, 3];
    assert_eq!(direct_cut(&tapes(6, crt, 0..6), 1), (3, 2, 1));
    assert_eq!(direct_cut(&tapes(6, crt, 1..6), 1), (3, 2, 2));
    println!(
        "mod 12 line: cuts {ranks:?}, price 7 + log2(3); mod 6 CRT puncture: same alphabets (3,2), rank 1 -> 2"
    );
}

// Only the fixtures' placements are needed: a base line plus at most
// one elevated point. The hull uses at most the two extreme base sites.
fn placed_price(taps: &[usize], points: &[[f64; 2]]) -> f64 {
    digit_readers(taps)
        .into_iter()
        .filter(|(_, sites)| *sites != 0)
        .map(|(radix, sites)| {
            let mut base = points
                .iter()
                .enumerate()
                .filter(|(i, xy)| sites & (1 << i) != 0 && xy[1] == 0.0)
                .map(|(_, xy)| xy[0]);
            let first = base.next().unwrap();
            let (lo, hi) = base.fold((first, first), |(lo, hi), x| (lo.min(x), hi.max(x)));
            let above = points
                .iter()
                .enumerate()
                .find(|(i, xy)| sites & (1 << i) != 0 && xy[1] > 0.0);
            let half_perimeter = match above {
                None => hi - lo,
                Some((_, &[x, y])) => ((hi - lo) + (x - lo).hypot(y) + (x - hi).hypot(y)) / 2.0,
            };
            half_perimeter * (radix as f64).log2()
        })
        .sum()
}

fn domain_distance<const K: usize>(words: &[[usize; K]], domains: [usize; K]) -> u32 {
    let mut distance = u32::MAX;
    for (i, a) in words.iter().enumerate() {
        for b in &words[..i] {
            let domains = a
                .iter()
                .zip(b)
                .zip(domains)
                .fold(0_u32, |bits, ((u, v), d)| {
                    bits | if u != v { 1 << d } else { 0 }
                });
            distance = distance.min(domains.count_ones());
        }
    }
    distance
}

#[test]
fn cyclic_placement_hull_and_fault_domains_are_separate() {
    let sites = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let base = placed_price(&TAPS[..3], &sites);
    for x in [0.0_f64, 0.5, 1.0, 1.25, 3.0] {
        let price = placed_price(&TAPS, &[sites[0], sites[1], sites[2], [x, 0.0]]);
        let a = x.max(1.0);
        assert!((price - (1.0 + 3_f64.log2() + (a + 1.0 + a.hypot(1.0)) / 2.0)).abs() < EPS);
        assert_eq!((price - base).abs() < EPS, x <= 1.0);
    }
    assert_eq!(
        domain_distance(&tapes(CLOCK, [1, 2, 3], 0..CLOCK), [0, 1, 2]),
        2
    );
    assert_eq!(
        domain_distance(&tapes(CLOCK, TAPS, 0..CLOCK), [0, 1, 2, 3]),
        2
    );

    let span = [[0.0, 0.0], [2.0, 0.0], [1.0, 0.0]];
    let old = placed_price(&[1, 1], &span[..2]);
    let middle = placed_price(&[1, 1, 1], &span);
    assert!((old - 2.0 * (CLOCK as f64).log2()).abs() < EPS);
    assert!((old - middle).abs() < EPS);
    let codes = tapes(CLOCK, [1, 1, 1], 0..CLOCK);
    assert_eq!(domain_distance(&tapes(CLOCK, [1, 1], 0..CLOCK), [0, 1]), 2);
    assert_eq!(domain_distance(&codes, [0, 1, 2]), 3);
    assert_eq!(domain_distance(&codes, [0, 1, 0]), 2);
    for (opening, code) in codes.iter().enumerate() {
        for i in 0..code.len() {
            for v in 0..CLOCK {
                let mut reply = *code;
                reply[i] = v;
                let compatible: Vec<_> = codes
                    .iter()
                    .enumerate()
                    .filter_map(|(x, candidate)| {
                        (candidate
                            .iter()
                            .zip(reply)
                            .filter(|(a, b)| **a != *b)
                            .count()
                            <= 1)
                            .then_some(x)
                    })
                    .collect();
                assert_eq!(compatible, [opening]);
            }
        }
    }
    println!(
        "low-only relocation: price rises after s=1, distance stays 2; independent midpoint: same price, distance 2 -> 3 (copy stays 2)"
    );
}
