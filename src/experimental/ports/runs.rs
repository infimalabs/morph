use super::{
    Advice, Break, Error, Limits, PRIME, Part, Return, Returns, Sources, Stretch, gcd, lcm,
    power_mod, reduced, residue,
};
use crate::experimental::polynomial::{FactorWork, factors};
use crate::experimental::rank::{InferError, infer};
use crate::polynomial::{div_rem, gcd_counted, inverse_mod, product};
use std::{vec, vec::Vec};

fn law(window: &[i64], order: usize) -> Result<Option<Vec<i64>>, Error> {
    if let Some(found) = modular(window, order) {
        return Ok(found);
    }
    match infer(window, order) {
        Ok(fit) => Ok(Some(fit.law)),
        Err(InferError::NoRecurrence | InferError::NonMonic) => Ok(None),
        Err(InferError::TooShort | InferError::Overflow) => Err(Error::Refused),
    }
}

/// `Σ law[i] · samples[i]`, or `None` when it does not fit.
pub(super) fn residual(law: &[i64], samples: &[i64]) -> Option<i128> {
    law.iter().zip(samples).try_fold(0_i128, |sum, (&c, &y)| {
        i128::from(c)
            .checked_mul(y.into())
            .and_then(|v| sum.checked_add(v))
    })
}

/// The least law of `window` found modulo [`PRIME`] by Berlekamp–Massey and
/// checked exactly. `Some(None)`: no monic whole-number law of order at most
/// `order` holds, since such a law would hold modulo the prime too.
/// `Some(Some(law))`: the lifted law holds exactly, and then it is the least
/// law over the rationals. Proof: the least law, of order `a`, and the lifted
/// one, of order `b ≥ a`, continue the window to one sequence when it is at
/// least `a + b` long, so the least law divides the lifted one, is whole by
/// Gauss's lemma, holds modulo the prime and so has order at least `b`.
/// `None`: the exact search must decide. The window holds at least
/// `2 * order` samples.
fn modular(window: &[i64], order: usize) -> Option<Option<Vec<i64>>> {
    let s: Vec<u128> = window.iter().map(|&y| residue(y)).collect();
    // Connection polynomials, constant term first: `c` now, `b` before the
    // last length change.
    let (mut c, mut b) = (vec![1_u128], vec![1_u128]);
    let (mut length, mut gap, mut last) = (0, 1, 1_u128);
    for n in 0..s.len() {
        let discrepancy = (1..=length).fold(s[n], |d, j| {
            (d + c.get(j).copied().unwrap_or(0) * s[n - j]) % PRIME
        });
        if discrepancy == 0 {
            gap += 1;
            continue;
        }
        let scale = discrepancy * power_mod(last, PRIME - 2) % PRIME;
        let previous = c.clone();
        if c.len() < b.len() + gap {
            c.resize(b.len() + gap, 0);
        }
        for (x, &y) in c[gap..].iter_mut().zip(&b) {
            *x = (*x + PRIME - scale * y % PRIME) % PRIME;
        }
        if 2 * length <= n {
            length = n + 1 - length;
            if length > order {
                return Some(None);
            }
            (b, last, gap) = (previous, discrepancy, 1);
        } else {
            gap += 1;
        }
    }
    c.resize(length + 1, 0);
    let law: Vec<i64> = c
        .iter()
        .rev()
        .map(|&v| {
            let v = if v > PRIME / 2 {
                v as i128 - PRIME as i128
            } else {
                v as i128
            };
            i64::try_from(v).ok()
        })
        .collect::<Option<_>>()?;
    let holds = window
        .windows(law.len())
        .all(|t| residual(&law, t) == Some(0));
    holds.then_some(Some(law))
}

/// The least law of the first `2 * order + 1` samples, if it is monic, within
/// the ceiling and free of zero roots, and how many samples from the first it
/// holds for. A zero root only frees the first samples, so a stretch with it
/// starts later. Massey: when a least law of order `d` holds for `m` samples
/// and fails on the next, every law of the `m + 1` samples has order at least
/// `m + 1 − d`, which exceeds the ceiling here. So no law within the ceiling
/// holds longer.
pub(super) fn lasting(samples: &[i64], order: usize) -> Result<Option<(Vec<i64>, usize)>, Error> {
    let least = 2 * order + 1;
    let Some(fit) = law(&samples[..least], order)?.filter(|f| f[0] != 0) else {
        return Ok(None);
    };
    let end = holds(&fit, samples, least)?;
    Ok(Some((fit, end)))
}

