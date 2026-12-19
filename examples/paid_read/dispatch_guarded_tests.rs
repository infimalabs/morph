use super::super::tests::reference_from;
use super::*;

fn literal(tape: Tape, trial: Trial, credit: Credit) -> Window {
    let start = usize::from(credit != Credit::EVEN);
    Window {
        ticks: reference_from(tape, trial, start).0,
    }
}

fn independent_prefixes(tape: [usize; PHASES], got: &[Phase], cap: i64) {
    let (mut start, mut baseline_start) = (Credit::EVEN, Credit::EVEN);
    let mut balance = 0;
    for (i, phase) in got.iter().enumerate() {
        let truth = literal(TAPES[tape[i]], phase.choice.trial, start);
        let baseline = literal(TAPES[tape[i]], Trial::Never, baseline_start);
        assert_eq!(phase.live.ticks, truth.ticks);
        assert_eq!(phase.baseline.ticks, baseline.ticks);
        start = truth.credit();
        baseline_start = baseline.credit();
        balance += phase.choice.effort;
        assert!(balance <= cap);
        let mut peak = balance;
        for (t, b) in truth.ticks.iter().zip(&baseline.ticks) {
            let exposure = balance + t.bill.cost() - b.bill.cost();
            assert!(
                exposure <= cap,
                "phase {i}, tape {tape:?}, {exposure} > {cap}"
            );
            peak = peak.max(exposure);
        }
        balance += truth.cost() - baseline.cost();
        assert_eq!((phase.balance, phase.peak), (balance, peak));
    }
}

fn model() -> Book {
    Book::new(|t, trial, c| Window::play(t, trial, c, false))
}

#[test]
fn guarded_dispatch_matches_literal_through_all_prefixes_and_drain() {
    let book = model();
    let reference = Book::new(literal);
    let mut actions = [false; 2];
    for rights in [RIGHTS, [Some(Trial::Shared), Some(Trial::Side), None]] {
        for cap in [0, CAP - 1, CAP, WIDE_CAP] {
            for tape in oracle::tapes() {
                let got = run(&book, tape, rights, Policy::Guarded, cap, true).unwrap();
                independent_prefixes(tape, &got, cap);
                oracle::check_guard(&reference, rights, cap, &got);
                for (i, phase) in got.iter().enumerate() {
                    if phase.choice.trial != Trial::Never {
                        assert_eq!(rights[i], Some(phase.choice.trial));
                        actions[0] = true;
                    } else if phase.choice.why == "prefix cap" {
                        actions[1] = true;
                    }
                    if rights[i].is_none() {
                        assert_eq!(phase.choice.effort, 0);
                    }
                }
            }
        }
    }
    assert_eq!(actions, [true; 2]);
}

#[test]
fn guarded_dispatch_reference_is_causal_and_compares_fixed_cost() {
    let production = model();
    let reference = Book::new(literal);
    for rights in [RIGHTS, [Some(Trial::Side), Some(Trial::Shared), None]] {
        for cap in [0, CAP - 1, CAP] {
            let fixed = oracle::best_fixed(&reference, rights, cap);
            let causal = oracle::best_policy(&reference, rights, cap).unwrap();
            assert_eq!(oracle::best_fixed(&production, rights, cap), fixed);
            assert_eq!(oracle::best_policy(&production, rights, cap), Some(causal));
            let mut online = 0;
            for tape in oracle::tapes() {
                let bill = run(&production, tape, rights, Policy::Guarded, cap, false).unwrap();
                online += bill.last().unwrap().balance;
            }
            assert!(causal <= fixed.1 && causal <= online);
            if rights == RIGHTS && cap == CAP {
                assert_eq!(
                    (online, fixed, causal),
                    (526, (1 << (PHASES - 1), -288), -360)
                );
            }
        }
    }
}

