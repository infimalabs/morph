//! Paired tariffs on the same policy. Only an idle worker needs a release alarm;
//! service already owns a busy worker. Neither dispatch nor the learner is free.
use super::{Arm, Even, POLICIES, Tick, Work, advise, transition};

#[derive(Default)]
pub(super) struct Totals {
    clock: Work,
    age_reads: u64,
    age_tests: u64,
    sets: u64,
    cancels: u64,
    fires: u64,
}

impl Totals {
    fn timer(&self) -> Work {
        Work {
            reads: self.clock.reads - self.age_reads + self.fires,
            predicates: self.clock.predicates - self.age_tests + self.sets + self.cancels,
            ..self.clock
        }
    }
}

// A completed offer supplies a new absolute release time. Arming is deferred
// until the worker actually has no service to do. The simulator delivers the
// scheduled event; the policy never reads an age while the alarm is armed.
fn paired(
    tape: &[Tick],
    total: &mut Totals,
    advice: impl FnMut(usize, bool) -> ((bool, u64, u64), bool, bool, usize),
) {
    paired_observed(tape, total, advice, |_, _, _, _, _| {});
}

fn paired_observed(
    tape: &[Tick],
    total: &mut Totals,
    mut advice: impl FnMut(usize, bool) -> ((bool, u64, u64), bool, bool, usize),
    mut observe: impl FnMut(usize, bool, usize, Option<usize>, &Totals),
) {
    let (mut now, mut ready, mut queue) = (0, false, 0);
    let (mut deadline, mut alarm) = (0, None);
    while now < tape.len() || ready || queue > 0 {
        let tick = tape.get(now).copied().unwrap_or_default();
        let ((keep, reads, tests), age_read, age_test, hold) = if now < tape.len() {
            advice(now, ready)
        } else {
            ((false, 0, 0), false, false, 0)
        };
        if alarm == Some(now) {
            total.fires += 1;
            alarm = None;
        } else if tick.offers > 0 && alarm.take().is_some() {
            total.cancels += 1;
        }
        if now > 0 && now < tape.len() && tape[now - 1].offers > 0 {
            deadline = now.saturating_add(hold).min(tape.len());
        }
        if queue == 0 && tick.offers == 0 {
            if ready && alarm.is_none() && now < deadline {
                alarm = Some(deadline);
                total.sets += 1;
            }
            assert_eq!(
                alarm.is_some(),
                keep,
                "timer and clock disagree on idle service"
            );
        }
        // With demand the dispatcher retains the worker regardless of either request.
        let (next, left, mut work) = transition(ready, queue, tick, alarm.is_some());
        work.reads = 1 + reads;
        work.predicates = 1 + tests;
        total.clock = total.clock.join(work).unwrap();
        total.age_reads += u64::from(age_read);
        total.age_tests += u64::from(age_test);
        (ready, queue) = (next, left);
        now += 1;
        observe(now, ready, queue, alarm, total);
    }
    assert_eq!(total.sets, total.cancels + total.fires);
}

pub(super) fn block(
    tape: &[Tick],
    skip: usize,
    even: Even,
    arms: &mut [Arm],
    sums: &mut Vec<Totals>,
) {
    sums.resize_with(2 + arms.len(), Totals::default);
    for (sum, policy) in sums.iter_mut().zip(&POLICIES[..2]) {
        let hold = if *policy == "band-1" { tape.len() } else { 0 };
        paired(tape, sum, |_, ready| {
            (advise(policy, &[], ready, 0, 0), false, false, hold)
        });
    }
    for (arm, sum) in arms.iter_mut().zip(&mut sums[2..]) {
        let begun = arm.rule.begin();
        paired(tape, sum, |now, ready| {
            let closed = if now == 0 {
                arm.carry.take()
            } else {
                Some(tape[now - 1].offers)
            };
            let (mut decision, seen) = arm.opening(
                closed,
                if now == 0 { skip } else { 0 },
                ready,
                even,
                tape.len(),
            );
            if now == 0 {
                decision.1 += begun.0;
                decision.2 += begun.1;
            }
            (
                decision,
                seen.timed && !seen.skipped_clock,
                seen.timed,
                arm.rule.hold(),
            )
        });
        arm.carry = tape.last().map(|tick| tick.offers);
    }
}

