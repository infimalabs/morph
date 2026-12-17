//! Equal-total pulse trains and the lattice walks in their permanent reads.
use morph::{
    polynomial::{FactorOrder, exact_quotient, factor_order},
    ring::Plastic,
};
use std::collections::BTreeMap;
use std::f64::consts::{E, LN_2, PI};

const PLASTIC: &[i64] = &[1, 0, -1, -1]; // 1-z²-z³ (causal delay)
pub(super) const SIGN: &[i64] = &[1, 1];
const QUARTER: &[i64] = &[1, 0, 1];
pub(super) const SIXTH: &[i64] = &[1, -1, 1];
const TENTH: &[i64] = &[1, -1, 1, -1, 1];
const SHORT: &[usize] = &[2, 3];
const TICKS: usize = 32;
type Tape = [i64; TICKS];
pub(super) type State = [i64; 4];
const ZERO: State = [0; 4];

pub(super) fn divide<const N: usize>(tape: [i64; N], divisor: &[i64]) -> [i64; N] {
    let divisor: Vec<_> = divisor.iter().copied().map(i128::from).collect();
    let quotient = exact_quotient(&tape.map(i128::from), &divisor)
        .expect("checked polynomial division")
        .expect("nonzero polynomial remainder");
    let mut padded = [0; N];
    for (out, coefficient) in padded.iter_mut().zip(quotient) {
        *out = i64::try_from(coefficient).unwrap();
    }
    padded
}

fn add_pulses(tape: &mut Tape, delay: usize, positions: &[usize], weight: i64) {
    for &t in positions {
        tape[delay + t] += weight;
    }
}

fn add(a: State, b: State) -> State {
    std::array::from_fn(|i| a[i] + b[i])
}

fn advance(state: State, law: &[i64]) -> State {
    let rank = law.len() - 1;
    let overflow = state[rank - 1];
    let mut out = [0; 4];
    for i in 0..rank {
        out[i] = -overflow * law[i];
        if i != 0 {
            out[i] += state[i - 1];
        }
    }
    out
}

pub(super) fn read(tape: &[i64], law: &[i64]) -> State {
    tape.iter().rev().fold(ZERO, |state, &digit| {
        add(advance(state, law), [digit, 0, 0, 0])
    })
}

fn unit() -> State {
    [1, 0, 0, 0]
}

fn steps<const N: usize>(law: &[i64]) -> [State; N] {
    let mut state = unit();
    let orbit = std::array::from_fn(|_| {
        let current = state;
        state = advance(state, law);
        current
    });
    assert_eq!(state, unit());
    orbit
}

fn split_replay() {
    let cases: &[(&[usize], &[&[i64]])] = &[
        (&[1, 5], &[SIXTH]),
        (&[3, 4, 5], &[QUARTER]),
        (&[1, 6, 10], &[SIGN, SIXTH, TENTH]),
        (SHORT, &[]),
    ];
    let choices = [
        (0, 1),
        (2, 1),
        (1, -1),
        (1, 1),
        (5, 1),
        (8, -1),
        (11, 1),
        (13, -1),
        (18, 1),
    ];
    for &(route, factors) in cases {
        let mut denominator = [0; TICKS];
        denominator[0] = 1;
        add_pulses(&mut denominator, 0, route, -1);
        let mut cofactor = divide(denominator, PLASTIC);
        for factor in factors {
            cofactor = divide(cofactor, factor);
        }
        assert_eq!(cofactor[0], 1);
        assert!(cofactor[1..].iter().all(|&x| x == 0));

        // Both traces use nonnegative unit pulses. The sign only swaps which
        // trace uses the longer route. Arrival times may overlap.
        let (mut first, mut second) = ([0; TICKS], [0; TICKS]);
        for (delay, sign) in choices {
            let (a, b) = if sign > 0 {
                (route, SHORT)
            } else {
                (SHORT, route)
            };
            add_pulses(&mut first, delay, a, 1);
            add_pulses(&mut second, delay, b, 1);
        }
        let difference = std::array::from_fn(|i| first[i] - second[i]);
        let quotient = divide(difference, PLASTIC);
        if factors.is_empty() {
            assert_eq!(quotient, [0; TICKS]);
        }
        for &factor in factors {
            let mut register_sum = ZERO;
            for (delay, sign) in choices {
                let step = (0..delay).fold(unit(), |s, _| advance(s, factor));
                register_sum = add(register_sum, step.map(|x| sign * x));
            }
            assert_eq!(read(&quotient, factor), register_sum);
            println!("lags {route:?}, factor {factor:?}: signed register sum {register_sum:?}");
        }
    }

    // One root expansion, then two independent children whose outputs overlap.
    let mut root = [0; TICKS];
    root[0] = 1;
    let refine = |mut tape: Tape, at| {
        tape[at] -= 1;
        add_pulses(&mut tape, at, SHORT, 1);
        tape
    };
    let parent = refine(root, 0);
    let first = refine(refine(parent, 2), 3);
    assert_eq!(first, refine(refine(parent, 3), 2));
    let q = divide(std::array::from_fn(|i| first[i] - root[i]), PLASTIC);
    let mut expected = [0; TICKS];
    add_pulses(&mut expected, 0, &[0, 2, 3], -1);
    assert_eq!(q, expected);
    assert_eq!(first[5], 2);
    println!(
        "nested and disjoint edits preserve the root discounted total; overlapping tick 5 has two pulses"
    );
}

