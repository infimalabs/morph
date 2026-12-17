//! The unity rung E₉ as one shear on E₈'s thirty-tick clock, and a table of
//! what each Salem rung from ten to forty turns, repeats and is tied by.
use super::{
    Cartan, DUAL, FORWARD, NULL_ROOT, Poly, apply, cartan, characteristic, coxeter,
    coxeter_element, det, dot, mul, product,
};
use crate::companion::{extend, tick};
use climbs::{broom_edges, salem_rung};
use stars::{
    backward_star, balance, identity_row, sporadic_quadruples, star_root, times, triples,
    unity_factors, unity_screen,
};
use std::collections::BTreeMap;

#[path = "locks/canonical.rs"]
mod canonical;
#[path = "locks/climbs.rs"]
mod climbs;
#[path = "locks/stars.rs"]
mod stars;

#[path = "salem/broom_tip.rs"]
mod broom_tip;

#[cfg(test)]
#[path = "salem/broom_sweep.rs"]
mod broom_sweep;

#[cfg(test)]
#[path = "salem/exterior_drive.rs"]
mod exterior_drive;

#[cfg(test)]
#[path = "salem/racing_clocks.rs"]
mod racing_clocks;

#[cfg(test)]
#[path = "salem/backward_spiral.rs"]
mod backward_spiral;

#[cfg(test)]
#[path = "salem/strip_transfer.rs"]
mod strip_transfer;

#[cfg(test)]
#[path = "salem/inverse_path.rs"]
mod inverse_path;

#[cfg(test)]
#[path = "star/degree.rs"]
mod star_degree;

#[cfg(test)]
#[path = "star/pairs.rs"]
mod star_pairs;

