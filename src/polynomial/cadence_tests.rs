#[path = "legal_record_tests.rs"]
mod legal_record_tests;
#[path = "paid_tap_tests.rs"]
mod paid_tap_tests;
#[path = "phase_count_tests.rs"]
mod phase_count_tests;

use crate::polynomial::{Error, alias, cadence, div_rem};
use std::collections::BTreeSet;
use std::vec;

#[test]
fn least_scalar_return_agrees_with_consecutive_powers() {
    for degree in 1..=4 {
        for mut digits in 0..5usize.pow(degree) {
            let mut law = (0..degree)
                .map(|_| {
                    let c = (digits % 5) as i128 - 2;
                    digits /= 5;
                    c
                })
                .collect::<std::vec::Vec<_>>();
            law.push(1);
            for _ in 0..2 {
                let mut power = vec![1];
                let mut first = None;
                assert_eq!(cadence(&law, 0), Ok(None));
                for k in 1..=24 {
                    if first.is_none() {
                        power.insert(0, 0);
                        let Ok((_, next)) = div_rem(&power, &law) else {
                            break;
                        };
                        power = next;
                        if let [scale] = power[..] {
                            first = Some((k, scale));
                        }
                    }
                    assert_eq!(cadence(&law, k), Ok(first), "g={law:?} limit={k}");
                }
                for c in &mut law {
                    *c = -*c;
                }
            }
        }
    }
}

#[test]
fn horizon_does_not_create_a_return_or_require_a_larger_scale() {
    assert_eq!(cadence(&[-1, -1, 1], 1_000_000), Ok(None));
    assert_eq!(cadence(&[-1, -1, 0, 1], 1_000_000), Ok(None));
    // Some, but not all, roots collide. Repeating a root does not add pairs.
    assert_eq!(cadence(&[-1, 0, 0, 0, -1, 1], usize::MAX), Ok(None));
    assert_eq!(cadence(&[1, 0, -2, 0, 1], usize::MAX), Ok(None));
    let huge = [1i128 << 100, -(1i128 << 50), 1];
    assert_eq!(cadence(&huge, 2), Ok(None));
    assert_eq!(cadence(&huge, 12), Err(Error::ArithmeticLimit));
    assert_eq!(cadence(&[i128::MIN, -1], 1), Ok(Some((1, i128::MIN))));
    assert_eq!(cadence(&[i128::MIN, 1], 1), Err(Error::ArithmeticLimit));
    // Both ratios ±i occur, but not at a common scalar before tick four.
    assert_eq!(cadence(&[-1, 1, -1, 1], 3), Ok(None));
    assert_eq!(cadence(&[-1, 1, -1, 1], 4), Ok(Some((4, 1))));
}

#[test]
fn first_scalar_return_includes_ratios_between_distinct_factors() {
    // Φ₅ Φ₈ = (1 + x + x² + x³ + x⁴)(1 + x⁴). A root of each gives a
    // ratio of order 40, attaining φ(40) = 16 = 8²/4.
    let law = [1, 1, 1, 1, 2, 1, 1, 1, 1];
    assert_eq!(cadence(&law, 39), Ok(None));
    assert_eq!(cadence(&law, 40), Ok(Some((40, 1))));
    assert_eq!(alias(&law, 40), Ok(Some(vec![-1, 1])));
}

const REPEATED_ROOT: [i128; 3] = [1, 2, 1];
const DISTINCT_ROOTS: [i128; 3] = [-1, 0, 1];

fn wrapping_snapshots<const N: usize>(
    law: &[i128; 3],
    m: usize,
    [a, b]: [usize; 2],
    ticks: [usize; N],
) -> [[usize; 2]; N] {
    let mut tick = 0;
    let mut state = [a as i128, b as i128];
    ticks.map(|j| {
        assert!(tick <= j);
        while tick < j {
            let (_, r) = div_rem(&[0, state[0], state[1]], law).unwrap();
            state = std::array::from_fn(|i| r.get(i).copied().unwrap_or(0).rem_euclid(m as i128));
            tick += 1;
        }
        state.map(|x| x as usize)
    })
}

fn repeated_taps<const N: usize>(m: usize, start: [usize; 2], ticks: [usize; N]) -> [usize; N] {
    wrapping_snapshots(&REPEATED_ROOT, m, start, ticks).map(|s| s[1])
}

