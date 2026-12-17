//! Search for trees carrying a hub law by residues of their branch types.
//!
//! A branch type's center term R = (1 − φ)⁻¹, with φ the sum of the inverse
//! hub pivots below its connector, is one element of Q\[y\]/(h). The center
//! pivot of a tree vanishes exactly when Σ copies·R over its types equals
//! y − leaves, which is linear in the copies. Modulo a prime, the residues at
//! y² and above of the terms copies·R then sum to zero. Filing every such
//! term by those residues finds the last type of a center by one lookup, so
//! two types cost about the menu and three about its square.
//!
//! One rule bounds the search. From the top root θ upward no pivot of a tree
//! that carries the law decreases, so at an integer n ≥ θ each pivot below
//! the center is positive and the center's is not negative.

use super::branch::{BranchTree, Roots};
use crate::polynomial::{Error, add, mul};
use std::{vec, vec::Vec};

mod inverse;

/// The sieve's prime, 2³¹ − 1, so that a product of residues fits `u64`.
const PRIME: u64 = 2_147_483_647;
/// Largest law degree the residue arrays hold.
const MOST: usize = 8;

type Residue = [u64; MOST];

/// What [`BranchTree::search`] found, and how far its sieve reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchSearch {
    /// Every tree found that carries the law, fewest vertices first.
    pub trees: Vec<BranchTree>,
    /// Branch types sieved.
    pub types: usize,
    /// Branch types not sieved: a pivot is singular modulo the prime yet not
    /// refuted at the top root. A pivot that vanishes there excludes its type.
    pub singular: usize,
    /// Sieve survivors the certificate refuted.
    pub refuted: usize,
    /// Sieve survivors the certificate could not decide within `i128`.
    pub undecided: usize,
    /// Whether the law was shown irreducible modulo a prime below 100. On
    /// a reducible law a tree can carry a root of one factor only, so its
    /// center equation need not hold modulo the whole law.
    pub irreducible: bool,
}

impl BranchSearch {
    /// Whether every tree of the menu that carries the law is in
    /// [`trees`](Self::trees): the law is irreducible, so each such tree
    /// meets the center equation modulo the law; no type escaped the sieve;
    /// and every survivor was decided.
    pub fn exhaustive(&self) -> bool {
        self.irreducible && self.singular == 0 && self.undecided == 0
    }
}

impl BranchTree {
    /// Every tree carrying the monic `law` whose center has leaves and copies
    /// of at most two branch types from this menu: a simple type is a
    /// connector whose hubs carry only leaves; a deeper type is a connector
    /// to equal hubs, each with leaves and copies of one simple type of at
    /// most `child_hubs` hubs. Each tree is certified by
    /// [`carries`](Self::carries).
    ///
    /// The menu is finite. With n the least integer that no root of `law`
    /// exceeds, the Perron root θ ≤ n, so at n every pivot below the center
    /// is positive and the center's is not negative: a hub has fewer than n
    /// leaves, a connector's hubs with leaf counts e satisfy
    /// Σ 1/(n − e) < 1, and the center has leaves + Σ copies·R(n) ≤ n, which
    /// keeps its degree below n, since every R(n) exceeds one.
    ///
    /// Returns [`Error::InvalidFactor`] unless `law` is monic of degree 2 to
    /// 8, and [`Error::ArithmeticLimit`] when the bounds exceed `i128`.
    pub fn search(law: &[i128], child_hubs: usize) -> Result<BranchSearch, Error> {
        sieve(law, usize::MAX, child_hubs, PRIME, false)
    }

    /// As [`search`](Self::search), over the smaller menu whose connectors
    /// at the center join at most `hubs` hubs. With `child_hubs` bounded
    /// too, the types number at most a fixed power of n, so small caps
    /// answer in a fraction of the time; an empty result excludes only
    /// this menu.
    pub fn search_within(
        law: &[i128],
        hubs: usize,
        child_hubs: usize,
    ) -> Result<BranchSearch, Error> {
        sieve(law, hubs, child_hubs, PRIME, false)
    }

