//! Compare labelled receipts with replay after withdrawing a subset of offers.
use morph::credit::{Credit, Share};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Span {
    inverted_low: u64,
    high: u64,
}

impl Span {
    fn between(b: u64, end: u64) -> Self {
        Self {
            inverted_low: !b.min(end),
            high: b.max(end),
        }
    }

    // Both coordinates grow. The host fixes the run, not the delivery order.
    fn join(self, next: Self) -> Self {
        Self {
            inverted_low: self.inverted_low.max(next.inverted_low),
            high: self.high.max(next.high),
        }
    }

    fn conflicts(self, d: u64, complete: bool) -> Option<bool> {
        if !self.inverted_low < d && d <= self.high {
            Some(true)
        } else if complete || d == 0 {
            Some(false)
        } else {
            None
        }
    }
}

#[derive(Debug, PartialEq)]
struct Settlement {
    before_withdrawal: Credit,
    granted: u128,
    debit: u128,
    restored: Credit,
}

// Bit i names offer i in modification order, never a phase word.
fn compare<const N: usize>(
    offers: &[(u64, Share); N],
    withdrawn: usize,
) -> (Settlement, usize, [Option<u64>; N]) {
    let removed = |i: usize| withdrawn & (1 << i) != 0;
    let (mut live, mut omitted) = (Credit::EVEN, Credit::EVEN);
    let (mut granted, mut retained) = (0u128, 0u128);
    let mut receipts = [None; N];
    let mut d = 0u64;
    let mut run = Span::default();
    let mut run_start = live.bits();
    let mut run_delta = 0i128;
    let mut run_changed = false;
    let mut changed = 0;
    for (label, &(n, p)) in offers.iter().enumerate() {
        let b = live.bits();
        let (paid, next) = live.grant(n, p);
        live = next;
        granted += u128::from(paid);
        if removed(label) {
            d = d.wrapping_add(live.bits().wrapping_sub(b));
            run = Span::default();
            run_start = live.bits();
            run_delta = 0;
            run_changed = false;
            continue;
        }

        let (expected, next) = omitted.grant(n, p);
        omitted = next;
        receipts[label] = Some(expected);
        retained += u128::from(expected);
        let mark = |word: u64| i128::from(word < d);
        let delta = i128::from(expected) - i128::from(paid);
        assert_eq!(delta, mark(b) - mark(live.bits()));
        run_delta += delta;
        assert_eq!(run_delta, mark(run_start) - mark(live.bits()));
        let receipt = Span::between(b, live.bits());
        assert_eq!(receipt.conflicts(d, true), Some(paid != expected));
        changed += usize::from(paid != expected);
        run_changed |= paid != expected;
        run = run.join(receipt);
        assert_eq!(run.conflicts(d, true), Some(run_changed));
        if let Some(early) = run.conflicts(d, false) {
            assert_eq!(early, run_changed);
        }
    }

    // Debit each withdrawal at the current word, not its original snapshot.
    let mut restored = live;
    let mut debit = 0u128;
    for (label, &(n, p)) in offers.iter().enumerate() {
        if removed(label) {
            let (a, reflected) = Credit::from_bits(!restored.bits()).grant(n, p);
            restored = Credit::from_bits(!reflected.bits());
            debit += u128::from(a);
        }
    }
    assert_eq!(granted - debit, retained);
    assert_eq!(restored.bits(), live.bits().wrapping_sub(d));
    assert_eq!(restored, omitted);
    // An even split sends the next unit to the first side iff it is not ahead.
    let half = Share::of(1, 1).unwrap();
    assert_eq!(restored.grant(1, half).0, omitted.bits() >> 63);
    let settlement = Settlement {
        before_withdrawal: live,
        granted,
        debit,
        restored,
    };
    (settlement, changed, receipts)
}

#[test]
fn same_settlement_can_hide_two_changed_receipts() {
    let half = (1, Share::of(1, 1).unwrap());
    let (two, changed, _) = compare(&[half; 2], 1);
    assert_eq!((two.debit, changed), (0, 1));

    let (three, flips, _) = compare(&[half; 3], 1);
    let (fixed, unchanged, _) = compare(&[half, (1, Share::ALL), (1, Share::NOTHING)], 1);
    assert_eq!(three, fixed);
    assert_eq!((three.debit, flips, unchanged), (1, 2, 0));
}

#[test]
fn individually_harmless_withdrawals_can_reverse_a_pair() {
    let half = Share::of(1, 1).unwrap();
    for (widths, pair, flips) in [([1, 1, 3, 5], [0, 1], 2), ([1, 1, 5, 3], [1, 0], 0)] {
        let offers = widths.map(|w| (1, Share::of(w, 8 - w).unwrap()));
        assert_eq!(compare(&offers, 0).2, [0, 0, 1, 0].map(Some));
        for single in [1, 2] {
            assert_eq!(compare(&offers, single).1, 0);
        }
        let (joint, changed, receipts) = compare(&offers, 0b0011);
        assert_eq!(receipts, [None, None, Some(pair[0]), Some(pair[1])]);
        assert_eq!(changed, flips);
        assert_eq!(joint.granted - joint.debit, 1);
        assert_eq!(joint.restored, Credit::EVEN);
        assert_eq!(joint.restored.grant(1, half).0, 1);
    }
}