#[cfg(test)]
#[path = "timer_carry.rs"]
mod carry;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prices, sparse_arms};

    // Carry a gap observation from the last bin over a skipped block. A
    // simultaneous expiry and arrival, queued jobs across expiry, and a
    // busy final bin exercise different drain and timer bills.
    const PANEL_MINUTES: [(u32, u32); 18] = [
        (0, 1),
        (240, 1),
        (245, 4),
        (250, 12),
        (251, 2),
        (350, 1),
        (359, 5),
        (480, 1),
        (481, 4),
        (485, 9),
        (540, 1),
        (555, 1),
        (599, 3),
        (600, 1),
        (607, 2),
        (690, 1),
        (719, 1),
        (901, 1),
    ];

    #[test]
    fn stride_hand_record() {
        let mut arms = sparse_arms(Even::at(1), "--account=slack-timer");
        let mut sums = vec![];
        for offers in [&[9][..], &[], &[0, 3, 6, 9], &[11]] {
            let tape = std::array::from_fn::<_, 12, _>(|i| Tick {
                offers: usize::from(offers.contains(&i)),
                ..Tick::default()
            });
            block(&tape, 0, Even::at(1), &mut arms, &mut sums);
        }
        for (name, clock, timer, events) in [
            ("hold-4", 546, 530, [5, 3, 2]),
            ("doze-slack-law-reach-2-golden2", 674, 672, [1, 0, 1]),
        ] {
            let row = &sums[2 + arms.iter().position(|arm| arm.name == name).unwrap()];
            assert_eq!(
                [
                    row.clock.bill(&prices(1)).unwrap(),
                    row.timer().bill(&prices(1)).unwrap()
                ],
                [clock, timer]
            );
            assert_eq!([row.sets, row.cancels, row.fires], events);
        }
    }

    #[test]
    fn expiry_coincident_with_demand_is_not_a_cancellation() {
        // Hold 4 after minute 0: armed on the first idle opening (2), due at 5.
        // Four jobs at 5 keep the worker busy past the block end without a new idle hold.
        let tape = [1, 0, 0, 0, 0, 4, 0].map(|offers| Tick {
            offers,
            ..Tick::default()
        });
        let mut sums = vec![];
        let mut arms = sparse_arms(Even::at(1), "--account=slack-timer");
        block(&tape, 0, Even::at(1), &mut arms, &mut sums);
        let hold = &sums[2];
        assert_eq!([hold.sets, hold.cancels, hold.fires], [1, 0, 1]);
        assert_eq!([hold.clock.warm, hold.clock.serving], [1, 5]);
        assert_eq!([sums[1].sets, sums[1].cancels, sums[1].fires], [1, 1, 0]);
    }

    #[test]
    fn panel_engine_matches_minute_ledger_and_timer() {
        use crate::panel_engine;
        for (mode, kinds, names) in [
            (
                "--account=slack-strides",
                &[
                    "golden",
                    "plastic",
                    "doubling",
                    "golden2",
                    "golden3",
                    "plastic2",
                    "plastic3",
                    "golden2:law",
                    "golden3:law",
                    "plastic2:law",
                    "plastic3:law",
                    "golden2:cross",
                    "plastic2:cross",
                ][..],
                &[
                    "ladder-reach-2-golden",
                    "ladder-reach-3-plastic",
                    "ladder-reach-1-doubling",
                    "ladder-reach-2-golden2",
                    "ladder-reach-2-golden3",
                    "ladder-reach-3-plastic2",
                    "ladder-reach-3-plastic3",
                    "law-reach-2-golden2",
                    "law-reach-2-golden3",
                    "law-reach-3-plastic2",
                    "law-reach-3-plastic3",
                    "cross-reach-2-golden2",
                    "cross-reach-3-plastic2",
                ][..],
            ),
            (
                "--account=slack-twins",
                &["golden2a:law", "golden2b:law"][..],
                &["law-reach-2-golden2a", "law-reach-2-golden2b"][..],
            ),
            (
                "--account=slack-even",
                &["golden2aa:law", "golden2a+even:law", "golden2aa-even:law"][..],
                &[
                    "law-reach-2-golden2aa",
                    "law-reach-2-golden2a+even",
                    "law-reach-2-golden2aa-even",
                ][..],
            ),
        ] {
            for (price, wait, free) in [
                (1, 16, false),
                (2, 8, false),
                (8, 32, false),
                (32, 16, true),
            ] {
                compare_panel_tariff(mode, kinds, names, price, wait, free);
            }
        }
        assert!(panel_engine::score(&[(1, 2)], 1, 16, false, &[]).is_empty());
    }

    fn compare_panel_tariff(
        mode: &str,
        kinds: &[&str],
        names: &[&str],
        price: u64,
        wait: u64,
        free: bool,
    ) {
        use crate::{Rule, panel_draw, panel_engine, replay};
        let mut tariff = prices(price);
        tariff[super::super::WAITS] = wait;
        let even = Even::of(&tariff, !free);
        let mut arms = sparse_arms(even, mode);
        let mut original = sparse_arms(even, mode);
        let mut sums = vec![];
        let mut releases = vec![0; arms.len() + 2];
        for (start, skip, bins) in panel_draw::scored(&PANEL_MINUTES) {
            let mut tape = [Tick::default(); 120];
            for &(t, n) in bins {
                tape[(t - start) as usize].offers = n as usize;
            }
            block(&tape, skip as usize, even, &mut arms, &mut sums);
            for (i, p) in ["on-demand", "band-1"].into_iter().enumerate() {
                releases[i] += replay(&tape, p, even.hold).released;
            }
            for (i, a) in original.iter_mut().enumerate() {
                releases[2 + i] += a.run(&tape, skip as usize, even).0.released;
            }
        }
        let rows = panel_engine::score(&PANEL_MINUTES, price, wait, free, kinds);
        let accounts = names.iter().map(|name| {
            2 + arms
                .iter()
                .position(|a| a.name.strip_prefix("doze-slack-") == Some(name))
                .unwrap()
        });
        for (row, i) in rows.into_iter().zip([2, 0, 1].into_iter().chain(accounts)) {
            let (summed, moved) = match i.checked_sub(2).map(|n| &arms[n].rule) {
                Some(Rule::Sparse(s)) => (
                    s.tally.kept.as_ref().unwrap().summed(),
                    s.causes.iter().map(|p| p[1]).sum(),
                ),
                _ => (0, 0),
            };
            let clock = &sums[i].clock;
            let discount = if free {
                releases[i] * (tariff[0] + tariff[1] + tariff[6])
            } else {
                0
            };
            let cost = clock.bill(&tariff).unwrap() as i64 - discount as i64;
            assert_eq!(
                (row.work, row.released, row.summed, row.moved),
                (*clock, releases[i], summed, moved)
            );
            assert_eq!(row.charges(price, wait, free).iter().sum::<i64>(), cost);
            assert_eq!(
                cost + row.timer_delta,
                sums[i].timer().bill(&tariff).unwrap() as i64 - discount as i64
            );
        }
    }
}
