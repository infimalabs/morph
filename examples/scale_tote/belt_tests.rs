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
    let nominal = |case: &Case| Policy::Verdict.encode([7, 0], case.capture);
    assert_eq!(nominal(light), nominal(heavy));
    for case in [light, heavy] {
        assert_eq!(replay(case, Policy::Verdict).decision.action, Action::Hold);
        let expected = if case.mass <= case.lane.limit {
            Action::Release(4)
        } else {
            Action::Reject
        };
        for policy in [Policy::Bounds, Policy::Direct] {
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
                let bounds = Policy::Bounds.encode([7, 1], capture);
                let raw = Policy::Direct.encode([7, 1], capture);
                let a = wire::decode(&bounds[2..]).unwrap();
                let b = wire::decode(&raw[2..]).unwrap();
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
                    assert_eq!(a.query(NOMINAL, limit), pick);
                    assert_eq!(b.query(NOMINAL, limit), pick);
                }
            }
        }
    }
    let mut capture = Capture {
        gain: [1, 4],
        skus: 0b1110,
        bands: [[-3, -3], [5, 5], [-1, 3]],
    };
    let span = capture.extrema();
    assert_eq!(span, Some([1, 3]));
    assert_ne!(capture.masses().unwrap() & (1 << 2), 0);
    capture.skus = 0b1010;
    assert_eq!(capture.extrema(), span);
    assert_eq!(capture.masses().unwrap() & (1 << 2), 0);
    capture.gain = [3, 4];
    assert_eq!(capture.masses(), Some(0));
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
