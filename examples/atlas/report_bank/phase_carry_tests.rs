use super::*;

const X_AB: u16 = (1 << A) | (1 << B);
const Y_A: usize = Y * SOURCES + A;
const CERT_X: usize = 1 << X;
const CERT_YZ: usize = (1 << Y) | (1 << Z);

fn certificate(form: usize, opening: usize) -> u32 {
    (form & opening).count_ones() % 2
}

fn keep(id: usize, source: usize) -> bool {
    id / SOURCES == X || id % SOURCES == source
}

fn certified_flags(r: &Run, current_x: u8) -> u16 {
    flags(r, 3, false, |id, x_a| {
        id / SOURCES == X || keep(id, if x_a.unwrap() == current_x { B } else { A })
    })
}

fn payloads_possible(runs: &[Run], r: &Run, mask: u16, form: usize) -> u8 {
    let value = certificate(form, r.opening);
    let legal = runs
        .iter()
        .filter(|u| certificate(form, u.opening) == value);
    candidates(legal, r.trace, mask)
}

fn safe_fives<'a>(runs: &'a [Run], r: &'a Run, form: usize) -> impl Iterator<Item = u16> + 'a {
    (0..1 << STAMPS).filter(move |&m: &u16| {
        m & !r.paid == 0
            && m.count_ones() >= 5
            && payloads_possible(runs, r, m, form).count_ones() >= 2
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

fn assert_carry<'a>(
    runs: impl Iterator<Item = &'a Run>,
    wait: usize,
    form: usize,
    policy: impl Fn(&Run) -> u16,
) {
    let cases: Vec<_> = runs
        .map(|r| {
            let mask = policy(r);
            assert_eq!(mask.count_ones(), 4 + u32::from(r.paid & X_C != 0));
            (r, mask, certificate(form, r.opening))
        })
        .collect();
    assert_two_openings(wait, cases.iter().copied());
}

#[test]
fn phase_purchase_publication_carried_sign_and_persistent_identity() {
    let all = runs(Orders::Capped, PAYLOADS);
    assert_carry(all.iter(), 3, CERT_X, |r| {
        certified_flags(r, (r.opening & 1) as u8)
    });

    for culprit in A..=C {
        let legal = all.iter().filter(|r| agrees_outside(r, culprit));
        assert_carry(legal, 0, 0, |r| {
            flags(r, 0, false, |id, _| keep(id, culprit))
        });
    }

    // Carry A's diagnosis into a fresh epoch in which B can now be wrong.
    let reset = run(Orders::Capped, 0, B, [1, 0, 0]);
    let mask = flags(&reset, 0, false, |id, _| keep(id, A));
    assert_eq!(candidates(&all, reset.trace, mask), 1);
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
        assert!(safe_fives(&all, r, CERT_X).eq([needed]));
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
    let b_masks: Vec<_> = safe_fives(&all, &b, 0).collect();
    let shared = X_AB | ALL_Y;
    assert!(
        safe_fives(&all, &a, 0)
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
    assert_eq!(candidates(&all, malformed.trace, committed), 1 << b.opening);

    // The same old value looks correct on A's run. Without a valid epoch
    // link, it cannot exclude B's world, on which following it discloses.
    let stale_mask = certified_flags(&b, 0);
    assert_eq!(stale_mask, certified_flags(&a, 0));
    assert_eq!(candidates(&all, b.trace, stale_mask), 1 << b.opening);
}

#[test]
fn phase_purchase_publication_complementary_certificates_have_equal_final_partitions() {
    let forms = [CERT_X, CERT_YZ];
    let keys: [_; 1 << MAX_SIGNS] = std::array::from_fn(|opening| {
        let honest = std::array::from_fn(|axis| (opening >> axis & 1) as u8);
        let r = run(Orders::Capped, opening, A, honest);
        forms.map(|form| (certificate(form, opening), r.trace.product))
    });
    for (i, [x, yz]) in keys.into_iter().enumerate() {
        for &[other_x, other_yz] in &keys[..i] {
            assert_eq!(x == other_x, yz == other_yz);
        }
    }
}

#[test]
fn phase_purchase_publication_complementary_product_misses_both_culprit_flags() {
    let all = runs(Orders::Capped, PAYLOADS);
    let [a, b] = [(0, A, [1, 0, 0]), (1, B, [0, 0, 0])].map(|(opening, source, tape)| {
        let mut bus = Bus::new(opening, source, tape, LAG);
        let product = bus.buy(MAX_SIGNS, PAIRS);
        assert_eq!(bus.reply(X, C, DRAIN - 1), None);
        assert_eq!(bus.reply(X, C, DRAIN), Some(opening as u8));
        assert_eq!(bus.products(MAX_SIGNS, DRAIN - 1), 0b11);
        assert_eq!(bus.products(MAX_SIGNS, DRAIN), 1 << product);
        run(Orders::Capped, opening, source, tape)
    });
    assert_eq!(
        certificate(CERT_YZ, a.opening),
        certificate(CERT_YZ, b.opening)
    );
    assert!(equal_inputs(&a, &b, DRAIN));
    assert!(!equal_inputs(&a, &b, DRAIN + 1));
    for id in [Y_A, Y_B] {
        assert!(usize::from(a.trace.slots[id]) + LAG < DRAIN);
        assert!(equal_inputs(&a, &b, usize::from(a.trace.slots[id]) + LAG));
    }

    // Enumeration ignores flag evidence and includes off-alphabet tapes in
    // the observer's alternatives, although the two actual tapes are binary.
    for (culprit, r) in [(A, &a), (B, &b)] {
        let only = flags(r, 0, false, |id, _| keep(id, culprit));
        assert!(safe_fives(&all, r, CERT_YZ).eq([only]));
        assert_eq!(only & (1 << Y_A) != 0, culprit == A);
        assert_eq!(only & (1 << Y_B) != 0, culprit == B);
    }
}