#[test]
fn changed_receipts_and_locked_totals_have_different_deadlines() {
    let half = Share::of(1, 1).unwrap();
    let offers = [(1, half); 4];
    let (_, _, original) = compare(&offers, 0);
    assert_eq!(original, [1, 0, 1, 0].map(Some));

    // Same report: four identical issues, two withdrawn. Entries below give
    // feasible new payments to A to match replay after 0, 1 or 2 more units.
    for ([i, j], flips, payments) in [
        ([0usize, 2], 1, [None, Some(0), Some(0)]), // AA
        ([1, 3], 1, [None, None, Some(2)]),         // BB
        ([1, 2], 2, [Some(0), Some(1), Some(1)]),   // BA
    ] {
        let held = original[i].unwrap() + original[j].unwrap();
        let removed = 0b1111 ^ (1 << i) ^ (1 << j);
        let (net, changed, receipts) = compare(&offers, removed);
        let mut replay = [None; 4];
        replay[i] = Some(1);
        replay[j] = Some(0);
        assert_eq!(receipts, replay);
        assert_eq!(changed, flips);
        assert_eq!(net.restored, net.before_withdrawal);
        assert_eq!((net.restored, net.debit), (Credit::EVEN, 1));

        let feasible = [0u64, 1, 2].map(|n| {
            let target = (2 + n).div_ceil(2);
            assert_eq!(1 + net.restored.grant(n, half).0, target);
            (0..=n).find(|&pay| held + pay == target)
        });
        assert_eq!(feasible, payments);
        // Even BB can get within half a unit of 3/2 after one more offer.
        assert!((held..=held + 1).any(|a| (2 * a).abs_diff(3) <= 1));
    }
}

#[test]
fn a_span_across_a_withdrawal_can_report_a_false_conflict() {
    let idle = (1, Share::NOTHING);
    let half = (1, Share::of(1, 1).unwrap());
    let (_, changed, receipts) = compare(&[idle, half, idle], 0b010);
    assert_eq!(receipts, [Some(0), None, Some(0)]);
    assert_eq!(changed, 0);
    let d = Credit::EVEN.bits();
    let joined = Span::between(d, d).join(Span::between(0, 0));
    assert_eq!(joined.conflicts(d, true), Some(true));
}

#[test]
fn two_unchanged_reporters_can_expose_a_conflict_in_the_gap() {
    let half = (1, Share::of(1, 1).unwrap());
    let idle = (1, Share::NOTHING);
    let d = Credit::EVEN.bits();
    assert_eq!(Span::default().conflicts(0, false), Some(false));

    // The two idle reporters bracket the first survivor. Deliver the second
    // report twice, then the first, before either survivor reports.
    for (a, b, flips) in [(half, half, 2), ((1, Share::ALL), idle, 0)] {
        let offers = [half, idle, a, idle, b];
        let (settlement, changed, _) = compare(&offers, 1);
        assert_eq!(changed, flips);
        let mut word = Credit::EVEN;
        let [_, left, first, right, last] = offers.map(|(n, share)| {
            let start = word.bits();
            word = word.grant(n, share).1;
            Span::between(start, word.bits())
        });
        assert_eq!(settlement.before_withdrawal.bits(), 0);
        assert_eq!(left, Span::between(0, 0));
        assert_eq!(left.join(Span::between(0, 0)).conflicts(d, false), None);
        assert_eq!(right.conflicts(d, true), Some(false));
        let partial = right.join(right).join(left);
        assert_eq!(partial.conflicts(d, false), (flips != 0).then_some(true));
        let full = partial.join(last).join(first);
        assert_eq!(full, left.join(first).join(right).join(last));
        assert_eq!(full.conflicts(d, true), Some(changed != 0));
    }
}

#[test]
fn a_rotated_phase_needs_its_grant_boundary() {
    let quarter = 1_u64 << 62;
    let start = Credit::from_bits(quarter);
    let end = start.grant(1, Share::of(1, 3).unwrap()).1;
    let span = Span::between(start.bits(), end.bits());
    assert_eq!(span.conflicts(quarter, true), Some(false));
    assert_eq!(span.conflicts(2 * quarter, true), Some(true));

    let cut = quarter.wrapping_neg();
    let [a, b] = [start, end].map(|word| word.bits().wrapping_add(cut));
    let unmarked = Span::between(a, b);
    assert_eq!(unmarked.conflicts(2 * quarter, true), Some(false));
    let recovered = Span::between(a.wrapping_sub(cut), b.wrapping_sub(cut));
    assert_eq!(recovered, span);
}

#[test]
fn local_and_joined_spans_predict_omission_across_offer_orders() {
    let offers = [
        (1, Share::of(1, 1).unwrap()),
        (1, Share::of(1, u64::MAX).unwrap()), // one low bit
        (7, Share::of(1, 2).unwrap()),
        (u64::MAX, Share::of(5, 3).unwrap()),
        (u64::MAX, Share::ALL),
        (1, Share::NOTHING),
    ];
    for a in offers {
        for b in offers {
            for c in offers {
                for withdrawn in 0..8 {
                    compare(&[a, b, c], withdrawn);
                }
            }
        }
    }
}