#[test]
fn guarded_dispatch_restart_and_revocation_do_not_recredit() {
    let book = model();
    // Paying for A at the first tie changes no packet. It leaves A
    // favored again, while the control's half-share favors B next.
    let (live, baseline) = book.pair(0, 0, Trial::Side);
    assert_eq!(live.ticks[1].observed.sent, baseline.ticks[1].observed.sent);
    assert_eq!(live.cost() - baseline.cost() + REVIEW, CAP);
    assert_ne!(live.credit(), baseline.credit());
    let pair = outgoing(live, baseline);
    let next = |tape| {
        let a = literal(TAPES[tape], Trial::Never, live.credit());
        let b = literal(TAPES[tape], Trial::Never, baseline.credit());
        (a.cost() - b.cost(), outgoing(&a, &b), a)
    };
    // A correlated next menu restricted to quiet tapes would not owe the loss on B.
    assert_eq!(next(TAPES.len() - 1).0, 0);
    let (saved, ac, a) = next(0);
    let (lost, bc, mut b) = next(1);
    assert_eq!((saved, lost), (-(MISS as i64), MISS as i64));
    assert_eq!(ac, bc);
    // Remove only the ordinary ACK's late bit: opposite bills now look alike.
    assert!(!a.word().eq(b.word()));
    let [Receipt::Ack { late, .. }] = b.ticks[4].observed.receipts.as_mut_slice() else {
        panic!("expected the second ordinary delivery");
    };
    assert!(*late);
    *late = false;
    assert!(a.word().eq(b.word()));
    assert_eq!(book.peak(0, 0, Trial::Side, REVIEW, 2), WIDE_CAP);
    assert_eq!(book.peak(1, pair, Trial::Never, 0, 0), MISS as i64);
    let guarded = |tape, rights, cap, restart| {
        run(&book, tape, rights, Policy::Guarded, cap, restart).unwrap()
    };
    let chosen = guarded(CHANGED, RIGHTS, WIDE_CAP, true);
    assert_eq!(chosen, guarded(CHANGED, RIGHTS, WIDE_CAP, false));
    assert_eq!(chosen[0].choice.trial, Trial::Side);
    assert_eq!(chosen[0].peak, CAP);
    assert_ne!(
        chosen[0].live.ticks[1].observed.sent,
        chosen[0].baseline.ticks[1].observed.sent
    );
    let revoked = guarded(CHANGED, [RIGHTS[0], None, None], WIDE_CAP, true);
    assert_eq!(revoked[1].choice.why, "no acquisition right");
    assert_ne!(revoked[0].balance, 0);
    independent_prefixes(CHANGED, &revoked, WIDE_CAP);
    let unshielded = run(&book, CHANGED, RIGHTS, Policy::Unshielded, 0, false).unwrap();
    assert!(unshielded[0].peak > 0);
    let final_only = [None, None, RIGHTS[2]];
    let equality = guarded(CHANGED, final_only, CAP, true);
    assert_eq!(equality[2].choice.trial, Trial::Side);
    assert_eq!(equality[2].peak, CAP);
    let tight = guarded(CHANGED, RIGHTS, CAP, true);
    assert_eq!(tight[2].choice.why, "prefix cap");
    assert!(tight[1].balance > 0);
    let quiet = guarded([TAPES.len() - 1; PHASES], RIGHTS, CAP, true);
    assert!(
        quiet
            .iter()
            .all(|phase| phase.balance == 0 && phase.choice.trial == Trial::Never)
    );
}

#[test]
fn guarded_dispatch_refuses_an_unsupported_ingress_or_receipt() {
    let book = model();
    assert_eq!(admit(2), Err(UNSUPPORTED));
    let choice = choose(&book, OPEN, 3, PHASES - 1, RIGHTS[0], Policy::Guarded, CAP);
    let mut tampered = Window::play(EARLY_B, choice.trial, Credit::EVEN, true);
    tampered.ticks[0].observed.receipts.push(Receipt::Ack {
        id: 999,
        delivered: 0,
        late: false,
    });
    assert!(matches!(
        settle(&book, OPEN, 3, choice, tampered.word()),
        Err(UNSUPPORTED)
    ));

    let choice = Choice {
        trial: Trial::Side,
        effort: REVIEW,
        why: "buy",
    };
    let mut reordered = literal(LATE, choice.trial, Credit::EVEN);
    assert!(settle(&book, OPEN, 3, choice, reordered.word()).is_ok());
    let (word, earlier) = reordered
        .ticks
        .iter_mut()
        .find_map(|t| {
            let word = &mut t.observed.receipts;
            let earlier = word.windows(2).position(|w| w[0] != w[1])?;
            Some((word, earlier))
        })
        .unwrap();
    word.swap(earlier, earlier + 1);
    assert!(matches!(
        settle(&book, OPEN, 3, choice, reordered.word()),
        Err(UNSUPPORTED)
    ));
}

#[test]
fn guarded_dispatch_public_word_determines_both_credits_and_excess() {
    let book = Book::new(literal);
    for pair in 0..4 {
        for trial in TRIALS {
            for i in 0..TAPES.len() {
                let (a, b) = book.pair(i, pair, trial);
                for j in 0..i {
                    let (c, d) = book.pair(j, pair, trial);
                    if a.word().eq(c.word()) {
                        assert_eq!((a.credit(), b.credit()), (c.credit(), d.credit()));
                        assert_eq!(a.cost() - b.cost(), c.cost() - d.cost());
                    }
                }
            }
        }
    }
    let held = |tape| literal(tape, Trial::Never, Credit::EVEN);
    assert!(held(LATE).word().eq(held(MISSING).word()));
}
