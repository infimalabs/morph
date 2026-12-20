use super::{Choice, PricedRead, ReadError, prepare_actions, value};

/// Why the channels cannot be compared as observations of one decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuError {
    /// Invalid model, insufficient reply storage or loss overflow.
    Read(ReadError),
    /// This channel changes at least one action's no-read loss numerator.
    DifferentLosses(usize),
}

#[derive(Clone, Copy, Debug)]
struct Channel<const R: usize> {
    informed: u64,
    actions: [usize; R],
    replies: usize,
}

/// Alternatives to stopping, with space for `N` channels of at most `R` replies each.
/// All channels describe the same decision. Only the observation may vary.
/// No loss cells are retained.
#[derive(Debug)]
pub struct ReadMenu<const N: usize, const R: usize> {
    mass: u64,
    stop: u64,
    stop_action: usize,
    channels: [Channel<R>; N],
}

/// A recommendation, not authority to issue a request.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadChoice<'a> {
    /// Take this action without acquiring a reply.
    Stop(usize),
    /// Attempt just this observation, subject to the caller's checks.
    Buy {
        /// Position in the original channel order.
        channel: usize,
        /// Charge once on issue, including on timeout.
        fee: u64,
        /// Use [`PricedRead::act`] with a verified reply from this channel.
        read: PricedRead<'a>,
    },
}

impl<const N: usize, const R: usize> ReadMenu<N, R> {
    /// Prepare each channel as in [`super::prepare_read`]. Require identical
    /// column totals, not just equal minima. The host must supply one prior,
    /// mass scale, deadline, loss unit and ordered action set: equal totals
    /// cannot authenticate those facts. Rebuild when any of them or a reply
    /// model changes. Represent late delivery as an observable outcome.
    ///
    /// # Errors
    /// Refuses empty, oversized, inconsistent or overflowing models.
    pub fn prepare<const A: usize>(models: [&[[u64; A]]; N], mass: u64) -> Result<Self, MenuError> {
        let mut channels = [Channel {
            informed: 0,
            actions: [0; R],
            replies: 0,
        }; N];
        let mut common = None;
        for (index, rows) in models.into_iter().enumerate() {
            let channel = &mut channels[index];
            let (columns, informed) =
                prepare_actions(rows, mass, &mut channel.actions).map_err(MenuError::Read)?;
            if let Some(reference) = &common {
                if reference != &columns {
                    return Err(MenuError::DifferentLosses(index));
                }
            } else {
                common = Some(columns);
            }
            channel.replies = rows.len();
            channel.informed = informed;
        }
        let columns = common.ok_or(MenuError::Read(ReadError::EmptyModel))?;
        let (stop_action, stop) = super::best_stop(columns).map_err(MenuError::Read)?;
        Ok(Self {
            mass,
            stop,
            stop_action,
            channels,
        })
    }

    /// Scan fees without observing a reply. `None` disables a channel;
    /// the hard budget covers the fee, not terminal action costs. Stop on
    /// equality with no read; otherwise take the first cheapest channel.
    ///
    /// # Errors
    /// Refuses if any available, affordable fee scaled by mass exceeds `u64`.
    pub fn select(&self, fees: [Option<u64>; N], budget: u64) -> Result<ReadChoice<'_>, ReadError> {
        let mut best = ReadChoice::Stop(self.stop_action);
        let mut saving = 0;
        for (channel, fee) in fees.into_iter().enumerate() {
            let Some(fee) = fee.filter(|&f| f <= budget) else {
                continue;
            };
            let price = fee.checked_mul(self.mass).ok_or(ReadError::Overflow)?;
            let plan = &self.channels[channel];
            // Compare gains, so an expensive losing sum need not fit.
            let gain = (self.stop - plan.informed).saturating_sub(price);
            if gain > saving {
                saving = gain;
                best = ReadChoice::Buy {
                    channel,
                    fee,
                    read: PricedRead {
                        value: value(self.stop, plan.informed, price),
                        choice: Choice::Buy(&plan.actions[..plan.replies]),
                    },
                };
            }
        }
        Ok(best)
    }
}
