use super::modular::{Field, Primes, gcd, orders, overlap_degree, ratio_totient_bound};
use super::{Error, stride, valid_factor};
use std::{vec, vec::Vec};

/// Which distinct root images merge on a `k`-tick clock?
///
/// `Ok(None)` means `x^k` generates `Q[x]/(g)`. Otherwise the monic result
/// names each merged image once. A repeated nonzero root retains its chain
/// for `k > 0`; a repeated zero root loses it for `k > 1`. At `k = 0` the
/// image is scalar. This concerns a fixed law, not changes on unread ticks.
/// Unlike [`stride`], the full powered law need not fit in `i128`.
/// For degree `d`, screening considers candidate orders `m | k` with
/// `φ(m) <= max(d, ⌊d²/4⌋)`, a count bounded in terms of `d`. It skips orders
/// already dividing the confirmed clock. One separating prime can rule
/// out an order; confirmation needs agreeing primes whose product exceeds
/// a bound on the norm of a nonzero resultant.
///
/// Reconstruction first targets the lcm `s` of the confirmed orders.
/// Discriminant bounds certify the root counts at `s`; coefficient-height
/// bounds certify the signed lift. If `k != s`, either refusal to
/// reconstruct at `s` or refusal to power its result with [`stride`] can
/// trigger direct reconstruction at `k`, still checking root counts at
/// `s`. An unrepresentable merged coefficient or exhaustion of the
/// word-sized proof primes returns [`Error::ArithmeticLimit`], never a
/// verdict based on incomplete evidence.
///
/// ```
/// use morph::polynomial::alias;
/// assert_eq!(alias(&[-1, -1, 1], 1_000_000), Ok(None));
/// assert_eq!(alias(&[-1, 0, 0, 0, -1, 1], 600), Ok(Some(vec![-1, 1])));
/// ```
pub fn alias(g: &[i128], k: usize) -> Result<Option<Vec<i128>>, Error> {
    let g = valid_factor(g)?;
    if k == 0 {
        return Ok((g.len() > 2).then(|| vec![-1, 1]));
    }
    if k == 1 {
        return Ok(None);
    }
    let zeros = g.iter().position(|&a| a != 0).unwrap();
    let g = &g[zeros..];
    let degree = g.len() - 1;
    let mut merged = vec![1];
    if degree > 1 && !single_root(g) {
        let s = collision_clock(g, k)?;
        if s > 1 {
            // Every collision has already happened at s. Try powering just
            // its merged images; neither an oversized intermediate at s nor
            // a refusal in stride proves the *requested* image is too large.
            merged = match recover(g, s, s) {
                Ok(h) if h.len() == 1 || k == s => h,
                Ok(h) => stride(&h, k / s).or_else(|_| recover(g, s, k))?,
                Err(_) if k != s => recover(g, s, k)?,
                Err(err) => return Err(err),
            };
        }
    }
    if zeros >= 2 {
        merged.insert(0, 0);
    }
    Ok((merged.len() > 1).then_some(merged))
}

// A unit-leading polynomial with just one distinct root is ±(x+t)^d
// for an integer t. Compare its coefficient ratios, not its expanded
// powers. After cancelling j against d-j+1 the remaining divisor divides
// binom(d,j-1), hence divides the preceding coefficient of a true power.
fn single_root(g: &[i128]) -> bool {
    let d = g.len() - 1;
    let linear = g[d - 1].unsigned_abs();
    if linear == 0 || !linear.is_multiple_of(d as u128) {
        return false;
    }
    let t = linear / d as u128;
    let negative = g[d - 1].is_negative() != g[d].is_negative();
    (2..=d).all(|j| {
        let (prev, next) = (g[d - j + 1], g[d - j]);
        if (prev.is_negative() != next.is_negative()) != negative {
            return false;
        }
        let numer = d - j + 1;
        let a = gcd(numer, j);
        let denom = (j / a) as u128;
        let prev = prev.unsigned_abs();
        prev.is_multiple_of(denom)
            && (prev / denom)
                .checked_mul((numer / a) as u128)
                .and_then(|v| v.checked_mul(t))
                == Some(next.unsigned_abs())
    })
}