/// The quotient p / f for a monic f, if the division is exact.
pub(super) fn quotient(p: &[i128], f: &[i128]) -> Option<Poly> {
    let d = f.len() - 1;
    if p.len() <= d {
        return None;
    }
    let mut r = p.to_vec();
    let mut q = vec![0; p.len() - d];
    for k in (0..q.len()).rev() {
        let lead = r[k + d];
        q[k] = lead;
        for (i, &c) in f.iter().enumerate() {
            r[k + i] -= lead * c;
        }
    }
    r.iter().all(|&x| x == 0).then_some(q)
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Rank over the rationals by fraction-free elimination, each row kept
/// primitive.
fn rank(mut m: Vec<Poly>) -> usize {
    let mut rank = 0;
    for column in 0..m[0].len() {
        let Some(found) = (rank..m.len()).find(|&r| m[r][column] != 0) else {
            continue;
        };
        m.swap(rank, found);
        let pivot = m[rank].clone();
        for row in &mut m[rank + 1..] {
            let factor = row[column];
            if factor == 0 {
                continue;
            }
            for (x, y) in row.iter_mut().zip(&pivot) {
                *x = *x * pivot[column] - factor * y;
            }
            let g = row.iter().fold(0, |g, &x| gcd(g, x));
            if g > 1 {
                row.iter_mut().for_each(|x| *x /= g);
            }
        }
        rank += 1;
    }
    rank
}

fn identity(n: usize) -> Vec<Poly> {
    (0..n)
        .map(|i| (0..n).map(|j| i128::from(i == j)).collect())
        .collect()
}

/// p(M) by Horner's rule.
fn evaluate(p: &[i128], m: &[Poly]) -> Vec<Poly> {
    let one = identity(m.len());
    p.iter()
        .rev()
        .fold(vec![vec![0; m.len()]; m.len()], |acc, &c| {
            let mut next = product(&acc, m);
            for (row, unit) in next.iter_mut().zip(&one) {
                for (x, u) in row.iter_mut().zip(unit) {
                    *x += c * u;
                }
            }
            next
        })
}

fn totient(mut m: usize) -> usize {
    let mut phi = m;
    let mut p = 2;
    while p * p <= m {
        if m.is_multiple_of(p) {
            while m.is_multiple_of(p) {
                m /= p;
            }
            phi -= phi / p;
        }
        p += 1;
    }
    if m > 1 {
        phi -= phi / m;
    }
    phi
}

/// Every cyclotomic polynomial Φₘ of degree at most `degree`. Since
/// φ(m) ≥ √(m/2), scanning m ≤ 2·degree² misses none.
fn cyclotomics(degree: usize) -> BTreeMap<usize, Poly> {
    let mut found: BTreeMap<usize, Poly> = BTreeMap::new();
    for m in (1..=2 * degree * degree).filter(|&m| totient(m) <= degree) {
        let mut p: Poly = vec![0; m + 1];
        (p[0], p[m]) = (-1, 1);
        for (d, factor) in &found {
            if m % d == 0 {
                p = quotient(&p, factor).unwrap();
            }
        }
        assert_eq!(p.len() - 1, totient(m), "Φ_{m}");
        found.insert(m, p);
    }
    found
}

#[test]
fn the_unity_rung_is_one_shear_on_a_thirty_tick_clock() {
    // E₉ = Φ₁²Φ₂Φ₃Φ₅ from x⁷F + R = (x − 1)E₉.
    let (phi1, phi2, phi3, phi5) = ([-1, 1], [1, 1], [1, 1, 1], [1, 1, 1, 1, 1]);
    let squarefree = mul(&mul(&mul(&phi1, &phi2), &phi3), &phi5);
    assert_eq!(coxeter(9), mul(&squarefree, &phi1));
    // The semisimple part has the squarefree polynomial Φ₁Φ₂Φ₃Φ₅, so its
    // k-th power is the identity exactly when that divides xᵏ − 1.
    let orders: Vec<usize> = (1..=60)
        .filter(|&k| {
            let mut unit: Poly = vec![0; k + 1];
            (unit[0], unit[k]) = (-1, 1);
            quotient(&unit, &squarefree).is_some()
        })
        .collect();
    assert_eq!(orders, [30, 60]);

    for n in 3..=14 {
        let a = cartan(n);
        // The first n−1 normals form a positive leading block. The sign
        // of the last Schur pivot then gives the remaining inertia.
        for k in 1..n {
            let leading: Vec<Poly> = a[..k].iter().map(|row| row[..k].to_vec()).collect();
            assert!(det(leading) > 0, "E_{n}, minor {k}");
        }
        let last = det(a.clone()).signum();
        let inertia = (
            n - 1 + usize::from(last > 0),
            usize::from(last < 0),
            usize::from(last == 0),
        );
        let expected = match n {
            3..=8 => (n, 0, 0),
            9 => (8, 0, 1),
            _ => (n - 1, 1, 0),
        };
        assert_eq!(inertia, expected, "E_{n}");

        let c = coxeter_element(&a);
        let mut law = characteristic(&c);
        assert_eq!(law, coxeter(n), "E_{n}");
        let mut algebraic = 0;
        while let Some(q) = quotient(&law, &phi1) {
            algebraic += 1;
            law = q;
        }
        let shifted: Vec<Poly> = c
            .iter()
            .zip(identity(n))
            .map(|(row, unit)| row.iter().zip(unit).map(|(x, u)| x - u).collect())
            .collect();
        let geometric = n - rank(shifted.clone());
        assert_eq!(
            (algebraic, geometric),
            if n == 9 { (2, 1) } else { (0, 0) },
            "E_{n}"
        );

        if n == 9 {
            assert_eq!(rank(product(&shifted, &shifted)), 7);
            let delta: Poly = (0..8).chain([9]).map(|k| NULL_ROOT[k]).collect();
            assert_eq!(delta[7], 1); // primitive, and nonzero
            let normal = apply(&a, &delta);
            assert_eq!(normal, [0; 9]);
            assert_eq!(dot(&delta, &normal), 0);
            assert_eq!(apply(&c, &delta), delta);
            let block = evaluate(&squarefree, &c);
            assert!(block.iter().flatten().any(|&x| x != 0));
            assert!(product(&block, &block).iter().flatten().all(|&x| x == 0));
        }
    }
}

/// Run backward, the leaf recursion continues (x − 1)E_n = x^(n−2)F + R below
/// E₃. At n = 2 the law is not monic. From n = 1 down, m = 2 − n gives the
/// monic palindromic law Q_m with (x − 1)Q_m = F + x^m R. None has a real root
/// outside [−1, 1]. Up to m = 62 only six have finite order, and every other
/// one has exactly one expanding pair.
#[test]
fn the_ladder_run_backward_turns_or_spirals_and_never_boosts() {
    let phi1: Poly = vec![-1, 1];
    let pair: Poly = FORWARD.into_iter().zip(DUAL).map(|(f, r)| f + r).collect();
    assert_eq!(pair, mul(&phi1, &[2, 3, 2]));

    let cyclotomic = cyclotomics(64);
    let forests = assert_return_forests(&cyclotomic);
    // p(x + a) by Horner's rule, lowest power first.
    let shift = |p: &[i128], a: i128| -> Poly {
        p.iter().rev().fold(Vec::new(), |acc: Poly, &c| {
            let mut next = vec![0; acc.len() + 1];
            for (i, &v) in acc.iter().enumerate() {
                next[i + 1] += v;
                next[i] += a * v;
            }
            next[0] += c;
            next
        })
    };

    let mut finite = Vec::new();
    let mut nearest = (f64::INFINITY, 0, 0, 0);
    for m in 1..=62usize {
        let mut blend: Poly = vec![0; m + 4];
        for (i, (f, r)) in FORWARD.into_iter().zip(DUAL).enumerate() {
            blend[i] += f;
            blend[m + i] += r;
        }
        let q = quotient(&blend, &phi1).unwrap();
        assert_eq!((q.len(), q[m + 2]), (m + 3, 1), "m = {m}");
        assert!(q.iter().eq(q.iter().rev()), "m = {m}");
        assert_eq!(q.iter().sum::<i128>(), m as i128 + 7, "m = {m}");
        // Q(1 + y) > 0 and Q(−1 − y) ≠ 0 for y > 0: no real root outside [−1, 1].
        assert!(shift(&q, 1).iter().all(|&c| c >= 0), "m = {m}");
        let below: Poly = shift(&q, -1)
            .iter()
            .enumerate()
            .map(|(k, &c)| if k % 2 == 0 { c } else { -c })
            .collect();
        assert!(
            below.iter().all(|&c| c >= 0) || below.iter().all(|&c| c <= 0),
            "m = {m}"
        );
        // Kronecker: every root is on the unit circle exactly when the monic
        // law is a product of cyclotomic polynomials.
        let mut rest = q.clone();
        for factor in cyclotomic.values() {
            while let Some(next) = quotient(&rest, factor) {
                rest = next;
            }
        }
        if rest == [1] {
            assert_eq!(forests.get(&m), Some(&q), "m = {m}");
            finite.push(m);
        } else {
            // With just one expanding conjugate pair, every other irreducible
            // factor is cyclotomic (Kronecker). The reciprocal quartet does
            // not exhaust the remaining factor: it also has unit-circle roots.
            assert!(rest.len() > 6, "m = {m}, residual {rest:?}");
            assert!(rest.iter().eq(rest.iter().rev()), "m = {m}");
            assert_spiral(&q, &rest, m);
            let angle = backward_spiral::measured_half_turn(&blend);
            for k in 1..=400 {
                let j = (angle * f64::from(k)).round() as i32;
                let gap = (angle - f64::from(j) / f64::from(k)).abs();
                if gap < nearest.0 {
                    nearest = (gap, m, j, k);
                }
            }
        }
    }
    assert_eq!(finite, [1, 2, 3, 5, 8, 13]);
    let (gap, rung, j, k) = nearest;
    assert_eq!((rung, j, k), (62, 142, 183));
    assert!((6.16e-10..6.18e-10).contains(&gap));
    let limit = backward_spiral::measured_half_turn(&FORWARD);
    assert!((1.15e-6..1.16e-6).contains(&(142.0 / 183.0 - limit)));

    assert_ladder_tail_bound();
}

fn assert_return_forests(cyclotomic: &BTreeMap<usize, Poly>) -> BTreeMap<usize, Poly> {
    let law = |arms: [usize; 3]| -> Poly {
        let law = Cartan::star(arms).unwrap().coxeter_law().unwrap();
        law.into_iter().map(i128::from).collect()
    };
    let (a1, a2, a4) = (law([0, 0, 0]), law([0, 0, 1]), law([0, 0, 3]));
    let (d5, e6, e7) = (law([1, 1, 2]), law([1, 2, 2]), law([1, 2, 3]));
    let b4: Poly = Cartan::new(vec![
        vec![2, -1, 0, 0],
        vec![-1, 2, -1, 0],
        vec![0, -1, 2, -1],
        vec![0, 0, -2, 2],
    ])
    .and_then(|b4| b4.coxeter_law())
    .unwrap()
    .into_iter()
    .map(i128::from)
    .collect();
    assert_eq!(b4, cyclotomic[&8]);
    let sixth = [2, 5, 8, 18]
        .iter()
        .fold(vec![1], |p, m| mul(&p, &cyclotomic[m]));
    let forests = BTreeMap::from([
        (1, mul(&mul(&a1, &a1), &a1)),
        (2, mul(&a2, &a2)),
        (3, mul(&a1, &a4)),
        (5, mul(&a2, &d5)),
        (8, mul(&a4, &e6)),
        (13, mul(&mul(&e7, &a4), &b4)),
    ]);
    assert_eq!(forests[&13], sixth);
    // No product of A_n, D_n and E₆–E₈ laws through rank 15 is the sixth law:
    // its forest needs B₄'s double link.
    fn splits(law: &[i128], parts: &[Poly]) -> bool {
        law == [1]
            || parts
                .iter()
                .enumerate()
                .any(|(i, part)| quotient(law, part).is_some_and(|rest| splits(&rest, &parts[i..])))
    }
    let simply_laced: Vec<Poly> = (1..=15)
        .map(|n| law([0, 0, n - 1]))
        .chain((4..=15).map(|n| law([1, 1, n - 3])))
        .chain((2..=4).map(|c| law([1, 2, c])))
        .collect();
    assert!(splits(&forests[&8], &simply_laced));
    assert!(!splits(&sixth, &simply_laced));
    forests
}

fn assert_spiral(q: &Poly, rest: &[i128], m: usize) {
    // At least four roots z, z̄, 1/z, 1/z̄ lie off the circle. Sign
    // changes of the real e^{−idθ}P(e^{iθ}) on (0, π) put at least
    // m − 2 on it, so z and z̄ are the only expanding roots. An odd
    // law first sheds its root at −1.
    let odd = q.len().is_multiple_of(2);
    let even = if odd {
        quotient(q, &[1, 1]).unwrap()
    } else {
        q.clone()
    };
    let d = (even.len() - 1) / 2;
    let (mut sign, mut changes) = (0.0f64, 0);
    for k in 1..4096 {
        let theta = core::f64::consts::PI * k as f64 / 4096.0;
        let cosines: f64 = (1..=d)
            .map(|j| even[d + j] as f64 * (j as f64 * theta).cos())
            .sum();
        let trace = even[d] as f64 + 2.0 * cosines;
        if trace.abs() > 1e-9 {
            changes += usize::from(sign * trace < 0.0);
            sign = trace.signum();
        }
    }
    assert!(2 * changes + usize::from(odd) >= m - 2, "m = {m}");
    backward_spiral::assert_open_turn(rest, m);
}

fn assert_ladder_tail_bound() {
    // Past the replay. Let z be R's root with positive imaginary part, a root
    // of x² + (1 + 1/ρ)x + ρ. On |x − z| = 1/25, |x| > 1.11, |R(x)| > 1/10 and,
    // with F(z) = −1/z, |F(x)| < 1.08, so x^m R outgrows F from m = 23 on and
    // Rouché leaves a root of Q_m above modulus 1.11.
    let rho = (0..60).fold(1.3f64, |x, _| {
        x - (x * x * x - x - 1.0) / (3.0 * x * x - 1.0)
    });
    let a = 1.0 + 1.0 / rho;
    let (re, im) = (-a / 2.0, (4.0 * rho - a * a).sqrt() / 2.0);
    let (modulus, to_inverse) = (re.hypot(im), (re - 1.0 / rho).hypot(im));
    let r = 1.0 / 25.0;
    assert!((modulus * modulus - rho).abs() < 1e-12);
    assert!(modulus - r > 1.11);
    assert!(r * (2.0 * im - r) * (to_inverse - r) > 0.1);
    assert!(1.0 / modulus + r * (3.0 * (modulus + r).powi(2) + 1.0) < 1.08);
    assert!(1.11f64.powi(23) > 10.8);
}

#[test]
fn golden_exchange_has_distinct_five_beat_and_affine_reads() {
    // A receives one old piece and gives its two golden children.
    let tape = [0, 0, 0, 1, -1, -1];
    let opposite = tape.map(|v| -v);
    let golden_charge = [-1, 1, 1]; // inverse-golden law
    let cyclotomic = [1; 5];
    let dual = [1, -2, 1]; // (x-1)^2
    let residue = [0, 1, 1, 2];
    assert_eq!(quotient(&tape, &golden_charge), Some(vec![0, 0, 0, -1]));
    let strip = std::array::from_fn::<_, 6, _>(|k| tape[k] - residue.get(k).unwrap_or(&0));
    assert_eq!(quotient(&strip, &cyclotomic), Some(vec![0, -1]));
    assert_eq!(tape.iter().sum::<i128>(), -1);
    assert_eq!(
        tape.iter()
            .enumerate()
            .map(|(k, v)| k as i128 * v)
            .sum::<i128>(),
        -6
    );

    let law = coxeter(9);
    let c = coxeter_element(&cartan(9));
    let delta: Poly = (0..8).chain([9]).map(|k| NULL_ROOT[k]).collect();
    assert_eq!(apply(&c, &delta), delta);
    let unit = |node: usize| (0..9).map(|i| i128::from(i == node)).collect::<Poly>();
    let filter = |p: &[i128], v: &[i128]| apply(&evaluate(p, &c), v);
    let affine = filter(&quotient(&law, &dual).unwrap(), &unit(3))
        .into_iter()
        .map(|x| -x)
        .collect::<Poly>();
    let stepped = apply(&c, &affine);
    assert!(
        affine
            .iter()
            .zip(&delta)
            .zip(stepped)
            .all(|((u, d), s)| u + d == s)
    );

    let five_filter = evaluate(&quotient(&law, &cyclotomic).unwrap(), &c);
    let five = (0..9)
        .map(|i| apply(&five_filter, &unit(i)))
        .find(|column| column.iter().any(|&x| x != 0))
        .unwrap();
    assert_eq!(filter(&cyclotomic, &five), [0; 9]);

    let inject = evaluate(&tape, &c);
    let undo = evaluate(&opposite, &c);
    let mut a = apply(&inject, &affine);
    let mut b = apply(&undo, &affine);
    assert!(
        a.iter()
            .zip(&affine)
            .zip(&delta)
            .all(|((a, u), d)| *a == -u - 6 * d)
    );
    let start = a[7];
    for tick in 0..=30 {
        assert_eq!(a[7] - start, -tick);
        assert!(a.iter().zip(&b).all(|(x, y)| x + y == 0));
        a = apply(&c, &a);
        b = apply(&c, &b);
    }

    let a = apply(&inject, &five);
    let mut moved = a.clone();
    let mut b = apply(&undo, &five);
    let no_exchange = filter(&[0], &five);
    assert_eq!(no_exchange, [0; 9]);
    assert_ne!(a, no_exchange);
    assert_eq!(a, filter(&residue, &five));
    for tick in 1..=5 {
        moved = apply(&c, &moved);
        b = apply(&c, &b);
        assert_eq!(moved == a, tick == 5);
        assert!(moved.iter().zip(&b).all(|(x, y)| x + y == 0));
    }
}

// Finite rungs: rank, period and orders of the cyclotomic factors.
const SPHERICAL: [(usize, usize, &[usize]); 6] = [
    (3, 6, &[2, 3]),
    (4, 5, &[5]),
    (5, 8, &[2, 8]),
    (6, 12, &[3, 12]),
    (7, 18, &[2, 18]),
    (8, 30, &[30]),
];

#[test]
fn native_whole_clock_returns() {
    let phi = cyclotomics(8);
    for &(m, period, orders) in &SPHERICAL[1..] {
        let law = coxeter(m);
        let factors = orders.iter().fold(vec![1], |p, j| mul(&p, &phi[j]));
        assert_eq!(law, factors);
        for n in m + 1..=m + 2 * period {
            assert_eq!(quotient(&coxeter(n), &law).is_some(), (n - m) % period == 0);
        }
        let n = m + period;
        let target = coxeter(n);
        for seed in identity(m) {
            let image = extend(seed.clone(), &law, n);
            assert_eq!(image[..m], seed);
            assert_eq!(tick(&target, image), extend(tick(&law, seed), &law, n));
        }
        // B₂ ≡ 2B₁−1 modulo the source law at the second return.
        let mut residue = quotient(&coxeter(m + 2 * period), &law).unwrap();
        for (r, b) in residue.iter_mut().zip(quotient(&target, &law).unwrap()) {
            *r -= 2 * b;
        }
        residue[0] += 1;
        assert!(quotient(&residue, &law).is_some());
    }
    for (m, n) in [(9, 39), (10, 40)] {
        assert!(quotient(&coxeter(n), &coxeter(m)).is_none());
    }

    for n in 4..=68 {
        let e = coxeter(n);
        let mut next = coxeter(n + 1);
        for (v, a) in next.iter_mut().zip(e) {
            *v -= a;
        }
        assert!(next[..n - 2].iter().all(|&v| v == 0));
        assert_eq!(next[n - 2..], super::FORWARD);
    }

    // Φ₃₀ kills every source state but kills no target state at rank 12.
    let c12 = coxeter_element(&cartan(12));
    assert_eq!(rank(evaluate(&coxeter(8), &c12)), 12);
}

/// Multiply a coefficient state by x modulo its monic law.
fn advance(v: &mut [i128], law: &[i128]) {
    let lead = v[v.len() - 1];
    v.rotate_right(1);
    v[0] = 0;
    for (word, &c) in v.iter_mut().zip(law) {
        *word -= lead * c;
    }
}

#[test]
fn a_native_rank_return_costs_more_than_reading_a_clean_prefix() {
    use morph::experimental::bridge::smith_polynomial;

    // B = target / source. These are integer coefficients of gain / B mod A.
    for (m, n, gain, index, c) in [
        (4, 9, 5, 25, &[3, 0, 1, 1][..]),
        (
            8,
            38,
            1711,
            2_927_521,
            &[349, -150, -90, -52, -74, 38, 112, 14],
        ),
    ] {
        let a = coxeter(m);
        let upper = coxeter(n);
        let b = quotient(&upper, &a).unwrap();
        let filter = mul(c, &b);
        let mut certificate = filter.clone();
        certificate[0] -= gain;
        assert!(quotient(&certificate, &a).is_some());
        assert_eq!(c.iter().copied().fold(gain, gcd), 1); // denominator is minimal

        // Price the all-start commuting read, not the known-image prefix.
        let bridge = smith_polynomial(&a, &b).unwrap();
        assert_eq!(bridge.image_index(), Some(index));
        assert_eq!(bridge.image_gain(), gain);
        let mut factors = vec![1; m];
        factors[m - 2..].fill(gain);
        assert_eq!(bridge.factors(), factors);

        // Independently read *histories*: apply the shift stencil c(E)B(E)
        // to m consecutive windows, including upper inputs not in the image.
        let read = |v: Poly| -> Poly {
            extend(v, &upper, filter.len() + m - 1)
                .windows(filter.len())
                .map(|w| filter.iter().zip(w).map(|(k, x)| k * x).sum())
                .collect()
        };
        for seed in identity(m) {
            assert_eq!(
                read(extend(seed.clone(), &a, n)),
                seed.iter().map(|x| gain * x).collect::<Poly>()
            );
        }
        for seed in identity(n) {
            assert_eq!(read(tick(&upper, seed.clone())), tick(&a, read(seed)));
        }
        let mut other = vec![0; n - m];
        other[0] = 1;
        assert_eq!(read(extend(other, &b, n)), vec![0; m]);
    }
}

#[test]
fn native_rank_return_affine_prices_match_direct_division() {
    use crate::rank_return::{PERIODS, cofactor};
    use morph::experimental::bridge::smith_polynomial;

    let last_factors = [
        [[5, 5], [11, 11]],
        [[7, 21], [17, 85]],
        [[39, 39], [185, 185]],
        [[73, 292], [361, 2_527]],
        [[1_711, 1_711], [18_301, 18_301]],
    ];
    for (i, (period, last)) in PERIODS.into_iter().zip(last_factors).enumerate() {
        let m = i + 4;
        let law = coxeter(m);
        for (k, [penultimate, gain]) in (1..=2).zip(last) {
            let (a, b) = cofactor(m, period, k as u64);
            assert_eq!(a, law);
            let direct = quotient(&coxeter(m + k * period), &law).unwrap();
            let mut difference = direct.clone();
            for (c, affine) in difference.iter_mut().zip(&b) {
                *c -= affine;
            }
            assert!(quotient(&difference, &law).is_some());

            let smith = smith_polynomial(&a, &b).unwrap();
            assert_eq!(smith, smith_polynomial(&law, &direct).unwrap());
            let mut factors = vec![1; m];
            factors[m - 2..].copy_from_slice(&[penultimate, gain]);
            assert_eq!(smith.factors(), factors);
            assert_eq!(smith.image_gain(), gain);
            assert_eq!(smith.image_index(), Some(penultimate * gain));
        }
    }
}

fn gain_four(p: &[i128]) -> [i128; 2] {
    let [a, b] = p.iter().rev().fold([0, 0], |[a, b], &c| [c - b, a - b]);
    [b, b - a] // multiply p(ω) by −ω
}

#[test]
fn a_three_beat_packet_crosses_at_ten_to_one() {
    let eight = coxeter(8);
    let twelve = coxeter(12);
    let third = [1, 1, 1];
    let s = quotient(&twelve, &third).unwrap();
    assert_eq!(s, [1, 0, -1, 0, 0, -1, 0, 0, -1, 0, 1]);
    let source = |a, b| vec![a - b, 0, 0, 0, 0, b, 0, 0]; // a+b(x⁵−1)
    let target = |a, b| mul(&s, &[a, b]);
    for (a, b) in [(1, 0), (0, 1), (-1, -1), (2, -3)] {
        let mut v = source(a, b);
        let mut w = target(a, b);
        assert_eq!(quotient(&w, &s).unwrap(), [a, b]);
        assert_eq!(gain_four(&w), [4 * a, 4 * b]);
        for _ in 0..10 {
            advance(&mut v, &eight);
        }
        advance(&mut w, &twelve);
        assert_eq!(v, source(-b, a - b));
        assert_eq!(w, target(-b, a - b));
    }
    // An off-plane unit does not divide by S, but the global reader still advances.
    assert!(quotient(&[1], &s).is_none());
    assert_eq!(gain_four(&[1]), [0, -1]);
    assert_eq!(gain_four(&[0, 1]), [1, 1]);
}

#[test]
fn a_three_beat_packet_relays_to_two_distinct_centers() {
    let law = coxeter(12);
    let s = quotient(&law, &[1, 1, 1]).unwrap();
    // On the active symmetric-matrix chart the lap is congruence by AB.
    let switched = |[x, y, z]: [i128; 3]| {
        [
            9 * x - 78 * y + 169 * z,
            3 * x - 25 * y + 52 * z,
            x - 8 * y + 16 * z,
        ]
    };
    let rewind = |x| switched(switched(x));
    let inject_switched = |[a, b]: [i128; 2]| [8 * a + 7 * b, 3 * a + b, a];
    let read_switched = |[x, y, z]: [i128; 3]| [-x + 8 * y - 15 * z, 2 * y - 7 * z];
    let phase = |[a, b]: [i128; 2]| [-b, a - b];
    let inject_native = |p: [i128; 2]| {
        let packet = mul(&s, &p);
        std::array::from_fn::<_, 12, _>(|i| packet.get(i).copied().unwrap_or(0))
    };
    let retreat = |v: &mut [i128; 12]| {
        let lead = -v[0]; // E12 has constant coefficient 1
        for (word, &c) in v[1..].iter_mut().zip(&law[1..]) {
            *word += lead * c;
        }
        v.rotate_left(1);
        v[11] = lead;
    };
    let add = |v: [i128; 3], w: [i128; 3], sign: i128| std::array::from_fn(|i| v[i] + sign * w[i]);
    let write = |v: &mut [i128; 12], p, sign: i128| {
        for (word, f) in v.iter_mut().zip(inject_native(p)) {
            *word += sign * f;
        }
    };

    // Verify compatibility on whole-carrier bases, not only the clean orbit.
    for v in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
        assert_eq!(read_switched(switched(v)), phase(read_switched(v)));
    }
    for i in 0..12 {
        let mut v = std::array::from_fn::<_, 12, _>(|j| i128::from(i == j));
        let read = gain_four(&v);
        advance(&mut v, &law);
        assert_eq!(gain_four(&v), phase(read));
    }
    for [a, b] in [[1, 0], [0, 1]] {
        assert_eq!(read_switched(inject_switched([a, b])), [a + b, 2 * b - a]);
        assert_eq!(gain_four(&inject_native([a, b])), [4 * a, 4 * b]);
    }

    // Advance all clocks once per hop. Writes are additions, not resets.
    let start = (
        [1, 0, 0],
        std::array::from_fn::<_, 12, _>(|i| i128::from(i == 0)),
        [-2, 1, 0],
    );
    let (mut a, mut b, mut c) = start;
    a = switched(a);
    advance(&mut b, &law);
    c = switched(c);
    let mut quiet_b = b;
    write(&mut b, read_switched(a), 1);
    assert_eq!(
        std::array::from_fn::<_, 12, _>(|i| b[i] - quiet_b[i]),
        inject_native([0, -1])
    );
    assert_eq!(c, switched(start.2));

    a = switched(a);
    advance(&mut b, &law);
    c = switched(c);
    advance(&mut quiet_b, &law);
    let cut_c = add(c, inject_switched(gain_four(&quiet_b)), 1);
    c = add(c, inject_switched(gain_four(&b)), 1);
    assert_eq!(add(c, cut_c, -1), inject_switched([4, 4]));

    c = add(c, inject_switched(gain_four(&b)), -1);
    c = rewind(c);
    retreat(&mut b);
    a = rewind(a);
    write(&mut b, read_switched(a), -1);
    retreat(&mut b);
    assert_eq!((rewind(a), b, rewind(c)), start);
}

