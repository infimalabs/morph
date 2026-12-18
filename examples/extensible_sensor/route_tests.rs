use super::*;

// Replay literal signed moves, without chart decoding or the path tracker.
fn referee(model: &Model<'_>, actual: i64, arm: Arm) -> Option<i64> {
    let start = model.start.start as i64;
    let upper = |v| start + v >= (super::super::HALF as i64);
    let admitted = |v| match arm {
        Arm::Prepaid | Arm::Shared | Arm::Separate => upper(v) == upper(actual),
        Arm::Direct => v == actual,
        _ => true,
    };
    [0, -STROKE, STROKE].into_iter().find(|&dx| {
        if arm == Arm::Shared && dx != 0 {
            return false;
        }
        for &first in model.velocities {
            if !admitted(first) {
                continue;
            }
            for second in [first, -first] {
                if second != first && model.reverse_after.is_none() {
                    continue;
                }
                let end = start + first + second + dx;
                if end < model.window.start as i64 || end >= model.window.end as i64 {
                    return false;
                }
            }
        }
        true
    })
}

#[test]
fn route_checks_all_permitted_continuations_before_moving() {
    let ends = equal_bands();
    let chart = ends.view();
    for allowed in [false, true] {
        let mut model = fixture(&[-STEP, STEP], allowed);
        for opening in OPENING - STROKE as u64..=OPENING + STROKE as u64 {
            model.start = opening..opening + 1;
            for &velocity in model.velocities {
                for reverses in [false, true].into_iter().take(1 + usize::from(allowed)) {
                    for arm in ARMS {
                        let motion = Motion { velocity, reverses };
                        let out = run(&chart, &model, motion, arm, 1);
                        let dx = referee(&model, velocity, arm);
                        assert_eq!(out.stroke, dx, "{opening} {velocity} {arm:?}");
                        let travel = if reverses { 0 } else { 2 * velocity };
                        assert_eq!(
                            out.settled as i64,
                            opening as i64 + travel + dx.unwrap_or(0)
                        );
                        let reads = u64::from(arm != Arm::Hold) + u64::from(arm == Arm::Direct);
                        let loss = if dx.is_none() { HOLD } else { 0 };
                        let moved = u64::from(dx.unwrap_or(0) != 0);
                        assert_eq!(
                            out.total(),
                            reads + loss + moved * (COMMAND_FEE + SWITCH_FEE)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn route_needs_both_a_reply_and_a_slot_before_service() {
    let ends = equal_bands();
    let chart = ends.view();
    let model = fixture(&[-STEP, STEP], false);
    for velocity in [-STEP, STEP] {
        let motion = Motion {
            velocity,
            reverses: false,
        };
        let replay = |arm, latency| run(&chart, &model, motion, arm, latency);
        let timely = replay(Arm::Prepaid, 1);
        assert_eq!(timely.stroke, Some(-2 * velocity));
        assert_eq!(timely.settled, OPENING);
        assert!(timely.total() < replay(Arm::Hold, 1).total());
        for arm in [Arm::Shared, Arm::Late, Arm::Lost, Arm::Stale] {
            let out = replay(arm, 1);
            assert_eq!(out.stroke, None);
            assert_eq!(out.settled, replay(Arm::Hold, 1).settled);
            assert_eq!(out.total(), HALF_FEE + HOLD);
        }
        assert_eq!(replay(Arm::Separate, 2).stroke, None);
    }
}

#[test]
fn route_open_end_and_quiet_control() {
    let ends = equal_bands();
    let chart = ends.view();
    let mut model = fixture(&[0], false);
    let still = Motion {
        velocity: 0,
        reverses: false,
    };
    let hold = run(&chart, &model, still, Arm::Hold, 1);
    assert_eq!(hold.stroke, Some(0));
    assert!(hold.total() < run(&chart, &model, still, Arm::Prepaid, 1).total());
    model.start = OPENING + 1..OPENING + 2;
    assert_eq!(run(&chart, &model, still, Arm::Hold, 1).stroke, None);
}
