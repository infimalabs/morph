use super::replay::{Policy, Query, ResultLog, TAPE, query, run};
use super::*;
use std::collections::BTreeSet;

fn literal_sum([a, b]: [i16; 2]) -> i16 {
    a + b
}

// Compare complete answer words of distinct totals, not the controller's
// interval partitions or retained summaries.
pub(super) fn literal_words(
    support: u16,
    cuts: impl Iterator<Item = u8> + Clone,
    floor: usize,
) -> bool {
    let totals = || (0..u16::BITS as u8).filter(|&sum| support & (1 << sum) != 0);
    support != 0
        && totals().all(|sum| {
            totals()
                .filter(|&other| cuts.clone().all(|cut| (sum >= cut) == (other >= cut)))
                .take(floor)
                .count()
                == floor
        })
}

// Referee deliberately uses actual complete stuffed bytes, start and arrival
// timestamps, not the policy's support bits or predicted answer partitions.
fn trace(pairs: &[[i16; 2]], tape: &[Query], policy: Policy) -> Vec<(i16, ResultLog)> {
    pairs
        .iter()
        .map(|&row| {
            (
                literal_sum(row),
                run(pairs, row, tape, policy, Some(8), &[]),
            )
        })
        .collect()
}

fn minimum_distinct(logs: &[(i16, ResultLog)]) -> usize {
    logs.iter()
        .flat_map(|(_, log)| {
            (0..=log.bill.drain).flat_map(move |t| {
                // Include both the presence and absence of scheduled transmissions.
                // A frame's contents are observable from its first turn here.
                (0..=log.frames.iter().filter(|frame| frame.start == t).count()).map(move |n| {
                    let observed = prefix(log, t, n);
                    logs.iter()
                        .filter(|(_, other)| prefix(other, t, n) == observed)
                        .map(|(sum, _)| sum)
                        .collect::<BTreeSet<_>>()
                        .len()
                })
            })
        })
        .min()
        .unwrap()
}

fn prefix(log: &ResultLog, t: u8, same_turn: usize) -> Vec<(u8, u8, &[u8])> {
    log.frames
        .iter()
        .filter(|f| f.start < t)
        .chain(log.frames.iter().filter(|f| f.start == t).take(same_turn))
        .map(|f| (f.start, f.arrival, f.wire.as_slice()))
        .collect()
}

#[test]
fn meter_release_projected_ambiguity_matches_literal_classes() {
    let totals = PAIRS
        .into_iter()
        .fold(0, |seen, row| seen | (1 << literal_sum(row)));
    for first in 0..=6 {
        for second in 0..=6 {
            for third in 0..=6 {
                let cuts = [first, second, third];
                assert_eq!(
                    safe(support(&PAIRS), [first, second], third),
                    literal_words(totals, cuts.into_iter(), 2),
                    "{cuts:?}"
                );
            }
        }
    }
    // Two distinct native pairs, but only one exact sum on the yes branch.
    assert!(!safe(support(&PAIRS[..3]), [], 1));
}

