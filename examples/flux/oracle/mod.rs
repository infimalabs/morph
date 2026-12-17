//! The oracle: the least bill on known arrivals, under each host's own rules and billing horizon.
//! The host replays the plan for its bill. If a proved lower bound meets that
//! bill, the least is exact; otherwise the two bills bracket it.

use std::fmt;

pub(super) mod open;
pub(super) mod sessions;

#[derive(Clone, Copy)]
pub(super) enum Least {
    Exact(u64),
    Between(u64, u64),
}

impl Least {
    fn certified(lower: u64, attained: u64) -> Self {
        assert!(lower <= attained);
        if lower == attained {
            Self::Exact(attained)
        } else {
            Self::Between(lower, attained)
        }
    }

    pub(super) fn bounds(self) -> (u64, u64) {
        match self {
            Self::Exact(bill) => (bill, bill),
            Self::Between(lower, attained) => (lower, attained),
        }
    }
}

impl fmt::Display for Least {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact(bill) => write!(f, "{bill}, exact"),
            Self::Between(lower, attained) => {
                write!(f, "at least {lower}; a schedule pays {attained}")
            }
        }
    }
}