    /// As [`search`](Self::search), and also every such tree whose center
    /// has three branch types of which at most one is deeper. The two
    /// simple types are tried in pairs, which the bound on the center keeps
    /// few: the more a type weighs at n, the fewer partners it has.
    pub fn search_three(law: &[i128], child_hubs: usize) -> Result<BranchSearch, Error> {
        sieve(law, usize::MAX, child_hubs, PRIME, true)
    }
}

/// Degree, integer upper bound for the root, and common weight denominator.
fn bounds(law: &[i128]) -> Result<(usize, usize, i128), Error> {
    let d = law.len().wrapping_sub(1);
    if !(2..=MOST).contains(&d) || law[d] != 1 {
        return Err(Error::InvalidFactor);
    }
    let (roots, mut top) = (Roots::of(law)?, 1);
    while roots.above(top, 1)? > 0 {
        top = add(top, 1)?;
    }
    // Leaf weights 1/(n − e) as integers over lcm(1..=n), with room for n times it.
    let mut scale = 1;
    for k in 2..=top {
        let (mut a, mut b) = (scale, k);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        scale = mul(scale / a, k)?;
    }
    mul(scale, top)?;
    let n = usize::try_from(top).map_err(|_| Error::ArithmeticLimit)?;
    Ok((d, n, scale))
}

fn sieve(
    law: &[i128],
    hubs: usize,
    child_hubs: usize,
    prime: u64,
    three: bool,
) -> Result<BranchSearch, Error> {
    let (d, n, scale) = bounds(law)?;
    let top = n as i128;
    let ring = Ring::new(law, prime);
    let unit: Vec<_> = (0..n)
        .map(|e| ring.inverse(&ring.hub(e, 0, &[0; MOST])))
        .collect();
    let menu = Menu {
        ring: &ring,
        n,
        top,
        scale,
        hubs,
        child_hubs,
        unit: &unit,
    };
    let (mut residues, mut weights, mut stuck) = (Vec::new(), Vec::new(), Vec::new());
    let mut pairable = Vec::new();
    menu.simple(
        0,
        scale,
        &[0; MOST],
        &mut Vec::new(),
        &mut |r, weight, simple, kind| match r {
            Some(r) => {
                if three && simple {
                    pairable.push(weights.len());
                }
                residues.extend(r[..d].iter().map(|&x| x as u32));
                weights.push(weight);
            }
            None => stuck.push(kind()),
        },
    );
    // A pivot singular modulo the prime may vanish at the top root, which
    // excludes its type exactly; otherwise the type escapes the sieve.
    let mut singular = 0;
    for parents in stuck {
        let lone = BranchTree::from_branches(0, vec![(1, parents.clone())]);
        match lone.admits(law) {
            Ok(false) if !parents.is_empty() => {}
            Ok(_) | Err(Error::ArithmeticLimit) => singular += 1,
            Err(e) => return Err(e),
        }
    }
    let found = centers(&ring, &residues, &weights, n, &pairable);
    let mut wanted: Vec<usize> = found.iter().flat_map(|f| f.1.iter().map(|t| t.0)).collect();
    wanted.sort_unstable();
    wanted.dedup();
    let mut kinds = vec![Vec::new(); wanted.len()];
    let mut index = 0;
    menu.simple(
        0,
        scale,
        &[0; MOST],
        &mut Vec::new(),
        &mut |r, _, _, kind| {
            if r.is_some() {
                if let Ok(at) = wanted.binary_search(&index) {
                    kinds[at] = kind();
                }
                index += 1;
            }
        },
    );
    let mut leads: Vec<BranchTree> = found
        .iter()
        .map(|(leaves, types)| {
            let branches = types.iter().map(|&(t, k)| {
                let at = wanted
                    .binary_search(&t)
                    .expect("every wanted type was named");
                (k, kinds[at].clone())
            });
            BranchTree::from_branches(*leaves, branches.collect())
        })
        .collect();
    leads.sort_unstable();
    leads.dedup();
    let mut search = BranchSearch {
        trees: Vec::new(),
        types: weights.len(),
        singular,
        refuted: 0,
        undecided: 0,
        irreducible: irreducible(law),
    };
    for tree in leads {
        match tree.carries(law) {
            Ok(true) => search.trees.push(tree),
            Ok(false) => search.refuted += 1,
            Err(Error::ArithmeticLimit) => search.undecided += 1,
            Err(e) => return Err(e),
        }
    }
    Ok(search)
}

