use super::{Poly, coxeter, mul, power, power_sums, scaled, trace, unity_lock::quotient};
use morph::polynomial::div_rem;
use std::collections::BTreeSet;

const TURN: [i128; 3] = [1, 1, 1];
const GOLDEN: [i128; 3] = [-1, -1, 1];

fn rem(p: &[i128], law: &[i128]) -> Poly {
    div_rem(p, law).unwrap().1
}

#[test]
fn salem_trace_exchange_keeps_the_exact_rotation_share() {
    let e10 = coxeter(10);
    let e11 = quotient(&coxeter(11), &[1, 1]).unwrap();
    let e12 = quotient(&coxeter(12), &TURN).unwrap();
    for (rung, law) in [(10, e10), (11, e11), (12, e12)] {
        let q = trace(&law);
        let d = q.len() - 1;
        assert_eq!(law.len(), 2 * d + 1);
        assert!(law.iter().eq(law.iter().rev()));
        // Disjoint sign-change intervals and any exact grid roots already
        // exhaust the degree, counting one interval strictly outside [-2, 2].
        const DENOM: i128 = 1_000;
        let v = |i| scaled(&q, i, DENOM);
        assert_ne!(v(-2 * DENOM), 0);
        assert_ne!(v(2 * DENOM), 0);
        assert_ne!(v(3 * DENOM), 0);
        let (mut rotations, mut stretches) = (0, 0);
        let mut previous = v(-2 * DENOM);
        for i in -2 * DENOM + 1..=3 * DENOM {
            let current = v(i);
            if current == 0 || (previous != 0 && previous.signum() != current.signum()) {
                if i <= 2 * DENOM {
                    rotations += 1;
                } else {
                    stretches += 1;
                }
            }
            previous = current;
        }
        assert_eq!((rotations, stretches), (d - 1, 1));

        let sums = power_sums(&law, 12);
        let trace_polynomial_sums = power_sums(&q, 12);
        let (mut previous, mut current) = (vec![2], vec![0, 1]);
        println!(
            "E{rung} Salem factor: T={q:?}; traces={sums:?}; |rotation share| <= {}",
            2 * rotations
        );
        for (n, &sum) in sums.iter().enumerate() {
            let matrix_sum: i128 = power(&law, n).iter().enumerate().map(|(i, c)| c[i]).sum();
            assert_eq!(sum, matrix_sum);
            // D_n(y) = lambda^n + lambda^(-n) in the expanding embedding.
            // Its trace over all roots of T is the companion trace of the law.
            assert_eq!(
                sum,
                previous
                    .iter()
                    .zip(&trace_polynomial_sums)
                    .map(|(a, b)| a * b)
                    .sum()
            );
            let mut share = previous.clone();
            share[0] -= sum;
            println!("  tick {n}: negative rotation share = {share:?} in Z[y]/T at y>2");
            let mut next = vec![0; (current.len() + 1).max(previous.len())];
            next[1..=current.len()].copy_from_slice(&current);
            for (x, p) in next.iter_mut().zip(previous) {
                *x -= p;
            }
            (previous, current) = (current, rem(&next, &q));
        }
    }
}

/// A linear relay that commutes with multiplication by x is determined by the
/// receiver image of source 1. This test uses the unscaled unit packet if it
/// descends to the quotient. In the coprime cases no other packet can descend.
fn unit_packet(source: &[i128], receiver: &[i128]) -> bool {
    rem(source, receiver).is_empty()
}

fn exchange_tick(source: &mut Poly, receiver: &mut Poly, law: &[i128], linked: bool) {
    let step = |s: &[i128], p: &[i128]| rem(&[&[0], s].concat(), p);
    *source = step(source, law);
    *receiver = step(receiver, &TURN);
    if linked {
        let packet = rem(source, &TURN);
        receiver.resize(TURN.len() - 1, 0);
        for (r, a) in receiver.iter_mut().zip(packet) {
            *r += a;
        }
    }
}

