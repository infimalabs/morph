use super::*;

const X_AB: u16 = (1 << A) | (1 << B);
const Y_A: usize = Y * SOURCES + A;

fn keep(id: usize, source: usize) -> bool {
    id / SOURCES == X || id % SOURCES == source
}

fn certified_flags(r: &Run, current_x: u8) -> u16 {
    flags(r, 3, false, |id, x_a| {
        id / SOURCES == X || keep(id, if x_a.unwrap() == current_x { B } else { A })
    })
}

fn supports(
    runs: &[Run],
    wait: usize,
    masks: &[u16],
    certified_x: bool,
    legal: impl Fn(&Run) -> bool,
) {
    for by in 0..=DRAIN {
        let mut seen = BTreeMap::<_, u8>::new();
        for (r, &mask) in runs.iter().zip(masks).filter(|(r, _)| legal(r)) {
            let x = certified_x.then_some(r.opening & 1);
            *seen.entry((x, observation(r, mask, wait, by))).or_default() |= 1 << r.opening;
            assert_eq!(mask.count_ones(), 4 + u32::from(r.paid & X_C != 0));
        }
        let least = seen.values().map(|s| s.count_ones()).min().unwrap();
        assert!(least >= 2, "prefix {by}");
        if by == DRAIN {
            assert_eq!(least, 2);
        }
    }
}

fn payloads_possible(runs: &[Run], r: &Run, mask: u16, certified_x: bool) -> u8 {
    let observed = public(r.trace, mask);
    runs.iter()
        .filter(|u| !certified_x || (r.opening ^ u.opening) & 1 == 0)
        .filter(|u| public(u.trace, mask) == observed)
        .fold(0, |set, u| set | (1 << u.opening))
}

fn safe_fives<'a>(
    runs: &'a [Run],
    r: &'a Run,
    certified_x: bool,
) -> impl Iterator<Item = u16> + 'a {
    (0..1 << STAMPS).filter(move |&m: &u16| {
        m & !r.paid == 0
            && m.count_ones() >= 5
            && payloads_possible(runs, r, m, certified_x).count_ones() >= 2
    })
}

// The identity certification restricts the worlds, not the number of paid
// replies. Omitted payloads do not count as evidence against an opening.
fn agrees_outside(r: &Run, suspect: usize) -> bool {
    (0..STAMPS).all(|id| {
        let bit = 1 << id;
        r.paid & bit == 0
            || id % SOURCES == suspect
            || (r.trace.invalid & bit == 0
                && (r.trace.ones & bit != 0) == (r.opening >> (id / SOURCES) & 1 != 0))
    })
}

#[test]
fn phase_purchase_publication_carried_sign_and_persistent_identity() {
    let all = runs(Orders::Capped, PAYLOADS);
    let masks: Vec<_> = all
        .iter()
        .map(|r| certified_flags(r, (r.opening & 1) as u8))
        .collect();
    supports(&all, 3, &masks, true, |_| true);

    for culprit in A..=C {
        let masks: Vec<_> = all
            .iter()
            .map(|r| flags(r, 0, false, |id, _| keep(id, culprit)))
            .collect();
        supports(&all, 0, &masks, false, |r| agrees_outside(r, culprit));
    }

    // Carry A's diagnosis into a fresh epoch in which B can now be wrong.
    let reset = run(Orders::Capped, 0, B, [1, 0, 0]);
    let mask = flags(&reset, 0, false, |id, _| keep(id, A));
    assert_eq!(payloads_possible(&all, &reset, mask, false), 1);
}

#[test]
fn phase_purchase_publication_carried_sign_needs_three_slots() {
    let all = runs(Orders::Capped, PAYLOADS);
    let faults = [
        run(Orders::Capped, 0, A, [1, 0, 0]),
        run(Orders::Capped, 0, B, [1, 0, 0]),
    ];
    let y_a_deadline = usize::from(faults[0].trace.slots[Y_A]) + 2;
    assert!(equal_inputs(&faults[0], &faults[1], y_a_deadline));
    assert!(!equal_inputs(&faults[0], &faults[1], y_a_deadline + 1));
    for (culprit, r) in faults.iter().enumerate() {
        let needed = flags(r, 0, false, |id, _| keep(id, culprit));
        assert!(safe_fives(&all, r, true).eq([needed]));
        assert_eq!(needed & (1 << Y_A) != 0, culprit == A);
    }
}

#[test]
fn phase_purchase_publication_stale_sign_fails_even_with_private_inputs() {
    let all = runs(Orders::Capped, PAYLOADS);
    let a = run(Orders::Capped, 0, A, [1, 0, 0]);
    let b = run(Orders::Capped, 1, B, [0, 0, 0]);
    assert_eq!(a.paid, b.paid);
    let before_x_c = usize::from(a.trace.slots[C]) + LAG;
    assert!(equal_inputs(&a, &b, before_x_c));
    assert!(!equal_inputs(&a, &b, before_x_c + 1));

    // All flags bind before the late xC delivery, even at wait four.
    let b_masks: Vec<_> = safe_fives(&all, &b, false).collect();
    let shared = X_AB | ALL_Y;
    assert!(
        safe_fives(&all, &a, false)
            .filter(|m| b_masks.contains(m))
            .eq([shared])
    );

    let malformed = run(Orders::Capped, 1, B, [0, 2, 0]);
    let committed = X_AB | (1 << Y_A) | (1 << Y_B);
    for id in 0..STAMPS {
        if committed & (1 << id) != 0 {
            assert!(equal_inputs(
                &b,
                &malformed,
                usize::from(b.trace.slots[id]) + LAG
            ));
        }
    }
    assert_eq!(
        payloads_possible(&all, &malformed, committed, false),
        1 << b.opening
    );

    // The same old value looks correct on A's run. Without a valid epoch
    // link, it cannot exclude B's world, on which following it discloses.
    let stale_mask = certified_flags(&b, 0);
    assert_eq!(stale_mask, certified_flags(&a, 0));
    assert_eq!(
        payloads_possible(&all, &b, stale_mask, false),
        1 << b.opening
    );
}
