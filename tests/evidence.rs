#[allow(dead_code)]
#[path = "support/evidence_policy.rs"]
mod evidence_policy;

use crate::evidence_policy::{self as evidence, Error, Form, Prices, Quote, Route};

const PRICES: Prices = Prices {
    source_byte: 2,
    visit: 3,
};

fn reply(forms: char, encoded: usize, visits: u64) -> Form<char> {
    Form {
        forms,
        encoded,
        visits,
        route: Route::Reply,
    }
}

#[test]
fn every_small_reply_agrees_with_independent_visit_enumeration() {
    let quotes = [Quote::Bytes(2), Quote::Bytes(11), Quote::Bytes(0)];
    for cap in 0..10 {
        for left in 0..8 {
            for right in 0..8 {
                let menu = [
                    reply('a', 3, left),
                    reply('b', 5, right),
                    reply('c', 3, 0b100),
                ];
                // Compute the bill from a list of distinct source IDs rather
                // than scanning bit positions with the production algorithm.
                let score = |offer: &Form<_>| {
                    let charged: Vec<_> = [(1, 2), (2, 11), (4, 0)]
                        .into_iter()
                        .filter(|&(id, _)| offer.visits & id != 0)
                        .collect();
                    let source = charged.iter().map(|(_, bytes)| bytes).sum::<u64>();
                    let visits = charged.len() as u64;
                    (
                        offer.encoded as u64 + source * 2 + visits * 3,
                        visits,
                        offer.encoded,
                    )
                };
                let exact = menu
                    .iter()
                    .filter(|offer| offer.encoded <= cap)
                    .min_by_key(|offer| score(offer));
                let result = evidence::select(cap, &quotes, PRICES, menu).unwrap();
                assert_eq!(result.smallest_reply, Some(3));
                assert_eq!(result.pick.as_ref().map(|pick| &pick.form), exact);
                if let (Some(pick), Some(offer)) = (result.pick, exact) {
                    let (total, visits, _) = score(offer);
                    assert_eq!(
                        (pick.bill.total, u64::from(pick.bill.visits)),
                        (total, visits)
                    );
                    assert_eq!(pick.slack, Some(cap - offer.encoded));
                }
            }
        }
    }
}

#[test]
fn an_unknown_or_unavailable_visit_is_not_free_evidence() {
    let menu = [
        reply('a', 3, 1),
        reply('b', 3, 2),
        reply('c', 4, 0),
        reply('d', 4, 0),
    ];
    let quotes = [Quote::Unknown, Quote::Unavailable];
    let decision = evidence::select(3, &quotes, PRICES, menu).unwrap();
    assert!(decision.pick.is_none() && decision.unpriced && decision.unavailable);
    assert_eq!(decision.smallest_reply, Some(3));
    let decision = evidence::select(4, &quotes, PRICES, menu).unwrap();
    assert_eq!(decision.pick.unwrap().form.forms, 'c');
    let unavailable = evidence::select(3, &quotes, PRICES, [menu[1]]).unwrap();
    assert!(unavailable.pick.is_none() && !unavailable.unpriced && unavailable.unavailable);
}

#[test]
fn widening_and_visits_must_be_offered_and_paid() {
    let quote = [Quote::Bytes(5)];
    let now = reply('r', 4, 1);
    let wider = Form {
        forms: 'w',
        encoded: 9,
        visits: 0,
        route: Route::Wider { limit: 9, extra: 2 },
    };
    let direct = Form {
        forms: 'd',
        encoded: 0,
        visits: 1,
        route: Route::Direct { extra: 0 },
    };
    assert!(
        evidence::select(3, &quote, PRICES, [now])
            .unwrap()
            .pick
            .is_none()
    );
    let pick = evidence::select(3, &quote, PRICES, [now, direct, wider])
        .unwrap()
        .pick
        .unwrap();
    assert_eq!(
        (pick.form, pick.slack, pick.bill.total),
        (wider, Some(0), 11)
    );
    let pick = evidence::select(3, &[Quote::Bytes(2)], PRICES, [now, direct, wider])
        .unwrap()
        .pick
        .unwrap();
    assert_eq!((pick.form, pick.slack, pick.bill.total), (direct, None, 7));
    assert_eq!(
        evidence::select(9, &quote, PRICES, [wider]),
        Err(Error::InvalidForm)
    );
}

#[test]
fn last_visit_identity_and_checked_prices() {
    assert_eq!(
        evidence::select(4, &[], PRICES, [reply('a', 4, 1)]),
        Err(Error::InvalidForm)
    );
    assert_eq!(
        evidence::select(4, &[Quote::Bytes(u64::MAX)], PRICES, [reply('a', 4, 1)]),
        Err(Error::Overflow)
    );
    assert_eq!(
        evidence::select(4, &[Quote::Bytes(0); 64], PRICES, [reply('a', 4, 1 << 63)])
            .unwrap()
            .pick
            .unwrap()
            .bill
            .total,
        7
    );
    assert_eq!(
        evidence::select(4, &[Quote::Bytes(0); 65], PRICES, [reply('a', 4, 0)]),
        Err(Error::InvalidForm)
    );
}
