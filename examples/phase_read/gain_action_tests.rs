use super::*;
use std::collections::BTreeMap;

fn mask(side: Side) -> u8 {
    match side {
        Side::Below => 1,
        Side::Tie => 2,
        Side::Above => 4,
    }
}

fn errors(radius: u8) -> impl Iterator<Item = [i16; 2]> {
    let e = i16::from(radius);
    (-e..=e).flat_map(move |dx| (-e..=e).map(move |dy| [dx, dy]))
}

#[test]
fn gain_action_bounds_match_count_corners_and_literal_forward_truth() {
    const GRID: u16 = 4;
    // Independent forward enumeration: true point and gains first, then
    // literal signed count errors. No inversion of the receiver's bounds.
    let mut planted = BTreeMap::new();
    let positive = |value: u16, noise: i16, error| {
        value
            .checked_add_signed(noise)
            .filter(|&u| u > u16::from(error))
    };
    for (gx, gy) in (1..=2u16).flat_map(|gx| (1..=2).map(move |gy| (gx, gy))) {
        for (x, y) in (1..=GRID).flat_map(|x| (1..=GRID).map(move |y| (x, y))) {
            let truth = mask(match y.cmp(&x) {
                std::cmp::Ordering::Less => Side::Below,
                std::cmp::Ordering::Equal => Side::Tie,
                std::cmp::Ordering::Greater => Side::Above,
            });
            for error in 0..=1 {
                for ([ex, ey], [ep, eq]) in
                    errors(error).flat_map(|s| errors(error).map(move |p| (s, p)))
                {
                    let [Some(a), Some(b), Some(p), Some(q)] = [
                        positive(gx * x, ex, error),
                        positive(gy * y, ey, error),
                        positive(gx, ep, error),
                        positive(gy, eq, error),
                    ] else {
                        continue;
                    };
                    *planted.entry((error, [a, b], [p, q])).or_insert(0u8) |= truth;
                }
            }
        }
    }
    assert!(planted.values().any(|&m| m.count_ones() > 1));
    for ((error, xy, pp), truth) in planted {
        let found = margin(Counts { xy, error }, Some(Counts { xy: pp, error })).unwrap();
        if let Some(verdict) = found.decide() {
            assert_eq!(truth, mask(verdict));
        }
        // Wide boxes may contain unreachable combinations. Check exact
        // extrema on the box separately; do not infer a converse on the grid.
        let mut low = i64::MAX;
        let mut high = i64::MIN;
        for [ex, ey] in errors(error) {
            for [ep, eq] in errors(error) {
                let [x, y] = xy.map(i64::from);
                let [p, q] = pp.map(i64::from);
                let cross = (y + i64::from(ey)) * (p + i64::from(ep))
                    - (x + i64::from(ex)) * (q + i64::from(eq));
                low = low.min(cross);
                high = high.max(cross);
            }
        }
        assert_eq!(found, Margin(low, high));
    }
}

#[test]
fn gain_action_exact_alias_zero_and_offset_violation() {
    assert_eq!(CHANGED.seen(true).xy, SAME_SCENE.seen(true).xy);
    assert_eq!(CHANGED.seen(true).xy, [6 * SCENE_SCALE, 4 * SCENE_SCALE]);
    for scale in [1, 2, SCENE_SCALE, 1024] {
        let counts = Counts {
            xy: [6 * scale, 4 * scale],
            error: 0,
        };
        assert_eq!(margin(counts, None).unwrap().decide(), None);
        assert_eq!(
            margin(counts, Some(CHANGED.pilot())).unwrap().decide(),
            Some(Side::Above)
        );
        assert_eq!(
            margin(counts, Some(SAME_SCENE.pilot())).unwrap().decide(),
            Some(Side::Below)
        );
    }
    // Equal pilot at (1,1): these distinct instruments emit identical
    // scene and pilot counts, yet the literal reference directions differ.
    let observe =
        |[x, y]: [u16; 2], [gx, gy]: [u16; 2], [ox, oy]: [u16; 2]| [gx * x + ox, gy * y + oy];
    let with_offset = [5, 4];
    assert_eq!(
        observe(with_offset, [1, 1], [1, 0]),
        observe(CHANGED.scene, [2, 1], [0, 0])
    );
    assert_eq!(observe([1, 1], [1, 1], [1, 0]), [2, 1]);
    assert_eq!(observe([1, 1], [2, 1], [0, 0]), [2, 1]);
    assert!(with_offset[0] > with_offset[1] && CHANGED.scene[0] < CHANGED.scene[1]);
    let uncalibrated = replay(
        Case {
            rights: Rights {
                known_zero: false,
                ..RIGHTS
            },
            ..SWITCH
        },
        Policy::Book,
    );
    assert_eq!((uncalibrated.verdict, uncalibrated.issued), (None, None));
    let zero = margin(
        Counts {
            xy: [6, 3],
            error: 0,
        },
        Some(CHANGED.pilot()),
    );
    assert_eq!(zero, Some(Margin(0, 0)));
    assert_eq!(issue(zero.and_then(Margin::decide), false), None);
    assert_eq!(
        margin(
            Counts {
                xy: [1, 2],
                error: 1
            },
            None
        ),
        None
    );
}