/// F_p\[y\]/(h) for a monic h of degree `d`, with `h` its lower coefficients.
struct Ring {
    prime: u64,
    d: usize,
    h: Residue,
}

impl Ring {
    fn new(law: &[i128], prime: u64) -> Self {
        let d = law.len() - 1;
        let mut h = [0; MOST];
        for (slot, &c) in h.iter_mut().zip(&law[..d]) {
            *slot = c.rem_euclid(i128::from(prime)) as u64;
        }
        Self { prime, d, h }
    }

    fn times(&self, a: &Residue, b: &Residue) -> Residue {
        let p = self.prime;
        let mut out = [0; MOST];
        for &c in b[..self.d].iter().rev() {
            out = self.times_y(&out);
            for (slot, &x) in out.iter_mut().zip(a) {
                *slot = (*slot + c * x) % p;
            }
        }
        out
    }

    fn power(&self, a: &Residue, mut e: u64) -> Residue {
        let (mut x, mut out) = (*a, [0; MOST]);
        out[0] = 1;
        while e > 0 {
            if e & 1 == 1 {
                out = self.times(&out, &x);
            }
            x = self.times(&x, &x);
            e >>= 1;
        }
        out
    }

    fn times_y(&self, a: &Residue) -> Residue {
        let (p, top) = (self.prime, a[self.d - 1]);
        let mut out = [0; MOST];
        out[1..self.d].copy_from_slice(&a[..self.d - 1]);
        for (slot, &c) in out[..self.d].iter_mut().zip(&self.h) {
            *slot = (*slot + (p - c) * top) % p;
        }
        out
    }

    /// The inverse, by elimination on the columns a·yʲ, or `None` if singular.
    fn inverse(&self, a: &Residue) -> Option<Residue> {
        let (p, d) = (self.prime, self.d);
        let mut m = [[0; MOST + 1]; MOST];
        let mut column = *a;
        for j in 0..d {
            for (row, &x) in m.iter_mut().zip(&column[..d]) {
                row[j] = x;
            }
            column = self.times_y(&column);
        }
        m[0][d] = 1;
        for c in 0..d {
            let pivot = (c..d).find(|&r| m[r][c] != 0)?;
            m.swap(c, pivot);
            let scale = power(m[c][c], p - 2, p);
            for x in &mut m[c][c..=d] {
                *x = *x * scale % p;
            }
            let lead = m[c];
            for (r, row) in m[..d].iter_mut().enumerate() {
                if r != c && row[c] != 0 {
                    let f = p - row[c];
                    for j in c..=d {
                        row[j] = (row[j] + f * lead[j]) % p;
                    }
                }
            }
        }
        let mut out = [0; MOST];
        for (slot, row) in out.iter_mut().zip(&m[..d]) {
            *slot = row[d];
        }
        Some(out)
    }

    /// y − leaves − copies·r, a hub's pivot.
    fn hub(&self, leaves: usize, copies: usize, r: &Residue) -> Residue {
        let p = self.prime;
        let k = copies as u64 % p;
        let mut out = [0; MOST];
        for (slot, &x) in out[..self.d].iter_mut().zip(r) {
            *slot = (p - k * x % p) % p;
        }
        out[0] = (out[0] + p - leaves as u64 % p) % p;
        out[1] = (out[1] + 1) % p;
        out
    }

