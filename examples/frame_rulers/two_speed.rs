//! Two prepared runs through one merged port; the second doubles every transit.
//!
//! Polynomials are coefficient vectors, constant term first, without trailing
//! zeros; the empty vector is zero. `z` is one emitter tick of delay.

type Poly = Vec<i64>;

const SHORT: [usize; 2] = [2, 3];
const LONG: [usize; 2] = [1, 5];

fn trim(mut p: Poly) -> Poly {
    while p.last() == Some(&0) {
        p.pop();
    }
    p
}

fn add_at(p: &mut Poly, tick: usize, count: i64) {
    if p.len() <= tick {
        p.resize(tick + 1, 0);
    }
    p[tick] += count;
}

/// Event routing, kept apart from the algebra: each launch of `count` at tick
/// `s` sends that count along both paths of its branch, transits times `speed`.
fn route(short: &[i64], long: &[i64], speed: usize) -> Poly {
    let mut port = Vec::new();
    for (train, paths) in [(short, SHORT), (long, LONG)] {
        for (s, &count) in train.iter().enumerate() {
            for d in paths {
                add_at(&mut port, s + speed * d, count);
            }
        }
    }
    trim(port)
}

fn word(paths: [usize; 2], speed: usize) -> Poly {
    let mut w = Vec::new();
    for d in paths {
        add_at(&mut w, speed * d, 1);
    }
    w
}

fn mul(a: &[i64], b: &[i64]) -> Poly {
    let mut p = vec![0; (a.len() + b.len()).saturating_sub(1)];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            p[i + j] += x * y;
        }
    }
    trim(p)
}

fn sub(a: &[i64], b: &[i64]) -> Poly {
    let mut p = a.to_vec();
    for (i, &y) in b.iter().enumerate() {
        add_at(&mut p, i, -y);
    }
    trim(p)
}

fn dilate(p: &[i64]) -> Poly {
    let mut d = Vec::new();
    for (i, &c) in p.iter().enumerate() {
        add_at(&mut d, 2 * i, c);
    }
    trim(d)
}

/// The determinant of the two runs' branch words, `S1 L2 − L1 S2`.
fn determinant(first: [Poly; 2], second: [Poly; 2]) -> Poly {
    let [s1, l1] = first;
    let [s2, l2] = second;
    sub(&mul(&s1, &l2), &mul(&l1, &s2))
}

#[derive(Debug, PartialEq)]
enum Refusal {
    /// No finite integer trains give both records.
    Remainder,
    /// The only integer trains giving both records have a negative count.
    Negative,
}
use Refusal::{Negative, Remainder};

/// Exact division by a divisor whose lowest nonzero coefficient is one: causal
/// long division never leaves the integers, and a finite quotient leaves no remainder.
fn divide(n: &[i64], d: &[i64]) -> Result<Poly, Refusal> {
    let shift = d.iter().position(|&c| c != 0).expect("nonzero divisor");
    assert_eq!(d[shift], 1);
    let d = &d[shift..];
    if n.is_empty() {
        return Ok(Vec::new());
    }
    if n.len() < shift + d.len() || n[..shift].iter().any(|&c| c != 0) {
        return Err(Remainder);
    }
    let mut rest = n[shift..].to_vec();
    let mut q = vec![0; rest.len() + 1 - d.len()];
    for i in 0..q.len() {
        q[i] = rest[i];
        for (j, &c) in d.iter().enumerate() {
            rest[i + j] -= q[i] * c;
        }
    }
    if rest.iter().any(|&c| c != 0) {
        return Err(Remainder);
    }
    Ok(trim(q))
}

/// Cramer's rule over Z[z] from the normal record `u` and the doubled-transit
/// record `w`: Δ·A = L(z²)U − L·W and Δ·B = S·W − S(z²)U.
fn recover(u: &[i64], w: &[i64]) -> Result<(Poly, Poly), Refusal> {
    let (s1, l1) = (word(SHORT, 1), word(LONG, 1));
    let (s2, l2) = (word(SHORT, 2), word(LONG, 2));
    let delta = determinant([s1.clone(), l1.clone()], [s2.clone(), l2.clone()]);
    let short = divide(&sub(&mul(&l2, u), &mul(&l1, w)), &delta)?;
    let long = divide(&sub(&mul(&s1, w), &mul(&s2, u)), &delta)?;
    if short.iter().chain(&long).any(|&c| c < 0) {
        return Err(Negative);
    }
    Ok((short, long))
}

