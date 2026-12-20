//! A one-step price comparison for an already eligible ordinary start.

/// A caller-certified interval for service by an existing worker, or why no
/// such interval is available. Timestamps share the request's tick clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Service {
    /// Inclusive supported bounds for this obligation, not sample extrema.
    Bounded {
        /// Earliest supported service.
        earliest: i64,
        /// Latest supported service.
        latest: i64,
    },
    /// No supported bounds.
    Unknown,
    /// A prior observation is no longer valid for this obligation.
    Stale,
}

/// Facts for one obligation. The caller owns eligibility and reservations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    /// Current tick.
    pub now: i64,
    /// Durable tick at which this obligation became ready, not the last scan.
    pub ready: i64,
    /// Absolute hard reconsideration time. Reuse it across scans and restart.
    pub deadline: i64,
    /// Delay from reserving the row to useful work by a new worker.
    pub startup: u64,
    /// Nonrefundable launch price.
    pub launch_price: u64,
    /// Price of one tick to useful work.
    pub wait_price: u64,
    /// Existing service if the host does not reserve the row now.
    pub service: Service,
}

/// A proposal, never a receipt or permission to start another worker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Paying the price now strictly improves every supported case.
    Launch,
    /// Paying the price now improves no supported case (wait wins a tie).
    Wait,
    /// Some supported cases pay and others do not, or the clock moved back.
    Ambiguous,
    /// Hand back to the caller's hard reconsideration rule, not the price rule.
    Due,
}

/// Evidence used in the price comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Evidence {
    /// Valid interval, clipped below at the current tick.
    Bounds,
    /// No supported reading.
    Unknown,
    /// Stated stale or all supported times already passed.
    Stale,
    /// Reversed endpoints; evaluated without a bound.
    Contradictory,
    /// Clock precedes this obligation's READY origin; do not price a launch.
    BeforeReady,
    /// The deadline takes precedence over forecasting.
    Deadline,
}

/// Inclusive endpoints of nonnegative delay credit. Zero also covers an
/// early service that a reservation actually delays. Equal price never pays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BreakEven {
    /// Below this price every supported case pays.
    pub least: u128,
    /// At or above this price no supported case pays.
    pub most: u128,
}

/// The result and the next time to reconsider without an intervening event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    /// Price recommendation, abstention, or deadline handback.
    pub action: Action,
    /// Earliest next supported boundary, never later than the hard deadline
    /// (or `now` if already due). Relevant evidence may wake the host sooner.
    pub reconsider_at: i64,
    /// Reasons the calculation could or could not use an interval.
    pub evidence: Evidence,
    /// Delay credit at the two supported extremes, absent only when due.
    pub break_even: Option<BreakEven>,
}

/// Compare paying to reserve one row now with not reserving until the deadline.
/// A reservation excludes incumbent service, including during startup. If
/// waiting, incumbent service at or before the deadline wins; otherwise value
/// the delay at a launch started at the deadline. Charge the whole launch
/// price now: no credit for an assumed purchase at a later reconsideration.
/// This is a conservative one-step tariff, not a policy for all future starts.
///
/// Rescans do not move the supplied deadline. After `Due`, use host progress
/// and revalidation; never reset the deadline merely because selection moved.
#[must_use]
pub fn decide(request: Request) -> Decision {
    let Request {
        now,
        ready,
        deadline,
        startup,
        launch_price,
        wait_price,
        service,
    } = request;
    if now >= deadline {
        return Decision {
            action: Action::Due,
            reconsider_at: now,
            evidence: Evidence::Deadline,
            break_even: None,
        };
    }
    let horizon = now.abs_diff(deadline);
    let value = |ticks| u128::from(ticks) * u128::from(wait_price);
    let credit = |at: i64| {
        if at > deadline {
            horizon
        } else {
            at.max(now).abs_diff(now).saturating_sub(startup)
        }
    };
    let unknown = BreakEven {
        least: 0,
        most: value(horizon),
    };
    let (evidence, reconsider_at, range) = match service {
        _ if now < ready => (Evidence::BeforeReady, ready.min(deadline), unknown),
        Service::Bounded { earliest, latest } if earliest > latest => {
            (Evidence::Contradictory, deadline, unknown)
        }
        Service::Bounded { latest, .. } if latest < now => (Evidence::Stale, deadline, unknown),
        Service::Bounded { earliest, latest } => {
            let next = [earliest, latest]
                .into_iter()
                .find(|&at| at > now)
                .unwrap_or(deadline);
            (
                Evidence::Bounds,
                next.min(deadline),
                BreakEven {
                    least: value(credit(earliest)),
                    most: value(credit(latest)),
                },
            )
        }
        Service::Stale => (Evidence::Stale, deadline, unknown),
        Service::Unknown => (Evidence::Unknown, deadline, unknown),
    };
    let price = u128::from(launch_price);
    let action = if evidence == Evidence::BeforeReady {
        Action::Ambiguous
    } else if price < range.least {
        Action::Launch
    } else if price >= range.most {
        Action::Wait
    } else {
        Action::Ambiguous
    };
    Decision {
        action,
        reconsider_at,
        evidence,
        break_even: Some(range),
    }
}
