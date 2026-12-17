//! Small exact FRACTRAN fixtures; None pads a trace after the first failed choice.
use std::collections::BTreeSet;

#[path = "ratio_valuation.rs"]
mod valuation;

type Ratio = (u64, u64);

// Independent oracle: multiply the full positive state, then check integrality.
fn direct<const K: usize>(mut n: u64, program: &[Ratio]) -> [Option<usize>; K] {
    let mut trace = [None; K];
    for choice in &mut trace {
        let next = program.iter().enumerate().find_map(|(i, &(a, b))| {
            let product = n.checked_mul(a).unwrap();
            product.is_multiple_of(b).then(|| (i, product / b))
        });
        let Some((i, value)) = next else { break };
        *choice = Some(i);
        n = value;
    }
    trace
}

// Reduced fractions, d the denominator LCM, initial register r modulo d^K.
// Zero here is a residue of positive inputs, not a FRACTRAN input of zero.
fn from_residue<const K: usize>(mut r: u64, d: u64, program: &[Ratio]) -> [Option<usize>; K] {
    let mut modulus = d.checked_pow(K as u32).unwrap();
    let mut trace = [None; K];
    for choice in &mut trace {
        let Some((i, &(a, b))) = program
            .iter()
            .enumerate()
            .find(|&(_, &(_, b))| r.is_multiple_of(b))
        else {
            break;
        };
        modulus /= d;
        r = ((u128::from(r / b) * u128::from(a)) % u128::from(modulus)) as u64;
        *choice = Some(i);
    }
    trace
}

fn check<const K: usize>(program: &[Ratio], d: u64, least: usize, classes: usize) {
    let full = d.pow(K as u32);
    let period: Vec<_> = (1..=full)
        .map(|n| {
            let predicted = from_residue::<K>(n % full, d, program);
            for m in [n, n + full, n + 11 * full] {
                assert_eq!(predicted, direct::<K>(m, program));
            }
            predicted
        })
        .collect();
    assert_eq!(period.iter().collect::<BTreeSet<_>>().len(), classes);
    // Least cyclic period of the full table (whose repetition is proved).
    let p = (1..=period.len()).find(|&shift| {
        period
            .iter()
            .eq(period.iter().cycle().skip(shift).take(period.len()))
    });
    assert_eq!(p, Some(least));
}

#[test]
fn ratio_horizon_predicts_branch_and_halt_not_final_value() {
    let reciprocal = [(3, 2), (2, 3)];
    check::<0>(&reciprocal, 6, 1, 1);
    check::<1>(&reciprocal, 6, 6, 3);
    check::<3>(&reciprocal, 6, 24, 5);
    check::<4>(&reciprocal, 6, 48, 6);
    check::<3>(&[(1, 4)], 4, 64, 4);
    check::<3>(&[(2, 1)], 1, 1, 1);
    check::<3>(&[], 1, 1, 1);
    // Drop a factor of two from 24: both are zero mod 12. Drop the
    // factor of three: 1 and 9 agree mod 8, but only the latter moves.
    let (a, b) = (Some(0), Some(1));
    assert_eq!(direct::<3>(12, &reciprocal), [a, a, b]);
    assert_eq!(direct::<3>(24, &reciprocal), [a, a, a]);
    assert_eq!(direct::<3>(1, &reciprocal), [None; 3]);
    assert_eq!(direct::<3>(9, &reciprocal), [b, a, b]);
    assert_eq!(direct::<3>(16, &[(1, 4)]), [a, a, None]);
    assert_eq!(direct::<3>(64, &[(1, 4)]), [a, a, a]);
}
