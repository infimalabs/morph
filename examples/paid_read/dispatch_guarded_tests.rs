use super::super::tests::reference_from;
use super::*;

fn literal(tape: Tape, trial: Trial, credit: Credit) -> Window {
    let start = usize::from(credit != Credit::EVEN);
    let (ticks, favored) = reference_from(tape, trial, start);
    Window {
        ticks,
        credit: if favored == 0 {
            Credit::EVEN
        } else {
            Credit::from_bits(0)
        },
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
        assert_eq!(phase.live.credit, truth.credit);
        assert_eq!(phase.baseline.credit, baseline.credit);
        start = truth.credit;
        baseline_start = baseline.credit;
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
    let mut actions = [false; 2];
    for rights in [RIGHTS, [Some(Trial::Shared), Some(Trial::Side), None]] {
        for cap in [0, CAP - 1, CAP, WIDE_CAP] {
            for h in histories() {
                let got = run(&book, h.tape, rights, Policy::Guarded, cap, true).unwrap();
                independent_prefixes(h.tape, &got, cap);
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
            for h in histories() {
                let bill = run(&production, h.tape, rights, Policy::Guarded, cap, false).unwrap();
                online += bill.last().unwrap().balance;
            }
            assert!(causal <= fixed.1 && causal <= online);
        }
    }
}

#[test]
fn guarded_dispatch_restart_and_revocation_do_not_recredit() {
    let book = model();
    // Paying for A at the first tie changes no packet. It leaves A
    // favored again, while the control's half-share favors B next.
    let agrees_now = History::new([0, 1, 0]);
    let (live, baseline) = agrees_now.windows(&book, 0, Trial::Side);
    assert_eq!(live.ticks[1].observed.sent, baseline.ticks[1].observed.sent);
    assert_eq!(live.cost() - baseline.cost() + REVIEW, CAP);
    assert_ne!(live.credit, baseline.credit);
    assert_eq!(
        quote(&book, &[agrees_now], 0, Trial::Side, REVIEW),
        WIDE_CAP
    );
    let chosen = run(&book, CHANGED, RIGHTS, Policy::Guarded, WIDE_CAP, true).unwrap();
    let uninterrupted = run(&book, CHANGED, RIGHTS, Policy::Guarded, WIDE_CAP, false).unwrap();
    for (a, b) in chosen.iter().zip(uninterrupted) {
        assert_eq!(a.choice, b.choice);
        assert_eq!(a.live.ticks, b.live.ticks);
        assert_eq!(a.balance, b.balance);
    }
    assert_eq!(chosen[0].choice.trial, Trial::Side);
    assert_eq!(chosen[0].peak, CAP);
    assert_ne!(
        chosen[0].live.ticks[1].observed.sent,
        chosen[0].baseline.ticks[1].observed.sent
    );
    let revoked = run(
        &book,
        CHANGED,
        [RIGHTS[0], None, None],
        Policy::Guarded,
        WIDE_CAP,
        true,
    )
    .unwrap();
    assert_eq!(revoked[1].choice.why, "no acquisition right");
    assert_ne!(revoked[0].balance, 0);
    independent_prefixes(CHANGED, &revoked, WIDE_CAP);
    let unshielded = run(&book, CHANGED, RIGHTS, Policy::Unshielded, 0, false).unwrap();
    assert!(unshielded[0].peak > 0);
    let final_only = [None, None, RIGHTS[2]];
    let equality = run(&book, CHANGED, final_only, Policy::Guarded, CAP, true).unwrap();
    assert_eq!(equality[2].choice.trial, Trial::Side);
    assert_eq!(equality[2].peak, CAP);
    let tight = run(&book, CHANGED, RIGHTS, Policy::Guarded, CAP, true).unwrap();
    assert_eq!(tight[2].choice.why, "prefix cap");
    assert!(tight[1].balance > 0);
    let quiet = run(
        &book,
        [TAPES.len() - 1; PHASES],
        RIGHTS,
        Policy::Guarded,
        CAP,
        true,
    )
    .unwrap();
    assert!(
        quiet
            .iter()
            .all(|phase| phase.balance == 0 && phase.choice.trial == Trial::Never)
    );
}

#[test]
fn guarded_dispatch_refuses_an_unsupported_ingress_or_receipt() {
    let book = model();
    assert_eq!(admit(&mut histories(), 0, 2), Err(UNSUPPORTED));
    let mut worlds = histories();
    admit(&mut worlds, 0, 3).unwrap();
    let choice = choose(&book, &worlds, 0, RIGHTS[0], Policy::Guarded, CAP);
    let mut tampered = Window::play(EARLY_B, choice.trial, Credit::EVEN, true);
    tampered.ticks[0].observed.receipts.push(Receipt::Ack {
        id: 999,
        delivered: 0,
        late: false,
    });
    assert_eq!(
        settle(&book, &mut worlds, 0, choice, &tampered),
        Err(UNSUPPORTED)
    );
}
