//! Compare stopping now with paying for one prospective reply. No allocation or `std` required.
//! Use [`prepare_read`] for one channel or [`ReadMenu`] to choose among channels.

mod menu;

pub use menu::{MenuError, ReadChoice, ReadMenu};

/// Risks before and after a prospective reading, excluding its fee.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadValue {
    /// Loss numerator for the best single action before the reply.
    pub stop: u64,
    /// Loss numerator when the action may depend on the reply.
    pub informed: u64,
    /// Whether the reduction in expected loss strictly exceeds the fee.
    pub buy: bool,
}

/// Price one prospective reading, not a receipt or authority to obtain it.
///
/// Each row names a possible reply, each column the same terminal action.
/// A cell is the sum of `joint_mass(world, reply) * loss(world, action)`;
/// `mass` is the total joint mass across worlds and replies. Dividing either
/// returned numerator by `mass` gives expected loss in the units of `fee`.
/// Do not normalize rows separately: that would give rare replies equal weight.
/// Include missing or late delivery as an outcome, using only information
/// available by the decision deadline. The fee is paid even then. An
/// impossible reply contributes a zero row.
///
/// Stopping minimizes the column totals. Reading lets each row take its own
/// minimum. Their difference is nonnegative because a reader can ignore every
/// reply.
/// Stop on a price tie. Returns `None` for no replies or actions, zero
/// total mass, or a column total or scaled fee that does not fit `u64`.
/// Calibration, loss units, and acquisition rights are the caller's.
///
/// ```
/// use morph::paid_read::{ReadValue, price_read};
///
/// // Equally likely states, unit mistake loss, perfect label at no cost.
/// assert_eq!(price_read(&[[0, 1], [1, 0]], 2, 0), Some(ReadValue {
///     stop: 1, informed: 0, buy: true,
/// }));
/// ```
pub fn price_read<const A: usize>(
    joint_loss: &[[u64; A]],
    mass: u64,
    fee: u64,
) -> Option<ReadValue> {
    if joint_loss.is_empty() || mass == 0 || A == 0 {
        return None;
    }
    let price = fee.checked_mul(mass)?;
    let (columns, informed) = losses::<A, false>(joint_loss, |_| {})?;
    let stop = columns.into_iter().min()?;
    Some(value(stop, informed, price))
}

fn value(stop: u64, informed: u64, price: u64) -> ReadValue {
    ReadValue {
        stop,
        informed,
        buy: stop - informed > price,
    }
}

fn losses<const A: usize, const RECORD: bool>(
    joint_loss: &[[u64; A]],
    mut record: impl FnMut(usize),
) -> Option<([u64; A], u64)> {
    let mut columns = [0_u64; A];
    let mut informed = 0;
    for row in joint_loss {
        let mut best = u64::MAX;
        let mut action = 0;
        for (index, (total, &loss)) in columns.iter_mut().zip(row).enumerate() {
            *total = total.checked_add(loss)?;
            if RECORD && loss < best {
                action = index;
            }
            best = best.min(loss);
        }
        // Row minima sum to at most any of the checked column totals.
        informed += best;
        if RECORD {
            record(action);
        }
    }
    Some((columns, informed))
}

/// Refusal to prepare, restore or price a one-read action plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The model needs positive total mass and at least one reply and action.
    EmptyModel,
    /// More reply actions than the chosen capacity; carries the required count.
    Storage(usize),
    /// A column total or scaled fee did not fit `u64`.
    Overflow,
    /// The saved risks or action indices are inconsistent with the supplied model shape.
    InvalidCheckpoint,
}

/// Scalar state carried with the ordered reply actions at a checkpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadState {
    /// Total joint mass used in preparation.
    pub mass: u64,
    /// Minimum single-action loss numerator.
    pub stop: u64,
    /// Minimum reply-dependent loss numerator, before fees.
    pub informed: u64,
    /// Stable column index of the best action without buying.
    pub stop_action: usize,
}

/// A one-read plan, with caller-selected capacity for ordered reply actions.
/// It retains no loss rows. The host separately carries the model identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadPlan<const CAPACITY: usize> {
    state: ReadState,
    actions: [usize; CAPACITY],
    replies: usize,
}

/// A quote paired with the terminal decision or the actions conditional on buying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PricedRead<'a> {
    value: ReadValue,
    choice: Choice<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice<'a> {
    Stop(usize),
    Buy(&'a [usize]),
}

impl PricedRead<'_> {
    /// Risks and strict comparison to the quoted fee.
    #[must_use]
    pub fn quote(&self) -> ReadValue {
        self.value
    }

    /// Return the chosen column. Ask for a verified reply index only if buying.
    /// The closure is owned by the host: check permission, model and receipt
    /// before returning an index. `None` or an out-of-range index gives no
    /// action; a modeled timeout must be supplied as its own index.
    pub fn act(self, reply: impl FnOnce() -> Option<usize>) -> Option<usize> {
        match self.choice {
            Choice::Stop(action) => Some(action),
            Choice::Buy(actions) => actions.get(reply()?).copied(),
        }
    }
}

