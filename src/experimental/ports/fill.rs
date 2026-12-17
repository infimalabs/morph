//! Fill a port's missing samples from whichever source magnifies a count
//! error least: its law run forwards from the samples before the gap, the
//! reversed law run back from the samples after it, or a direct relation
//! to other ports.
//!
//! A law of order `d` reaches `k` ticks past its window through an integer
//! row of the `k`-th power of its companion matrix, so a count error of at
//! most one in each window sample moves the value by at most the row's
//! absolute sum, and some choice of signs moves it by exactly that. The
//! reversed law is integral only when the constant coefficient is a unit;
//! otherwise the backward side is never used. A relation solved for the port
//! moves by the other coefficients' absolute sum over the port's own.
//!
//! Sides are not independent copies: for a unit law the reversed recurrence
//! has the same residuals as the forward one, so nothing is averaged. The
//! bounds of every estimate that reaches a tick must share a value; when they
//! do not, the estimate ending lowest and the one starting highest are
//! reported as a contradiction, even if a third touches both.
use super::{Error, MAX_DEGREE, Relation};
use std::{vec, vec::Vec};

/// Where an estimate of a missing sample comes from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    /// The law, run this many ticks past the samples before the gap.
    Forward(usize),
    /// The reversed law, run this many ticks back from the samples after it.
    Backward(usize),
    /// The relation at this index, solved for the port.
    Relation(usize),
}

/// `value / scale`, off by at most `bound / scale` when every sample it uses
/// is off by at most one count. `scale` is positive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Estimate {
    pub source: Source,
    pub value: i128,
    pub scale: i128,
    pub bound: i128,
}

/// What [`fill`] says about one missing sample.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fill {
    /// The estimate with the least bound; some value lies within every
    /// estimate's bound.
    Least(Estimate),
    /// Two estimates whose bounds share no value: the first ends below where
    /// the second starts. Of every estimate reaching the tick the first ends
    /// lowest and the second starts highest, so a sample, the law or a
    /// relation is wrong here.
    Contradiction(Estimate, Estimate),
    /// No source reaches this tick.
    Unreached,
}

/// Every missing tick of `port`, in order, with its fill. `law` is monic,
/// oldest coefficient first, of degree 1 through [`MAX_DEGREE`], as in a
/// [`super::Stretch`]. Only relations with exactly one term on `port` and a
/// nonzero coefficient there are solved for it. Ties keep forward, then
/// backward, then the first relation. Unrepresentable arithmetic, including
/// reversal, offsets and bounds, returns [`Error::Refused`].
///
/// ```
/// use morph::experimental::ports::{Fill, Source, fill};
/// // y[t + 2] = y[t + 1] + y[t]; the sample at tick 4 is missing.
/// let port = [Some(1), Some(1), Some(2), Some(3), None, Some(8), Some(13)];
/// let filled = fill(&[&port], 0, &[-1, -1, 1], &[]).unwrap();
/// let Fill::Least(estimate) = filled[0].1 else { panic!() };
/// assert_eq!((filled[0].0, estimate.value, estimate.bound), (4, 5, 2));
/// assert_eq!(estimate.source, Source::Forward(1));
/// ```
pub fn fill(
    ports: &[&[Option<i64>]],
    port: usize,
    law: &[i64],
    relations: &[Relation],
) -> Result<Vec<(usize, Fill)>, Error> {
    let samples = *ports.get(port).ok_or(Error::Shape)?;
    if !(2..=MAX_DEGREE + 1).contains(&law.len())
        || law.last() != Some(&1)
        || ports.iter().any(|p| p.len() != samples.len())
    {
        return Err(Error::Shape);
    }
    let forward = run(samples, law, Source::Forward)?;
    let backward = if law[0].unsigned_abs() == 1 {
        // Reverse time: the oldest coefficient becomes the newest, and
        // dividing by a unit keeps the law whole and monic.
        let law = law
            .iter()
            .rev()
            .map(|&c| c.checked_mul(law[0]).ok_or(Error::Refused))
            .collect::<Result<Vec<_>, _>>()?;
        let reversed: Vec<_> = samples.iter().rev().copied().collect();
        let mut backward = run(&reversed, &law, Source::Backward)?;
        backward.reverse();
        backward
    } else {
        vec![None; samples.len()]
    };
    let mut filled = Vec::new();
    for tick in (0..samples.len()).filter(|&t| samples[t].is_none()) {
        let mut meet = Meet::default();
        for estimate in [forward[tick], backward[tick]].into_iter().flatten() {
            meet.add(estimate)?;
        }
        for (index, relation) in relations.iter().enumerate() {
            if let Some(estimate) = solve(ports, port, tick, relation, index)? {
                meet.add(estimate)?;
            }
        }
        filled.push((tick, meet.fill()?));
    }
    Ok(filled)
}

