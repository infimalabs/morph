//! Recover all bins at one length from a forward window of just one bin.

use super::{free_sites, layers};
use morph::polynomial::{div_rem, exact_quotient, sum};

const F: &[i128] = &[-1, -1, 0, 1];
const X: &[i128] = &[0, 1];
const R: &[i128] = &[-1, 0, 1];
const GOLDEN: &[i128] = &[-1, -1, 1];

fn quotient(p: &[i128], factor: &[i128]) -> Vec<i128> {
    exact_quotient(p, factor).unwrap().unwrap()
}

// F^m - D^m has one redundant factor. Add a multiple of the reduced
// law to F before dividing by D: this gives the integral predecessor.
fn filters(m: usize, sites: bool) -> (Vec<i128>, Vec<i128>) {
    let (den, cancel) = if sites { (R, X) } else { (X, &[1, 1][..]) };
    let power = |p: &[i128]| (1..m).fold(p.to_vec(), |a, _| sum(&a, p).unwrap());
    let mut difference = power(F);
    for (a, b) in difference.iter_mut().zip(power(den)) {
        *a -= b;
    }
    let law = quotient(&difference, cancel);
    let mut adjusted = if sites { difference } else { law.clone() };
    if m % 2 == 1 {
        for a in &mut adjusted {
            *a = -*a;
        }
    }
    for (a, b) in adjusted.iter_mut().zip(F) {
        *a += b;
    }
    (law, quotient(&adjusted, den))
}

fn hankel(tape: &[i128], d: usize) -> i128 {
    let mut rows: Vec<_> = tape.windows(d).take(d).map(<[_]>::to_vec).collect();
    morph::determinant_in_place(&mut rows).unwrap()
}

fn apply(filter: &[i128], window: &[i128]) -> i128 {
    filter.iter().zip(window).map(|(a, b)| a * b).sum()
}

const N: usize = 40;

fn bins(table: &[[usize; N]; N], m: usize) -> Vec<[i128; N]> {
    let mut bins = vec![[0; N]; m];
    for (n, row) in table.iter().enumerate() {
        for (j, &count) in row[..=n].iter().enumerate() {
            bins[j % m][n] += count as i128;
        }
    }
    bins
}

#[test]
fn one_bin_reads_every_residue_from_the_same_window() {
    for (sites, counts) in [(true, layers(free_sites)), (false, layers(|l| l / 2 - 1))] {
        for m in 2..=6 {
            let tapes = bins(&counts, m);
            let d = 3 * m - 1;
            let (law, previous) = filters(m, sites);
            let step = if sites { -(m as i128) } else { -1 };
            for tape in &tapes {
                assert!(tape.windows(d + 1).all(|w| apply(&law, w) == 0));
                let initial = hankel(tape, d);
                assert_eq!(initial.abs(), 1);
                assert_eq!(hankel(&tape[1..], d), step * initial);
            }
            if sites && m == 3 {
                assert_eq!([0, 1, 2].map(|r: usize| tapes[r][12]), [34, 34, 21]);
                assert_eq!(previous, [1, -2, -5, -1, 4, 2, 0, -1]);
            }
            // Reduce each power before reading: never extend the source window.
            assert_eq!(previous.len(), d);
            let mut filter = vec![1];
            for back in 1..=m {
                let mut product = vec![0; d + filter.len() - 1];
                for (i, a) in filter.iter().enumerate() {
                    for (b, c) in product[i..].iter_mut().zip(&previous) {
                        *b += a * c;
                    }
                }
                filter = div_rem(&product, &law).unwrap().1;
                for (r, tape) in tapes.iter().enumerate() {
                    let expected = &tapes[(r + m - back) % m];
                    for (n, w) in tape.windows(d).enumerate() {
                        assert_eq!(apply(&filter, w), expected[n], "m={m}, n={n}, bin={r}");
                    }
                }
            }
            assert_eq!(filter, [1]);
        }
    }
}

#[test]
fn residue_differences_lose_only_the_common_golden_counts() {
    let sites = layers(free_sites);
    let together = layers(|l| l / 2 - 1);
    for m in 2..=4 {
        let extra = |sites| quotient(&filters(m, sites).0, GOLDEN);
        let law = sum(&extra(true), &extra(false)).unwrap();
        let order = 6 * (m - 1);
        for (mut tape, other) in bins(&sites, m).into_iter().zip(bins(&together, m)) {
            for (a, b) in tape.iter_mut().zip(other) {
                *a -= b;
            }
            assert!(tape.windows(order + 1).all(|w| apply(&law, w) == 0));
            assert_ne!(hankel(&tape, order), 0);
        }
    }
}

#[cfg(feature = "experimental")]
#[test]
fn the_largest_delay_factor_prices_rewind_not_the_index() {
    use morph::experimental::bridge::smith_polynomial;

    for m in 2..=6 {
        for sites in [true, false] {
            let (law, _) = filters(m, sites);
            for h in 0..=6 {
                let mut delay = vec![0; h + 1];
                delay[h] = 1;
                // Present Z[x]/(C, x^h) on the truncated basis. Reducing C
                // first avoids large intermediate entries in the time matrix.
                let smith = smith_polynomial(&delay, &law).unwrap();
                let mut gain = 1;
                if sites && h > 0 {
                    gain = m as i128;
                    for p in [2, 3, 5] {
                        if m % p == 0 {
                            gain *= (p as i128).pow(((h - 1) / (p - 1)) as u32);
                        }
                    }
                }
                let step = if sites { m as i128 } else { 1 };
                assert_eq!(smith.rank(), h);
                assert_eq!(smith.image_index(), Some(step.pow(h as u32)));
                assert_eq!(smith.image_gain(), gain, "m={m}, h={h}, sites={sites}");
                if sites && m == 3 && h == 4 {
                    assert_eq!(smith.factors(), [1, 1, 9, 9]);
                }
            }
        }
    }
}

#[test]
fn each_missing_early_impulse_is_invisible_on_every_late_phase() {
    for m in 2..=6 {
        let (law, previous) = filters(m, true);
        let d = law.len() - 1;
        for h in 0..=6 {
            // Each row expresses a late reading in the unknown initial window.
            let mut power = vec![0; h + 1];
            power[h] = 1;
            let mut rows = Vec::with_capacity(d);
            for _ in 0..d {
                let mut row = div_rem(&power, &law).unwrap().1;
                row.resize(d, 0);
                rows.push(row);
                power.insert(0, 0);
            }
            for p in [2_i128, 3, 5] {
                let mut q = 1;
                while m as i128 % (q * p) == 0 {
                    q *= p;
                }
                let r = h.min(q as usize - 1);
                // The first r readings fix the first r columns. The first
                // d-r late readings solve the rest even over prime powers.
                let mut minor: Vec<_> = rows[..d - r].iter().map(|row| row[r..].to_vec()).collect();
                assert_ne!(morph::determinant_in_place(&mut minor).unwrap() % p, 0);
                for i in 0..r {
                    // A height-p impulse at i, measured modulo p².
                    let mut response = Vec::with_capacity(2 * d - 1);
                    response.extend(rows.iter().map(|row| p * row[i]));
                    for phase in 0..m {
                        if phase > 0 {
                            for j in 0..d - 1 {
                                response.push(-apply(&law, &response[j..]));
                            }
                            for j in 0..d {
                                response[j] = apply(&previous, &response[j..]);
                            }
                            response.truncate(d);
                        }
                        assert!(response.iter().all(|x| x % (p * p) == 0));
                    }
                }
            }
        }
    }
}