fn total(out: &Outcome) -> u8 {
    out.bill.spent + out.loss
}

#[test]
fn gain_action_books_without_hindsight_and_respects_the_issue_slot() {
    let opening = Case {
        epoch: BASE.epoch,
        world: OPENING,
        ..SWITCH
    };
    let retained = replay(opening, Policy::Retain);
    assert_eq!(
        (retained.issued, retained.settled, total(&retained)),
        (Some((ISSUE, 2)), (SETTLE, 0), 1)
    );
    let uniform_contract = |case| POLICIES.map(|policy| replay(case, policy));
    let changed = uniform_contract(SWITCH);
    let steady = uniform_contract(opening);
    assert_eq!(changed.each_ref().map(total), [7, 3, 8, 9, 7, 7]);
    assert_eq!(steady.each_ref().map(total), [1, 3, 8, 3, 7, 7]);
    let [_, booked, same_tick, fine, _, trusted] = changed;
    assert_eq!(booked.bill.reservations, steady[1].bill.reservations);
    assert_eq!(booked.receipt, Some(Receipt::Accepted(STROBE)));
    assert_eq!(
        (booked.verdict, booked.issued, booked.settled),
        (Some(Side::Above), Some((ISSUE, -2)), (SETTLE, 0))
    );
    assert_eq!(same_tick.receipt, Some(Receipt::Accepted(ISSUE)));
    assert!(same_tick.occupied);
    assert_eq!(
        (same_tick.margin, same_tick.verdict),
        (booked.margin, booked.verdict)
    );
    assert_eq!((same_tick.issued, same_tick.settled), (None, (SETTLE, 2)));
    assert_eq!((fine.verdict, fine.issued), (None, None));
    assert_eq!(
        (trusted.issued, trusted.settled, trusted.bill.read_bytes),
        (booked.issued, (SETTLE, 0), 5)
    );
    assert_eq!(
        booked.bill,
        Bill {
            reservations: 1,
            exposures: 1,
            scene_bytes: 9,
            read_bytes: 9,
            spent: 3
        }
    );
    // The same measured scene demands the opposite physical stroke.
    let other = replay(
        Case {
            world: SAME_SCENE,
            ..SWITCH
        },
        Policy::Book,
    );
    assert_eq!(
        (other.issued, other.settled),
        (Some((ISSUE, 2)), (SETTLE, 0))
    );
}

#[test]
fn gain_action_refuses_ineligible_pilots_but_counts_their_delivery() {
    for (delivery, expected, bytes) in [
        (Delivery::Late, Receipt::Late(SETTLE), 9),
        (Delivery::Stale, Receipt::Rejected(STROBE), 9),
        (Delivery::WrongJob, Receipt::Rejected(STROBE), 9),
        (Delivery::Lost, Receipt::Lost, 0),
    ] {
        let out = replay(Case { delivery, ..SWITCH }, Policy::Book);
        assert_eq!(
            (out.receipt, out.bill.read_bytes, out.bill.exposures),
            (Some(expected), bytes, 1)
        );
        assert_eq!(
            (
                out.verdict,
                out.issued,
                out.settled,
                out.bill.spent,
                out.loss
            ),
            (None, None, (SETTLE, 2), 2, 7)
        );
    }
    for (policy, rights) in [
        (
            Policy::Book,
            Rights {
                reserve: false,
                ..RIGHTS
            },
        ),
        (
            Policy::ReadNow,
            Rights {
                pilot: false,
                ..RIGHTS
            },
        ),
        (
            Policy::Fine,
            Rights {
                fine: false,
                ..RIGHTS
            },
        ),
        (
            Policy::Direct,
            Rights {
                direct: false,
                ..RIGHTS
            },
        ),
    ] {
        let out = replay(Case { rights, ..SWITCH }, policy);
        assert_eq!(
            (
                out.bill.reservations,
                out.bill.exposures,
                out.bill.read_bytes,
                out.issued
            ),
            (0, 0, 0, None)
        );
    }
}