/// Prepare a price-independent action plan for the same model as [`price_read`].
/// Each result is the earliest minimizing column in the caller's immutable
/// action order. The reply index is the row position, not an external label.
/// A zero loss row takes the first action; the host must not map an impossible
/// reply there. Include a timeout as a modeled row when it can occur.
///
/// Changing only the fee does not invalidate a plan. Rebuild when the action
/// order, reply interpretation/order, joint losses, or total mass changes.
///
/// # Errors
/// Refuses an empty model, insufficient reply capacity, or a column sum that
/// exceeds `u64`. A refusal returns no plan.
pub fn prepare_read<const A: usize, const CAPACITY: usize>(
    joint_loss: &[[u64; A]],
    mass: u64,
) -> Result<ReadPlan<CAPACITY>, ReadError> {
    let mut actions = [0; CAPACITY];
    let (columns, informed) = prepare_actions(joint_loss, mass, &mut actions)?;
    let (stop_action, stop) = best_stop(columns)?;
    Ok(ReadPlan {
        state: ReadState {
            mass,
            stop,
            informed,
            stop_action,
        },
        actions,
        replies: joint_loss.len(),
    })
}

fn prepare_actions<const A: usize>(
    joint_loss: &[[u64; A]],
    mass: u64,
    actions: &mut [usize],
) -> Result<([u64; A], u64), ReadError> {
    if joint_loss.is_empty() || mass == 0 || A == 0 {
        return Err(ReadError::EmptyModel);
    }
    if joint_loss.len() > actions.len() {
        return Err(ReadError::Storage(joint_loss.len()));
    }
    let mut next = actions.iter_mut();
    losses::<A, true>(joint_loss, |action| *next.next().unwrap() = action)
        .ok_or(ReadError::Overflow)
}

fn best_stop<const A: usize>(columns: [u64; A]) -> Result<(usize, u64), ReadError> {
    columns
        .into_iter()
        .enumerate()
        .min_by_key(|&(_, loss)| loss)
        .ok_or(ReadError::EmptyModel)
}

impl<const CAPACITY: usize> ReadPlan<CAPACITY> {
    /// Save these fields and the modeled reply actions with the host's model ID.
    #[must_use]
    pub fn checkpoint(&self) -> (ReadState, &[usize]) {
        (self.state, &self.actions[..self.replies])
    }

    /// Restore a checkpoint already verified by the host against the same
    /// immutable model. The action count is the number of columns in that
    /// model. This checks shape and risk ordering, not provenance or optimality.
    ///
    /// # Errors
    /// Requires positive mass, a nonempty map within capacity, in-range action
    /// indices and informed loss no greater than stop loss.
    pub fn restore(
        state: ReadState,
        reply_actions: &[usize],
        action_count: usize,
    ) -> Result<Self, ReadError> {
        let replies = reply_actions.len();
        if replies > CAPACITY {
            return Err(ReadError::Storage(replies));
        }
        if replies == 0 || state.mass == 0 || action_count == 0 {
            return Err(ReadError::EmptyModel);
        }
        if state.informed > state.stop
            || state.stop_action >= action_count
            || reply_actions.iter().any(|&i| i >= action_count)
        {
            return Err(ReadError::InvalidCheckpoint);
        }
        let mut actions = [0; CAPACITY];
        actions[..replies].copy_from_slice(reply_actions);
        Ok(Self {
            state,
            actions,
            replies,
        })
    }

    /// Price a not-yet-issued read without revisiting the model. Stop on ties.
    ///
    /// # Errors
    /// Refuses a fee whose product with total mass does not fit `u64`.
    pub fn at_fee(&self, fee: u64) -> Result<PricedRead<'_>, ReadError> {
        let state = self.state;
        let price = fee.checked_mul(state.mass).ok_or(ReadError::Overflow)?;
        let value = value(state.stop, state.informed, price);
        let choice = if value.buy {
            Choice::Buy(&self.actions[..self.replies])
        } else {
            Choice::Stop(state.stop_action)
        };
        Ok(PricedRead { value, choice })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_read_includes_missing_replies_and_charges_every_attempt() {
        // Loss 3 for a missed warrant, 2 for a false alarm. Four equally
        // weighted cases: one positive, one negative, and one of each missing.
        let rows = [[3, 0], [0, 2], [3, 2], [0, 0]];
        let quote = price_read(&rows, 4, 0).unwrap();
        assert_eq!((quote.stop, quote.informed, quote.buy), (4, 2, true));
        assert!(!price_read(&rows, 4, 1).unwrap().buy);
        let perfect = [[4, 0], [0, 4]];
        assert!(price_read(&perfect, 2, 1).unwrap().buy);
        assert!(!price_read(&perfect, 2, 2).unwrap().buy);
        let useless = price_read(&[[1, 3], [2, 4]], 3, 0).unwrap();
        assert_eq!((useless.stop, useless.informed, useless.buy), (3, 3, false));
        // The two truthful labels arrive too late. Only the common timeout is observable.
        assert_eq!(
            price_read(&[[0, 0], [0, 0], [4, 4]], 2, 0),
            Some(ReadValue {
                stop: 4,
                informed: 4,
                buy: false
            })
        );
    }