// If distinct nonzero roots r,t merge on k ticks, r/t has order m | k with
// φ(m) <= ratio_totient_bound(d). Test each such divisor directly and keep
// the lcm of the orders that occur.
// It has the collisions of k, however many small factors k has.
fn collision_clock(g: &[i128], mut k: usize) -> Result<usize, Error> {
    let d = g.len() - 1;
    let bound = ratio_totient_bound(d);
    // Each prime p | k with the largest a such that p^a | k, φ(p^a) <= bound.
    let mut powers = Vec::new();
    let mut p = 2;
    while p - 1 <= bound && p <= k / p {
        let (mut a, mut phi) = (0, p - 1);
        while k.is_multiple_of(p) {
            k /= p;
            if phi <= bound {
                a += 1;
            }
            phi = phi.saturating_mul(p);
        }
        if a > 0 {
            powers.push((p, a));
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if k > 1 && k - 1 <= bound {
        powers.push((k, 1));
    }
    let mut clock = 1usize;
    for &(m, phi) in &orders(&powers, bound, usize::MAX)[1..] {
        if !clock.is_multiple_of(m) && overlap_degree(g, m, phi, &powers)? != 0 {
            clock = clock / gcd(clock, m) * m;
        }
    }
    Ok(clock)
}

// For a monic input even when its leading sign cannot be normalized in a
// signed word, every complex root has modulus <= R = 1 + max |coefficient|.
// The radical and radical of the s-image are monic *integer* polynomials.
// A prime that coalesces distinct roots divides one of their nonzero
// discriminants. The product of their absolute discriminants is bounded
// by (2R)^(d(d-1)) (2R^s)^(d(d-1)). This bounds bad primes collectively,
// not probabilistically. At good primes the multiplicities of the fibers
// are unchanged; even if the subsequent k/s power coalesces modulo p, its
// characteristic polynomial (with multiplicities) reduces the true answer.
fn recover(g: &[i128], s: usize, k: usize) -> Result<Vec<i128>, Error> {
    let d = g.len() - 1;
    let log_r = u128::from(
        g[..d]
            .iter()
            .filter_map(|a| a.unsigned_abs().checked_ilog2())
            .max()
            .unwrap_or(0),
    ) + 2;
    let n = d as u128;
    let bad_bits = n
        .saturating_mul(n - 1)
        .saturating_mul(2 + log_r * (1 + s as u128));
    let mut best = (0, 0);
    let mut bits = 0u128;
    let mut lift = Lift::default();
    let mut primes = Primes::one_mod(1, d);
    loop {
        let f = primes.next()?;
        let roots = f.radical(f.reduce(g));
        let image = f.power_law(&roots, s);
        let repeated = f.common(image.clone(), f.derivative(&image));
        let profile = (roots.len() - 1, image.len() - repeated.len());
        if profile == (d, d) {
            return Ok(vec![1]);
        }
        if profile >= best {
            if profile != best {
                best = profile;
                bits = 0;
                lift = Lift::default();
            }
            let merged = f.radical(repeated);
            let degree = merged.len() - 1;
            let residues = f.power_law(&merged, k / s);
            lift.push(f, &residues);
            bits += u128::from(f.0.ilog2());
            // Once these primes cannot all be bad, this profile is the
            // true one. Every prime having it is good. A disagreement with
            // every signed-word lift is then a *proved* output overflow.
            if bits > bad_bits {
                if degree == 0 {
                    return Ok(vec![1]);
                }
                if let Lift::Fixed(candidate) = &lift {
                    let candidate = candidate.as_ref().ok_or(Error::ArithmeticLimit)?;
                    // |coefficient| <= 2^degree R^(k degree). Include the
                    // candidate's own magnitude when bounding a difference.
                    let height = (degree as u128).saturating_mul(1 + log_r * k as u128);
                    if bits > height.max(127).saturating_add(1) {
                        return Ok(candidate.clone());
                    }
                }
            }
        }
    }
}

// Exact CRT only up to the public signed-word interval. Once the combined
// modulus exceeds its width there is at most one candidate per coefficient;
// further residues test that candidate, never pretending a residue is a bound.
#[derive(Default)]
enum Lift {
    #[default]
    Empty,
    Residues(u128, Vec<u128>),
    Fixed(Option<Vec<i128>>),
}

impl Lift {
    fn push(&mut self, f: Field, ys: &[i128]) {
        let p = f.0 as u128;
        match self {
            Self::Empty => *self = Self::Residues(p, ys.iter().map(|&y| y as u128).collect()),
            Self::Fixed(xs) => {
                if xs
                    .as_ref()
                    .is_some_and(|xs| xs.iter().zip(ys).any(|(&x, &y)| x.rem_euclid(f.0) != y))
                {
                    *xs = None;
                }
            }
            Self::Residues(m, xs) => {
                let inv = f.inverse((*m % p) as i128);
                let digit =
                    |x: u128, y: i128| ((y - (x % p) as i128) * inv).rem_euclid(f.0) as u128;
                if let Some(next) = m.checked_mul(p) {
                    for (x, &y) in xs.iter_mut().zip(ys) {
                        *x += *m * digit(*x, y);
                    }
                    *m = next;
                } else {
                    *self = Self::Fixed(
                        xs.iter()
                            .zip(ys)
                            .map(|(&x, &y)| {
                                let t = digit(x, y);
                                if let Some(z) = t
                                    .checked_mul(*m)
                                    .and_then(|z| z.checked_add(x))
                                    .and_then(|z| i128::try_from(z).ok())
                                {
                                    return Some(z);
                                }
                                let magnitude = (p - t - 1).checked_mul(*m)?.checked_add(*m - x)?;
                                (magnitude <= i128::MIN.unsigned_abs())
                                    .then(|| (magnitude as i128).wrapping_neg())
                            })
                            .collect(),
                    );
                }
            }
        }
    }
}
