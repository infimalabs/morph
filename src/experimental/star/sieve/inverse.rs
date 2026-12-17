//! Complete a fixed center without materializing a menu of missing branches.
use super::{
    BranchSearch, BranchTree, Error, MOST, PRIME, Residue, Ring, bounds, hang, irreducible, nested,
    power,
};
use crate::polynomial::{div_rem, gcd_counted, mul, sturm::at, sub};
use std::{vec, vec::Vec};

impl BranchTree {
    /// Add one or more copies of one missing branch type to this rooted tree.
    /// Vertex zero fixes the center; its leaves and all existing branches stay.
    /// The missing connector may join hubs bearing only leaves, or equal hubs
    /// bearing leaves and copies of one simple connector of at most `child_hubs`
    /// hubs. Set `child_hubs` to zero for simple completions only.
    ///
    /// As in [`Self::search`], the monic law has degree 2 to 8. Every result is
    /// checked by [`Self::carries`]. [`BranchSearch::exhaustive`] distinguishes
    /// a complete answer from one limited by the law or checked arithmetic.
    /// Here `types` counts bounded proposals sent to the certificate, not a
    /// stored menu. Memory does not grow with the number of rejected shapes.
    pub fn complete_branch(&self, law: &[i128], child_hubs: usize) -> Result<BranchSearch, Error> {
        let (_, n, scale) = bounds(law)?;
        let mut result = BranchSearch {
            trees: Vec::new(),
            types: 0,
            singular: 0,
            refuted: 0,
            undecided: 0,
            irreducible: irreducible(law),
        };
        let degree = self.leaves + self.branches.iter().map(|(k, _)| k).sum::<usize>();
        // Every non-leaf connector contributes strictly more than one at n.
        let copies = n.saturating_sub(degree + 1);
        if copies == 0 {
            return Ok(result);
        }
        let super::super::Reading {
            numerator: num,
            denominator: den,
        } = match self.remaining(law) {
            Ok(Some(c)) => c,
            Ok(None) => return Ok(result),
            Err(Error::ArithmeticLimit) => {
                result.undecided += 1;
                return Ok(result);
            }
            Err(e) => return Err(e),
        };
        let inverse = Inverse {
            law,
            ring: Ring::new(law, PRIME),
            n,
            scale,
            values: (0..n - 1)
                .map(|e| at(law, e as i128, 1))
                .collect::<Result<_, _>>()?,
        };
        let mut certify = |parents: Vec<usize>, copies: usize| -> Result<(), Error> {
            let mut kinds = self.branches.clone();
            kinds.push((copies, parents));
            let tree = Self::from_branches(self.leaves, kinds);
            result.types += 1;
            match tree.carries(law) {
                Ok(true) => result.trees.push(tree),
                Ok(false) => result.refuted += 1,
                Err(Error::ArithmeticLimit) => result.undecided += 1,
                Err(e) => return Err(e),
            }
            Ok(())
        };
        // For C=num/den, v copies of a simple type give Σm_f/(y-f)+v/C=1.
        let simple = inverse.solve(&num, &den, copies, n - 1, |hubs, v| {
            let mut parents = Vec::new();
            hang(&mut parents, 0, hubs);
            certify(parents, v)
        });
        let mut refused = 0;
        let mut account = |r| match r {
            Err(Error::ArithmeticLimit) => {
                refused += 1;
                Ok(())
            }
            other => other,
        };
        account(simple)?;
        if child_hubs > 0 {
            for v in 1..=copies {
                // For H equal hubs the hub pivot is H*C/(C-v). Its child
                // connectors must contribute U/V = y-e-H*C/(C-v).
                let base = difference(&num, v, &den);
                let vpoly = match base {
                    Ok(p) => p,
                    Err(err) => {
                        account(Err(err))?;
                        continue;
                    }
                };
                if vpoly.iter().all(|&c| c == 0) {
                    continue;
                } // C=v cannot pay for a non-leaf.
                for high in 1..n - 1 {
                    for leaves in 0..n - high - 1 {
                        let below_max = n - high - leaves - 1;
                        let mut search = || -> Result<(), Error> {
                            let mut yv = vec![0];
                            yv.extend(&vpoly);
                            let u = difference(&difference(&yv, leaves, &vpoly)?, high, &num)?;
                            let u = div_rem(&u, law)?.1;
                            if u.is_empty() {
                                return Ok(());
                            } // b positive, child value positive
                            inverse.solve(&u, &vpoly, below_max, child_hubs, |child, below| {
                                certify(nested(high, leaves, below, child), v)
                            })
                        };
                        account(search())?;
                    }
                }
            }
        }
        result.undecided += refused;
        result.trees.sort_unstable();
        result.trees.dedup();
        Ok(result)
    }
}