/// How many samples from the first `law` holds for, given that it holds for
/// the first `from`.
fn holds(law: &[i64], samples: &[i64], from: usize) -> Result<usize, Error> {
    let d = law.len() - 1;
    let mut end = from;
    while end < samples.len() {
        if residual(law, &samples[end - d..]).ok_or(Error::Refused)? != 0 {
            break;
        }
        end += 1;
    }
    Ok(end)
}

/// A law, how many samples from the first it holds for, and its parts.
type Run = (Vec<i64>, usize, Vec<Part>);

/// The first of `known` that explains the samples from the first through
/// its order and is still least there, and its index. A known law has no
/// free coefficient, so its order plus one samples test it. A run on which
/// some part of the law is spent obeys a lesser law, which is another law: a
/// fit must find it.
fn readmit(
    samples: &[i64],
    known: &[usize],
    found: &[Stretch],
) -> Result<Option<(Run, usize)>, Error> {
    for (i, &index) in known.iter().enumerate() {
        let law = &found[index].law;
        let d = law.len() - 1;
        if samples.len() <= d {
            continue;
        }
        let end = holds(law, samples, d)?;
        if end > d {
            let parts = parts(&samples[..end], law)?;
            if whole(&parts)? {
                return Ok(Some(((law.clone(), end, parts), i)));
            }
        }
    }
    Ok(None)
}

/// The `law.len() − 1` values that follow `steps` ticks after the state
/// `tail` under `law`, or `None` when they do not fit.
fn carry(law: &[i64], tail: &[i64], steps: usize) -> Option<Vec<i128>> {
    let mut state: Vec<i128> = tail.iter().map(|&v| v.into()).collect();
    for _ in 0..steps {
        let next = law.iter().zip(&state).try_fold(0_i128, |sum, (&c, &v)| {
            i128::from(c)
                .checked_mul(v)
                .and_then(|p| sum.checked_sub(p))
        })?;
        state.push(next);
        state.remove(0);
    }
    Some(state)
}