#[cfg_attr(test, test)]
fn first_differing_read() {
    const LONG: &[usize] = &[1, 5];
    let route = |branches: &[&[usize]]| {
        let mut tape = [0; TICKS];
        for (&branch, tick) in branches.iter().zip([0, 2, 3]) {
            add_pulses(&mut tape, tick, branch, 1);
        }
        tape
    };
    let parity = |tape: &Tape| {
        tape.chunks_exact(2)
            .map(|pair| pair[0] - pair[1])
            .sum::<i64>()
    };
    // Independent exact evaluation in Z[ρ], using 1/ρ = ρ² − 1.
    let derivative = |tape: &Tape, order| {
        tape.iter().enumerate().skip(order).rev().fold(
            Plastic::default(),
            |value, (tick, &count)| {
                let digit = (0..order).fold(i128::from(count), |c, j| c * (tick - j) as i128);
                let mut next = value.checked_mul(Plastic([-1, 0, 1])).unwrap();
                next.0[0] += digit;
                next
            },
        )
    };
    let factor: Vec<_> = PLASTIC.iter().copied().map(i128::from).collect();
    for (a, b, order, count) in [
        (route(&[LONG]), route(&[SHORT]), 1, 2),
        (
            route(&[LONG, SHORT, SHORT]),
            route(&[SHORT, LONG, LONG]),
            2,
            6,
        ),
    ] {
        let difference: [i128; TICKS] = std::array::from_fn(|i| i128::from(a[i] - b[i]));
        assert_eq!(
            factor_order(&difference, &factor),
            Ok(FactorOrder::Finite {
                order,
                cofactor: vec![0, 1, -1],
            })
        );
        for j in 0..order {
            assert_eq!(derivative(&a, j), derivative(&b, j));
        }
        assert_ne!(derivative(&a, order), derivative(&b, order));
        assert_eq!([a.iter().sum::<i64>(), b.iter().sum()], [count; 2]);
        assert_eq!([parity(&a), parity(&b)], [-2, 0]);
        println!("same {count} arrivals; first differing derivative {order}; parity -2 vs 0");
    }
    let a = route(&[LONG, SHORT, SHORT]);
    let b = route(&[LONG, SHORT, SHORT]);
    let difference: [i128; TICKS] = std::array::from_fn(|i| i128::from(a[i] - b[i]));
    assert_eq!(factor_order(&difference, &factor), Ok(FactorOrder::Zero));
}

fn census(orbit: &[State], rank: u32, ticks: u32, expected_counts: &[usize]) -> (f64, f64) {
    let mut counts = BTreeMap::from([(ZERO, 1_u128)]);
    let entropy = |counts: &BTreeMap<State, u128>, k: u32| {
        let total = (orbit.len() as u128).pow(k) as f64;
        counts.values().fold(0.0, |h, &n| {
            let p = n as f64 / total;
            h - p * p.log2()
        })
    };
    let mut before = 0.0;
    for k in 1..=ticks {
        let mut next = BTreeMap::new();
        for (state, n) in counts {
            for &step in orbit {
                *next.entry(add(state, step)).or_default() += n;
            }
        }
        if let Some(&expected) = expected_counts.get(k as usize - 1) {
            assert_eq!(next.len(), expected);
            println!("rank {rank}, k={k}: {expected} reachable residues");
        }
        assert!(next.len() <= (2 * k as usize + 1).pow(rank));
        assert_eq!(
            next.keys().flatten().map(|&x| x.unsigned_abs()).max(),
            Some(u64::from(k))
        );
        if k + 1 == ticks {
            before = entropy(&next, k);
        }
        counts = next;
    }
    let h = entropy(&counts, ticks);
    println!(
        "rank {rank}, k={ticks}: {} states; H={h:.8} bits; step information={:.8} bits",
        counts.len(),
        h - before
    );
    (h, h - before)
}