fn difference(a: &[i128], k: usize, b: &[i128]) -> Result<Vec<i128>, Error> {
    (0..a.len().max(b.len()))
        .map(|j| {
            sub(
                a.get(j).copied().unwrap_or(0),
                mul(k as i128, b.get(j).copied().unwrap_or(0))?,
            )
        })
        .collect()
}

struct Inverse<'a> {
    law: &'a [i128],
    ring: Ring,
    n: usize,
    scale: i128,
    values: Vec<i128>,
}

impl Inverse<'_> {
    fn residue(&self, p: &[i128]) -> Residue {
        let mut a = [0; MOST];
        for &c in p.iter().rev() {
            a = self.ring.times_y(&a);
            a[0] = (a[0] + c.rem_euclid(PRIME as i128) as u64) % PRIME;
        }
        a
    }
    fn linear(&self, p: &Residue, e: usize) -> Residue {
        let mut q = self.ring.times_y(p);
        for (a, &b) in q.iter_mut().zip(p) {
            *a = (*a + (PRIME - e as u64) * b) % PRIME;
        }
        q
    }

    // Solve Σm_e U/(y-e) + b V = U. Both the support and the positive b
    // are unknown. Prune impossible poles before building any columns.
    fn solve(
        &self,
        u: &[i128],
        v: &[i128],
        max_b: usize,
        cap: usize,
        mut visit: impl FnMut(&[usize], usize) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let n = self.n;
        let mut poles = (0..n - 1).collect::<Vec<_>>();
        let base = self
            .values
            .iter()
            .enumerate()
            .map(|(e, &h)| {
                let h = h.unsigned_abs();
                if h == 0 {
                    return Ok(1);
                } // no nonzero modulus at this pole
                Ok(h / gcd_counted(h, at(u, e as i128, 1)?.unsigned_abs(), &mut 0))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let mut steps = vec![1; n - 1];
        loop {
            for &e in &poles {
                // Cancel the gcd one factor at a time: no factorial product.
                let mut step = base[e];
                for &f in &poles {
                    if f != e {
                        step /= gcd_counted(step, e.abs_diff(f) as u128, &mut 0);
                    }
                }
                steps[e] = usize::try_from(step).unwrap_or(usize::MAX);
            }
            let old = poles.len();
            poles.retain(|&e| steps[e] < n - e && steps[e] <= cap);
            if old == poles.len() {
                break;
            }
        }
        if poles.is_empty() {
            return Ok(());
        }
        // Multiply the equation by S=∏(y-e). Prefixes/suffixes give S/(y-e)
        // without dividing even when the reduction of h mod PRIME is singular.
        let mut one = [0; MOST];
        one[0] = 1;
        let mut prefixes = vec![one];
        for &e in &poles {
            prefixes.push(self.linear(prefixes.last().unwrap(), e));
        }
        let s = *prefixes.last().unwrap();
        let u = self.residue(u);
        let vars = poles.len() + 1;
        let mut rows = vec![vec![0; vars + 1]; self.law.len() - 1];
        let mut suf = u;
        for (j, &e) in poles.iter().enumerate().rev() {
            let col = self.ring.times(&suf, &prefixes[j]);
            for (row, x) in rows.iter_mut().zip(col) {
                row[j] = x * steps[e] as u64 % PRIME;
            }
            suf = self.linear(&suf, e);
        }
        let last = self.ring.times(&self.residue(v), &s);
        for ((row, x), rhs) in rows.iter_mut().zip(last).zip(suf) {
            row[vars - 1] = x;
            row[vars] = rhs;
        }
        // The integer boxes fit below PRIME (the common denominator in bounds
        // already limits n). Modular pivots have a unique bounded lift once
        // free columns are chosen. A rank drop only increases free choices.
        let mut bounds: Vec<_> = poles
            .iter()
            .map(|&e| (0, cap.min(n - e - 1) / steps[e]))
            .collect();
        bounds.push((1, max_b));
        let mut hubs = Vec::new();
        solutions(&mut rows, &bounds, |x| {
            let mut weight = 0;
            hubs.clear();
            for (&q, &e) in x.iter().zip(&poles) {
                let count = q * steps[e];
                weight += count as i128 * (self.scale / (n - e) as i128);
                if weight >= self.scale || count > cap - hubs.len() {
                    return Ok(());
                }
                hubs.extend(std::iter::repeat_n(e, count));
            }
            if !hubs.is_empty() {
                visit(&hubs, x[vars - 1])?;
            }
            Ok(())
        })
    }
}

// Row reduce once. Enumerate only the bounded free columns, retaining one
// assignment (including the pivot values) at a time.
fn solutions(
    rows: &mut [Vec<u64>],
    bounds: &[(usize, usize)],
    mut visit: impl FnMut(&[usize]) -> Result<(), Error>,
) -> Result<(), Error> {
    let n = bounds.len();
    let mut pivots = Vec::new();
    let mut free = Vec::new();
    for col in 0..n {
        let i = pivots.len();
        let Some(r) = (i..rows.len()).find(|&r| rows[r][col] != 0) else {
            free.push(col);
            continue;
        };
        rows.swap(i, r);
        let scale = power(rows[i][col], PRIME - 2, PRIME);
        for x in &mut rows[i] {
            *x = *x * scale % PRIME;
        }
        let (above, rest) = rows.split_at_mut(i);
        let (lead, below) = rest.split_first_mut().unwrap();
        for row in above.iter_mut().chain(below) {
            let f = PRIME - row[col];
            if f != PRIME {
                for (x, &y) in row.iter_mut().zip(lead.iter()) {
                    *x = (*x + f * y) % PRIME;
                }
            }
        }
        pivots.push(col);
    }
    if rows[pivots.len()..].iter().any(|r| r[n] != 0) {
        return Ok(());
    }
    let mut x: Vec<_> = bounds.iter().map(|r| r.0).collect();
    loop {
        let fits = rows.iter().zip(&pivots).all(|(r, &p)| {
            x[p] = free
                .iter()
                .fold(r[n], |s, &k| (s + (PRIME - r[k]) * x[k] as u64) % PRIME)
                as usize;
            (bounds[p].0..=bounds[p].1).contains(&x[p])
        });
        if fits {
            visit(&x)?;
        }
        let mut iter = free.iter();
        loop {
            let Some(&k) = iter.next() else {
                return Ok(());
            };
            if x[k] < bounds[k].1 {
                x[k] += 1;
                break;
            }
            x[k] = bounds[k].0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completions_match_the_forward_menu() {
        for law in [[3, -5, 1], [1, -4, 1]] {
            let forward = BranchTree::search(&law, 2).unwrap();
            assert!(forward.exhaustive() && !forward.trees.is_empty());
            for tree in &forward.trees {
                for (i, (copies, _)) in tree.branches.iter().enumerate() {
                    let mut keep = tree.branches.clone();
                    keep.remove(i);
                    let partial = BranchTree::from_branches(tree.leaves, keep);
                    let found = partial.complete_branch(&law, 2).unwrap();
                    assert!(
                        found.exhaustive() && found.trees.contains(tree),
                        "{law:?}, copies {copies}"
                    );
                    assert!(found.trees.iter().all(|t| forward.trees.contains(t)));
                }
            }
        }
    }
}
