use super::{Adaptive, Decision, Forecast, Vec, VecDeque};

/// One fixed lookback's next prediction and its record on the common clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Maximum number of errors used to rank the methods.
    pub horizon: usize,
    /// Number actually used, smaller during startup.
    pub used: usize,
    pub forecast: Forecast,
    /// Sum of absolute errors of this policy's earlier choices, not the
    /// hindsight loss of the method it happens to prefer now.
    pub loss: u128,
    /// Number of settled choices in `loss`, the same across policies.
    pub scored: usize,
}

struct Policy {
    horizon: usize,
    scores: Vec<(u128, usize)>,
    forecast: Option<Forecast>,
    errors: VecDeque<u64>,
    loss: u128,
}

impl Policy {
    fn evidence(&self) -> Option<Span> {
        let scored = self.errors.len();
        Some(Span {
            horizon: self.horizon,
            used: scored.min(self.horizon),
            forecast: self.forecast?,
            loss: self.loss,
            scored,
        })
    }
}

/// Learn how far back to score [`Adaptive`]'s methods. Start with the caller's
/// capacity C and halve (rounding down) through one. Each policy ranks methods
/// over as much of its span as has arrived. Follow the policy with least loss
/// on the last C settled predictions, longest span on ties. Only the first word
/// is unscored. A short span can recover earlier after a change, but switching
/// on noisy evidence can cost more than staying with one span.
///
/// For S = 1 + floor(log₂ C) spans and D delays, keep one [`Adaptive`] with
/// C + 2D history slots, S rings of C absolute errors and S−1 extra sets of
/// 2D+1 method scores. Each update beyond the shared reader takes O(SD) work
/// and no allocation. Each sum fits `u128`: at most C differences of two
/// `i64` words, removing the oldest before adding a new one.
///
/// ```
/// use morph::experimental::stream::Spans;
/// let mut stream = Spans::new(2, 0, 4, 16).unwrap();
/// stream.push(10);
/// let issued = stream.selected().unwrap();
/// assert_eq!(issued.used, 0);
/// assert_eq!(stream.push(3).1, Some(7));
/// assert_eq!(stream.selected().unwrap().loss, 7);
/// ```
pub struct Spans {
    reader: Adaptive,
    policies: Vec<Policy>,
    selected: Option<Span>,
}

impl Spans {
    /// Same limits as [`Adaptive::new`], with `capacity` the ceiling rather
    /// than a fixed scoring span. Reject invalid or unreservable sizes.
    pub fn new(order: usize, error: u64, max_delay: usize, capacity: usize) -> Option<Self> {
        let reader = Adaptive::new(order, error, max_delay, capacity)?;
        let mut policies = Vec::new();
        policies
            .try_reserve_exact(capacity.ilog2() as usize + 1)
            .ok()?;
        let mut horizon = capacity;
        while horizon != 0 {
            let mut errors = VecDeque::new();
            errors.try_reserve_exact(capacity).ok()?;
            // Adaptive already maintains the longest span in its offers.
            let mut scores = Vec::new();
            if horizon != capacity {
                scores.try_reserve_exact(reader.offers.len()).ok()?;
                scores.resize(reader.offers.len(), (0, 0));
            }
            policies.push(Policy {
                horizon,
                scores,
                forecast: None,
                errors,
                loss: 0,
            });
            horizon /= 2;
        }
        Some(Self {
            reader,
            policies,
            selected: None,
        })
    }

    /// Next choice with evidence, absent only before the first word.
    pub fn selected(&self) -> Option<Span> {
        self.selected
    }

    /// Compare all issuing policies, longest to shortest.
    pub fn spans(&self) -> impl Iterator<Item = Span> + '_ {
        self.policies.iter().filter_map(Policy::evidence)
    }

    /// Settle the previous choice and all alternatives before choosing again.
    /// Return the shared reader's decision and the previous absolute error.
    pub fn push(&mut self, word: i64) -> (Decision, Option<u64>) {
        let error = self.selected.map(|s| s.forecast.value.abs_diff(word));
        for policy in &mut self.policies {
            if let Some(issued) = policy.forecast {
                if policy.errors.len() == self.reader.horizon {
                    policy.loss -= u128::from(policy.errors.pop_front().unwrap());
                }
                let paid = issued.value.abs_diff(word);
                policy.errors.push_back(paid);
                policy.loss += u128::from(paid);
                for (score, offer) in policy.scores.iter_mut().zip(&self.reader.offers) {
                    *score = offer.settle(&self.reader.history, policy.horizon, word, *score);
                }
            }
        }
        let (decision, _) = self.reader.push(word);
        for policy in &mut self.policies {
            policy.forecast = if policy.horizon == self.reader.horizon {
                self.reader.forecast()
            } else {
                self.reader.winner(policy.scores.iter().copied())
            };
        }
        let winner = self.spans().min_by_key(|s| s.loss);
        self.selected = winner;
        (decision, error)
    }
}