#[test]
fn wrapping_clock_taps_count_clean_continuations() {
    use super::modular::gcd;

    let m = 8;
    for (k, expected) in [(2, 32), (4, 16), (8, 8)] {
        let (mut repeated, mut distinct, mut augmented, mut snapshots) = (
            BTreeSet::new(),
            BTreeSet::new(),
            BTreeSet::new(),
            BTreeSet::new(),
        );
        let ticks = [0, k, 2 * k, 3 * k];
        for a in 0..m {
            for b in 0..m {
                let start = [a, b];
                let tape = repeated_taps(m, start, ticks);
                assert_eq!(
                    tape,
                    ticks.map(|j| {
                        // Every sampled tick is even.
                        (b as i128 - j as i128 * (a as i128 - b as i128)).rem_euclid(m as i128)
                            as usize
                    })
                );
                repeated.insert(tape);
                distinct.insert(wrapping_snapshots(&DISTINCT_ROOTS, m, start, ticks).map(|s| s[1]));
                augmented.insert(repeated_taps(m, start, [0, 1, k, 2 * k, 3 * k]));
                snapshots.insert(wrapping_snapshots(&REPEATED_ROOT, m, start, [k])[0]);
            }
        }
        assert_eq!(repeated.len(), expected);
        assert_eq!(repeated.len(), m * m / gcd(m, k));
        assert_eq!(distinct.len(), m);
        assert_eq!(augmented.len(), m * m);
        assert_eq!(snapshots.len(), m * m);
    }
    let lone = (0..6).map(|a| repeated_taps(6, [a, 1], [3]));
    let pair = (0..6).map(|a| repeated_taps(6, [a, 1], [2, 3]));
    assert_eq!(lone.collect::<BTreeSet<_>>().len(), 6 / gcd(6, 3));
    assert_eq!(pair.collect::<BTreeSet<_>>().len(), 6 / gcd(gcd(6, 2), 3));
}

fn changed_domains<const N: usize>(a: [usize; N], b: [usize; N], domains: [usize; N]) -> u32 {
    a.iter()
        .zip(b)
        .zip(domains)
        .fold(0u32, |bits, ((&x, y), d)| bits | (u32::from(x != y) << d))
        .count_ones()
}

fn domain_tap_bank<const N: usize>(ticks: [usize; N], domains: [usize; N], expected: u32) {
    const M: usize = 6;
    let tapes: [_; M] = std::array::from_fn(|a| repeated_taps(M, [a, 1], ticks));
    let certificate = [2, 3]
        .map(|p| {
            ticks
                .iter()
                .zip(domains)
                .fold(0u32, |bits, (&j, d)| bits | (u32::from(j % p != 0) << d))
                .count_ones()
        })
        .into_iter()
        .min()
        .unwrap();
    let distance = (0..M)
        .flat_map(|a| (a + 1..M).map(move |b| changed_domains(tapes[a], tapes[b], domains)))
        .min()
        .unwrap();
    assert_eq!(certificate, expected);
    assert_eq!(distance, certificate);

    let decode = |reply| {
        let mut candidates = (0..M).filter(|&a| changed_domains(reply, tapes[a], domains) <= 1);
        let first = candidates.next();
        if candidates.next().is_none() {
            first
        } else {
            None
        }
    };
    if distance >= 3 {
        for (a, &tape) in tapes.iter().enumerate() {
            // The successful fixtures use separate failure domains, one per report.
            for i in 0..N {
                for replacement in 0..M {
                    let mut reply = tape;
                    reply[i] = replacement;
                    assert_eq!(decode(reply), Some(a));
                }
            }
        }
    } else {
        // Openings 0 and 2 disagree only on the even ticks. Take the
        // first even tick's entire domain from opening 2, the rest from 0.
        let d = domains[0];
        let reply = std::array::from_fn(|i| tapes[if domains[i] == d { 2 } else { 0 }][i]);
        assert_eq!(changed_domains(reply, tapes[0], domains), 1);
        assert_eq!(changed_domains(reply, tapes[2], domains), 1);
        assert_eq!(decode(reply), None);
    }
}

#[test]
fn wrapping_clock_taps_correct_one_bad_domain() {
    let ticks = [2, 3, 4, 8, 9, 15];
    domain_tap_bank(ticks, [0, 1, 2, 3, 4, 5], 3);
    domain_tap_bank([2, 3, 4, 9, 15], [0, 1, 2, 3, 4], 2);
    domain_tap_bank(ticks, [0, 1, 0, 2, 3, 4], 2);
    domain_tap_bank([1, 5, 7], [0, 1, 2], 3);
}
