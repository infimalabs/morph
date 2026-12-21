use super::{evidence::*, host::*, proposal};
use Decision::{Recommend, Unbounded, Veto, Wait};

// Independent oracle: enumerate two complete answers before interpreting the
// transcript. A nonempty set can justify a veto before naming all answers.
fn every_completion(prefix: &[(usize, bool)]) -> Decision {
    let possible: Vec<_> = [[false, false], [false, true], [true, false], [true, true]]
        .into_iter()
        .filter(|answer| prefix.iter().all(|&(slot, clear)| answer[slot] == clear))
        .collect();
    let mut missing = 0;
    let mut conflicting = 0;
    let mut negative = 0;
    for slot in 0..2 {
        let has = |verdict| prefix.contains(&(slot, verdict));
        match (has(false), has(true)) {
            (true, true) => conflicting |= 1 << slot,
            (false, false) => missing |= 1 << slot,
            (true, false) => negative |= 1 << slot,
            _ => (),
        }
    }
    if possible == [[true, true]] {
        return Recommend;
    }
    if !possible.is_empty() && !possible.contains(&[true, true]) {
        return Veto(negative);
    }
    Wait {
        missing,
        conflicting,
    }
}

#[test]
fn every_prefix_agrees_with_all_compatible_final_transcripts() {
    let scope = proposal();
    let alphabet = [
        None,
        Some((0, true)),
        Some((1, true)),
        Some((0, false)),
        Some((1, false)),
    ];
    const TICKS: u32 = 5;
    for mut word in 0..alphabet.len().pow(TICKS) {
        let mut view = View::new(Some(&scope));
        let mut prefix = Vec::new();
        for _ in 0..TICKS {
            if let Some((slot, clear)) = alphabet[word % alphabet.len()] {
                prefix.push((slot, clear));
                view.receive(Delivery::check(&scope, slot, clear));
            }
            assert_eq!(view.decision(), every_completion(&prefix), "{prefix:?}");
            word /= alphabet.len();
        }
    }
}

#[test]
fn local_receivers_wait_for_independent_final_reports() {
    let scope = proposal();
    let mut left = View::new(Some(&scope));
    let mut right = left;
    let mut no_roster = View::new(None);
    let a = Delivery::check(&scope, 0, true);
    let b = Delivery::check(&scope, 1, true);
    assert!(!no_roster.receive(a));
    assert_eq!(no_roster.decision(), Unbounded);
    assert!(left.receive(a));
    assert!(left.receive(a));
    assert!(right.receive(b));
    assert_eq!(
        left.decision(),
        Wait {
            missing: 0b10,
            conflicting: 0
        }
    );
    assert_eq!(
        right.decision(),
        Wait {
            missing: 0b01,
            conflicting: 0
        }
    );
    assert!(!left.receive(Delivery::from_channel(a.report.check.owner, b.report)));
    let mut interim = b.report;
    interim.final_report = false;
    assert!(!left.receive(Delivery::from_channel(interim.check.owner, interim)));
    assert_eq!(
        left.decision(),
        Wait {
            missing: 0b10,
            conflicting: 0
        }
    );
    assert!(right.receive(a));
    assert_eq!(right.decision(), Recommend);
    assert_ne!(left.decision(), Recommend);
    let delayed_veto = Delivery::check(&scope, 1, false);
    assert!(left.receive(delayed_veto));
    assert_eq!(left.decision(), Veto(0b10));
    // Conflicting purportedly final messages violate the model. Do not use
    // arrival order to turn this into clearance or a supported veto.
    right.receive(delayed_veto);
    assert_eq!(
        right.decision(),
        Wait {
            missing: 0,
            conflicting: 0b10
        }
    );
}

fn ready(scope: &Scope) -> View<'_> {
    let mut view = View::new(Some(scope));
    for (slot, check) in scope.checks.iter().enumerate() {
        if check.is_some() {
            view.receive(Delivery::check(scope, slot, true));
        }
    }
    view
}

#[test]
fn resume_at_each_prefix_preserves_the_next_decision_and_exclusive_write() {
    let scope = proposal();
    let a = Delivery::check(&scope, 0, true);
    let b = Delivery::check(&scope, 1, true);
    let messages = [a, a, b];
    for cut in 0..=messages.len() {
        let mut host = Host::new(&scope);
        let old = host.fence();
        let mut live = View::new(Some(&scope));
        for &message in &messages[..cut] {
            live.receive(message);
        }
        let previous = host.checkpoint(View::new(Some(&scope)));
        let current = host.checkpoint(live);
        host.stop();
        assert_eq!(host.resume(previous), Err(Refusal::Image));
        let (mut resumed, holder) = host.resume(current).unwrap();
        assert_eq!(host.publish(old, resumed), Err(Refusal::Fence));
        for (n, &message) in messages.iter().enumerate().skip(cut) {
            let mut rebuilt = View::new(Some(&scope));
            for &prior in &messages[..n] {
                rebuilt.receive(prior);
            }
            assert_eq!(resumed.decision(), rebuilt.decision());
            if rebuilt.decision() != Recommend {
                assert_eq!(host.publish(holder, resumed), Err(Refusal::Evidence));
                assert_eq!(host.bytes, scope.input.base);
            }
            resumed.receive(message);
            live.receive(message);
            assert_eq!(resumed.decision(), live.decision());
        }
        let mut fresh = Host::new(&scope);
        let fresh_permit = fresh.fence();
        assert_eq!(
            host.publish(holder, resumed),
            fresh.publish(fresh_permit, ready(&scope))
        );
        assert_eq!(host.bytes, "c\ntail\n");
        assert_eq!(host.bytes, fresh.bytes);
        assert_eq!(host.publish(holder, resumed), Err(Refusal::Spent));
        host.stop();
        assert_eq!(host.resume(current), Err(Refusal::Spent));
        assert_eq!(host.writes, 1);
    }
}