fn residues(source: &[i128], modulus: i128, linked: bool) -> BTreeSet<[i128; 2]> {
    let linked = linked && unit_packet(source, &TURN);
    (0..modulus)
        .flat_map(|a| (0..modulus).map(move |b| [a, b]))
        .map(|[a, b]| {
            let (mut carrier, mut partner) = (vec![a, b], vec![]);
            exchange_tick(&mut carrier, &mut partner, source, linked);
            std::array::from_fn(|i| partner.get(i).copied().unwrap_or(0).rem_euclid(modulus))
        })
        .collect()
}

#[test]
fn salem_trace_exchange_only_opens_the_shared_packet() {
    let rung = coxeter(12);
    let core = quotient(&rung, &TURN).unwrap();
    let e8 = coxeter(8);
    let e10 = coxeter(10);
    // These integer remainders are themselves coprime to the irreducible
    // quadratic TURN over Q. No rational intertwiner reaches TURN from them.
    for source in [&core[..], &e8, &e10, &GOLDEN] {
        assert!(!unit_packet(source, &TURN));
    }
    for source in [&rung[..], &TURN] {
        assert!(unit_packet(source, &TURN));
        for k in 0..source.len() - 1 {
            let mut basis = vec![0; k + 1];
            basis[k] = 1;
            let mut advanced = vec![0];
            advanced.extend(&basis);
            let mut local = vec![0];
            local.extend(rem(&basis, &TURN));
            assert_eq!(rem(&rem(&advanced, source), &TURN), rem(&local, &TURN));
        }
    }
    // A source perturbation in its Salem sector is a multiple of TURN. It
    // never reaches the receiver on this channel, even after arbitrary ticks.
    assert_eq!(mul(&core, &TURN), rung);
    let (mut carrier, mut partner) = (TURN.to_vec(), vec![]);
    for _ in 0..12 {
        exchange_tick(&mut carrier, &mut partner, &rung, true);
        assert!(partner.iter().all(|&x| x == 0));
    }
    assert_ne!(carrier, TURN);
    for modulus in [2, 3, 5] {
        let isolated = residues(&rung, modulus, false);
        let salem_only = residues(&core, modulus, true);
        let mixed = residues(&rung, modulus, true);
        let turning_only = residues(&TURN, modulus, true);
        assert_eq!(salem_only, isolated);
        assert_eq!(mixed, turning_only);
        assert_eq!(mixed.len() as i128, modulus * modulus);
        println!(
            "mod {modulus}: new from packet exchange = {:?}; new over rotating control = 0",
            mixed.difference(&isolated).collect::<Vec<_>>()
        );
    }

    // The composite's characteristic law is the product, whether the
    // packet write is enabled or not: the one-way tick is block triangular.
    let pair_sums = power_sums(&mul(&rung, &TURN), 12);
    let source_sums = power_sums(&rung, 12);
    for (n, &sum) in pair_sums.iter().enumerate() {
        for linked in [true, false] {
            let src_rank = rung.len() - 1;
            let matrix_sum: i128 = (0..src_rank + TURN.len() - 1)
                .map(|i| {
                    let mut s: Poly = (0..src_rank).map(|j| i128::from(i == j)).collect();
                    let mut r: Poly = (src_rank..src_rank + TURN.len() - 1)
                        .map(|j| i128::from(i == j))
                        .collect();
                    for _ in 0..n {
                        exchange_tick(&mut s, &mut r, &rung, linked);
                    }
                    if i < src_rank {
                        s.get(i)
                    } else {
                        r.get(i - src_rank)
                    }
                    .copied()
                    .unwrap_or(0)
                })
                .sum();
            assert_eq!(sum, matrix_sum);
        }
    }
    let receiver_sums = power_sums(&TURN, 12);
    assert!(
        pair_sums
            .iter()
            .zip(source_sums.iter().zip(&receiver_sums))
            .all(|(pair, (a, b))| *pair == a + b)
    );
}