fn runs(short: &[i64], long: &[i64]) -> (Poly, Poly) {
    (route(short, long, 1), route(short, long, 2))
}

// Two shorts at 0 and 4 against two longs at 1 and 2.
const SHORTS: [i64; 5] = [1, 0, 0, 0, 1];
const LONGS: [i64; 3] = [0, 1, 1];

#[test]
fn determinant_starts_at_delay_four() {
    let first = [word(SHORT, 1), word(LONG, 1)];
    let doubled = [word(SHORT, 2), word(LONG, 2)];
    let delta = determinant(first.clone(), doubled);
    assert_eq!(delta, [0, 0, 0, 0, 1, 0, 0, -1, 0, -1, 0, -1, 1, 1]);
    // Equal speeds, or a delay only at the receiver, give no second equation.
    assert!(determinant(first.clone(), first.clone()).is_empty());
    for d in 1..=4 {
        let late = first.clone().map(|w| [vec![0; d], w].concat());
        assert!(determinant(first.clone(), late).is_empty());
    }
}

#[test]
fn collision_ties_once_and_separates_at_doubled_transit() {
    let (u_short, w_short) = runs(&SHORTS, &[]);
    let (u_long, w_long) = runs(&[], &LONGS);
    assert_eq!(u_short, u_long);
    assert_eq!(u_short, [0, 0, 1, 1, 0, 0, 1, 1]);
    assert_eq!(w_short, [0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 1]);
    assert_eq!(w_long, [0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1]);
    assert_eq!(
        recover(&u_short, &w_short),
        Ok((SHORTS.to_vec(), Vec::new()))
    );
    assert_eq!(recover(&u_long, &w_long), Ok((Vec::new(), LONGS.to_vec())));

    // Overlapping mixed trains with repeated counts at one tick.
    let (short, long) = (vec![2, 0, 0, 1], vec![0, 1, 0, 0, 3]);
    let (u, w) = runs(&short, &long);
    assert_eq!(recover(&u, &w), Ok((short, long)));
}

#[test]
fn routed_box_is_recovered_only_with_the_second_run() {
    const TICKS: usize = 6;
    let train = |mask: usize| trim((0..TICKS).map(|i| (mask >> i & 1) as i64).collect());
    let mut first = std::collections::HashSet::new();
    let mut both = std::collections::HashSet::new();
    for a in 0..1 << TICKS {
        for b in 0..1 << TICKS {
            let (short, long) = (train(a), train(b));
            let (u, w) = runs(&short, &long);
            // Reindexing everything, launches included, only dilates the first record.
            assert_eq!(route(&dilate(&short), &dilate(&long), 2), dilate(&u));
            assert_eq!(recover(&u, &w), Ok((short, long)));
            first.insert(u.clone());
            both.insert((u, w));
        }
    }
    assert_eq!((first.len(), both.len()), (3584, 4096));
}

#[test]
fn changed_launches_fit_or_refuse_but_never_certify_repeats() {
    // The first run launches the shorts, the second the longs: a clean fit to the
    // longs reproduces both records and is wrong about the first run.
    let (u, _) = runs(&SHORTS, &[]);
    let (_, w) = runs(&[], &LONGS);
    let fit = recover(&u, &w).unwrap();
    assert_eq!(fit, (Vec::new(), LONGS.to_vec()));
    assert_eq!(runs(&fit.0, &fit.1), (u.clone(), w));

    // An extra short at tick 1 in the second run leaves a remainder.
    let (_, w) = runs(&[1, 1, 0, 0, 1], &[]);
    assert_eq!(recover(&u, &w), Err(Remainder));

    // Exact division with a negative long count: refused as a reconstruction.
    let (u, _) = runs(&[0, 0, 0, 0, 0, 0, 1], &[0, 1]);
    assert_eq!(u, [0, 0, 1, 0, 0, 0, 1, 0, 1, 1]);
    let w = [0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 2];
    assert_eq!(recover(&u, &w), Err(Negative));
}
