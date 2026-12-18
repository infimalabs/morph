use super::margins::*;
use super::*;

// Each fresh first slot allows either immediate guess, or buying and
// assigning a guess to each of slot 0, slot 1 and timeout. A first timeout
// leaves only a guess. Enumerate these maps before seeing any pairing.
const TAILS: usize = 2 + (1 << 3);
const PLANS: usize = 2 * TAILS * TAILS;

fn observation(world: &Shadow, port: usize, at: Tick) -> usize {
    match CLOCK.receive(at, world.ports[port], || world.marks[port]) {
        Reply::Fresh(_, Mark::Slot(Some(i))) => i,
        Reply::Missing => 2,
        other => panic!("unexpected receipt {other:?}"),
    }
}

fn costs(rows: &[Shadow], first: usize, fees: [u64; 2], issue: Tick) -> [u64; PLANS] {
    let mut bills = [0; PLANS];
    for row in rows {
        let observed = observation(row, first, issue);
        let next = if observed < 2 && issue + 1 < CLOCK.deadline {
            Some(observation(row, 1 - first, issue + 1))
        } else {
            None
        };
        for (policy, bill) in bills.iter_mut().enumerate() {
            let branch = match observed {
                0 => policy / 2 % TAILS,
                1 => policy / 2 / TAILS,
                _ => policy % 2,
            };
            let mut cost = fees[0];
            let choice = if branch < 2 {
                branch != 0
            } else if let Some(answer) = next {
                cost += fees[1];
                (branch - 2) & (1 << answer) != 0
            } else {
                *bill = u64::MAX; // Cannot issue the second read at closing.
                continue;
            };
            *bill = bill.saturating_add(cost + error(choice, row));
        }
    }
    bills
}

const ALL: u8 = 0b1111;
const STOP: u64 = 2 * MISTAKE;

fn matched(total: usize, age: u8, priority: u8) -> Vec<Shadow> {
    (0..total)
        .flat_map(|t| {
            let mask = |set: u8| if set & (1 << t) != 0 { ALL } else { 0 };
            placements(mask(age), mask(priority))
        })
        .collect()
}

#[test]
fn joint_margins_match_every_timing_pair_and_order() {
    let total = 4;
    for fees in [[1, 1], [1, 2], [2, 0]] {
        let mut extrema = [[[i64::MAX, i64::MIN]; 5]; 5];
        for a in 0..=ALL {
            for p in 0..=ALL {
                let rows = matched(total, a, p);
                for (first, r, s) in [(0, a, p), (1, p, a)] {
                    let best = costs(&rows, first, fees, CLOCK.epoch)
                        .into_iter()
                        .min()
                        .unwrap();
                    let saving = (rows.len() as u64 * MISTAKE / 2) as i64 - best as i64;
                    let bounds = &mut extrema[r.count_ones() as usize][s.count_ones() as usize];
                    bounds[0] = bounds[0].min(saving);
                    bounds[1] = bounds[1].max(saving);
                }
            }
        }
        for (first, row) in extrema.iter().enumerate() {
            for (second, &bounds) in row.iter().enumerate() {
                let counts = Margins {
                    total: total as i64,
                    first: first as i64,
                    second: second as i64,
                };
                assert_eq!(counts.bounds(fees.map(|v| v as i64)).map(|x| x * 4), bounds);
            }
        }
    }
}

#[test]
fn joint_margins_issue_lags_ties_and_direct_scan() {
    let mut desk = Desk {
        clock: CLOCK,
        fees: [Some(1), Some(1), None],
    };
    // Four timely occasions per port. Shift one calendar to make 2, 3, 4 overlaps.
    let half_unit = 8 * 4 / 2;
    for (shift, saving) in [(2, -half_unit), (1, 0), (0, half_unit)] {
        let rows = matched(8, ALL, ALL << shift);
        let worlds: Vec<_> = rows.iter().collect();
        let stop = 4 * rows.len() as i64;
        let forced = costs(&rows, 0, [1, 1], CLOCK.epoch)
            .into_iter()
            .min()
            .unwrap();
        assert_eq!(stop - forced as i64, saving);
        let quote = desk
            .quote(&worlds, CLOCK.epoch, desk.fees, ATTEMPTS)
            .unwrap();
        assert_eq!(quote.cost, oracle(&desk, &worlds));
        assert_eq!(
            quote.action,
            if saving > 0 {
                Action::Buy(Tap::Age)
            } else {
                Action::Stop(false)
            }
        );
    }
    // Priority only opens at 21. Either issue age at 20 then priority at 21,
    // or wait to lead with priority. Its tick-22 receipt cannot launch age.
    let rows = placements(ALL, ALL);
    let lead = |port, at| costs(&rows, port, [1, 1], at).into_iter().min();
    assert_eq!(lead(0, CLOCK.epoch), Some(8));
    assert_eq!(lead(1, CLOCK.epoch + 1), Some(STOP + rows.len() as u64));
    desk.fees[2] = Some(1);
    let quote = desk
        .quote(&rows.each_ref(), CLOCK.epoch, desk.fees, ATTEMPTS)
        .unwrap();
    assert_eq!(
        quote,
        Quote {
            action: Action::Buy(Tap::Direct),
            cost: 4
        }
    );
    assert_eq!(quote.cost, oracle(&desk, &rows.each_ref()));
}

#[test]
fn joint_margins_hidden_selection_reverses_the_purchase() {
    let desk = Desk {
        clock: CLOCK,
        fees: [Some(1), Some(1), None],
    };
    let mut worst = [[0; PLANS]; 2];
    let (mut tables, mut low, mut high) = (0, STOP, 0);
    for rows in half_tables() {
        let mut best = STOP;
        for (first, bills) in worst.iter_mut().enumerate() {
            let plan = costs(&rows, first, [1, 1], CLOCK.epoch);
            best = best.min(*plan.iter().min().unwrap());
            for (high, cost) in bills.iter_mut().zip(plan) {
                *high = (*high).max(cost);
            }
        }
        let quote = desk
            .quote(&rows.each_ref(), CLOCK.epoch, desk.fees, ATTEMPTS)
            .unwrap();
        assert_eq!(quote.cost, best);
        tables += 1;
        low = low.min(best);
        high = high.max(best);
    }
    assert_eq!(tables, 6 * 6);
    let two_reads = 4 + 2 + MISTAKE;
    assert_eq!((low, high), (4, two_reads));
    assert!(worst.iter().flatten().all(|&cost| cost > STOP));
    // Even the same overlap of one does not identify the cost.
    for (age, cost) in [(0b0011, two_reads), (0b1001, 4)] {
        let rows = placements(age, 0b0101);
        assert_eq!(oracle(&desk, &rows.each_ref()), cost);
    }
}