    #[test]
    fn price_read_matches_enumerating_every_contingent_action() {
        // Two replies, three actions. Enumerate all 3² policies directly.
        for mut code in 0..3_u32.pow(6) {
            let rows: [[u64; 3]; 2] = core::array::from_fn(|_| {
                core::array::from_fn(|_| {
                    let x = code % 3;
                    code /= 3;
                    u64::from(x) * 5
                })
            });
            let mut stop = (u64::MAX, 0);
            let mut informed = (u64::MAX, [0; 2]);
            for a in 0..3 {
                for b in 0..3 {
                    let loss = rows[0][a] + rows[1][b];
                    informed = informed.min((loss, [a, b]));
                    if a == b {
                        stop = stop.min((loss, a));
                    }
                }
            }
            let (stop, stop_action) = stop;
            let (informed, actions) = informed;
            let plan = prepare_read::<_, 2>(&rows, 2).unwrap();
            assert_eq!(plan.checkpoint().1, &actions);
            for fee in [0, 1, 5] {
                let q = price_read(&rows, 2, fee).unwrap();
                let buy = informed + 2 * fee < stop;
                assert_eq!((q.stop, q.informed, q.buy), (stop, informed, buy));
                let priced = plan.at_fee(fee).unwrap();
                assert_eq!(priced.quote(), q);
                for (reply, action) in actions.into_iter().enumerate() {
                    let expected = if buy { action } else { stop_action };
                    assert_eq!(
                        priced.act(|| {
                            assert!(buy, "a refusal must not request a reply");
                            Some(reply)
                        }),
                        Some(expected)
                    );
                }
                let doubled = [rows[0], rows[1], rows[0], rows[1]];
                let q2 = price_read(&doubled, 4, fee).unwrap();
                assert_eq!(
                    (q2.stop, q2.informed, q2.buy),
                    (2 * stop, 2 * informed, buy)
                );
            }
        }
    }

    #[test]
    fn price_read_refuses_undefined_or_unrepresentable_risks() {
        assert_eq!(price_read::<2>(&[], 1, 0), None);
        assert_eq!(price_read(&[[]], 1, 0), None);
        assert_eq!(price_read(&[[0, 0]], 0, 0), None);
        assert_eq!(price_read(&[[u64::MAX, 0], [1, 0]], 1, 0), None);
        assert_eq!(price_read(&[[0]], u64::MAX, 2), None);
        let max = price_read(&[[u64::MAX]], 1, u64::MAX).unwrap();
        assert_eq!(
            (max.stop, max.informed, max.buy),
            (u64::MAX, u64::MAX, false)
        );
    }

    #[test]
    fn plan_checks_refusals_and_accepts_full_width_numerators() {
        assert_eq!(prepare_read::<2, 2>(&[], 1), Err(ReadError::EmptyModel));
        assert_eq!(prepare_read::<0, 2>(&[[]], 1), Err(ReadError::EmptyModel));
        assert_eq!(
            prepare_read::<_, 2>(&[[0, 0]], 0),
            Err(ReadError::EmptyModel)
        );
        assert_eq!(
            prepare_read::<_, 1>(&[[0, 0], [0, 0]], 1),
            Err(ReadError::Storage(2))
        );
        assert_eq!(
            prepare_read::<_, 2>(&[[0, u64::MAX], [0, 1]], 1),
            Err(ReadError::Overflow)
        );
        let plan = prepare_read::<_, 1>(&[[u64::MAX; 2]], u64::MAX).unwrap();
        assert_eq!(plan.at_fee(2), Err(ReadError::Overflow));
        let priced = plan.at_fee(1).unwrap();
        assert_eq!(
            priced.quote(),
            price_read(&[[u64::MAX; 2]], u64::MAX, 1).unwrap()
        );
        assert_eq!(priced.act(|| panic!("cannot benefit from buying")), Some(0));
        assert_eq!(plan.checkpoint().1, &[0]);

        let (mut state, _) = plan.checkpoint();
        assert_eq!(
            ReadPlan::<0>::restore(state, &[0], 2),
            Err(ReadError::Storage(1))
        );
        assert_eq!(
            ReadPlan::<1>::restore(state, &[], 2),
            Err(ReadError::EmptyModel)
        );
        assert_eq!(
            ReadPlan::<1>::restore(state, &[2], 2),
            Err(ReadError::InvalidCheckpoint)
        );
        state.stop_action = 2;
        assert_eq!(
            ReadPlan::<1>::restore(state, &[0], 2),
            Err(ReadError::InvalidCheckpoint)
        );
        state.stop_action = 0;
        state.stop -= 1;
        assert_eq!(
            ReadPlan::<1>::restore(state, &[0], 2),
            Err(ReadError::InvalidCheckpoint)
        );
    }
}
