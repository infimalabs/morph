//! Least period of finite ordered ratio-choice traces, for bounded fixtures.
use super::{Ratio, direct};
use std::collections::BTreeSet;

// Bound the trial factorization and the number of stored traces independently.
const MAX_DENOMINATOR: u64 = 1_000_000;
const MAX_CELLS: usize = 65_536;

#[derive(Debug)]
struct Axis {
    prime: u64,
    per_step: usize,
    cap: usize,
    stride: usize,
    boundary: Option<(usize, usize)>, // highest differing edge: (low valuation, cell)
}

impl Axis {
    fn value(&self, cell: usize) -> usize {
        cell / self.stride % (self.cap + 1)
    }

    fn needed(&self) -> usize {
        self.boundary.map_or(0, |(v, _)| v + 1)
    }
}

struct Fit {
    axes: Vec<Axis>,
    cells: usize,
    modulus: u64,
}

fn primes(mut d: u64, out: &mut BTreeSet<u64>) {
    let mut p = 2;
    while p <= d / p {
        if d.is_multiple_of(p) {
            out.insert(p);
            while d.is_multiple_of(p) {
                d /= p;
            }
        }
        p += 1;
    }
    if d > 1 {
        out.insert(d);
    }
}

fn valuation(mut n: u64, p: u64) -> usize {
    let mut v = 0;
    while n.is_multiple_of(p) {
        n /= p;
        v += 1;
    }
    v
}

fn fit<const K: usize>(program: &[Ratio]) -> Option<Fit> {
    let mut ps = BTreeSet::new();
    for &(a, b) in program {
        if a == 0 || b == 0 || b > MAX_DENOMINATOR {
            return None;
        }
        primes(b, &mut ps);
    }
    let mut cells = 1usize;
    let mut axes = Vec::new();
    for p in ps {
        let per_step = program.iter().map(|&(_, b)| valuation(b, p)).max().unwrap();
        let cap = K.checked_mul(per_step)?;
        let stride = cells;
        cells = cells.checked_mul(cap.checked_add(1)?)?;
        if cells > MAX_CELLS {
            return None;
        }
        axes.push(Axis {
            prime: p,
            per_step,
            cap,
            stride,
            boundary: None,
        });
    }
    let rules: Vec<Vec<_>> = program
        .iter()
        .map(|&(a, b)| {
            axes.iter()
                .map(|axis| (valuation(a, axis.prime), valuation(b, axis.prime)))
                .collect()
        })
        .collect();
    // All denominator primes are present, so this detects every unreduced rule.
    if rules.iter().flatten().any(|&(up, down)| up > 0 && down > 0) {
        return None;
    }

    let mut table = Vec::with_capacity(cells);
    let mut v = vec![0; axes.len()];
    for cell in 0..cells {
        for (entry, axis) in v.iter_mut().zip(&axes) {
            *entry = axis.value(cell);
        }
        let mut trace = [None; K];
        for (i, slot) in trace.iter_mut().enumerate() {
            let Some((choice, rule)) = rules.iter().enumerate().find(|(_, rule)| {
                v.iter()
                    .zip(*rule)
                    .all(|(&count, &(_, down))| count >= down)
            }) else {
                break;
            };
            *slot = Some(choice);
            for ((count, &(up, down)), axis) in v.iter_mut().zip(rule).zip(&axes) {
                *count = (*count - down + up).min((K - 1 - i) * axis.per_step);
            }
        }
        table.push(trace);
    }
    let mut modulus = 1u64;
    for axis in &mut axes {
        for cell in 0..cells {
            let v = axis.value(cell);
            if v < axis.cap
                && axis.boundary.is_none_or(|(high, _)| v > high)
                && table[cell] != table[cell + axis.stride]
            {
                axis.boundary = Some((v, cell));
            }
        }
        modulus = modulus.checked_mul(axis.prime.checked_pow(axis.needed().try_into().ok()?)?)?;
    }
    Some(Fit {
        axes,
        cells,
        modulus,
    })
}