/// Whether each part needs its whole power, so that no lesser law holds on
/// the run the parts continue. A part obeys `factor^power`, of order `n`, so
/// `factor^(power − 1)` annihilates it exactly when its first `n` residuals
/// vanish.
fn whole(parts: &[Part]) -> Result<bool, Error> {
    for part in parts {
        let lower = power(&part.factor, part.power - 1)?;
        let n = part.seed.len();
        let values = values(part, n + lower.len() - 1)?;
        let mut spent = true;
        for t in 0..n {
            let r = lower
                .iter()
                .zip(&values[t..])
                .try_fold(0_i128, |sum, (&c, &v)| {
                    c.checked_mul(v).and_then(|p| sum.checked_add(p))
                });
            spent &= r.ok_or(Error::Refused)? == 0;
        }
        if spent {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A port's stretches and the candidate start ticks where arithmetic ran out.
/// With `readmit`, each start first tries the laws of the port's earlier
/// stretches, most recent first, and fits afresh only when none holds.
pub(super) fn stretches(
    samples: &[i64],
    order: usize,
    readmit: bool,
) -> (Vec<Stretch>, Vec<usize>) {
    let least = 2 * order + 1;
    let (mut found, mut refused, mut start) = (Vec::new(), Vec::new(), 0);
    // Indices of the latest stretch for each known law, most recent first.
    let mut known = Vec::new();
    while start < samples.len() {
        let rest = &samples[start..];
        let again = if readmit {
            self::readmit(rest, &known, &found)
        } else {
            Ok(None)
        };
        let next = match again {
            Ok(Some((run, i))) => {
                let left = found[known.remove(i)].end;
                let law = &run.0;
                let d = law.len() - 1;
                let steps = start + d - left;
                let shift = carry(law, &samples[left - d..left], steps).and_then(|carried| {
                    let back = rest.iter().zip(carried);
                    back.map(|(&v, c)| i128::from(v).checked_sub(c)).collect()
                });
                Ok(Some((run, Some(Return { left, shift }))))
            }
            Ok(None) if rest.len() < least => Ok(None),
            Ok(None) => match lasting(rest, order) {
                Ok(Some((law, length))) => match parts(&rest[..length], &law) {
                    Ok(parts) => Ok(Some(((law, length, parts), None))),
                    Err(_) => {
                        // The run is skipped, as no stretch can start in it.
                        refused.push(start);
                        start += length;
                        continue;
                    }
                },
                Ok(None) => Ok(None),
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        };
        match next {
            Ok(Some(((law, length, parts), readmitted))) => {
                let end = start + length;
                if readmit {
                    if readmitted.is_none() {
                        known.retain(|&i| found[i].law != law);
                    }
                    known.insert(0, found.len());
                }
                found.push(Stretch {
                    start,
                    end,
                    law,
                    parts,
                    readmitted,
                });
                start = end;
            }
            // With no law to readmit, no stretch starts in a tail shorter
            // than a fit needs.
            Ok(None) if known.is_empty() && rest.len() < least => break,
            Ok(None) => start += 1,
            Err(_) => {
                refused.push(start);
                start += 1;
            }
        }
    }
    (found, refused)
}

/// Each law's returns on one port, read as a feed of their own: the starts
/// of its readmitted stretches, and the stretches the same reader, with the
/// same order ceiling and no readmission, finds on the spacings between
/// consecutive returns.
pub(super) fn returns(stretches: &[Stretch], order: usize) -> Vec<Returns> {
    let mut found: Vec<Returns> = Vec::new();
    for s in stretches.iter().filter(|s| s.readmitted.is_some()) {
        match found.iter_mut().find(|r| r.law == s.law) {
            Some(r) => r.at.push(s.start),
            None => found.push(Returns {
                law: s.law.clone(),
                at: vec![s.start],
                spacing: Vec::new(),
                refused: Vec::new(),
            }),
        }
    }
    for r in &mut found {
        // Sample indices are bounded by the length of an i64 slice.
        let spacings: Vec<i64> = r.at.windows(2).map(|w| (w[1] - w[0]) as i64).collect();
        (r.spacing, r.refused) = self::stretches(&spacings, order, false);
    }
    found
}

fn power(factor: &[i128], power: usize) -> Result<Vec<i128>, Error> {
    (0..power).try_fold(vec![1], |acc, _| {
        product(&acc, factor).map_err(|_| Error::Refused)
    })
}

fn parts(window: &[i64], law: &[i64]) -> Result<Vec<Part>, Error> {
    let law: Vec<i128> = law.iter().map(|&c| c.into()).collect();
    let mut found = factors(&law, &mut FactorWork::default()).map_err(|_| Error::Refused)?;
    found.sort();
    found
        .into_iter()
        .map(|(factor, multiplicity)| {
            let block = power(&factor, multiplicity)?;
            let (cofactor, rest) = div_rem(&law, &block).map_err(|_| Error::Refused)?;
            let inverse = inverse_mod(&cofactor, &block).map_err(|_| Error::Refused)?;
            let inverse = inverse.filter(|_| rest.is_empty()).ok_or(Error::Refused)?;
            let mut projector = product(&inverse.numerator, &cofactor)
                .and_then(|p| div_rem(&p, &law))
                .map_err(|_| Error::Refused)?
                .1;
            let d = law.len() - 1;
            let last = window.len() - d;
            let seed = (0..block.len() - 1)
                .map(|t| {
                    // A return can be only d + 1 receipts long. At the last
                    // complete state advance the projector, not the window:
                    // multiply by x modulo the monic law.
                    if t > last {
                        projector.resize(d, 0);
                        let high = projector[d - 1];
                        projector.copy_within(..d - 1, 1);
                        projector[0] = 0;
                        for (e, &c) in projector.iter_mut().zip(&law) {
                            *e = high
                                .checked_mul(c)
                                .and_then(|v| e.checked_sub(v))
                                .ok_or(Error::Refused)?;
                        }
                    }
                    projector.iter().zip(&window[t.min(last)..]).try_fold(
                        0_i128,
                        |sum, (&e, &y)| {
                            e.checked_mul(y.into())
                                .and_then(|v| sum.checked_add(v))
                                .ok_or(Error::Refused)
                        },
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            let (seed, scale) = lowest(seed, inverse.scale)?;
            Ok(Part {
                factor,
                power: multiplicity,
                seed,
                scale,
            })
        })
        .collect()
}

/// Divide numerators and a nonzero denominator by their common divisor,
/// leaving the denominator positive.
pub(super) fn lowest(mut numerators: Vec<i128>, scale: i128) -> Result<(Vec<i128>, i128), Error> {
    let common = numerators.iter().fold(scale.unsigned_abs(), |g, &c| {
        gcd_counted(g, c.unsigned_abs(), &mut 0)
    });
    let common = i128::try_from(common).map_err(|_| Error::Refused)?;
    let common = if scale < 0 { -common } else { common };
    for c in &mut numerators {
        *c = c.checked_div(common).ok_or(Error::Refused)?;
    }
    let scale = scale.checked_div(common).ok_or(Error::Refused)?;
    Ok((numerators, scale))
}

/// `count` values of a part from its stretch start onward.
fn values(part: &Part, count: usize) -> Result<Vec<i128>, Error> {
    let law = power(&part.factor, part.power)?;
    let order = law.len() - 1;
    let mut values = part.seed.clone();
    while values.len() < count {
        let tail = &values[values.len() - order..];
        let next = law[..order]
            .iter()
            .zip(tail)
            .try_fold(0_i128, |sum, (&c, &v)| {
                c.checked_mul(v)
                    .and_then(|p| sum.checked_sub(p))
                    .ok_or(Error::Refused)
            })?;
        values.push(next);
    }
    Ok(values)
}

/// What one port's part did where two of its stretches meet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Seen {
    Changed,
    Kept,
    Refused,
}

/// One port's part on either side of a boundary.
struct Side {
    port: usize,
    seen: Seen,
    /// The greater law order of the two stretches.
    order: usize,
    /// For a changed part kept in kind: the old part continued and the new
    /// part, `2 * order` values each from the boundary, and their scales.
    across: Option<([Vec<i128>; 2], [i128; 2])>,
}

/// Every part at one boundary of one port, with its factor.
fn boundary(port: usize, old: &Stretch, new: &Stretch) -> Vec<(Vec<i128>, Side)> {
    let order = old.law.len().max(new.law.len()) - 1;
    let side = |seen, across| Side {
        port,
        seen,
        order,
        across,
    };
    let mut found = Vec::new();
    for part in &old.parts {
        let matched = new
            .parts
            .iter()
            .find(|q| q.factor == part.factor && q.power == part.power);
        let side = match matched {
            None => side(Seen::Changed, None),
            Some(q) => match across(part, new.start - old.start, q) {
                Ok((before, after)) => {
                    let differs = (0..before.len() / 2).try_fold(false, |differs, t| {
                        let old = before[t].checked_mul(q.scale)?;
                        let new = after[t].checked_mul(part.scale)?;
                        Some(differs || old != new)
                    });
                    match differs {
                        Some(true) => side(
                            Seen::Changed,
                            Some(([before, after], [part.scale, q.scale])),
                        ),
                        Some(false) => side(Seen::Kept, None),
                        None => side(Seen::Refused, None),
                    }
                }
                Err(_) => side(Seen::Refused, None),
            },
        };
        found.push((part.factor.clone(), side));
    }
    for q in new
        .parts
        .iter()
        .filter(|q| !old.parts.iter().any(|p| p.factor == q.factor))
    {
        found.push((q.factor.clone(), side(Seen::Changed, None)));
    }
    found
}

type Sides = Vec<(usize, Vec<i128>, Vec<Side>)>;

pub(super) fn breaks(stretches: &[Vec<Stretch>], delay: usize) -> Vec<Break> {
    let mut sides: Sides = Vec::new();
    for (port, list) in stretches.iter().enumerate() {
        for pair in list.windows(2).filter(|p| p[0].end == p[1].start) {
            let at = pair[1].start;
            for (factor, side) in boundary(port, &pair[0], &pair[1]) {
                match sides.iter_mut().find(|(a, f, _)| *a == at && *f == factor) {
                    Some((_, _, list)) => list.push(side),
                    None => sides.push((at, factor, vec![side])),
                }
            }
        }
    }
    let mut found: Vec<Break> = sides
        .iter()
        .filter_map(|(at, factor, list)| {
            let at = *at;
            let with = |seen| {
                let mut ports: Vec<usize> = list
                    .iter()
                    .filter(|s| s.seen == seen)
                    .map(|s| s.port)
                    .collect();
                ports.sort_unstable();
                ports
            };
            let (ports, refused) = (with(Seen::Changed), with(Seen::Refused));
            if ports.is_empty() && refused.is_empty() {
                return None;
            }
            let changed: Vec<&Side> = list.iter().filter(|s| s.seen == Seen::Changed).collect();
            let reach = changed.iter().map(|s| s.order).max().unwrap_or(0) + delay;
            let mut others =
                (0..stretches.len()).filter(|p| !ports.contains(p) && !refused.contains(p));
            let sources = if ports.is_empty() {
                Sources::Refused
            } else if others
                .clone()
                .any(|p| kept(&stretches[p], p, factor, at, reach, &sides))
            {
                Sources::Several
            } else {
                let compared = if ports.len() < 2 {
                    Sources::Undecided
                } else {
                    sources(&changed, factor.len() - 1)
                };
                match compared {
                    Sources::Several => Sources::Several,
                    _ if !refused.is_empty() => Sources::Refused,
                    Sources::Undecided
                        if ports.len() < 2
                            && others.any(|p| near(&stretches[p], factor, at, reach)) =>
                    {
                        Sources::Unaligned
                    }
                    other => other,
                }
            };
            Some(Break {
                at,
                factor: factor.clone(),
                ports,
                refused,
                sources,
            })
        })
        .collect();
    found.sort_by(|a, b| (a.at, &a.factor).cmp(&(b.at, &b.factor)));
    found
}

/// Whether `port`'s part with `factor` stays one trajectory from `reach`
/// plus its laws' greatest order before `at` to as many ticks after.
fn kept(
    list: &[Stretch],
    port: usize,
    factor: &[i128],
    at: usize,
    reach: usize,
    sides: &Sides,
) -> bool {
    let Some(i) = list.iter().position(|s| (s.start..s.end).contains(&at)) else {
        return false;
    };
    if !list[i].parts.iter().any(|p| p.factor == factor) {
        return false;
    }
    let through = |tick: usize| {
        sides.iter().any(|(a, f, l)| {
            *a == tick
                && f.as_slice() == factor
                && l.iter().any(|s| s.port == port && s.seen == Seen::Kept)
        })
    };
    let (mut first, mut last) = (i, i);
    while first > 0 && list[first - 1].end == list[first].start && through(list[first].start) {
        first -= 1;
    }
    while last + 1 < list.len() && list[last].end == list[last + 1].start && through(list[last].end)
    {
        last += 1;
    }
    let own = list[first..=last]
        .iter()
        .map(|s| s.law.len() - 1)
        .max()
        .unwrap_or(0);
    list[first].start + own + reach <= at && at + reach + own <= list[last].end
}

/// Whether a stretch carrying `factor` overlaps the `reach` ticks on either
/// side of `at`.
fn near(list: &[Stretch], factor: &[i128], at: usize, reach: usize) -> bool {
    list.iter().any(|s| {
        s.start < at + reach
            && at.saturating_sub(reach) < s.end
            && s.parts.iter().any(|p| p.factor == factor)
    })
}

/// The old part continued to the boundary and the new part from it.
fn across(old: &Part, since: usize, new: &Part) -> Result<(Vec<i128>, Vec<i128>), Error> {
    let order = new.seed.len();
    let before = values(old, since + 2 * order)?.split_off(since);
    Ok((before, values(new, 2 * order)?))
}

/// Several when a pair of changed ports changed its ratio; otherwise Refused
/// when a ratio could not be computed, Undecided when a pair has no ratio to
/// compare, and OneFits.
fn sources(changed: &[&Side], order: usize) -> Sources {
    let (mut refused, mut apart) = (false, false);
    for (i, a) in changed.iter().enumerate() {
        for b in &changed[i + 1..] {
            let (Some((va, sa)), Some((vb, sb))) = (&a.across, &b.across) else {
                apart = true;
                continue;
            };
            if va[0].len() != 2 * order || vb[0].len() != 2 * order {
                apart = true;
                continue;
            }
            let ratios: Result<Vec<_>, _> = (0..2)
                .map(|side| ratio(&va[side], sa[side], &vb[side], sb[side], order))
                .collect();
            match ratios {
                Ok(r) if r[0] != r[1] => return Sources::Several,
                Ok(_) => {}
                Err(_) => refused = true,
            }
        }
    }
    if refused {
        Sources::Refused
    } else if apart {
        Sources::Undecided
    } else {
        Sources::OneFits
    }
}

/// The polynomial `r` modulo the part's law with `a = r(T) b`, as numerators
/// over a positive denominator in lowest terms.
fn ratio(
    a: &[i128],
    scale_a: i128,
    b: &[i128],
    scale_b: i128,
    order: usize,
) -> Result<(Vec<i128>, i128), Error> {
    let rows: Vec<Vec<i128>> = (0..order)
        .map(|t| {
            let mut row = b[t..t + order].to_vec();
            row.push(a[t]);
            row
        })
        .collect();
    let rows = reduced(rows)?;
    if rows.len() != order || (0..order).any(|i| rows[i][i] == 0) {
        return Err(Error::Refused);
    }
    // Row i reads rows[i][i] · r_i = rows[i][order] · scale_b / scale_a.
    let mut fractions = Vec::with_capacity(order);
    for (i, row) in rows.iter().enumerate() {
        let n = row[order].checked_mul(scale_b).ok_or(Error::Refused)?;
        let d = row[i].checked_mul(scale_a).ok_or(Error::Refused)?;
        let g = gcd(n, d)?;
        fractions.push((n / g, d / g));
    }
    let denominator = fractions.iter().try_fold(1, |l, &(_, d)| lcm(l, d))?;
    let numerators = fractions
        .iter()
        .map(|&(n, d)| (denominator / d).checked_mul(n).ok_or(Error::Refused))
        .collect::<Result<Vec<_>, _>>()?;
    lowest(numerators, denominator)
}

pub(super) fn advise(port: usize, samples: &[i64], limits: Limits) -> Vec<Advice> {
    let order = limits.order;
    let least = 2 * order + 1;
    if samples.len() < least {
        return vec![Advice::Samples {
            port,
            window: 0..samples.len(),
            more: least - samples.len(),
        }];
    }
    let mut advice = Vec::new();
    for stride in 2..=limits.stride {
        if samples.len() < least * stride {
            break;
        }
        let laws: Option<Vec<Vec<i64>>> = (0..stride)
            .map(|r| {
                let strand: Vec<i64> = samples[r..].iter().step_by(stride).copied().collect();
                match lasting(&strand, order) {
                    Ok(Some((law, end))) if end == strand.len() => Some(law),
                    _ => None,
                }
            })
            .collect();
        if let Some(laws) = laws {
            advice.push(Advice::Stride { port, stride, laws });
            break;
        }
    }
    'scale: for d in 1..=order {
        for start in 0..=samples.len() - 2 * d {
            let fit = start..start + 2 * d;
            let Ok(Some(found)) = law(&samples[fit.clone()], d) else {
                continue;
            };
            if found.len() < 2 {
                continue;
            }
            // Rounding each sample by at most half a count moves a residual
            // by at most half the sum of the law's coefficient sizes.
            let bound = found
                .iter()
                .map(|c| i128::from(c.unsigned_abs()))
                .sum::<i128>()
                / 2;
            let within = samples.windows(found.len()).all(|t| {
                residual(&found, t).is_some_and(|r| r.unsigned_abs() <= bound.unsigned_abs())
            });
            if within {
                advice.push(Advice::Scale {
                    port,
                    fit,
                    law: found,
                    bound,
                });
                break 'scale;
            }
        }
    }
    advice
}
