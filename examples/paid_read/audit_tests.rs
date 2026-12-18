use super::{replay::*, *};

const SAVING_NUMERATOR: usize = 10;
const SAVING_DENOMINATOR: usize = 7;

// Literal schedule, independent of Credit and the fixture's receipt builder.
fn is_audit(id: usize) -> bool {
    matches!(id % 8, 2 | 5 | 7)
}

fn expected_truth(id: usize, changed: bool) -> bool {
    (id % 2 == 1) != (changed && (PHASE..2 * PHASE).contains(&id))
}

fn expected_issues(arm: Arm, fee: usize, changed: bool) -> Vec<Issue> {
    let mut last_mode = false;
    (0..FRAMES)
        .map(|id| {
            let primary = id % 2 == 1;
            let mismatch = (0..id)
                .rfind(|&j| {
                    is_audit(j) && j + if j.is_multiple_of(2) { MAX_DELAY } else { 1 } <= id
                })
                .is_some_and(|j| expected_truth(j, changed) != (j % 2 == 1));
            let (read_mode, use_primary) = match arm {
                Arm::Hold | Arm::Agreement | Arm::Fixed(false) => (false, true),
                Arm::Fixed(true) | Arm::Direct => (true, false),
                Arm::Audited => (
                    mismatch && SAVING_DENOMINATOR * fee < SAVING_NUMERATOR,
                    !mismatch,
                ),
            };
            let read = read_mode && id % 8 != 3;
            let decision = match (read, use_primary) {
                (true, _) if !id.is_multiple_of(4) => Some(expected_truth(id, changed)),
                (false, true) => Some(primary),
                _ => None,
            };
            let switch = read_mode != last_mode;
            last_mode = read_mode;
            let audit = is_audit(id);
            Issue {
                primary,
                decision,
                audit,
                read,
                switch,
                label: audit.then(|| expected_truth(id, changed)),
            }
        })
        .collect()
}

fn check_reference(host: &Host, changed: bool) {
    let expected = expected_issues(host.arm, host.fee, changed);
    assert_eq!(host.issues, expected);
    for (phase, issues) in expected.chunks_exact(PHASE).enumerate() {
        let id = phase * PHASE;
        let actual = score(&host.issues[id..id + PHASE], id, host.fee, changed);
        let judged = issues
            .iter()
            .enumerate()
            .map(|(offset, issue)| (issue, expected_truth(id + offset, changed)));
        let decision_charge: usize = judged
            .clone()
            .map(|(issue, truth)| match issue.decision {
                Some(answer) => 8 * usize::from(answer != truth),
                None => 2,
            })
            .sum();
        let audits = issues.iter().filter(|i| i.audit).count();
        let reads = issues.iter().filter(|i| i.read).count();
        let switches = issues.iter().filter(|i| i.switch).count();
        assert_eq!(actual.audit, audits);
        assert_eq!(actual.read, reads);
        assert_eq!(actual.switch, switches);
        assert_eq!(
            actual.delay,
            judged
                .clone()
                .position(|(i, truth)| i.decision == Some(truth))
        );
        assert_eq!(
            actual.false_service,
            judged
                .clone()
                .filter(|(i, truth)| !truth && i.decision == Some(true))
                .count()
        );
        assert_eq!(
            actual.missed_service,
            judged
                .filter(|(i, truth)| *truth && i.decision != Some(true))
                .count()
        );
        assert_eq!(
            actual.loss,
            decision_charge + audits + reads * host.fee + switches
        );
    }
}

#[test]
fn audit_controller_scores_common_mode_failure_under_equal_rights() {
    assert!(worthwhile(1));
    assert!(!worthwhile(2));
    for change in [false, true] {
        for fee in [1, 2] {
            let fixed = trained(fee);
            assert_eq!(fixed, Arm::Fixed(false));
            let [hold, fixed, agreement, tuned, direct] =
                [Arm::Hold, fixed, Arm::Agreement, Arm::Audited, Arm::Direct]
                    .map(|arm| run(arm, fee, FRAMES, change));
            for host in [&hold, &fixed, &agreement, &tuned, &direct] {
                check_reference(host, change);
                assert_eq!(host.remaining, 0);
            }
            assert_eq!(hold.issues, agreement.issues);
            let bill = |host: &Host| score(&host.issues, 0, fee, change);
            if change {
                assert_eq!(bill(&agreement).wrong, PHASE);
                assert!(bill(&tuned).wrong < bill(&agreement).wrong);
                assert!(bill(&tuned).loss < bill(&hold).loss);
                assert_eq!(bill(&tuned).read == 0, fee == 2);
            } else {
                assert_eq!(bill(&tuned), bill(&hold));
                assert!(bill(&hold).loss < bill(&direct).loss);
            }
        }
    }
}

#[test]
fn audit_controller_restarts_with_pending_labels_and_audit_credit() {
    const CHECKPOINT: usize = 19;
    let ordinary = run(Arm::Audited, 1, FRAMES, true);
    let mut saved = Host::new(Arm::Audited, 1);
    advance(&mut saved, CHECKPOINT, true);
    assert!(saved.issues[CHECKPOINT - 1].audit && saved.issues[CHECKPOINT - 1].label.is_none());
    let bits = saved.credit.bits();
    assert_ne!(bits, 0);
    let mut resumed = saved.clone();
    resumed.credit = Credit::from_bits(bits);
    let mut duplicate = witness(15, true);
    duplicate.value = !duplicate.value;
    resumed.settle(duplicate, CHECKPOINT);
    assert_eq!(resumed, saved);
    advance(&mut resumed, FRAMES, true);
    assert!(resumed.issues[FRAMES - 1].label.is_none());
    drain(&mut resumed, true);
    check_reference(&resumed, true);
    assert_eq!(resumed, ordinary);

    saved.credit = Credit::from_bits(0);
    advance(&mut saved, FRAMES, true);
    assert!(ordinary.issues[23].audit && !saved.issues[23].audit);
}

#[test]
fn audit_controller_accepts_late_truth_once_without_rewriting_actions() {
    let mut host = Host::new(Arm::Audited, 1);
    advance(&mut host, 23, true); // Newer audit 21 has arrived; older 18 has not.
    let before = host.clone();
    let mut label = witness(18, true);
    host.settle(label, 22);
    label.domain = Domain::Bench;
    host.settle(label, 23);
    assert_eq!(host, before);
    label.domain = Domain::Witness;
    host.settle(label, 23);
    assert_eq!(host.latest, Some((21, true)));
    assert_eq!(host.issues[18].label, Some(true));
    for (new, old) in host.issues.iter().zip(&before.issues) {
        assert_eq!(
            (new.decision, new.read, new.switch),
            (old.decision, old.read, old.switch)
        );
    }
    let once = host.clone();
    label.value = !label.value;
    host.settle(label, 24);
    assert_eq!(host, once);
    advance(&mut host, FRAMES, true);
    drain(&mut host, true);
    check_reference(&host, true);
}
