//! A flat price round trip against a rebalanced account, in exact rationals.
//! This accounting fixture marks and trades actual quantities. It is not a
//! forecast, a strategy or investment advice.
use crate::exact::{Q, int};
use std::cmp::Ordering;

const ZERO: Q = int(0);
const ONE: Q = int(1);

/// Units of the risky asset and cash at a fixed cash price; both stay nonnegative.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Account {
    units: Q,
    cash: Q,
}

impl Account {
    /// Marked wealth 1 at price 1, a fraction `w` of it in the risky asset.
    fn start(w: Q) -> Self {
        Self {
            units: w,
            cash: ONE - w,
        }
    }

    fn mark(self, price: Q) -> Q {
        self.units * price + self.cash
    }

    /// Trade at `price` until the risky notional is `w` times the pre-fee
    /// wealth, paying `fee` times the traded notional from cash. Returns the
    /// new account and the traded notional, or `None` if cash would go negative.
    fn rebalance(self, price: Q, w: Q, fee: Q) -> Option<(Self, Q)> {
        let units = w * self.mark(price) / price;
        let bought = (units - self.units) * price;
        let traded = bought.abs();
        let cash = self.cash - bought - fee * traded;
        (cash >= ZERO).then_some((Self { units, cash }, traded))
    }
}

/// Buy-and-hold and rebalanced records over the prices `1`, `mid`, `end`.
#[derive(Debug, PartialEq)]
struct Trip {
    hold: Q,
    rebalanced: Q,
    traded: Q,
    mid_cash: Q,
}

fn trip(w: Q, mid: Q, end: Q, fee: Q) -> Option<Trip> {
    let start = Account::start(w);
    let (after, traded) = start.rebalance(mid, w, fee)?;
    // The ledger balances: the trade moves value between legs and the fee
    // is the only loss of marked wealth.
    assert_eq!(after.mark(mid), start.mark(mid) - fee * traded);
    assert!(after.units >= ZERO && after.cash >= ZERO);
    Some(Trip {
        hold: start.mark(end),
        rebalanced: after.mark(end),
        traded,
        mid_cash: after.cash,
    })
}

/// The documented closed form for the flat round trip `m`, then `1/m`.
fn closed_form(w: Q, m: Q, fee: Q) -> Q {
    let spread = w * (ONE - w);
    ONE + spread * (m + ONE / m - int(2)) - fee * spread * (m - ONE).abs()
}

#[test]
fn a_flat_round_trip_returns_the_price_not_the_rebalanced_wealth() {
    let (half, up, down) = (Q::new(1, 2), Q::new(5, 4), Q::new(4, 5));

    // Up then down: sell 1/16 of notional at 5/4, keep 81/80 without fees.
    let free = trip(half, up, ONE, ZERO).unwrap();
    assert_eq!(
        free,
        Trip {
            hold: ONE,
            rebalanced: Q::new(81, 80),
            traded: Q::new(1, 16),
            mid_cash: Q::new(9, 16)
        }
    );
    // At the break-even fee |1 − 1/m| = 1/5 the account ends exactly flat.
    assert_eq!(trip(half, up, ONE, Q::new(1, 5)).unwrap().rebalanced, ONE);

    // Down then up: the same price record and fee-free end, but a different
    // trade (buy 1/20), midpoint cash and break-even fee (1/4).
    let swapped = trip(half, down, ONE, ZERO).unwrap();
    assert_eq!(
        swapped,
        Trip {
            hold: ONE,
            rebalanced: Q::new(81, 80),
            traded: Q::new(1, 20),
            mid_cash: Q::new(9, 20)
        }
    );
    assert_eq!(trip(half, down, ONE, Q::new(1, 4)).unwrap().rebalanced, ONE);
    assert!(trip(half, down, ONE, Q::new(1, 5)).unwrap().rebalanced > ONE);
}

#[test]
fn independent_marks_match_the_closed_form_on_every_control() {
    let weights = [ZERO, Q::new(1, 4), Q::new(1, 2), Q::new(3, 4), ONE];
    let mut refused = 0;
    for m in [Q::new(1, 3), Q::new(4, 5), ONE, Q::new(5, 4), int(3)] {
        let threshold = (ONE - ONE / m).abs();
        let mut excess = Vec::new();
        for w in weights {
            for fee in [ZERO, Q::new(1, 10), threshold, threshold + Q::new(1, 10)] {
                // The fee must be payable from cash: the cash left after the
                // midpoint trade is (1 − w)(1 − w + wm − fee·w|m − 1|).
                let short = fee * w * (m - ONE).abs() > ONE - w + w * m;
                let Some(t) = trip(w, m, ONE, fee) else {
                    assert!(w < ONE && short, "{w:?} {m:?} {fee:?}");
                    refused += 1;
                    continue;
                };
                assert!(!short || w == ONE);
                assert_eq!(t.hold, ONE);
                assert_eq!(t.rebalanced, closed_form(w, m, fee), "{w:?} {m:?} {fee:?}");
                assert_eq!(t.traded, w * (ONE - w) * (m - ONE).abs());
                let flat = t.traded == ZERO;
                // Nothing trades at w = 0 or 1 or at a neutral factor.
                assert_eq!(flat, w == ZERO || w == ONE || m == ONE);
                // The fee at the threshold exactly cancels the excess.
                let expected = if flat {
                    Ordering::Equal
                } else {
                    fee.cmp(&threshold).reverse()
                };
                assert_eq!(t.rebalanced.cmp(&ONE), expected, "{w:?} {m:?} {fee:?}");
            }
            excess.push(trip(w, m, ONE, ZERO).unwrap().rebalanced - ONE);
        }
        // Off neutral, w = 1/2 is the unique fee-free maximum.
        let best = excess[2];
        let others = [0, 1, 3, 4].map(|i| excess[i]);
        assert!(if m == ONE {
            others.iter().all(|&e| e == best)
        } else {
            others.iter().all(|&e| e < best)
        });
    }
    // A steep fall with a high fee refuses, e.g. w = 3/4, m = 1/3.
    assert!(refused > 0);
}

#[test]
fn a_price_that_does_not_return_carries_no_guarantee() {
    let half = Q::new(1, 2);
    // A rising trend: rebalancing sold early and ends below buy-and-hold.
    let rise = trip(half, int(2), int(4), ZERO).unwrap();
    assert_eq!((rise.hold, rise.rebalanced), (Q::new(5, 2), Q::new(9, 4)));
    // A falling trend: rebalancing bought on the way down and ends below one.
    let fall = trip(half, half, Q::new(1, 4), ZERO).unwrap();
    assert_eq!((fall.hold, fall.rebalanced), (Q::new(5, 8), Q::new(9, 16)));

    // Buying at 1/5 with fee 3/2 spends the cash leg exactly; more is refused.
    let empty = trip(half, Q::new(1, 5), ONE, Q::new(3, 2)).unwrap();
    assert_eq!(empty.mid_cash, ZERO);
    assert_eq!(trip(half, Q::new(1, 5), ONE, int(2)), None);
}