    /// 1 − copies·r, a connector's pivot.
    fn connector(&self, copies: usize, r: &Residue) -> Residue {
        let p = self.prime;
        let k = copies as u64 % p;
        let mut out = [0; MOST];
        for (slot, &x) in out[..self.d].iter_mut().zip(r) {
            *slot = (p - k * x % p) % p;
        }
        out[0] = (out[0] + 1) % p;
        out
    }
}

/// The primes below 100.
fn primes() -> impl Iterator<Item = u64> {
    (2..100_u64).filter(|&q| (2..q).take_while(|k| k * k <= q).all(|k| q % k != 0))
}

/// Whether the monic `law` is irreducible modulo some prime q below 100,
/// and so over Q. Modulo q, a polynomial of degree d with a factor of degree
/// at most d/2 has an irreducible factor of some degree i ≤ d/2, which
/// divides y^(qⁱ) − y; coprime to every such difference, it is irreducible.
/// A law with no such prime, as when its Galois group has no d-cycle, is
/// not shown irreducible.
fn irreducible(law: &[i128]) -> bool {
    primes().any(|q| {
        let ring = Ring::new(law, q);
        let mut x = [0; MOST];
        x[1] = 1;
        (1..=ring.d / 2).all(|_| {
            x = ring.power(&x, q);
            let mut difference: Vec<u64> = x[..ring.d].to_vec();
            difference[1] = (difference[1] + q - 1) % q;
            let mut h = ring.h[..ring.d].to_vec();
            h.push(1);
            coprime(h, difference, q)
        })
    })
}

/// Whether the monic `law` is squarefree modulo some prime below 100, and
/// so over Q: a square factor over Q is monic and divides the law modulo
/// every prime.
pub(super) fn squarefree(law: &[i128]) -> bool {
    primes().any(|q| {
        let f: Vec<u64> = law
            .iter()
            .map(|&c| c.rem_euclid(i128::from(q)) as u64)
            .collect();
        let slope = f
            .iter()
            .enumerate()
            .skip(1)
            .map(|(k, &c)| k as u64 % q * c % q)
            .collect();
        coprime(f, slope, q)
    })
}

/// A common factor of the monic law can be taken monic over the integers,
/// so it survives reduction modulo PRIME even if p loses degree.
pub(super) fn certified_coprime(law: &[i128], p: &[i128]) -> bool {
    let reduce = |poly: &[i128]| {
        poly.iter()
            .map(|&c| c.rem_euclid(i128::from(PRIME)) as u64)
            .collect()
    };
    coprime(reduce(law), reduce(p), PRIME)
}

/// Whether f, with a nonzero leading coefficient, and g share no factor
/// modulo the prime q: Euclid ends at a nonzero constant.
fn coprime(mut f: Vec<u64>, mut g: Vec<u64>, q: u64) -> bool {
    loop {
        while g.last() == Some(&0) {
            g.pop();
        }
        let Some(&lead) = g.last() else {
            return f.len() == 1;
        };
        let inverse = power(lead, q - 2, q);
        while f.len() >= g.len() {
            let (scale, shift) = (f[f.len() - 1] * inverse % q, f.len() - g.len());
            for (i, &c) in g.iter().enumerate() {
                f[shift + i] = (f[shift + i] + q - scale * c % q) % q;
            }
            while f.last() == Some(&0) {
                f.pop();
            }
        }
        (f, g) = (g, f);
    }
}

fn power(mut x: u64, mut e: u64, p: u64) -> u64 {
    let mut out = 1;
    while e > 0 {
        if e & 1 == 1 {
            out = out * x % p;
        }
        x = x * x % p;
        e >>= 1;
    }
    out
}

