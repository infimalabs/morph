use super::*;
use crate::calibration::PILOT_DOMAIN;

const FRAMES: usize = 3 * PHASE;

fn replay(schedule: Schedule, drift: bool) -> Host {
    let mut host = Host::new(schedule);
    finish(&mut host, &quote().at_fee(FEE).unwrap(), FRAMES, drift);
    host
}

#[test]
fn delayed_alarm_pays_on_reflection_but_not_steady_exposures() {
    let p = train(&quote().at_fee(FEE).unwrap());
    assert_eq!(p, 8);
    for drift in [false, true] {
        let keep = replay(Schedule::Keep, drift);
        let fixed = replay(Schedule::Fixed(p), drift);
        let tuned = replay(Schedule::Respond(p), drift);
        let costs = [&keep, &fixed, &tuned].map(|run| bill(&run.issues).loss);
        if !drift {
            assert_eq!(costs, [0, 7, 7]);
            continue;
        }
        // From the actual physical turn, independently count the two
        // missed changes, two expiries, five rate changes and nine fees.
        assert_eq!(costs, [128, 119, 50]);
        let mut wrong = Vec::new();
        let mut held = Vec::new();
        for (id, issue) in tuned.issues.iter().enumerate() {
            let clockwise = (PHASE..2 * PHASE).contains(&id);
            if issue.turn == Action::Hold {
                held.push(id);
            } else if (issue.turn == Action::Clockwise) != clockwise {
                wrong.push(id);
            }
        }
        assert_eq!(wrong, [16, 17, 32, 33]);
        assert_eq!(held, [18, 34]);
        assert_eq!(bill(&tuned.issues).switches, 5);
    }
}

#[test]
fn an_early_duplicate_or_pilot_cannot_settle_an_action() {
    let mut host = Host::new(Schedule::Respond(8));
    let plan = quote();
    let price = plan.at_fee(FEE).unwrap();
    for now in 0..PHASE + 2 {
        deliver(&mut host, now, true);
        frame(&mut host, &price, true);
    }
    let before = host.clone();
    let now = PHASE + 2;
    let audit = witness(PHASE + 1, true);
    host.settle(now, witness(PHASE, true)); // Older action, later delivery.
    for (domain, exposure) in [(PILOT_DOMAIN, audit.stamp.exposure), (WITNESS, 1)] {
        let mut bad = audit;
        bad.stamp.domain = domain;
        bad.stamp.exposure = exposure;
        host.settle(now, bad);
    }
    assert_eq!(host, before);
    host.settle(now, audit);
    assert_eq!(host.issues[audit.id].turn, Action::Counterclockwise);
    assert_eq!(host.issues[audit.id].settled, Some(8));
    assert_eq!(host.issues[PHASE].settled, None);
    frame(&mut host, &price, true);
    assert_eq!(host.period, 1);
    assert_eq!(host.issues[now].turn, Action::Hold);
    assert!(host.issues[now].attempted);
    assert_eq!(host.guess, Action::Counterclockwise);
    let closed = host.clone();
    host.settle(now + 1, audit);
    assert_eq!(host, closed);
}

#[test]
fn restart_preserves_fractional_requests_and_the_separate_instrument_cap() {
    let schedule = Schedule::Respond(8);
    let uninterrupted = replay(schedule, true);
    let plan = quote();
    let price = plan.at_fee(FEE).unwrap();
    let mut host = Host::new(schedule);
    for now in 0..FRAMES {
        deliver(&mut host, now, true);
        frame(&mut host, &price, true);
        let mut resumed = host.clone();
        resumed.credit = Credit::from_bits(host.credit.bits());
        finish(&mut resumed, &price, FRAMES, true);
        assert_eq!(resumed, uninterrupted);
        if now == PHASE + 5 {
            // Two eighths from frames 16 and 17 survive the fast period.
            // Losing them moves the next request from 27 to 29.
            let mut reset = host.clone();
            reset.credit = Credit::from_bits(0);
            finish(&mut reset, &price, FRAMES, true);
            assert!(!reset.issues[27].attempted);
            assert!(reset.issues[29].attempted);
        }
    }
    assert_eq!(host.remaining, 0);
    let attempts: Vec<_> = host
        .issues
        .iter()
        .enumerate()
        .filter_map(|(i, issue)| issue.attempted.then_some(i))
        .collect();
    // Frames 20 and 36 are closed. Requests at 39 and 47 lack permission.
    assert_eq!(attempts, [7, 15, 18, 19, 21, 27, 34, 35, 37]);
    assert_eq!(host.credit.bits(), 0);
    let case = cases()[0];
    host.due = 1;
    host.issue(&price, case.scene, true, || panic!("spent cap"));
    assert!(!host.issues[FRAMES].attempted);
}