#[test]
fn three_beat_packet_has_a_generalized_mode_modulo_two() {
    let law = coxeter(12).into_iter().map(|c| c.rem_euclid(2));
    let third = [1, 1, 1];
    let other = [1, 1, 1, 0, 1, 0, 1, 1, 1];
    // This state is not killed by Φ₃, but multiplying once more gives E12 = 0.
    let next = mul(&third, &other);
    assert_eq!(next.len(), 11);
    assert_eq!(next[10], 1);
    assert!(mul(&third, &next).into_iter().map(|c| c % 2).eq(law));
    // Other mod Φ₃ is x: fold the powers using x³ = 1, before reducing x².
    let mut folded = [0; 3];
    for (i, c) in other.into_iter().enumerate() {
        folded[i % 3] ^= c;
    }
    assert_eq!(folded, [0, 1, 0]);
}

type Pair = [i64; 2];

fn twist(v: Pair, turns: usize) -> Pair {
    crate::packet_turn(v, turns, 0)
}

#[test]
fn three_paths_can_cancel_a_live_packet() {
    let add = |[a, b]: Pair, [c, d]: Pair| [a + c, b + d];
    let scale = |k, [a, b]: Pair| [k * a, k * b];
    for v @ [a, b] in [[1, 0], [0, 1], [-2, 3]] {
        let slipped = [2 * a - b, a + b];
        for (turns, short) in [
            ([0, 1, 2], false),
            ([1, 2, 0], false),
            ([0, 1, 0], false),
            ([0, 1, 2], true),
        ] {
            let mut sites = [[0; 2]; 8]; // endpoints 0,7; two interior slots per arm
            sites[0] = v;
            for hop in 1..=9 {
                let mut next = [[0; 2]; 8];
                for (arm, &turn) in turns.iter().enumerate() {
                    let first = 1 + 2 * arm;
                    let last = if short && arm == 2 { first } else { first + 1 };
                    next[0] = add(next[0], sites[first]);
                    next[first] = sites[0];
                    if first != last {
                        next[first] = add(next[first], sites[last]);
                        next[last] = sites[first];
                    }
                    next[last] = add(next[last], twist(sites[7], 3 - turn));
                    next[7] = add(next[7], twist(sites[last], turn));
                }
                sites = next;
                if hop == 1 {
                    assert_eq!([sites[1], sites[3], sites[5]], [v; 3]);
                }
                if short && hop == 2 {
                    assert_eq!(sites[7], twist(v, 2));
                } else if !short && turns[2] == turns[0] && hop == 3 {
                    assert_eq!(sites[7], slipped);
                } else if hop < (if short { 2 } else { 3 }) || (!short && turns[2] != turns[0]) {
                    assert_eq!(sites[7], [0, 0]);
                }
            }

            // Pin (24v,0), so the exact interior solutions at μ=3 are integral.
            let mut through = [0; 2];
            for (arm, &turn) in turns.iter().enumerate() {
                let length = if short && arm == 2 { 2 } else { 3 };
                let path: &[i64] = if length == 2 {
                    &[24, 8, 0]
                } else {
                    &[24, 9, 3, 0]
                };
                for w in path.windows(3) {
                    assert_eq!(3 * w[1], w[0] + w[2]);
                }
                let denominator = (1..length).fold((0, 1), |(a, b), _| (b, 3 * b - a)).1;
                let last = path[length - 1];
                assert_eq!(last * denominator, 24);
                through = add(through, scale(last, twist(v, turn)));
            }
            let expected = if short {
                scale(5, twist(v, 2))
            } else if turns[2] == turns[0] {
                scale(3, slipped)
            } else {
                [0; 2]
            };
            assert_eq!(through, expected);
        }
    }
}

