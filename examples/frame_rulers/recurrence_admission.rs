//! Exact bounded witness: infer the recurrence before consulting the law bank.
use super::exact::{Arithmetic, Q, int};
use morph::determinant_in_place;
use morph::experimental::rank::{InferError, infer};

// Coefficients in ascending order, including the monic term.
const BANK: [(&str, &[i64]); 4] = [
    ("golden", &[-1, -1, 1]),
    ("plastic", &[-1, -1, 0, 1]),
    ("supergolden", &[-1, 0, -1, 1]),
    ("supersilver", &[-1, 0, -2, 1]),
];
const MAX_ORDER: usize = 11;
const TRAIN: usize = 2 * MAX_ORDER;
const LENGTH: usize = TRAIN + 6;

#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Inference(InferError),
    Missing(usize),
    Arithmetic(Arithmetic),
    OutsideBank(Vec<Q>),
    Nonintegral,
    HeldOut {
        tick: usize,
        predicted: Q,
        observed: Q,
    },
}

impl From<Arithmetic> for Refusal {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
}

// Peel known irreducible factors only after inferring the full law.
fn divide(dividend: &[Q], divisor: &[Q]) -> Result<Option<Vec<Q>>, Arithmetic> {
    let Some(degree) = dividend.len().checked_sub(divisor.len()) else {
        return Ok(None);
    };
    let mut remainder = dividend.to_vec();
    let mut quotient = vec![int(0); degree + 1];
    for (i, q) in quotient.iter_mut().enumerate().rev() {
        *q = remainder[i + divisor.len() - 1];
        for (r, &d) in remainder[i..].iter_mut().zip(divisor) {
            *r = r.try_sub(q.try_mul(d)?)?;
        }
    }
    Ok(remainder.iter().all(|&x| x == int(0)).then_some(quotient))
}

fn continuation(law: &[Q], mut initial: Vec<Q>, end: usize) -> Result<Vec<Q>, Arithmetic> {
    let d = law.len() - 1;
    assert_eq!(initial.len(), d);
    while initial.len() < end {
        let sum = law[..d]
            .iter()
            .zip(&initial[initial.len() - d..])
            .try_fold(int(0), |sum, (&x, &y)| sum.try_add(x.try_mul(y)?))?;
        let next = int(0).try_sub(sum)?;
        initial.push(next);
    }
    Ok(initial)
}

