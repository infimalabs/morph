//! Translated pair laws after one synchronous traffic update.

const BLOOM: [[u32; 6]; 2] = [[0, 1, 4, 10, 12, 17], [0, 1, 8, 11, 13, 17]];
const FIRST: [[u32; 6]; 2] = [[0, 2, 5, 11, 13, 18], [0, 2, 9, 12, 14, 18]];
const LAG: u32 = 4;
const RING: u32 = 36;
const PARITY_RING: u32 = 12;
const COEFFICIENTS: [i32; 3] = [1, -1, 1];
const PARITY_LAW_DENOMINATOR: i32 = 96;

fn at(sites: &[u32]) -> u128 {
    sites.iter().fold(0, |row, &site| row | 1 << site)
}

fn rotate(row: u128, n: u32, shift: u32) -> u128 {
    let shift = shift % n;
    ((row << shift) | (row >> (n - shift))) & ((1 << n) - 1)
}

fn traffic(old: u128, n: u32) -> u128 {
    let mut cars = old;
    let mut next = 0;
    while cars != 0 {
        let site = cars.trailing_zeros();
        let ahead = (site + 1) % n;
        let destination = if old & (1 << ahead) == 0 { ahead } else { site };
        next |= 1 << destination;
        cars &= cars - 1;
    }
    next
}

fn pair(row: u128, n: u32, lag: u32) -> [i32; 4] {
    let mut law = [0; 4];
    for site in 0..n {
        let first = (row >> site) & 1;
        let second = (row >> ((site + lag) % n)) & 1;
        law[(2 * first + second) as usize] += 1;
    }
    law
}

fn all_ones(row: u128, n: u32, required: u128) -> i32 {
    (0..n)
        .filter(|&shift| {
            let mask = rotate(required, n, shift);
            row & mask == mask
        })
        .count() as i32
}

// Each feature can be read separately in the same translation ensemble.
// Products use union of required sites, including when the windows overlap.
fn features(row: u128, n: u32, lag: u32) -> [i32; 9] {
    let terms = [1, at(&[0, 1 % n]), at(&[1 % n, 2 % n])];
    std::array::from_fn(|i| {
        let left = terms[i / terms.len()];
        let right = rotate(terms[i % terms.len()], n, lag);
        all_ones(row, n, left | right)
    })
}

fn predict_joint_ones(counts: [i32; 9]) -> i32 {
    counts
        .into_iter()
        .enumerate()
        .map(|(i, count)| {
            count * COEFFICIENTS[i / COEFFICIENTS.len()] * COEFFICIENTS[i % COEFFICIENTS.len()]
        })
        .sum()
}

#[test]
fn traffic_pairs_one_update_separates_bloom_but_not_its_dilation() {
    let initial = BLOOM.map(|sites| at(&sites));
    let triple = at(&[0, 1, LAG]);
    assert_eq!(initial.map(|row| all_ones(row, RING, triple)), [1, 0]);
    for lag in 0..RING {
        let laws = initial.map(|row| pair(row, RING, lag));
        assert_eq!(laws[0], laws[1]);
        assert_eq!(laws[0][2] + laws[0][3], 6);
        assert_eq!(laws[0][1] + laws[0][3], 6);
        for shift in 0..RING {
            assert_eq!(
                initial.map(|row| pair(rotate(row, RING, shift), RING, lag)),
                laws
            );
        }
    }

    let predictions = initial.map(|row| predict_joint_ones(features(row, RING, LAG)));
    assert_eq!(predictions, [0, 1]);
    let first = initial.map(|row| traffic(row, RING));
    assert_eq!(first, FIRST.map(|sites| at(&sites)));
    let mut live = first;
    for tick in 0..=RING {
        assert_eq!(live, first.map(|row| rotate(row, RING, tick)));
        assert_eq!(live.map(|row| pair(row, RING, LAG)[3]), predictions);
        live = live.map(|row| traffic(row, RING));
    }

    let n = 2 * RING;
    let doubled = BLOOM.map(|sites| at(&sites.map(|site| 2 * site)));
    live = doubled;
    for tick in 0..=n {
        assert_eq!(live, doubled.map(|row| rotate(row, n, tick)));
        for lag in 0..n {
            assert_eq!(pair(live[0], n, lag), pair(live[1], n, lag));
        }
        live = live.map(|row| traffic(row, n));
    }
}

#[test]
fn traffic_pairs_fourth_order_is_sufficient_even_with_overlapping_windows() {
    for n in 1..=6 {
        for row in 0..1 << n {
            let next = traffic(row, n);
            assert_eq!(next.count_ones(), row.count_ones());
            for lag in 0..n {
                let predicted = predict_joint_ones(features(row, n, lag));
                assert_eq!(predicted, pair(next, n, lag)[3]);
            }
        }
    }
}

#[test]
fn traffic_pairs_opposite_four_bit_parities_tie_through_order_three() {
    let n = PARITY_RING;
    let fixed_parity = at(&[0, 1, LAG, LAG + 1]);
    let subsets: Vec<_> = (1..1_u128 << n).filter(|s| s.count_ones() <= 3).collect();
    let mut proper = vec![[0; 2]; subsets.len()];
    let mut sizes = [0; 2];
    let mut retained = [[[0; 9]; PARITY_RING as usize]; 2];
    let mut withheld = [[0; PARITY_RING as usize]; 2];
    for row in 0..1_u128 << n {
        let parity = ((row & fixed_parity).count_ones() % 2) as usize;
        sizes[parity] += 1;
        let shifted: [_; PARITY_RING as usize] =
            std::array::from_fn(|shift| rotate(row, n, shift as u32));
        for (&subset, count) in subsets.iter().zip(&mut proper) {
            count[parity] += shifted.iter().filter(|&&r| r & subset == subset).count();
        }
        let next = traffic(row, n);
        for lag in 0..n {
            for (total, count) in retained[parity][lag as usize]
                .iter_mut()
                .zip(features(row, n, lag))
            {
                *total += count;
            }
            withheld[parity][lag as usize] += pair(next, n, lag)[3];
        }
    }
    assert_eq!(sizes, [1 << (n - 1); 2]);
    let total = sizes[0] * n as usize;
    for (&subset, count) in subsets.iter().zip(proper) {
        assert_eq!(count, [total >> subset.count_ones(); 2]);
    }
    assert_eq!(
        retained.map(|by_lag| by_lag.map(predict_joint_ones)),
        withheld
    );
    assert_eq!(
        withheld.map(|counts| counts[LAG as usize] * PARITY_LAW_DENOMINATOR),
        [25, 23].map(|v| v * total as i32)
    );
}