/// The estimates reaching one tick, folded as they arrive: the one with the
/// least bound, the one ending lowest and the one starting highest, each the
/// first on ties. A lone estimate is kept without arithmetic.
#[derive(Default)]
struct Meet {
    least: Option<Estimate>,
    low: Option<Estimate>,
    high: Option<Estimate>,
}

impl Meet {
    fn add(&mut self, e: Estimate) -> Result<(), Error> {
        let (Some(least), Some(low), Some(high)) = (self.least, self.low, self.high) else {
            (self.least, self.low, self.high) = (Some(e), Some(e), Some(e));
            return Ok(());
        };
        if below(e.bound, e.scale, least.bound, least.scale)? {
            self.least = Some(e);
        }
        if below(end(e, 1)?, e.scale, end(low, 1)?, low.scale)? {
            self.low = Some(e);
        }
        if below(end(high, -1)?, high.scale, end(e, -1)?, e.scale)? {
            self.high = Some(e);
        }
        Ok(())
    }

    fn fill(self) -> Result<Fill, Error> {
        let (Some(least), Some(low), Some(high)) = (self.least, self.low, self.high) else {
            return Ok(Fill::Unreached);
        };
        Ok(
            if low != high && below(end(low, 1)?, low.scale, end(high, -1)?, high.scale)? {
                Fill::Contradiction(low, high)
            } else {
                Fill::Least(least)
            },
        )
    }
}

/// The numerator of an estimate's upper end, `sign` 1, or lower end, −1.
fn end(e: Estimate, sign: i128) -> Result<i128, Error> {
    e.value.checked_add(sign * e.bound).ok_or(Error::Refused)
}

/// Whether `a / s < b / t`, for positive `s` and `t`.
fn below(a: i128, s: i128, b: i128, t: i128) -> Result<bool, Error> {
    Ok(product(a, t)? < product(b, s)?)
}

fn product(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_mul(b).ok_or(Error::Refused)
}

/// The law run from the `d` samples before each gap to every tick in it.
fn run(
    samples: &[Option<i64>],
    law: &[i64],
    source: fn(usize) -> Source,
) -> Result<Vec<Option<Estimate>>, Error> {
    let order = law.len() - 1;
    // Row `i` writes the value `i` ticks into the window over the window.
    let mut rows: Vec<Vec<i128>> = (0..order)
        .map(|i| (0..order).map(|j| i128::from(i == j)).collect())
        .collect();
    let mut found = vec![None; samples.len()];
    let mut tick = order;
    while tick < samples.len() {
        let window = &samples[tick - order..tick];
        if samples[tick].is_some() || window.iter().any(Option::is_none) {
            tick += 1;
            continue;
        }
        let mut steps = 0;
        while tick < samples.len() && samples[tick].is_none() {
            steps += 1;
            while rows.len() < order + steps {
                let start = rows.len() - order;
                let mut next = vec![0i128; order];
                for (&c, row) in law.iter().zip(&rows[start..]) {
                    for (n, &r) in next.iter_mut().zip(row) {
                        *n = n
                            .checked_sub(product(i128::from(c), r)?)
                            .ok_or(Error::Refused)?;
                    }
                }
                rows.push(next);
            }
            let row = &rows[order + steps - 1];
            let mut value = 0i128;
            let mut bound = 0i128;
            for (&r, &w) in row.iter().zip(window) {
                value = value
                    .checked_add(product(r, i128::from(w.unwrap()))?)
                    .ok_or(Error::Refused)?;
                bound = bound
                    .checked_add(r.checked_abs().ok_or(Error::Refused)?)
                    .ok_or(Error::Refused)?;
            }
            found[tick] = Some(Estimate {
                source: source(steps),
                value,
                scale: 1,
                bound,
            });
            tick += 1;
        }
    }
    Ok(found)
}