#[test]
fn meter_release_pending_outcomes_and_refusal_are_visible() {
    for threshold in [2, 3] {
        assert_eq!(
            minimum_distinct(&trace(&PAIRS, &[query(1, threshold, 2, 9)], Policy::Shield)),
            2 + usize::from(threshold == 3)
        );
    }
    let shield = trace(&PAIRS, &TAPE, Policy::Shield);
    assert_eq!(minimum_distinct(&shield), 2);
    assert_eq!(minimum_distinct(&trace(&PAIRS, &TAPE, Policy::Open)), 1);
    assert_eq!(
        minimum_distinct(&trace(&PAIRS, &TAPE, Policy::DeliveredOnly)),
        1
    );
    let (yes, no) = (&shield[3].1, &shield[0].1);
    assert_eq!(yes.answered, [(1, Reply::Yes, 9)]);
    assert_eq!(no.answered, [(1, Reply::No, 9)]);
    assert_eq!(yes.narrowing, [(9, 0b11_1100)]);
    assert_eq!(no.narrowing, [(9, 0b00_0011)]);
    assert_eq!(
        yes.frames
            .iter()
            .map(|f| (f.start, f.arrival, f.wire.len()))
            .collect::<Vec<_>>(),
        [(0, 2, 9), (2, 4, 9), (4, 6, 9), (7, 9, 9), (9, 11, 9)]
    );
    assert_eq!(yes.frames[4].packet().value, Reply::Refuse as u8);
    assert_eq!(no.frames[4].wire, yes.frames[4].wire);
    assert_eq!(
        (
            yes.bill.attempts,
            yes.bill.denials,
            yes.bill.payload,
            yes.bill.framing,
            yes.bill.busy,
            yes.bill.drain
        ),
        (2, 1, 5, 40, 10, 11)
    );
    // The second request can instead arrive while the first answer is in
    // flight. It must still count, even though the receiver cannot use it yet.
    let in_flight = [TAPE[0], query(2, 3, 6, 11)];
    assert_eq!(
        minimum_distinct(&trace(&PAIRS, &in_flight, Policy::Shield)),
        2
    );
    assert_eq!(
        minimum_distinct(&trace(&PAIRS, &in_flight, Policy::DeliveredOnly)),
        1
    );
    let tape = [query(1, 1, 2, 9)];
    let safe = trace(&PAIRS[..4], &tape, Policy::Shield);
    assert_eq!(minimum_distinct(&safe), 3);
    assert_eq!(
        minimum_distinct(&trace(&PAIRS[..4], &tape, Policy::Branchwise)),
        1
    );
}

#[test]
fn meter_release_restart_cancels_only_unissued_bytes_and_accounts_for_late() {
    let cancelable = [TAPE[0], query(2, 4, 4, 11)];
    for &row in &PAIRS {
        for policy in [Policy::Shield, Policy::Open] {
            for cancels in [&[][..], &[(8, 2), (8, 1)]] {
                let restarted = run(&PAIRS, row, &cancelable, policy, Some(8), cancels);
                assert_eq!(
                    restarted,
                    run(&PAIRS, row, &cancelable, policy, None, cancels)
                );
                assert_eq!(restarted.bill.denials, 0);
                if !cancels.is_empty() {
                    assert_eq!(
                        (restarted.bill.canceled, restarted.bill.cancel_too_late),
                        (1, 1)
                    );
                    assert_eq!(restarted.frames.len(), 4);
                    assert_eq!(restarted.bill.drain, 9);
                }
            }
        }
    }
    let late = run(&PAIRS, [1, 1], &TAPE, Policy::AfterDrain, None, &[]);
    assert_eq!(late.answered, [(1, Reply::Yes, 9)]);
    assert_eq!(late.frames[3].start, 9);
    assert_eq!(late.frames.last().unwrap().arrival, 13);
    assert_eq!(late.narrowing.last(), Some(&(13, 0b100)));
    assert_eq!(
        minimum_distinct(&trace(&PAIRS, &TAPE, Policy::AfterDrain)),
        1
    );
}

#[test]
fn meter_release_wrong_stamp_denies_and_steady_opening_is_free() {
    let steady = [query(1, 6, 2, 2)];
    for policy in [Policy::Hold, Policy::Open, Policy::Shield] {
        let log = run(&PAIRS, PAIRS[0], &steady, policy, None, &[]);
        assert_eq!(log.answered, [(1, Reply::No, 2)]);
        assert_eq!((log.bill.attempts, log.frames.len()), (0, 1));
    }
    for stamp in [
        Stamp {
            source: SOURCE + 1,
            ..STAMP
        },
        Stamp {
            menu: MENU + 1,
            ..STAMP
        },
        Stamp {
            epoch: EPOCH - 1,
            ..STAMP
        },
    ] {
        let mut wrong = TAPE[0];
        wrong.packet.stamp = stamp;
        let logs = trace(&PAIRS, &[wrong], Policy::Shield);
        assert_eq!(minimum_distinct(&logs), 6);
        for (_, log) in logs {
            assert!(log.answered.is_empty() && log.narrowing.is_empty());
            assert_eq!(log.bill.denials, 1);
            assert_eq!(
                log.frames.last().unwrap().packet().value,
                Reply::Refuse as u8
            );
        }
    }
}
