use super::*;

fn rows(text: &str) -> Vec<Case> {
    input::parse(&format!("gain 1 4\n{text}")).unwrap()
}

#[test]
fn belt_same_approval_opposite_changed_routes_and_unchanged_price() {
    let cases = rows(
        "7 1 1 2 -3 0 0 31 1 right 8 -2 5 0 single restart\n\
                      7 2 2 2 -3 0 0 31 1 right 8 2 5 0 single keep\n\
                      7 3 2 2 -3 0 0 31 2 left 8 2 5 0 single keep",
    );
    let [light, heavy, same] = cases.as_slice() else {
        panic!("three cases")
    };
    let mut a = [0; wire::RAW_BYTES];
    let mut b = a;
    assert_eq!(
        Policy::Verdict.encode([7, 0], light.capture, &mut a),
        Policy::Verdict.encode([7, 0], heavy.capture, &mut b)
    );
    for case in [light, heavy] {
        assert_eq!(replay(case, Policy::Verdict).decision.action, Action::Hold);
        let expected = if case.mass <= case.lane.limit {
            Action::Release(4)
        } else {
            Action::Reject
        };
        for policy in [Policy::Bounds, Policy::Packed, Policy::Direct] {
            let out = replay(case, policy);
            assert_eq!(out.decision.action, expected);
            assert_eq!(out.charge.loss, 0);
            // Literal referee: the measured opening plus native drift and one stroke.
            let final_x = 8 + case.velocity + if expected == Action::Release(4) { 4 } else { 0 };
            assert_eq!(out.end, final_x as u64);
        }
    }
    let quiet = replay(same, Policy::Verdict);
    let bounds = replay(same, Policy::Bounds);
    let packed = replay(same, Policy::Packed);
    assert_eq!(packed.decision, quiet.decision);
    assert_eq!(packed.charge.total(), quiet.charge.total());
    assert!(quiet.charge.total() < replay(same, Policy::Hold).charge.total());
    assert!(quiet.charge.total() < replay(same, Policy::Direct).charge.total());
    assert_eq!(quiet.decision, bounds.decision);
    assert_eq!(quiet.decision.action, Action::Release(-4));
    assert_eq!((quiet.end, quiet.settled), (6, 3));
    assert_eq!((quiet.charge.payload, bounds.charge.payload), (4, 5));
    assert_eq!(quiet.charge.total() + 1, bounds.charge.total());
}

#[test]
fn belt_extrema_match_literal_masses_for_every_limit_but_lose_membership() {
    // Exact zero/span fix gain at 2 and offset at -3. Adjacent bands are not
    // isolated rounded mass guesses; test every integer against literal counts.
    for allowed in 1..(1 << (MASS_MAX + 1)) {
        for lo in -4..=6 {
            for hi in lo..=7 {
                let capture = Capture {
                    gain: [1, 4],
                    skus: allowed,
                    bands: [[-3, -3], [5, 5], [lo, hi]],
                };
                let members: Vec<_> = (0..=MASS_MAX)
                    .filter(|&m| {
                        allowed & (1 << m) != 0 && (lo..=hi).contains(&(2 * i16::from(m) - 3))
                    })
                    .collect();
                let mut buf = [0; wire::RAW_BYTES];
                let records = [Policy::Bounds, Policy::Packed, Policy::Direct]
                    .map(|p| wire::decode(&p.encode([7, 1], capture, &mut buf)[2..]).unwrap());
                for limit in 0..=MASS_MAX {
                    let pick = if members.is_empty() {
                        Load::Empty
                    } else if members.iter().all(|&m| m <= limit) {
                        Load::Safe
                    } else if members.iter().all(|&m| m > limit) {
                        Load::Over
                    } else {
                        Load::Unknown
                    };
                    assert!(records.iter().all(|record| record.query(limit) == pick));
                }
            }
        }
    }
    // Every SKU can fit at radius four. Different holes must share a code.
    let mut buf = [0; wire::RAW_BYTES];
    let mut answers = std::collections::BTreeMap::new();
    for mask in 0u8..=31 {
        let mass = mask.max(1).trailing_zeros();
        let bias = if mask == 0 { 16 } else { 0 };
        let cases = rows(&format!(
            "7 1 {mass} 1 0 4 {bias} {} 4 right 8 -2 5 0 single keep",
            mask.max(1)
        ));
        let case = &cases[0];
        assert_eq!(case.capture.masses(), Some(mask));
        let packed = Policy::Packed.encode([7, 0], case.capture, &mut buf);
        let record = wire::decode(&packed[2..]).unwrap();
        let profile = [0, 1, 2, 3, 4].map(|limit| record.query(limit) as u8);
        assert_eq!(*answers.entry(profile).or_insert(packed[3]), packed[3]);
        let at_top = replay(case, Policy::Verdict).decision.load;
        assert_eq!(at_top, if mask == 0 { Load::Empty } else { Load::Safe });
    }
    assert_eq!(answers.len(), 16);
    let mut capture = rows("7 1 2 2 -3 0 0 31 2 right 8 -2 5 0 single keep")[0].capture;
    capture.gain = [3, 4];
    assert_eq!(capture.masses(), Some(0));
}

