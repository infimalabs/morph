//! Choose a complete answer from already legal, encoded forms. The host owns
//! clipping, source identity, the ordered view, and permission to visit.

/// Quote for one actual visit to an entire source, not for a passage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quote {
    /// Bytes to retrieve the immutable source.
    Bytes(u64),
    /// The source is available but its cost is unobserved.
    Unknown,
    /// The source cannot be retrieved in this snapshot.
    Unavailable,
}

/// Byte prices in units of one encoded reply byte.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Prices {
    /// Cost per retrieved source byte.
    pub source_byte: u64,
    /// Fixed cost of one actual source visit.
    pub visit: u64,
}

/// The destination permitted for this particular alternative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Route {
    /// Admit a row under the current reply limit.
    Reply,
    /// Host-offered widening, never permission to exceed the current reply.
    Wider {
        /// Limit on encoded bytes in that wider reply.
        limit: usize,
        /// Additional cost, including any extra request/reply traffic.
        extra: u64,
    },
    /// Host-offered direct visit instead of sending a row now.
    Direct {
        /// Additional cost not charged to the sources in the visit mask.
        extra: u64,
    },
}

/// One host-approved way to finish the answer, possibly after paid retrieval.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Form<T> {
    /// Concrete host form identities, e.g. the selected indices of passages.
    pub forms: T,
    /// Actual encoded row bytes including omitted-field notices and framing.
    /// Must be zero for a direct visit, which sends no row.
    pub encoded: usize,
    /// One bit per actual source visit in the quote table. Merge requirements
    /// only when the host can recover them on the same visit to the same source.
    pub visits: u64,
    /// Where this alternative may run.
    pub route: Route,
}

/// Cost separated into observations and their common-unit total.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bill {
    /// Encoded bytes sent for the chosen row.
    pub encoded: usize,
    /// Whole-source bytes read after the current response.
    pub source_bytes: u64,
    /// Number of actual visits, after deduplication.
    pub visits: u32,
    /// All charges in reply-byte units.
    pub total: u64,
}

/// A recommendation; revalidate it against the original snapshot before use.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pick<T> {
    /// Selected form and its destination.
    pub form: Form<T>,
    /// Charges if the host carries out the recommendation.
    pub bill: Bill,
    /// Remaining bytes under this reply's hard limit; none for a direct visit.
    pub slack: Option<usize>,
}

/// A scan can return no feasible priced answer without returning a partial one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision<T> {
    /// Cheapest known sufficiently funded form, if any.
    pub pick: Option<Pick<T>>,
    /// Smallest encoded ordinary row offered, even if it does not fit or its
    /// references cannot be recovered. Only the wire can admit or refuse it.
    pub smallest_reply: Option<usize>,
    /// At least one otherwise feasible offered destination needs a fresh quote.
    pub unpriced: bool,
    /// At least one offered form fits its limit but cannot recover a source.
    pub unavailable: bool,
}

/// A malformed or unrepresentable menu is not safe to price.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// More than 64 visit identities, missing quote entry, or invalid route.
    InvalidForm,
    /// A byte sum or price could not be represented.
    Overflow,
}

fn source_bytes(mut visits: u64, quotes: &[Quote]) -> Result<Quote, Error> {
    // At most 64 u64 terms. Delay narrowing until availability is known.
    let mut sum = 0_u128;
    let mut unknown = false;
    while visits != 0 {
        let index = visits.trailing_zeros() as usize;
        visits &= visits - 1;
        match quotes[index] {
            Quote::Unavailable => return Ok(Quote::Unavailable),
            Quote::Unknown => unknown = true,
            Quote::Bytes(bytes) => sum += u128::from(bytes),
        }
    }
    Ok(if unknown {
        Quote::Unknown
    } else {
        Quote::Bytes(u64::try_from(sum).map_err(|_| Error::Overflow)?)
    })
}

fn bill(encoded: usize, mask: u64, bytes: u64, extra: u64, prices: Prices) -> Result<Bill, Error> {
    let visits = mask.count_ones();
    let cost = bytes
        .checked_mul(prices.source_byte)
        .ok_or(Error::Overflow)?;
    let fixed = u64::from(visits)
        .checked_mul(prices.visit)
        .ok_or(Error::Overflow)?;
    let total = u64::try_from(encoded)
        .map_err(|_| Error::Overflow)?
        .checked_add(extra)
        .and_then(|n| n.checked_add(cost))
        .and_then(|n| n.checked_add(fixed))
        .ok_or(Error::Overflow)?;
    Ok(Bill {
        encoded,
        source_bytes: bytes,
        visits,
        total,
    })
}

/// Scan a bounded host menu once using constant scratch. At the same total
/// cost prefer fewer visits, then fewer reply bytes, then earlier input.
/// Unknown costs never compete as zero. Pass only routes the caller has
/// explicitly offered; this operation cannot widen or fetch on its own.
///
/// # Errors
/// Rejects invalid visit identities, a direct row, or arithmetic overflow.
pub fn select<T>(
    current: usize,
    quotes: &[Quote],
    prices: Prices,
    forms: impl IntoIterator<Item = Form<T>>,
) -> Result<Decision<T>, Error> {
    if quotes.len() > u64::BITS as usize {
        return Err(Error::InvalidForm);
    }
    let mut decision = Decision {
        pick: None::<Pick<T>>,
        smallest_reply: None,
        unpriced: false,
        unavailable: false,
    };
    let key = |bill: Bill| (bill.total, bill.visits, bill.encoded);
    for form in forms {
        if form.visits.checked_shr(quotes.len() as u32).unwrap_or(0) != 0 {
            return Err(Error::InvalidForm);
        }
        let (limit, extra) = match form.route {
            Route::Reply => {
                let n = form.encoded;
                decision.smallest_reply =
                    Some(decision.smallest_reply.map_or(n, |small| small.min(n)));
                (Some(current), 0)
            }
            Route::Wider { limit, extra } if limit > current => (Some(limit), extra),
            Route::Direct { extra } if form.encoded == 0 && form.visits != 0 => (None, extra),
            _ => return Err(Error::InvalidForm),
        };
        let slack = if let Some(limit) = limit {
            let Some(slack) = limit.checked_sub(form.encoded) else {
                continue;
            };
            Some(slack)
        } else {
            None
        };
        match source_bytes(form.visits, quotes)? {
            Quote::Unavailable => decision.unavailable = true,
            Quote::Unknown => decision.unpriced = true,
            Quote::Bytes(bytes) => {
                let cost = bill(form.encoded, form.visits, bytes, extra, prices)?;
                if decision
                    .pick
                    .as_ref()
                    .is_none_or(|old| key(cost) < key(old.bill))
                {
                    decision.pick = Some(Pick {
                        form,
                        bill: cost,
                        slack,
                    });
                }
            }
        }
    }
    Ok(decision)
}