#[test]
fn old_clearance_cannot_admit_a_withdrawal_or_changed_proposal() {
    let original = proposal();
    let approved = ready(&original);
    let input = original.input;
    let sibling = Input {
        ordered: [input.ordered[0], Edit("b\n", "d\n")],
        post: "d\ntail\n",
        ..input
    };
    assert_eq!(input.post.len(), sibling.post.len());
    for (new, expected) in [
        (sibling, Ok(())),
        (Input { needs: 3, ..input }, Err(Refusal::Admission)),
        (
            Input {
                review_epoch: input.review_epoch + 1,
                ..input
            },
            Ok(()),
        ),
        (
            Input {
                path: "fork.txt",
                ..input
            },
            Ok(()),
        ),
        (
            Input {
                ordered: [input.ordered[1], input.ordered[0]],
                ..input
            },
            Err(Refusal::Admission),
        ),
        (
            Input {
                rules: Rules {
                    latched: true,
                    debt: 1,
                    ..input.rules
                },
                ..input
            },
            Err(Refusal::Admission),
        ),
    ] {
        let current = Scope {
            input: new,
            ..original
        };
        let mut host = Host::new(&original);
        let old = host.fence();
        let saved = host.checkpoint(approved);
        host.revise(&current);
        let (mut restored, permit) = host.resume(saved).unwrap();
        assert_eq!(host.publish(old, approved), Err(Refusal::Fence));
        assert_eq!(host.publish(permit, approved), Err(Refusal::Scope));
        assert_eq!(
            restored.decision(),
            Wait {
                missing: 0b11,
                conflicting: 0
            }
        );
        assert!(!restored.receive(Delivery::check(&original, 0, true)));
        assert_eq!(host.publish(permit, restored), Err(Refusal::Evidence));
        for slot in 0..2 {
            assert!(restored.receive(Delivery::check(&current, slot, true)));
        }
        let mut direct = Host::new(&current);
        direct.satisfied = host.satisfied;
        let fresh = direct.fence();
        assert_eq!(direct.publish(fresh, ready(&current)), expected);
        assert_eq!(host.publish(permit, restored), expected);
        assert_eq!(host.bytes, direct.bytes);
        assert_eq!(
            host.bytes,
            if expected.is_ok() {
                new.post
            } else {
                input.base
            }
        );
    }
    let mut withdrawn = Host::new(&original);
    let permit = withdrawn.fence();
    withdrawn.satisfied = 0;
    assert_eq!(withdrawn.publish(permit, approved), Err(Refusal::Admission));
    assert_eq!(withdrawn.bytes, input.base);
}

#[test]
fn roster_revision_only_carries_independently_unchanged_obligations() {
    let old = proposal();
    for retained in [true, false] {
        let new = Scope {
            revision: old.revision + 1,
            checks: [
                if retained { old.checks[0] } else { None },
                Some(Check {
                    owner: 12,
                    dependency: 21,
                }),
                Some(Check {
                    owner: 7,
                    dependency: 30,
                }),
            ],
            ..old
        };
        let mut host = Host::new(&old);
        let approved = ready(&old);
        let saved = host.checkpoint(approved);
        host.revise(&new);
        let (mut selective, permit) = host.resume(saved).unwrap();
        assert_eq!(host.publish(permit, approved), Err(Refusal::Scope));
        assert!(!selective.receive(Delivery::check(&old, 1, true)));
        assert_eq!(
            selective.decision(),
            Wait {
                missing: 0b110,
                conflicting: 0
            }
        );
        let mut fresh = View::new(Some(&new));
        if retained {
            fresh.receive(Delivery::check(&new, 0, true));
        }
        for slot in [1, 2] {
            assert_eq!(selective.decision(), fresh.decision());
            for view in [&mut selective, &mut fresh] {
                view.receive(Delivery::check(&new, slot, true));
            }
        }
        assert_eq!(selective, fresh);
        assert_eq!(host.publish(permit, selective), Ok(()));
        assert_eq!(host.bytes, new.input.post);
        assert_eq!(host.writes, 1);
    }
}