#[derive(Debug, PartialEq, Eq)]
struct Fit {
    law: Vec<Q>,
    parts: Vec<(&'static str, Vec<Q>)>,
}

fn admit(
    train: &[Option<i64>],
    bank: &[(&'static str, &[i64])],
    require_integral: bool,
) -> Result<Fit, Refusal> {
    let tape = train
        .iter()
        .enumerate()
        .map(|(i, v)| v.ok_or(Refusal::Missing(i)))
        .collect::<Result<Vec<_>, _>>()?;
    let inferred = infer(&tape, MAX_ORDER).map_err(Refusal::Inference)?;
    let sign = i128::from(*inferred.law.last().unwrap());
    let law: Vec<_> = inferred
        .law
        .into_iter()
        .map(|c| int(sign * i128::from(c)))
        .collect();
    let d = law.len() - 1;
    let mut remainder = law.clone();
    let mut selected = Vec::new();
    let mut columns = Vec::new();
    for &(name, factor) in bank {
        let coeffs: Vec<_> = factor.iter().map(|&c| int(i128::from(c))).collect();
        if let Some(quotient) = divide(&remainder, &coeffs)? {
            remainder = quotient;
            let order = coeffs.len() - 1;
            selected.push((name, order));
            for j in 0..order {
                let mut impulse = vec![int(0); order];
                impulse[j] = int(1);
                columns.push(continuation(&coeffs, impulse, d)?);
            }
        }
    }
    if remainder != [int(1)] {
        return Err(Refusal::OutsideBank(law));
    }
    // This second problem is not recurrence inference: decompose the first d
    // measured words into the already selected, distinct bank components.
    // Monic integer factors give integer impulse columns; rational seeds use
    // exact determinant ratios of this small fixed fixture.
    let mut matrix = vec![vec![0i128; d]; d];
    let mut determinant = |replaced| {
        for (i, row) in matrix.iter_mut().enumerate() {
            for (j, (slot, col)) in row.iter_mut().zip(&columns).enumerate() {
                *slot = if Some(j) == replaced {
                    i128::from(tape[i])
                } else {
                    col[i].parts().0
                };
            }
        }
        determinant_in_place(&mut matrix).ok_or(Arithmetic::WordExhausted)
    };
    let denominator = determinant(None)?;
    let seeds = (0..d)
        .map(|j| Q::try_new(determinant(Some(j))?, denominator))
        .collect::<Result<Vec<_>, _>>()?;
    if require_integral && seeds.iter().any(|x| x.parts().1 != 1) {
        return Err(Refusal::Nonintegral);
    }
    let mut offset = 0;
    let parts = selected
        .into_iter()
        .map(|(name, order)| {
            let part = seeds[offset..offset + order].to_vec();
            offset += order;
            (name, part)
        })
        .collect();
    Ok(Fit { law, parts })
}

fn verify(fit: &Fit, train: &[Option<i64>], held_out: &[Option<i64>]) -> Result<(), Refusal> {
    let d = fit.law.len() - 1;
    let predicted = continuation(
        &fit.law,
        train[..d]
            .iter()
            .map(|v| int(i128::from(v.unwrap())))
            .collect(),
        train.len() + held_out.len(),
    )?;
    for (i, (p, sample)) in predicted
        .into_iter()
        .skip(train.len())
        .zip(held_out)
        .enumerate()
    {
        let tick = train.len() + i;
        let observed = sample
            .map(|v| int(i128::from(v)))
            .ok_or(Refusal::Missing(tick))?;
        if p != observed {
            return Err(Refusal::HeldOut {
                tick,
                predicted: p,
                observed,
            });
        }
    }
    Ok(())
}

// Independent states generate the full tape before the observer sees anything.
fn source(which: usize, seeds: &[i64]) -> [i64; LENGTH] {
    let mut ring = seeds.to_vec();
    std::array::from_fn(|_| {
        let a = ring[0];
        let b = ring[1];
        let next = match which {
            0 | 1 => a + b,
            2 => a + ring[2],
            3 => a + 2 * ring[2],
            _ => unreachable!(),
        };
        ring.rotate_left(1);
        *ring.last_mut().unwrap() = next;
        a
    })
}

#[test]
fn recurrence_admission_discovers_a_subset_and_the_full_bank() {
    let seeds: [&[i64]; 4] = [&[2, -1], &[1, 1, 2], &[1, 0, 3], &[0, 1, -2]];
    for (mask, order) in [(0b0101_u8, 5), (0b1111, 11)] {
        let mut tape = [Some(0); LENGTH];
        let mut expected = Vec::new();
        for (j, (name, seed)) in BANK.iter().zip(seeds).enumerate() {
            if mask & (1 << j) != 0 {
                for (sample, component) in tape.iter_mut().zip(source(j, seed)) {
                    *sample = Some(sample.unwrap() + component);
                }
                expected.push((name.0, seed.iter().map(|&x| int(i128::from(x))).collect()));
            }
        }
        let (train, later) = tape.split_at(TRAIN);
        let fit = admit(train, &BANK, true).unwrap();
        assert_eq!(fit.law.len() - 1, order);
        assert_eq!(fit.parts, expected);
        println!("order={order}; {fit:?}");
        assert_eq!(verify(&fit, train, later), Ok(()));
        assert_eq!(
            admit(train, &BANK[..1], true),
            Err(Refusal::OutsideBank(fit.law.clone()))
        );
        let mut changed = later.to_vec();
        changed[2] = changed[2].map(|m| m + 1);
        assert!(
            matches!(verify(&fit, train, &changed), Err(Refusal::HeldOut { tick, .. }) if tick == TRAIN + 2)
        );
        changed[0] = None;
        assert_eq!(verify(&fit, train, &changed), Err(Refusal::Missing(TRAIN)));
        let mut erased = train.to_vec();
        erased[3] = None;
        assert_eq!(admit(&erased, &BANK, true), Err(Refusal::Missing(3)));
    }
}

#[test]
fn recurrence_admission_preserves_short_ties_and_integrality_refusals() {
    let prefix = [0, 1, 1, 1, 2];
    let compatible: Vec<_> = BANK
        .iter()
        .enumerate()
        .filter_map(|(j, &(name, law))| {
            let trace = source(j, &prefix[..law.len() - 1]);
            (trace[..5] == prefix).then_some((name, trace[5]))
        })
        .collect();
    assert_eq!(compatible, [("plastic", 2), ("supergolden", 3)]);
    assert_eq!(
        admit(&prefix.map(Some), &BANK, true),
        Err(Refusal::Inference(InferError::TooShort))
    );
    let golden = source(0, &[1, 0]);
    let silver = source(3, &[1, 0, 1]);
    let tape: [_; LENGTH] = std::array::from_fn(|i| {
        let sum = golden[i] + silver[i];
        assert_eq!(sum % 2, 0);
        Some(sum / 2)
    });
    assert_eq!(
        admit(&tape[..TRAIN], &BANK, true),
        Err(Refusal::Nonintegral)
    );
    let rational = admit(&tape[..TRAIN], &BANK, false).unwrap();
    assert_eq!(rational.parts[0], ("golden", vec![Q::new(1, 2), int(0)]));
    assert_eq!(verify(&rational, &tape[..TRAIN], &tape[TRAIN..]), Ok(()));
    assert_eq!(
        admit(&[Some(1); TRAIN], &BANK, true),
        Err(Refusal::OutsideBank(vec![int(-1), int(1)]))
    );
    assert!(
        admit(&[Some(0); TRAIN], &BANK, true)
            .unwrap()
            .parts
            .is_empty()
    );
    let mut late_spike = [Some(0); TRAIN];
    late_spike[TRAIN - 1] = Some(1);
    assert_eq!(
        admit(&late_spike, &BANK, true),
        Err(Refusal::Inference(InferError::NoRecurrence))
    );
}

#[test]
fn recurrence_admission_reports_exhaustion_instead_of_rejecting_the_law_bank() {
    let m = i64::MAX;
    let mut tape = [Some(0); TRAIN];
    tape[..4].copy_from_slice(&[Some(m), Some(1), Some(0), Some(m)]);
    // The discrepancy after the first two updates needs a cube of m.
    assert_eq!(
        admit(&tape, &BANK, true),
        Err(Refusal::Inference(InferError::Overflow))
    );
}