/// The branch types within the bounds, visited in one fixed order.
struct Menu<'a> {
    ring: &'a Ring,
    n: usize,
    top: i128,
    scale: i128,
    /// Most hubs on a connector that meets the center.
    hubs: usize,
    child_hubs: usize,
    /// (y − e)⁻¹ for each leaf count e below n.
    unit: &'a [Option<Residue>],
}

impl Menu<'_> {
    /// Simple types extending `hubs` by leaf counts from `low`, with `left`
    /// the unspent weight below `scale` and `phi` the inverse hub pivots so
    /// far. `visit` gets each type's R, or `None` if it escapes the sieve,
    /// then its [`weight`] and whether it is simple.
    fn simple(
        &self,
        low: usize,
        left: i128,
        phi: &Residue,
        hubs: &mut Vec<usize>,
        visit: &mut impl FnMut(Option<&Residue>, u32, bool, &dyn Fn() -> Vec<usize>),
    ) {
        for e in low..self.n {
            let w = self.scale / (self.top - e as i128);
            if w >= left {
                break;
            }
            hubs.push(e);
            if let Some(unit) = &self.unit[e] {
                let p = self.ring.prime;
                let mut next = *phi;
                for (x, &u) in next.iter_mut().zip(unit) {
                    *x = (*x + u) % p;
                }
                let r = self.ring.inverse(&self.ring.connector(1, &next));
                if hubs.len() <= self.hubs {
                    visit(r.as_ref(), weight(self.scale, left - w), true, &|| {
                        let mut out = Vec::new();
                        hang(&mut out, 0, hubs);
                        out
                    });
                }
                if let Some(r) = r
                    && hubs.len() <= self.child_hubs
                {
                    self.deeper(&r, left - w, hubs, visit);
                }
                if hubs.len() < self.hubs.max(self.child_hubs) {
                    self.simple(e, left - w, &next, hubs, visit);
                }
            } else {
                // y − e escapes, and with it every type with a hub of e leaves.
                visit(None, 0, true, &Vec::new);
            }
            hubs.pop();
        }
    }

    /// Connectors to `high` equal hubs, each with `leaves` leaves and `below`
    /// copies of the simple type `child`, whose R is `r` and whose unspent
    /// weight is `left`. Its R exceeds scale/left, which bounds the rest.
    fn deeper(
        &self,
        r: &Residue,
        left: i128,
        child: &[usize],
        visit: &mut impl FnMut(Option<&Residue>, u32, bool, &dyn Fn() -> Vec<usize>),
    ) {
        let (n, scale) = (self.top, self.scale);
        for below in 1..self.n {
            let b = below as i128 * scale;
            if (n - 1) * left <= b {
                break;
            }
            for leaves in 0..self.n {
                if (n - leaves as i128 - 1) * left <= b {
                    break;
                }
                // The hub pivot is shared by every count of equal hubs.
                let Some(pivot) = self.ring.inverse(&self.ring.hub(leaves, below, r)) else {
                    visit(None, 0, false, &|| nested(1, leaves, below, child));
                    continue;
                };
                // At n the hub pivot is hub/left and the connector's is rest/hub.
                let hub = (n - leaves as i128) * left - b;
                for high in 1..=self.hubs.min(self.n - 1) {
                    let rest = hub - high as i128 * left;
                    if rest <= 0 {
                        break;
                    }
                    let r = self.ring.inverse(&self.ring.connector(high, &pivot));
                    visit(r.as_ref(), weight(hub, rest), false, &|| {
                        nested(high, leaves, below, child)
                    });
                }
            }
        }
    }
}

/// Appends the parent labels of a connector under `parent` whose hubs have
/// these leaf counts; a vertex's label is its position in `out` plus one.
fn hang(out: &mut Vec<usize>, parent: usize, hubs: &[usize]) {
    out.push(parent);
    let connector = out.len();
    for &e in hubs {
        out.push(connector);
        let hub = out.len();
        out.extend(std::iter::repeat_n(hub, e));
    }
}

