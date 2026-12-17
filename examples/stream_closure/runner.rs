use super::chart::{Math, Model, Point, ZERO, sub};

// Retained receipt limit, not evidence that the phenomenon has this period.
pub(super) const HISTORY: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Adaptive,
    // Identical search and validation to Adaptive, without a split proposal.
    Unsplit,
    Tapped, // External proposals, same clock and fresh-receipt validation.
    Full,
    Line,
    Persistence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Match,
    OutsideSupport,
    WrongDynamics,
    Abstain,
    Missing,
    OutOfOrder,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Forecast {
    pub(super) read: Point,
    pub(super) chart: Option<Model>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Issued {
    pub(super) tick: Option<u64>,
    pub(super) exhausted: bool,
    pub(super) primary: Option<Forecast>,
    pub(super) trial: Option<Forecast>,
}

#[derive(Debug)]
pub(super) struct Settled {
    pub(super) outcome: Outcome,
    pub(super) coordinates: Option<Point>,
    pub(super) support_residual: Option<Point>,
    pub(super) forecast_residual: Option<Point>,
    pub(super) from_rank: Option<usize>,
    pub(super) kept: Option<Model>,
    pub(super) changed: bool,
    pub(super) split_revoked: bool,
    pub(super) split_refused: Option<&'static str>,
}

impl Settled {
    fn new(outcome: Outcome) -> Self {
        Self {
            outcome,
            coordinates: None,
            support_residual: None,
            forecast_residual: None,
            from_rank: None,
            kept: None,
            changed: false,
            split_revoked: false,
            split_refused: None,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Account {
    pub(super) made: usize,
    pub(super) matched: usize,
    pub(super) missed: usize,
    pub(super) abstained: usize,
    pub(super) missing: usize,
    pub(super) trials: usize,
    pub(super) trial_misses: usize,
    pub(super) suffix_fits: usize,
    pub(super) split_attempts: usize,
    pub(super) transition_multiply_adds: usize,
    pub(super) peak_receipts: usize,
    pub(super) peak_model_words: usize,
}

pub(super) struct Runner {
    mode: Mode,
    tick: Option<u64>,
    observations: Vec<Point>,
    pub(super) active: Option<Model>,
    pending: Option<Model>,
    kept_rank: Option<usize>,
    pub(super) account: Account,
}

impl Runner {
    pub(super) fn new(mode: Mode) -> Self {
        Self {
            mode,
            tick: None,
            observations: Vec::with_capacity(if mode == Mode::Persistence {
                1
            } else {
                HISTORY
            }),
            active: None,
            pending: None,
            kept_rank: None,
            account: Account::default(),
        }
    }

    pub(super) fn prefix(&self) -> &[Point] {
        &self.observations
    }

    pub(super) fn propose(&mut self, model: Model) {
        assert_eq!(self.mode, Mode::Tapped);
        self.pending = Some(model);
        self.count_model_words();
    }

    fn model_words(&self) -> usize {
        let words = |m: Model| 2 * (1 + m.chart.rank) + m.coefficients();
        self.active.map_or(0, words) + self.pending.map_or(0, words)
    }

    pub(super) fn live_words(&self) -> usize {
        2 * self.observations.len() + self.model_words()
    }

    pub(super) fn history_bytes(&self) -> usize {
        self.observations.capacity() * std::mem::size_of::<Point>()
    }

    fn count_model_words(&mut self) {
        self.account.peak_model_words = self.account.peak_model_words.max(self.model_words());
    }
    pub(super) fn issue(&self) -> Math<Issued> {
        let Some(&p) = self.observations.last() else {
            return Ok(Issued::default());
        };
        let Some(tick) = self.tick.and_then(|t| t.checked_add(1)) else {
            return Ok(Issued {
                exhausted: true,
                ..Issued::default()
            });
        };
        let forecast = |model: Option<Model>| -> Math<Option<Forecast>> {
            let Some(chart) = model else { return Ok(None) };
            Ok(chart
                .predict(p)?
                .map(|read| Forecast { read, chart: model }))
        };
        Ok(Issued {
            tick: Some(tick),
            exhausted: false,
            primary: if self.mode == Mode::Persistence {
                Some(Forecast {
                    read: p,
                    chart: None,
                })
            } else {
                forecast(self.active)?
            },
            trial: forecast(self.pending)?,
        })
    }

    fn cheaper(candidate: Model, live: Model) -> bool {
        // Charge the number of retained observation coordinates first,
        // then compare exact description/work for an equal-rank forecast.
        (
            candidate.chart.rank,
            candidate.coefficients(),
            candidate.multiply_adds(),
        ) < (live.chart.rank, live.coefficients(), live.multiply_adds())
    }

    pub(super) fn receive(&mut self, issued: Issued, tick: u64, p: Point) -> Math<Settled> {
        if self.tick.is_some_and(|previous| tick <= previous) {
            return Ok(Settled::new(Outcome::OutOfOrder));
        }
        let mut verdict = Settled::new(Outcome::Abstain);
        let adjacent = issued.tick == Some(tick);
        if self.tick.is_some() && !adjacent {
            // A next-tick forecast cannot score an observation at a different
            // epoch. Retain no pairs across the hole.
            self.account.missing += 1;
            self.observations.clear();
            self.active = None;
            self.pending = None;
            self.kept_rank = None;
            verdict.outcome = Outcome::Missing;
        }
        self.tick = Some(tick);
        if self.mode == Mode::Persistence {
            self.observations.clear();
        }
        if self.observations.len() == HISTORY {
            self.observations.remove(0);
        }
        self.observations.push(p);
        if adjacent {
            if let Some(given) = issued.primary {
                self.score_primary(given, p, &mut verdict)?;
            } else {
                self.account.abstained += 1;
            }
        }
        let mut admitted = None;
        if adjacent && let Some(trial) = issued.trial {
            let model = trial.chart.unwrap();
            self.account.transition_multiply_adds += model.multiply_adds();
            self.account.trials += 1;
            if trial.read != p {
                self.account.trial_misses += 1;
            } else if self.active.is_none_or(|live| Self::cheaper(model, live)) {
                verdict.from_rank = self.kept_rank.replace(model.chart.rank);
                verdict.changed = true;
                self.active = Some(model);
                admitted = Some(model);
            }
        }
        self.pending = None;
        if !matches!(self.mode, Mode::Persistence | Mode::Tapped) {
            self.fit_candidate()?;
            if self.mode == Mode::Adaptive
                && self.pending.is_none()
                && let Some(model) = admitted.filter(|m| m.chart.rank == 2 && !m.split)
            {
                self.account.split_attempts += 1;
                match model.split()? {
                    Ok(split) => self.pending = Some(split),
                    Err(reason) => verdict.split_refused = Some(reason),
                }
            }
        }
        verdict.kept = self.active;
        self.account.peak_receipts = self.account.peak_receipts.max(self.observations.len());
        self.count_model_words();
        Ok(verdict)
    }

    fn score_primary(&mut self, given: Forecast, p: Point, verdict: &mut Settled) -> Math<()> {
        self.account.made += 1;
        let residual = sub(p, given.read)?;
        verdict.forecast_residual = Some(residual);
        if let Some(chart) = given.chart {
            self.account.transition_multiply_adds += chart.multiply_adds();
            let (q, support) = chart.chart.read(p)?;
            verdict.coordinates = Some(q);
            verdict.support_residual = Some(support);
        }
        if residual == ZERO {
            verdict.outcome = Outcome::Match;
            self.account.matched += 1;
        } else {
            verdict.outcome = if verdict.support_residual.is_some_and(|r| r != ZERO) {
                Outcome::OutsideSupport
            } else {
                Outcome::WrongDynamics
            };
            self.account.missed += 1;
            verdict.split_revoked = self.active.is_some_and(|m| m.split);
            self.active = None;
        }
        Ok(())
    }

    fn fit_candidate(&mut self) -> Math<()> {
        let wanted = match self.mode {
            Mode::Full => 2..=2,
            Mode::Line => 1..=1,
            _ => 0..=2,
        };
        // The first eligible proposal must be the cheapest rank found;
        // within a rank, prefer a longer contiguous exact witness.
        if self.active.is_none_or(|m| m.chart.rank > *wanted.start()) {
            for start in 0..self.observations.len().saturating_sub(1) {
                let Some(model) =
                    Model::fit(&self.observations[start..], &mut self.account.suffix_fits)?
                else {
                    continue;
                };
                if wanted.contains(&model.chart.rank)
                    && self.active.is_none_or(|m| Self::cheaper(model, m))
                    && self.pending.is_none_or(|m| Self::cheaper(model, m))
                {
                    self.pending = Some(model);
                    if model.chart.rank == *wanted.start() {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}