/// The relation solved for `port` at `tick`, when the port has exactly one
/// term in it and every other term has a sample.
fn solve(
    ports: &[&[Option<i64>]],
    port: usize,
    tick: usize,
    relation: &Relation,
    index: usize,
) -> Result<Option<Estimate>, Error> {
    let mut own = relation.terms.iter().filter(|t| t.port == port);
    let (Some(term), None) = (own.next(), own.next()) else {
        return Ok(None);
    };
    if term.coefficient == 0 {
        return Ok(None);
    }
    let Some(base) = tick.checked_sub(term.offset) else {
        return Ok(None);
    };
    let mut rest = relation.level;
    let mut bound = 0i128;
    for other in relation.terms.iter().filter(|t| t.port != port) {
        let at = base.checked_add(other.offset).ok_or(Error::Refused)?;
        let Some(Some(sample)) = ports.get(other.port).and_then(|p| p.get(at)) else {
            return Ok(None);
        };
        rest = rest
            .checked_add(product(other.coefficient, i128::from(*sample))?)
            .ok_or(Error::Refused)?;
        bound = bound
            .checked_add(other.coefficient.checked_abs().ok_or(Error::Refused)?)
            .ok_or(Error::Refused)?;
    }
    // coefficient · sample + rest = 0, with the scale made positive.
    let scale = term.coefficient.checked_abs().ok_or(Error::Refused)?;
    Ok(Some(Estimate {
        source: Source::Relation(index),
        value: product(-term.coefficient.signum(), rest)?,
        scale,
        bound,
    }))
}

#[cfg(test)]
mod tests {
    use super::super::Term;
    use super::*;

    // t³ − t − 1, oldest coefficient first.
    const PLASTIC: [i64; 4] = [-1, -1, 0, 1];

    fn plastic(count: usize) -> Vec<i64> {
        let mut y = vec![1, 1, 1];
        while y.len() < count {
            let n = y.len();
            y.push(y[n - 2] + y[n - 3]);
        }
        y
    }

    fn holed(y: &[i64], gap: std::ops::Range<usize>) -> Vec<Option<i64>> {
        y.iter()
            .enumerate()
            .map(|(t, &v)| (!gap.contains(&t)).then_some(v))
            .collect()
    }

    fn least(fill: Fill) -> Estimate {
        let Fill::Least(estimate) = fill else {
            panic!("{fill:?}")
        };
        estimate
    }

    #[test]
    fn law_and_row_extremes_do_not_wrap() {
        let forward = fill(&[&[Some(1), None]], 0, &[i64::MIN, 1], &[]).unwrap();
        let e = least(forward[0].1);
        assert_eq!((e.value, e.bound, e.scale), (1 << 63, 1 << 63, 1));
        assert_eq!(
            fill(&[&[None, Some(1), Some(1)]], 0, &[-1, i64::MIN, 1], &[]),
            Err(Error::Refused)
        );
        // The prediction stays zero, but the 127th row is [−2^127].
        let mut zeros = [None; 128];
        zeros[0] = Some(0);
        assert_eq!(fill(&[&zeros], 0, &[2, 1], &[]), Err(Error::Refused));
        assert_eq!(
            fill(&[&zeros], 0, &[1; MAX_DEGREE + 2], &[]),
            Err(Error::Shape)
        );
    }