fn random_index(state: &mut u64, n: u64) -> usize {
    // SplitMix64 with rejection rather than a biased modulo reduction.
    let limit = u64::MAX - u64::MAX % n;
    loop {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        if z < limit {
            return (z % n) as usize;
        }
    }
}

fn returns(orbit: &[State]) -> [u32; 3] {
    let mut rng = 0x7365_6564_5f72_696d;
    let mut returned = [0; 3];
    for _ in 0..4096 {
        let mut state = ZERO;
        for tick in 1..=512 {
            state = add(state, orbit[random_index(&mut rng, orbit.len() as u64)]);
            if state == ZERO {
                for (n, bound) in returned.iter_mut().zip([32, 128, 512]) {
                    *n += u32::from(tick <= bound);
                }
                break;
            }
        }
    }
    returned
}

fn walk_replay() {
    let sign = steps::<2>(SIGN);
    let sixth = steps::<6>(SIXTH);
    let tenth = steps::<10>(TENTH);
    for (rank, orbit, ticks, prefix) in [
        (1, sign.as_slice(), 100, &[][..]),
        (2, sixth.as_slice(), 48, &[][..]),
        (4, tenth.as_slice(), 20, &[10, 51, 180, 501][..]),
    ] {
        let (h, information) = census(orbit, rank, ticks, prefix);
        let k = f64::from(ticks);
        let reference = match rank {
            1 => (2.0 * PI * E * k).log2() / 2.0 - 1.0,
            2 => (2.0 * PI * E * k / 3.0_f64.sqrt()).log2(),
            _ => 2.0 * (PI * E * k).log2() - (125.0_f64.sqrt() / 4.0).log2(),
        };
        if rank <= 2 {
            assert!((h - reference).abs() < 0.002);
        }
        assert!((information / (f64::from(rank) / (2.0 * k * LN_2)) - 1.0).abs() < 0.05);
        println!("rank {rank}: asymptotic entropy {reference:.8} bits");
        let positive = orbit[0];
        let negative = orbit[orbit.len() / 2];
        for (i, &step) in orbit.iter().enumerate() {
            // For uniform hidden phase this permutation preserves the entire
            // step law, conditional on either sign.
            assert_eq!(step.map(|x| -x), orbit[(i + orbit.len() / 2) % orbit.len()]);
        }
        let aligned = (0..ticks).fold(ZERO, |acc, _| add(acc, positive));
        assert_eq!(aligned, [i64::from(ticks), 0, 0, 0]);
        assert_eq!(returns(&[positive]), [0; 3]);
        println!(
            "rank {rank}: return by 32/128/512 (of 4096): uniform {:?}; biased 3:1 on one axis {:?}; aligned none",
            returns(orbit),
            returns(&[positive, positive, positive, negative])
        );
    }
}

fn cascade() {
    fn alternating(input: Tape) -> Tape {
        let mut state = 0;
        input.map(|u| {
            state = u - state;
            state
        })
    }
    let mut long = [0; TICKS];
    add_pulses(&mut long, 0, &[1, 5], 1);
    let long = alternating(alternating(long));
    assert_eq!(long[..7], [0, 1, -2, 3, -4, 6, -8]);
    for (t, &value) in long.iter().enumerate().skip(5) {
        let signed = if t % 2 == 0 { -1 } else { 1 };
        assert_eq!(value, signed * (2 * t as i64 - 4));
    }
    let mut short = [0; TICKS];
    add_pulses(&mut short, 0, SHORT, 1);
    let short = alternating(alternating(short));
    assert_eq!(
        short,
        std::array::from_fn(|t| if t < 2 {
            0
        } else if t % 2 == 0 {
            1
        } else {
            -1
        })
    );
    let tap = |tape: Tape| {
        std::array::from_fn::<_, TICKS, _>(|i| tape[i] + if i == 0 { 0 } else { tape[i - 1] })
    };
    assert_eq!(
        tap(long)[5..],
        std::array::from_fn::<_, { TICKS - 5 }, _>(|i| if i % 2 == 0 { 2 } else { -2 })
    );
    println!(
        "double-pole long {:?}; short {:?}; tap 1+z removes linear growth",
        &long[..8],
        &short[..8]
    );
}

pub(super) fn report() {
    split_replay();
    first_differing_read();
    walk_replay();
    cascade();
}
