//! Snapshot the existing paired ledger before drain, without closing it early.
use super::*;
use crate::{Rule, prices, sparse_arms};

#[test]
fn timer_carry_at_measurement_boundary() {
    let tariff = prices(1);
    let even = Even::at(1);
    for (name, arrivals) in [
        ("cold", &[0, 3, 6][..]),
        ("armed", &[12][..]),
        ("backlog", &[0, 3, 7, 15, 15, 15][..]),
    ] {
        let mut tape = [Tick::default(); 16];
        for &t in arrivals {
            tape[t].offers += 1;
        }
        for mut arm in sparse_arms(even, "--account=slack-timer")
            .into_iter()
            .filter(|a| matches!(a.name.as_str(), "hold-4" | "doze-slack-law-reach-2-golden2"))
        {
            let begun = arm.rule.begin();
            let mut total = Totals::default();
            let mut prefix = None;
            paired_observed(
                &tape,
                &mut total,
                |t, ready| {
                    let (mut d, seen) = arm.opening(
                        t.checked_sub(1).map(|i| tape[i].offers),
                        0,
                        ready,
                        even,
                        tape.len(),
                    );
                    if t == 0 {
                        d.1 += begun.0;
                        d.2 += begun.1;
                    }
                    (
                        d,
                        seen.timed && !seen.skipped_clock,
                        seen.timed,
                        arm.rule.hold(),
                    )
                },
                |elapsed, ready, queue, alarm, totals| {
                    if elapsed == tape.len() {
                        prefix = Some((
                            totals.clock.bill(&tariff).unwrap(),
                            totals.timer().bill(&tariff).unwrap(),
                            ready,
                            queue,
                            alarm,
                        ));
                    }
                },
            );
            let (clock, timer, ready, queue, alarm) = prefix.unwrap();
            let end = [
                total.clock.bill(&tariff).unwrap(),
                total.timer().bill(&tariff).unwrap(),
            ];
            let carry = [end[0] - clock, end[1] - timer];
            let (readds, rungs) = match &arm.rule {
                Rule::Sparse(s) => (
                    s.tally.kept.as_ref().unwrap().summed(),
                    s.tally.account.len(),
                ),
                _ => (0, 0),
            };
            // Tariff changes never buy a different release: paired_observed checks
            // the independent idle decisions at every opening and shares dispatch.
            assert_eq!(total.clock.serving as usize, arrivals.len());
            assert_eq!(total.sets, total.cancels + total.fires);
            assert_eq!(
                end[1] + u128::from(total.age_reads + total.age_tests),
                end[0] + u128::from(total.sets + total.cancels + total.fires)
            );
            if arm.name == "hold-4" {
                match name {
                    "cold" => assert_eq!((ready, queue, alarm, carry), (false, 0, None, [0, 0])),
                    "armed" => {
                        assert_eq!((ready, queue, alarm, carry), (true, 0, Some(16), [18, 19]))
                    }
                    _ => assert!(ready && queue >= 2 && carry.iter().all(|&c| c > 18)),
                }
            }
            println!(
                "{name} {}: prefix poll/timer {clock}/{timer}, carry {carry:?}, final {end:?}; age reads/tests {}/{}, sets/cancels/fires {}/{}/{}; re-adds {readds}, rungs per re-add {rungs}; at cut ready={ready} queued={queue} alarm={alarm:?}",
                arm.name, total.age_reads, total.age_tests, total.sets, total.cancels, total.fires
            );
        }
    }
}
