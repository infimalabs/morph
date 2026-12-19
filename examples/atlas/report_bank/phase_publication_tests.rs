use super::*;

#[path = "phase_carry_tests.rs"]
mod carry;

const DRAIN: usize = LAST + LAG;
const Y_B: usize = Y * SOURCES + B;
const Y_C: usize = Y * SOURCES + C;
const Z_A: usize = Z * SOURCES + A;

fn stamped_by(trace: Trace, offset: usize, by: usize) -> u16 {
    trace.slots.iter().enumerate().fold(0, |mask, (id, &slot)| {
        mask | (u16::from(slot != 0 && usize::from(slot) + offset <= by) << id)
    })
}

fn flags(r: &Run, k: usize, private: bool, rule: impl Fn(usize, Option<u8>) -> bool) -> u16 {
    let mut published = 0;
    for issue in 1..=LAST {
        let id = r
            .trace
            .slots
            .iter()
            .position(|&s| usize::from(s) == issue)
            .unwrap();
        let delivered = stamped_by(r.trace, LAG, issue + k - 1);
        let can_see_a = delivered & (1 << A) != 0 && (private || published & (1 << A) != 0);
        let x_a = can_see_a.then(|| {
            if r.trace.invalid & (1 << A) != 0 {
                2
            } else {
                u8::from(r.trace.ones & (1 << A) != 0)
            }
        });
        if rule(id, x_a) {
            published |= 1 << id;
        }
    }
    published
}

fn adapt(id: usize, x_a: Option<u8>) -> bool {
    match id {
        A | B => true,
        Y_B => x_a.unwrap() < 2,
        C | Z_A => x_a.unwrap() == 2,
        id if id == Z * SOURCES + B => x_a.unwrap() < 2,
        _ => false,
    }
}

fn observation(r: &Run, mask: u16, k: usize, by: usize) -> (Trace, u16) {
    let mut trace = public(r.trace, stamped_by(r.trace, LAG, by) & mask);
    trace
        .slots
        .iter_mut()
        .filter(|slot| usize::from(**slot) > by)
        .for_each(|slot| *slot = 0);
    if by < DRAIN {
        trace.product = 2;
    }
    (trace, mask & stamped_by(r.trace, k, by))
}

fn compatible(runs: &[Run], masks: &[u16], at: usize, by: usize, k: usize) -> u8 {
    let seen = observation(&runs[at], masks[at], k, by);
    runs.iter()
        .zip(masks)
        .filter(|&(r, &m)| observation(r, m, k, by) == seen)
        .fold(0, |set, (r, _)| set | (1 << r.opening))
}

fn assert_two_openings<'a>(k: usize, cases: impl Iterator<Item = (&'a Run, u16, u32)> + Clone) {
    for by in 0..=DRAIN {
        let mut groups = BTreeMap::<_, u8>::new();
        for (r, mask, certificate) in cases.clone() {
            *groups
                .entry((certificate, observation(r, mask, k, by)))
                .or_default() |= 1 << r.opening;
        }
        let floor = groups.values().map(|s| s.count_ones()).min().unwrap();
        assert!(floor >= 2, "slot {by}");
        if by == DRAIN {
            assert_eq!(floor, 2);
        }
    }
}

#[test]
fn phase_purchase_publication_two_slots_uses_only_the_first_public_reply() {
    const WAIT: usize = 2;
    let runs = runs(Orders::Capped, PAYLOADS);
    let masks: Vec<_> = runs.iter().map(|r| flags(r, WAIT, false, adapt)).collect();
    assert_two_openings(WAIT, runs.iter().zip(&masks).map(|(r, &mask)| (r, mask, 0)));
    for (r, &mask) in runs.iter().zip(&masks) {
        assert_eq!(mask.count_ones(), 4);
        if r.trace.invalid & (1 << A) != 0 {
            assert_eq!(mask, (1 << A) | (1 << B) | X_C | (1 << Z_A));
            assert_eq!(usize::from(r.trace.slots[C]), LAST);
        } else {
            assert_eq!(
                mask,
                (1 << A) | (1 << B) | (1 << Y_B) | (1 << (Z * SOURCES + B))
            );
        }
    }
    let clean = runs.iter().position(|r| r.honest).unwrap();
    let r = &runs[clean];
    assert_eq!(observation(r, masks[clean], WAIT, 5).1 & (1 << Y_B), 0);
    assert_ne!(observation(r, masks[clean], WAIT, 6).1 & (1 << Y_B), 0);
    assert_eq!(stamped_by(r.trace, LAG, 6) & (1 << Y_B), 0);
}