#[test]
fn belt_rejects_malformed_payload_before_accepting_a_valid_record() {
    let mut receiver = Receiver::resume([7, 0], Mailbox::default());
    for bad in [
        &[7, 0, 3, 16][..],
        &[7, 0, 3],
        &[7, 0, 3, 1, 0],
        &[7, 0, 0, 4],
        &[7, 0, 1, 4, 3],
        &[7, 0, 1, 0, 5],
        &[7, 0, 2],
        &[7, 0, 4, 0],
    ] {
        assert_eq!(receiver.receive(2, 5, bad), Receipt::Malformed);
    }
    assert_eq!(receiver.receive(2, 5, &[7, 0, 3, 0]), Receipt::Accepted);
}

#[test]
fn belt_late_foreign_duplicate_restart_and_motion_refusal() {
    let cases = rows(
        "7 1 1 2 -3 0 0 31 1 right 8 -2 5 0 duplicate restart\n\
                      7 2 1 2 -3 0 0 31 1 right 8 -2 5 4 single restart\n\
                      7 3 1 2 -3 0 0 31 1 right 8 -2 5 0 tote keep\n\
                      7 4 1 2 -3 0 0 31 1 right 8 -2 5 0 epoch keep\n\
                      7 5 1 2 -3 0 0 31 1 right 9 -2 5 0 single keep",
    );
    let delayed = rows("7 2 1 2 -3 0 0 31 1 right 8 -2 5 5 single restart");
    let on_time = replay(&cases[1], Policy::Packed);
    assert_eq!(
        (
            on_time.decision.action,
            on_time.decision.at,
            on_time.settled
        ),
        (Action::Release(4), 5, 6)
    );
    assert_eq!(on_time.charge.total(), 14);
    assert_eq!(
        replay(&cases[1], Policy::Verdict).decision,
        Decision::hold(Load::Unknown, 5)
    );
    let late = replay(&delayed[0], Policy::Packed);
    assert_eq!(late.decision, Decision::hold(Load::Unknown, 5));
    assert_eq!((late.charge.tail, late.charge.total()), (1, 21));
    let once = replay(&cases[0], Policy::Bounds);
    assert_eq!(
        once.transport.delivered,
        [Some((2, Receipt::Accepted)), Some((4, Receipt::Duplicate))]
    );
    assert_eq!((once.decision.action, once.end), (Action::Release(4), 10));
    assert_eq!(
        (once.charge.payload, once.charge.stroke, once.charge.tail),
        (10, 2, 1)
    );
    for (i, event) in [Receipt::Late, Receipt::WrongTote, Receipt::WrongEpoch]
        .into_iter()
        .enumerate()
    {
        let out = replay(&cases[i + 1], Policy::Bounds);
        assert_eq!(out.transport.delivered[0].unwrap().1, event);
        assert_eq!(
            (out.decision, out.end),
            (Decision::hold(Load::Unknown, 5), 6)
        );
        assert_eq!(out.charge.tail, u64::from(event == Receipt::Late));
    }
    let unsafe_motion = replay(&cases[4], Policy::Bounds);
    assert_eq!(unsafe_motion.decision, Decision::hold(Load::Safe, 2));
    assert_eq!(unsafe_motion.end, 7);
}

#[test]
fn belt_rejects_conflicting_exposure_identity_or_invalid_gain_before_replay() {
    let line = "7 1 1 2 -3 0 0 31 1 right 8 -2 5 0 single restart";
    assert!(input::parse(&format!("gain 1 4\n{line}\n{line}")).is_err());
    assert!(input::parse(&format!("gain 3 4\n{line}")).is_err());
    let cases = rows(
        "7 1 2 2 -3 0 16 31 2 right 8 -2 5 0 single restart\n\
                      7 2 2 2 -3 1 0 31 2 right 8 -2 5 0 single keep",
    );
    assert_eq!(
        replay(&cases[0], Policy::Bounds).decision,
        Decision::hold(Load::Empty, 2)
    );
    assert_eq!(
        replay(&cases[1], Policy::Bounds).decision,
        Decision::hold(Load::Unknown, 2)
    );
}