    #[test]
    fn coupled_extremes_need_a_real_divisor_and_representable_bounds() {
        let estimate = |own, other, offset, level| {
            let relation = Relation {
                terms: vec![
                    Term {
                        port: 0,
                        offset: 0,
                        coefficient: own,
                    },
                    Term {
                        port: 1,
                        offset,
                        coefficient: other,
                    },
                ],
                level,
            };
            fill(
                &[&[Some(1), None], &[Some(1), Some(0)]],
                0,
                &PLASTIC,
                &[relation],
            )
        };
        assert_eq!(estimate(0, 1, 0, 0).unwrap(), [(1, Fill::Unreached)]);
        assert_eq!(estimate(1, 1, usize::MAX, 0), Err(Error::Refused));
        assert_eq!(estimate(1, i128::MIN, 0, 0), Err(Error::Refused));
        assert_eq!(estimate(i128::MIN, 1, 0, 0), Err(Error::Refused));
        assert_eq!(estimate(1, 1, 0, i128::MIN), Err(Error::Refused));
        let max = i128::MAX;
        let e = least(estimate(-max, max, 0, max).unwrap()[0].1);
        assert_eq!((e.value, e.bound, e.scale), (max, max, max));
        let e = least(estimate(-1, 1, 0, i128::MIN).unwrap()[0].1);
        assert_eq!((e.value, e.bound, e.scale), (i128::MIN, 1, 1));
    }

    #[test]
    fn a_gap_fills_from_the_side_that_magnifies_an_error_least() {
        let y = plastic(60);
        let port = holed(&y, 20..30);
        let filled = fill(&[&port], 0, &PLASTIC, &[]).unwrap();
        assert_eq!(filled.len(), 10);
        // Each side alone, then both: the far end of the gap from each side.
        let left = holed(&y, 20..60);
        let right = holed(&y, 0..30);
        let forward = least(fill(&[&left], 0, &PLASTIC, &[]).unwrap()[9].1);
        let backward = least(fill(&[&right], 0, &PLASTIC, &[]).unwrap()[20].1);
        assert_eq!((forward.source, forward.bound), (Source::Forward(10), 21));
        assert_eq!((backward.source, backward.bound), (Source::Backward(10), 8));
        for (j, &(tick, f)) in filled.iter().enumerate() {
            let e = least(f);
            assert_eq!((tick, e.value, e.scale), (20 + j, i128::from(y[tick]), 1));
            let ahead = least(fill(&[&left], 0, &PLASTIC, &[]).unwrap()[j].1);
            let back = least(fill(&[&right], 0, &PLASTIC, &[]).unwrap()[20 + j].1);
            assert_eq!(e.bound, ahead.bound.min(back.bound));
            assert_eq!(
                e.source,
                if back.bound < ahead.bound {
                    back.source
                } else {
                    ahead.source
                }
            );
        }
        // The bound is attained: some count error of one in each window
        // sample moves the far fill by exactly 21.
        let moved = (0..8)
            .map(|signs| {
                let mut pushed = left.clone();
                for (j, t) in (17..20).enumerate() {
                    pushed[t] = pushed[t].map(|v| v + if signs >> j & 1 == 0 { -1 } else { 1 });
                }
                let filled = fill(&[&pushed], 0, &PLASTIC, &[]).unwrap();
                (least(filled[9].1).value - forward.value).abs()
            })
            .max();
        assert_eq!(moved, Some(21));
        // Longer reaches grow as about 1.32^k forwards and 1.15^k backwards.
        for (k, ahead, back) in [(10, 21, 8), (20, 351, 35), (40, 97_229, 353)] {
            let left = holed(&y, 15..60);
            let right = holed(&y, 0..45);
            assert_eq!(
                least(fill(&[&left], 0, &PLASTIC, &[]).unwrap()[k - 1].1).bound,
                ahead
            );
            assert_eq!(
                least(fill(&[&right], 0, &PLASTIC, &[]).unwrap()[45 - k].1).bound,
                back
            );
        }
    }