fn nested(high: usize, leaves: usize, below: usize, child: &[usize]) -> Vec<usize> {
    let mut out = vec![0];
    for _ in 0..high {
        out.push(1);
        let hub = out.len();
        out.extend(std::iter::repeat_n(hub, leaves));
        for _ in 0..below {
            hang(&mut out, hub, child);
        }
    }
    out
}

/// Fraction bits of a [`weight`].
const FRACTION: u32 = 20;

/// num/den rounded down to a multiple of 2^−[`FRACTION`], at most `u32::MAX`
/// of them: a type's R at n, which its R at the top root is not below.
fn weight(num: i128, den: i128) -> u32 {
    let fraction = (num % den)
        .checked_mul(1 << FRACTION)
        .map_or(0, |x| x / den);
    let whole = (num / den).checked_mul(1 << FRACTION);
    whole
        .and_then(|x| u32::try_from(x + fraction).ok())
        .unwrap_or(u32::MAX)
}

/// Every (leaves, [(type, copies)]) whose residues sum to y − leaves modulo
/// the prime and whose weights leave the center pivot at n nonnegative, with
/// one or two types, or with three of which two are in `pairable`.
///
/// Each term copies·R is filed under minus its residues at y² and above,
/// which sum to zero over a center. The last type of a center is then filed
/// under the sum of the others, so k types cost the menu to the power k − 1.
fn centers(
    ring: &Ring,
    residues: &[u32],
    weights: &[u32],
    n: usize,
    pairable: &[usize],
) -> Vec<(usize, Vec<(usize, usize)>)> {
    let (p, d) = (ring.prime, ring.d);
    let room = (n as u64) << FRACTION;
    let at = |t: usize| &residues[t * d..(t + 1) * d];
    let multiple = |t: usize, k: usize| {
        let mut v = [0; MOST];
        for (x, &r) in v.iter_mut().zip(&at(t)[2..]) {
            *x = k as u64 * u64::from(r) % p;
        }
        v
    };
    let key = |v: &Residue| {
        v[..d - 2]
            .iter()
            .fold(0_u64, |h, &x| (h ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    };
    let mut filed: Vec<(u64, u32, u32)> = Vec::new();
    for (t, &w) in weights.iter().enumerate() {
        for k in 1..=(room / u64::from(w)) as usize {
            let minus = multiple(t, k).map(|x| (p - x) % p);
            filed.push((key(&minus), t as u32, k as u32));
        }
    }
    filed.sort_unstable();
    // Sixteen buckets of leading key bits to a term: an empty one skips the lookup.
    let bits = (filed.len() * 16).next_power_of_two().max(64);
    let shift = 64 - bits.trailing_zeros();
    let mut present = vec![0_u64; bits / 64];
    for &(key, ..) in &filed {
        let i = (key >> shift) as usize;
        present[i / 64] |= 1 << (i % 64);
    }
    // The terms that cancel `v` at y² and above.
    let cancelling = |v: &Residue| {
        let key = key(v);
        let i = (key >> shift) as usize;
        let from = if present[i / 64] >> (i % 64) & 1 == 1 {
            filed.partition_point(|entry| entry.0 < key)
        } else {
            filed.len()
        };
        filed[from..]
            .iter()
            .take_while(move |entry| entry.0 == key)
            .map(|&(_, t, k)| (t as usize, k as usize))
    };
    let mut found = Vec::new();
    let mut keep = |terms: &[(usize, usize)]| {
        let sum = |j: usize| {
            terms
                .iter()
                .fold(0, |s, &(t, k)| (s + k as u64 * u64::from(at(t)[j])) % p)
        };
        if (2..d).any(|j| sum(j) != 0) || sum(1) != 1 {
            return;
        }
        let leaves = (p - sum(0)) % p;
        let weight = terms.iter().fold(leaves << FRACTION, |s, &(t, k)| {
            s + k as u64 * u64::from(weights[t])
        });
        if weight <= room {
            found.push((leaves as usize, terms.to_vec()));
        }
    };
    for &(_, t, k) in &filed {
        let first = (t as usize, k as usize);
        let v = multiple(first.0, first.1);
        if v == [0; MOST] {
            keep(&[first]);
        }
        for second in cancelling(&v) {
            if second.0 > first.0 {
                keep(&[first, second]);
            }
        }
    }
    // Two pairable types, lightest first, with room left for a third.
    let Some(lightest) = weights.iter().map(|&w| u64::from(w)).min() else {
        return found;
    };
    let mut order = pairable.to_vec();
    order.sort_unstable_by_key(|&t| weights[t]);
    for (i, &t1) in order.iter().enumerate() {
        let w1 = u64::from(weights[t1]);
        for &t2 in &order[i + 1..] {
            let w2 = u64::from(weights[t2]);
            if w1 + w2 + lightest > room {
                break;
            }
            for k1 in 1..=((room - w2 - lightest) / w1) as usize {
                let mut v = multiple(t1, k1);
                for k2 in 1..=((room - k1 as u64 * w1 - lightest) / w2) as usize {
                    for (x, &r) in v.iter_mut().zip(&at(t2)[2..]) {
                        *x = (*x + u64::from(r)) % p;
                    }
                    for third in cancelling(&v) {
                        keep(&[(t1, k1), (t2, k2), third]);
                    }
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every tree the menu holds that carries `law`, by the certificate
    /// alone: one or two types at the center, and with `three` also three of
    /// which at most one is deeper. A connector at the center joins at most
    /// `hubs` hubs.
    fn direct(law: &[i128], hubs: usize, child_hubs: usize, three: bool) -> Vec<BranchTree> {
        let (roots, mut top) = (Roots::of(law).unwrap(), 1);
        while roots.above(top, 1).unwrap() > 0 {
            top += 1;
        }
        let scale = (2..=top).fold(1, |l, k| {
            let (mut a, mut b) = (l, k);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            l / a * k
        });
        let n = top as usize;
        // Modulo y² every pivot the enumeration inverts is a unit, so the
        // menu is visited whole; residues are ignored.
        let ring = Ring {
            prime: PRIME,
            d: 2,
            h: [0; MOST],
        };
        let unit: Vec<_> = (0..n).map(|_| Some([0; MOST])).collect();
        let menu = Menu {
            ring: &ring,
            n,
            top,
            scale,
            hubs,
            child_hubs,
            unit: &unit,
        };
        let mut kinds = Vec::new();
        menu.simple(
            0,
            scale,
            &[0; MOST],
            &mut Vec::new(),
            &mut |_, _, simple, kind| {
                kinds.push((kind(), simple));
            },
        );
        let mut trees = Vec::new();
        let mut consider = |leaves: usize, branches: &[(usize, &Vec<usize>)]| {
            let branches = branches
                .iter()
                .map(|&(k, kind)| (k, kind.clone()))
                .collect();
            let tree = BranchTree::from_branches(leaves, branches);
            if tree.carries(law).unwrap() {
                trees.push(tree);
            }
        };
        for (i, (a, a_simple)) in kinds.iter().enumerate() {
            for k1 in 1..n {
                for leaves in 0..n - k1 {
                    consider(leaves, &[(k1, a)]);
                }
                for (j, (b, b_simple)) in kinds.iter().enumerate().skip(i + 1) {
                    for k2 in 1..n - k1 {
                        for leaves in 0..n - k1 - k2 {
                            consider(leaves, &[(k1, a), (k2, b)]);
                        }
                        for (c, c_simple) in &kinds[j + 1..] {
                            let simple = [a_simple, b_simple, c_simple];
                            if !three || simple.iter().filter(|x| !***x).count() > 1 {
                                continue;
                            }
                            for k3 in 1..n - k1 - k2 {
                                for leaves in 0..n - k1 - k2 - k3 {
                                    consider(leaves, &[(k1, a), (k2, b), (k3, c)]);
                                }
                            }
                        }
                    }
                }
            }
        }
        trees.sort_unstable();
        trees.dedup();
        trees
    }

    #[test]
    fn the_sieve_finds_what_the_certificate_finds() {
        // Degree two keeps no residue above y, so every term is filed under
        // one key: single types and all pairs are tried.
        for (law, child_hubs) in [(&[3, -5, 1][..], 2), (&[1, -4, 1], 2)] {
            let found = BranchTree::search(law, child_hubs).unwrap();
            assert!(found.exhaustive(), "{law:?}");
            let expected = direct(law, usize::MAX, child_hubs, false);
            assert!(!expected.is_empty(), "{law:?}");
            assert_eq!(found.trees, expected, "{law:?}");
            // A cap on the hubs of a center connector keeps exactly the
            // trees within it, over a smaller menu.
            let capped = BranchTree::search_within(law, 1, child_hubs).unwrap();
            assert!(capped.exhaustive() && capped.types < found.types);
            assert_eq!(capped.trees, direct(law, 1, child_hubs, false));
        }
    }

    #[test]
    fn the_three_type_sieve_finds_what_the_certificate_finds() {
        // y³ − 6y² + 7y − 1 keeps one residue above y. Its simple types
        // carry it once with at most two at the center and once with three.
        let law = [-1, 7, -6, 1];
        let found = BranchTree::search_three(&law, 0).unwrap();
        assert!(found.exhaustive());
        assert_eq!(found.trees, direct(&law, usize::MAX, 0, true));
        let two = BranchTree::search(&law, 0).unwrap().trees.len();
        assert_eq!((two, found.trees.len()), (1, 2));
    }

    #[test]
    #[ignore = "brute force over triples of 59 types; run in release"]
    fn the_three_type_sieve_keeps_at_most_one_deeper_type() {
        let law = [-1, 7, -6, 1];
        let found = BranchTree::search_three(&law, 1).unwrap();
        assert!(found.exhaustive());
        assert_eq!(found.trees, direct(&law, usize::MAX, 1, true));
        let two = BranchTree::search(&law, 1).unwrap().trees.len();
        assert_eq!((found.types, two, found.trees.len()), (59, 10, 11));
    }

    #[test]
    fn a_singular_residue_is_not_an_exclusion() {
        // y² − 5y + 3 vanishes at y = 0 modulo 3, so y − 0 has no inverse
        // there: the sieve reports what escaped instead of excluding it.
        let law = [3, -5, 1];
        let found = sieve(&law, usize::MAX, 2, 3, false).unwrap();
        assert!(found.singular > 0 && !found.exhaustive());
        let all = direct(&law, usize::MAX, 2, false);
        assert!(found.trees.iter().all(|tree| all.contains(tree)));
    }

    #[test]
    fn only_an_irreducible_law_makes_the_search_exhaustive() {
        assert!(irreducible(&[3, -5, 1]));
        // (y − 1)(y² − 5y + 3).
        assert!(!irreducible(&[-3, 8, -6, 1]));
        assert!(!BranchTree::search(&[-3, 8, -6, 1], 0).unwrap().exhaustive());
        // y⁴ + 1 is irreducible over Q but factors modulo every prime.
        assert!(!irreducible(&[1, 0, 0, 0, 1]));
    }

    #[test]
    fn only_a_monic_law_of_degree_two_to_eight_is_searched() {
        for law in [&[-3, 1][..], &[3, -5, 2], &[1; 10]] {
            assert_eq!(BranchTree::search(law, 0), Err(Error::InvalidFactor));
        }
    }
}
