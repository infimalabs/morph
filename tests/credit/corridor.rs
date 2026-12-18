//! Offline assignments on a quarter grid. A failed certificate names two prefixes.
use super::{Credit, Share};

const D: u64 = 4;
const UNIT: i64 = (D * D) as i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Lock {
    Both,
    A,
    B,
    Neither,
    Band(i64, i64),
}

use Lock::*;
type Offer = (u64, u64, u64, Lock); // units, parent and A numerators, eligibility

#[derive(Clone, Copy)]
struct Release {
    turns: i64,
    low: i64,
    high: i64,
    // Centers of the two error constraints on cumulative A, in ticks.
    a: i64,
    complement: i64,
}

fn seal<const N: usize>(offers: [Offer; N]) -> [Release; N] {
    let mut parent = Credit::EVEN;
    let (mut a, mut b, mut paid) = (0, 0, 0);
    offers.map(|(m, p, q, lock)| {
        let (n, next) = parent.grant(m, Share::of(p, D - p).unwrap());
        parent = next;
        let turns = n as i64;
        paid += turns;
        a += (m * p * q) as i64;
        b += (m * p * (D - q)) as i64;
        let (low, high) = match lock {
            Both => (0, turns),
            A => (turns, turns),
            B => (0, 0),
            Neither => (turns, 0),
            Band(l, u) => (l.max(0), u.min(turns)),
        };
        Release {
            turns,
            low,
            high,
            a,
            complement: paid * UNIT - b,
        }
    })
}

impl Release {
    fn interval(self, error: i64) -> (i64, i64) {
        let low = self.a.max(self.complement) - error;
        let high = self.a.min(self.complement) + error;
        (-(-low).div_euclid(UNIT), high.div_euclid(UNIT))
    }
}

// Inclusive prefix indices. Equal indices mean local impossibility.
#[derive(Debug, PartialEq, Eq)]
struct Conflict(usize, usize);

fn assign<const N: usize>(rows: &[Release; N], error: i64) -> Result<[i64; N], Conflict> {
    let (mut low, mut high) = (0, 0);
    let (mut lower_since, mut upper_since) = (0, 0);
    let mut maxima = [0; N];
    for (i, row) in rows.iter().enumerate() {
        let t = i + 1;
        let (l, u) = row.interval(error);
        if row.low > row.high || l > u {
            return Err(Conflict(t, t));
        }
        low += row.low;
        high += row.high;
        if low > u {
            return Err(Conflict(lower_since, t));
        }
        if high < l {
            return Err(Conflict(upper_since, t));
        }
        if low < l {
            (low, lower_since) = (l, t);
        }
        if high > u {
            (high, upper_since) = (u, t);
        }
        maxima[i] = high;
    }
    // A predecessor must lie in [total - row.high, total - row.low].
    // Its greatest reachable member needs only the previous maximum.
    let mut total = high;
    for i in (0..N).rev() {
        let cap = if i == 0 { 0 } else { maxima[i - 1] };
        let prior = cap.min(total - rows[i].low);
        maxima[i] = total - prior;
        total = prior;
    }
    Ok(maxima)
}

fn minimum<const N: usize>(rows: &[Release; N]) -> Option<i64> {
    if rows.iter().any(|row| row.low > row.high) {
        return None;
    }
    let mut lo = 0;
    // Total nominal work differs from the final parent issue by at most half a turn.
    let mut hi = rows.iter().map(|r| r.turns).sum::<i64>() * UNIT + UNIT / 2;
    while lo < hi {
        let mid = (lo + hi) / 2;
        if assign(rows, mid).is_ok() {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Some(lo)
}

#[path = "corridor_checks.rs"]
mod checks;
