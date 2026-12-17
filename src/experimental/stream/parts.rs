use super::{CoprimeSplit, Decision, Error, Part, Reason};
use crate::experimental::polynomial::{Block, Projectors, shift};
use crate::polynomial::{add, mul, sub};
use std::{vec, vec::Vec};

// Values and radii throughout an assembly have the same positive denominator.
#[derive(Clone, Copy, Default)]
struct Band {
    value: i128,
    radius: i128,
}

impl Band {
    fn accumulate(&mut self, c: i128, term: Self) -> Result<(), Error> {
        self.value = add(self.value, mul(c, term.value)?)?;
        if term.radius != 0 {
            let magnitude = c.checked_abs().ok_or(Error::ArithmeticLimit)?;
            self.radius = add(self.radius, mul(magnitude, term.radius)?)?;
        }
        Ok(())
    }

    fn evaluate(row: &[i128], seed: &[Self]) -> Result<Self, Error> {
        let mut result = Self::default();
        for (&c, &term) in row.iter().zip(seed) {
            result.accumulate(c, term)?;
        }
        Ok(result)
    }

    fn excludes_zero(self) -> bool {
        self.value.unsigned_abs() > self.radius as u128
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fit {
    Untested,
    Exact,
    Uncertain,
    Excluded,
}

struct Mode {
    // Evaluate T^k against the original seed, not recursively inflated
    // intervals. In particular, periodic parts keep bounded error bars.
    seed: Vec<Band>,
    row: Vec<i128>,
    next: Band,
    trial: Vec<Band>,
    fit: Fit,
}

impl Mode {
    fn new(
        block: &Block,
        law: &[i128],
        window: &[Band],
        projector: &[i128],
    ) -> Result<Self, Error> {
        let mut projector = projector.to_vec();
        let order = block.power().len() - 1;
        let mut seed = Vec::with_capacity(order);
        for j in 0..order {
            if j > 0 {
                shift(&mut projector, law)?;
            }
            seed.push(Band::evaluate(&projector, window)?);
        }
        let mut row = vec![0; order];
        row[0] = 1;
        Ok(Self {
            next: seed[0],
            seed,
            row,
            trial: Vec::with_capacity(order),
            fit: Fit::Untested,
        })
    }

    fn advance(&mut self, power: &[i128]) -> Result<(), Error> {
        shift(&mut self.row, power)?;
        self.next = Band::evaluate(&self.row, &self.seed)?;
        Ok(())
    }

    fn test(&mut self, power: &[i128], sample: Band) -> Result<Fit, Error> {
        if self.fit == Fit::Excluded {
            return Ok(self.fit);
        }
        if self.trial.len() == self.seed.len() {
            let mut residual = Band::evaluate(power, &self.trial)?;
            residual.accumulate(1, sample)?;
            if residual.excludes_zero() {
                self.fit = Fit::Excluded;
            } else if residual.value != 0 {
                self.fit = Fit::Uncertain;
            } else if self.fit == Fit::Untested {
                self.fit = Fit::Exact;
            }
            self.trial.remove(0);
        }
        self.trial.push(sample);
        Ok(self.fit)
    }

    fn reseat(&mut self) {
        core::mem::swap(&mut self.seed, &mut self.trial);
        self.row.fill(0);
        self.row[self.seed.len() - 1] = 1;
        self.next = self.seed[self.seed.len() - 1];
    }
}

pub(super) struct Assembly {
    pub(super) split: CoprimeSplit,
    modes: Vec<Mode>,
    scale: i128,
    error: i128,
    admitted: bool,
    since: Option<u64>,
    total: Band,
}

impl Assembly {
    pub(super) fn new(split: CoprimeSplit, words: &[i64], error: u64) -> Result<Self, Error> {
        let projectors = Projectors::new(&split)?;
        let scale = projectors.scale();
        let window: Vec<_> = words[words.len() + 1 - split.law().len()..]
            .iter()
            .map(|&y| Band {
                value: y.into(),
                radius: error.into(),
            })
            .collect();
        let mut modes = Vec::with_capacity(split.blocks().len());
        for (i, block) in split.blocks().iter().enumerate() {
            modes.push(Mode::new(
                block,
                split.law(),
                &window,
                projectors.projector(i),
            )?);
        }
        let mut a = Self {
            split,
            modes,
            scale,
            error: mul(error.into(), scale)?,
            admitted: false,
            since: None,
            total: Band::default(),
        };
        a.sum()?;
        for sample in window {
            assert_eq!(a.total.value, mul(sample.value, scale)?);
            a.advance()?;
        }
        Ok(a)
    }

    fn sum(&mut self) -> Result<(), Error> {
        self.total = Band::default();
        for mode in &self.modes {
            self.total.accumulate(1, mode.next)?;
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<(), Error> {
        for (mode, block) in self.modes.iter_mut().zip(self.split.blocks()) {
            mode.advance(block.power())?;
        }
        self.sum()?;
        // The original joint law is monic. An exact replacement adds an
        // integer difference obeying another monic law to this continuation.
        assert_eq!(self.total.value % self.scale, 0);
        i64::try_from(self.total.value / self.scale).map_err(|_| Error::ArithmeticLimit)?;
        Ok(())
    }

    pub(super) fn forecast(&self) -> Option<i64> {
        self.since
            .is_none()
            .then(|| (self.total.value / self.scale) as i64)
    }

    pub(super) fn parts(&self) -> impl Iterator<Item = Part> + '_ {
        self.modes.iter().map(|m| Part {
            value: m.next.value,
            scale: self.scale,
            radius: m.next.radius,
        })
    }

    pub(super) fn receive(&mut self, index: u64, sample: i64) -> Result<Decision, Error> {
        let measured = mul(sample.into(), self.scale)?;
        let difference = Band {
            value: sub(measured, self.total.value)?,
            radius: add(self.error, self.total.radius)?,
        };
        let event = if self.since.is_none() && difference.value == 0 {
            if self.admitted {
                Decision::Tracking
            } else {
                self.admitted = true;
                Decision::Admitted
            }
        } else {
            let since = *self.since.get_or_insert(index);
            if !self.admitted {
                return Ok(Decision::Rejoined {
                    since,
                    reason: Reason::FailedProposal,
                });
            }
            if since == index && !difference.excludes_zero() {
                return Ok(Decision::Rejoined {
                    since,
                    reason: Reason::Uncertain,
                });
            }
            self.attribute(difference, since, index)?
        };
        if self.since.is_none() {
            assert_eq!(self.total.value, measured);
        }
        if !matches!(event, Decision::Rejoined { .. }) {
            self.advance()?;
        }
        Ok(event)
    }

    fn attribute(&mut self, difference: Band, since: u64, index: u64) -> Result<Decision, Error> {
        let mut possible = 0;
        let mut exact = 0;
        let mut block = 0;
        for (i, (mode, b)) in self.modes.iter_mut().zip(self.split.blocks()).enumerate() {
            // Subtract only the other contributions, also in the radius.
            let candidate = Band {
                value: add(difference.value, mode.next.value)?,
                radius: sub(difference.radius, mode.next.radius)?,
            };
            match mode.test(b.power(), candidate)? {
                Fit::Excluded => continue,
                Fit::Exact => {
                    exact += 1;
                    block = i;
                }
                Fit::Untested | Fit::Uncertain => {}
            }
            possible += 1;
        }
        if possible == 0 {
            return Ok(Decision::Rejoined {
                since,
                reason: Reason::NoFit,
            });
        }
        if exact > 1 {
            return Ok(Decision::Tie { since });
        }
        if exact == 1 && possible == 1 {
            self.modes[block].reseat();
            for mode in &mut self.modes {
                mode.trial.clear();
                mode.fit = Fit::Untested;
            }
            self.since = None;
            self.sum()?;
            return Ok(Decision::Reseated { since, block });
        }
        if index - since + 1 == (self.split.law().len() - 1) as u64 {
            return Ok(Decision::Rejoined {
                since,
                reason: Reason::Uncertain,
            });
        }
        if exact == 1 {
            Ok(Decision::Provisional { since, block })
        } else {
            Ok(Decision::Testing { since })
        }
    }
}