fn triangle_tick(sites: [Pair; 3], transport: impl Fn(usize, Pair, bool) -> Pair) -> [Pair; 3] {
    std::array::from_fn(|i| {
        let prev = (i + 2) % 3;
        let [a, b] = transport(prev, sites[prev], true);
        let [c, d] = transport(i, sites[(i + 1) % 3], false);
        [a + c, b + d]
    })
}

#[test]
fn a_three_edge_twist_is_first_detected_on_return() {
    let tick = |sites, turns: [usize; 3], weights: [i64; 3]| {
        triangle_tick(sites, |edge, v, forward| {
            let turn = turns[edge];
            let [a, b] = twist(v, if forward { turn } else { 3 - turn });
            [weights[edge] * a, weights[edge] * b]
        })
    };
    let norm = |[a, b]: Pair| a * a - a * b + b * b;
    for h in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                let turns = [h, j, k];
                let f = if (h + j + k) % 3 == 0 { 2 } else { -1 };
                for v @ [a, b] in [[1, 0], [0, 1], [-2, 3]] {
                    let mut sites = [v, [0, 0], [0, 0]];
                    let mut expected = [1, 0, 2];
                    for _ in 0..=9 {
                        let [x, y, z] = expected;
                        assert_eq!(sites[0], [x * a, x * b]);
                        sites = tick(sites, turns, [1; 3]);
                        expected = [y, z, 3 * y + f * x];
                    }
                }
            }
        }
    }

    // A cut removes the winding term without turning off the root's neighbors.
    let v = [-2, 3];
    for turns in [[0, 0, 0], [0, 0, 1]] {
        let weights = [1, 0, 1];
        let one = tick([v, [0, 0], [0, 0]], turns, weights);
        let two = tick(one, turns, weights);
        assert_eq!(two[0], [-4, 6]);
        assert_eq!(tick(two, turns, weights)[0], [0, 0]);
    }

    // The identical nonzero alignment has no mismatch until the last edge is twisted.
    let sites = [v; 3];
    let mismatch = |turns: [usize; 3]| {
        (0..3)
            .map(|i| {
                let [a, b] = twist(sites[i], turns[i]);
                let [c, d] = sites[(i + 1) % 3];
                norm([a - c, b - d])
            })
            .sum::<i64>()
    };
    assert_eq!(mismatch([0, 0, 0]), 0);
    assert_eq!(mismatch([0, 0, 1]), 3 * norm(v));
}