    #[test]
    fn a_coupled_port_fills_at_half_a_count() {
        let y = plastic(60);
        let port = holed(&y, 20..30);
        let double: Vec<_> = y.iter().map(|&v| Some(2 * v)).collect();
        // 2·y[t] − double[t] = 0.
        let relation = Relation {
            terms: vec![
                Term {
                    port: 0,
                    offset: 0,
                    coefficient: 2,
                },
                Term {
                    port: 1,
                    offset: 0,
                    coefficient: -1,
                },
            ],
            level: 0,
        };
        for (tick, f) in fill(&[&port, &double], 0, &PLASTIC, &[relation]).unwrap() {
            let e = least(f);
            assert_eq!(e.source, Source::Relation(0));
            assert_eq!((e.value, e.scale, e.bound), (2 * i128::from(y[tick]), 2, 1));
        }
    }

    #[test]
    fn a_non_unit_law_never_fills_backwards_and_disagreeing_sides_are_not_averaged() {
        // y[t + 2] = 2 y[t]: the reversed law would halve.
        let y: Vec<i64> = (0..20).map(|t| 1 << (t / 2)).collect();
        let head = holed(&y, 0..4);
        assert!(
            fill(&[&head], 0, &[-2, 0, 1], &[])
                .unwrap()
                .iter()
                .all(|f| f.1 == Fill::Unreached)
        );
        let middle = holed(&y, 8..10);
        for (_, f) in fill(&[&middle], 0, &[-2, 0, 1], &[]).unwrap() {
            assert!(matches!(least(f).source, Source::Forward(_)));
        }
        // A plastic tape with the sample after the gap off by 100. Going
        // back one tick, y[29] = y[32] − y[30].
        let mut tape = holed(&plastic(60), 20..30);
        tape[30] = tape[30].map(|v| v + 100);
        let filled = fill(&[&tape], 0, &PLASTIC, &[]).unwrap();
        let Fill::Contradiction(least, other) = filled[9].1 else {
            panic!("{:?}", filled[9])
        };
        assert_eq!(
            (least.source, other.source),
            (Source::Backward(1), Source::Forward(10))
        );
    }

    #[test]
    fn sides_that_share_no_value_conflict_even_when_a_third_touches_both() {
        // y[t + 1] = y[t]; 2·y[t] − z[t] = 0 with z = 1 puts y at 1/2 ± 1/2.
        let coupled = [Some(1); 3];
        let relation = Relation {
            terms: vec![
                Term {
                    port: 0,
                    offset: 0,
                    coefficient: 2,
                },
                Term {
                    port: 1,
                    offset: 0,
                    coefficient: -1,
                },
            ],
            level: 0,
        };
        let relations = [relation];
        // Forward gives −1 ± 1 and backward 2 ± 1; [0, 1] touches both.
        let port = [Some(-1), None, Some(2)];
        let filled = fill(&[&port, &coupled], 0, &[-1, 1], &relations).unwrap();
        let [(1, Fill::Contradiction(low, high))] = filled[..] else {
            panic!("{filled:?}")
        };
        assert_eq!(
            (low.source, high.source),
            (Source::Forward(1), Source::Backward(1))
        );
        // Backward 1 ± 1 shares the single value 0 with forward: no conflict,
        // and the half-count relation stays least.
        let port = [Some(-1), None, Some(1)];
        let filled = fill(&[&port, &coupled], 0, &[-1, 1], &relations).unwrap();
        assert_eq!(least(filled[0].1).source, Source::Relation(0));
        // A lone estimate is kept without arithmetic.
        for (value, scale, bound) in [(i128::MAX, i128::MAX, i128::MAX), (i128::MIN, 1, 1)] {
            let lone = Estimate {
                source: Source::Forward(1),
                value,
                scale,
                bound,
            };
            let mut meet = Meet::default();
            meet.add(lone).unwrap();
            assert_eq!(meet.fill(), Ok(Fill::Least(lone)));
        }
    }
}