// Same complete inputs before the flag, including commands that moved
// (their payload may not have arrived). At these deadlines the product has
// not arrived. Any deterministic rule or fixed coin tape must agree.
fn equal_inputs(a: &Run, b: &Run, by: usize) -> bool {
    observation(a, a.paid, LAG, by - 1).0 == observation(b, b.paid, LAG, by - 1).0
}

fn tied_flags(clean: &Run, fault: &Run) -> u16 {
    fault
        .trace
        .slots
        .iter()
        .enumerate()
        .fold(0, |mask, (id, &slot)| {
            let tied = slot != 0
                && clean.trace.slots[id] == slot
                && equal_inputs(clean, fault, usize::from(slot) + 1);
            mask | (u16::from(tied) << id)
        })
}

fn refutes_at_one(runs: &[Run], clean: &Run, chosen: u16, fault: &Run) -> bool {
    let tied = tied_flags(clean, fault);
    (0..1 << STAMPS)
        .filter(|&mask: &u16| {
            mask & !fault.paid == 0 && mask & tied == chosen & tied && mask.count_ones() >= 4
        })
        .all(|mask| candidates(runs, fault.trace, mask).count_ones() == 1)
}

#[test]
fn phase_purchase_publication_one_slot_fails_even_with_private_inputs() {
    let runs = runs(Orders::Capped, PAYLOADS);
    for opening in 0..1 << MAX_SIGNS {
        let true_word = std::array::from_fn(|i| (opening >> i & 1) as u8);
        let clean = run(Orders::Capped, opening, A, true_word);
        let mut faults = Vec::new();
        for source in A..=C {
            for sign in X..=Z {
                for replacement in [true_word[sign] ^ 1, 2] {
                    let mut tape = true_word;
                    tape[sign] = replacement;
                    faults.push(run(Orders::Capped, opening, source, tape));
                }
            }
        }
        let mut checked = 0;
        for mask in 0..1 << STAMPS {
            if mask & !clean.paid != 0 || candidates(&runs, clean.trace, mask).count_ones() < 2 {
                continue;
            }
            assert!(mask.count_ones() <= 4);
            if mask.count_ones() == 4 {
                checked += 1;
                assert!(
                    faults
                        .iter()
                        .any(|fault| refutes_at_one(&runs, &clean, mask, fault)),
                    "opening={opening}, mask={mask:09b}"
                );
            }
        }
        assert_ne!(checked, 0);
    }

    // When yC promises its payload on a clean run, invalidating xB does
    // not change its inputs before slot six. At slot seven it would.
    let clean = run(Orders::Capped, 0, B, [0; MAX_SIGNS]);
    let invalid_b = run(Orders::Capped, 0, B, [2, 0, 0]);
    assert_eq!(clean.trace.slots[Y_C], 5);
    assert_ne!(tied_flags(&clean, &invalid_b) & (1 << Y_C), 0);
    assert!(!equal_inputs(&clean, &invalid_b, 7));
    let keep_c = (1 << A) | (1 << B) | (1 << Y_C) | (1 << (Z * SOURCES + C));
    assert!(refutes_at_one(&runs, &clean, keep_c, &invalid_b));
}

#[test]
fn phase_purchase_publication_private_bit_leaks_even_when_the_flag_is_off() {
    const WAIT: usize = 2;
    let runs = runs(Orders::Capped, PAYLOADS);
    let masks: Vec<_> = runs
        .iter()
        .map(|r| {
            flags(r, WAIT, true, |id, x_a| {
                id / SOURCES == Y || (id == Z_A && x_a == Some(0))
            })
        })
        .collect();
    let i = runs
        .iter()
        .position(|r| r.honest && r.opening == 1)
        .unwrap();
    assert_eq!(masks[i], ALL_Y);
    assert_eq!(candidates(&runs, runs[i].trace, ALL_Y).count_ones(), 2);
    assert_eq!(
        compatible(&runs, &masks, i, DRAIN, WAIT),
        1 << runs[i].opening
    );
}