#[test]
fn calibrated_loop_return_distinguishes_stretch_rotation_and_cut() {
    let identity = [[1, 0], [0, 1]];
    let rotation = [[0, -1], [1, -1]];
    let inverse_rotation = [[-1, 1], [-1, 0]];
    // Two Fibonacci steps: the one-step matrix has determinant −1.
    let stretch = [[2, 1], [1, 1]];
    let inverse_stretch = [[1, -1], [-1, 2]];
    let trace = |v, far_edge: Option<[[Pair; 2]; 2]>, calibrate| {
        let mut sites = [v, [0, 0], [0, 0]];
        std::array::from_fn::<_, 10, _>(|_| {
            let read = sites[0];
            sites = triangle_tick(sites, |edge, packet @ [x, y], forward| match edge {
                0 if calibrate => twist(packet, if forward { 1 } else { 2 }),
                1 => match far_edge {
                    Some([along, against]) => {
                        let [[a, b], [c, d]] = if forward { along } else { against };
                        [a * x + b * y, c * x + d * y]
                    }
                    None => [0, 0],
                },
                _ => packet,
            });
            read
        })
    };
    let cw = Some([rotation, inverse_rotation]);
    let ccw = Some([inverse_rotation, rotation]);
    for v @ [a, b] in [[1, 0], [0, 1], [-2, 3]] {
        for (edge, factor) in [
            (Some([identity; 2]), 2),
            (cw, -1),
            (ccw, -1),
            (Some([stretch, inverse_stretch]), 3),
            (Some([inverse_stretch, stretch]), 3),
            (None, 0),
            (Some([[[0, -1], [1, 0]], [[0, 1], [-1, 0]]]), 0),
        ] {
            assert_eq!(
                trace(v, edge, false)[..4],
                [v, [0, 0], [2 * a, 2 * b], [factor * a, factor * b]]
            );
        }
        assert_eq!(trace(v, cw, false), trace(v, ccw, false));
        assert_eq!(
            trace(v, Some([stretch, inverse_stretch]), false),
            trace(v, Some([inverse_stretch, stretch]), false)
        );
        assert_eq!(trace(v, cw, true)[3], [-a, -b]);
        assert_eq!(trace(v, ccw, true)[3], [2 * a, 2 * b]);
    }
}