fn modular_power(mut x: u64, mut n: u64, d: u64) -> u64 {
    let mut out = 1;
    let prod = |a: u64, b: u64| ((u128::from(a) * u128::from(b)) % u128::from(d)) as u64;
    while n != 0 {
        if n & 1 != 0 {
            out = prod(out, x);
        }
        x = prod(x, x);
        n >>= 1;
    }
    out
}

impl Fit {
    // Realize an adjacent distinct cell pair by keeping all other coordinates
    // congruent modulo enough prime powers to fix both their class and output
    // residues. The remaining congruence is at just one prime.
    fn witness(&self, axis: &Axis) -> Option<(u64, u64)> {
        let (low, cell) = axis.boundary?;
        let p = axis.prime;
        let q = p.checked_pow(low.try_into().ok()?)?;
        let mut n = 1u64;
        let mut stride = q;
        for other in &self.axes {
            let v = other.value(cell);
            n = n.checked_mul(other.prime.checked_pow(v.try_into().ok()?)?)?;
            if other.prime != p {
                let h = (v + 1).min(other.cap).max(other.needed());
                stride = stride.checked_mul(other.prime.checked_pow(h.try_into().ok()?)?)?;
            }
        }
        let p2 = p * p; // bounded by MAX_DENOMINATOR²
        let i = modular_power(stride / q, p * (p - 1) - 1, p2);
        let rhs = (p + p2 - (n / q) % p2) % p2;
        let t = ((u128::from(i) * u128::from(rhs)) % u128::from(p2)) as u64;
        Some((n, n.checked_add(t.checked_mul(stride)?)?))
    }
}

fn check<const K: usize>(program: &[Ratio], full: u64, least: u64, cells: usize) {
    let fit = fit::<K>(program).unwrap();
    assert_eq!((fit.modulus, fit.cells), (least, cells));
    // Independent full-integer oracle on the complete proven D^K cycle.
    for n in 1..=full {
        assert_eq!(
            direct::<K>(n, program),
            direct::<K>(1 + (n - 1) % least, program)
        );
    }
    for axis in &fit.axes {
        if axis.needed() == 0 {
            continue;
        }
        let (a, b) = fit.witness(axis).unwrap();
        let weak = least / axis.prime;
        assert_eq!(a % weak, b % weak);
        assert_ne!(direct::<K>(a, program), direct::<K>(b, program));
        println!(
            "{least} needs {}^{}: {a} and {b} collide modulo {weak}",
            axis.prime,
            axis.needed()
        );
    }
}

#[test]
fn ratio_valuation_prices_digits_not_all_residues() {
    check::<0>(&[(3, 2), (2, 3)], 1, 1, 1);
    check::<3>(&[(1, 4)], 64, 64, 7);
    check::<3>(&[(3, 2), (2, 3)], 216, 24, 16);
    check::<4>(&[(3, 2), (2, 3)], 1296, 48, 25);
    check::<3>(&[(3, 2), (2, 3), (1, 5)], 27_000, 3000, 64);
    check::<3>(&[(2, 3), (3, 2), (1, 5)], 27_000, 6750, 64);
    check::<3>(&[(3, 2), (2, 3), (1, 6)], 216, 24, 16);
    check::<3>(&[(1, 6), (3, 2), (2, 3)], 216, 216, 16);
}

#[test]
fn ratio_valuation_refuses_overwide_or_nonreduced_fixtures() {
    assert!(fit::<3>(&[(1, 0)]).is_none());
    assert!(fit::<3>(&[(0, 1)]).is_none());
    assert!(fit::<3>(&[(6, 4)]).is_none());
    assert!(fit::<3>(&[(1, MAX_DENOMINATOR + 1)]).is_none());
    assert!(fit::<40>(&[(1, 2), (1, 3), (1, 5), (1, 7)]).is_none());
    // Only 65 capped valuations; their exact minimum 2^64 will not fit u64.
    assert!(fit::<64>(&[(1, 2)]).is_none());
    check::<3>(&[], 1, 1, 1);
    check::<3>(&[(2, 1)], 1, 1, 1);
}
