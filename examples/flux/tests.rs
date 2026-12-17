use super::*;
use crate::trials::{always, plans, throttle::STATIONS};

/// Twenty jobs, a lull, then forty: few enough to follow by hand.
const JOBS: [u64; 7] = [20, 0, 0, 0, 40, 0, 0];

fn minute(size: u64, waiting: u64, moved: u64) -> Minute {
    Minute {
        size,
        waiting,
        moved,
    }
}

pub(super) fn stimulus(minutes: usize) -> Vec<u64> {
    (0..minutes as u64).map(|t| (t * 41 + t / 7) % 61).collect()
}

fn generated(warm: u64, times: &[usize], check: impl Fn(&Week)) {
    let jobs = stimulus(7 * DAY);
    check(&Week::new(warm, &jobs, times));
}

#[test]
fn the_first_whole_switch_fee_crosses_the_held_bill() {
    // A chooser costing 207 before seven switches is compared with holding for 231.
    let fee = always::whole_fee(231 - 207, 7).unwrap();
    assert_eq!(fee, 4);
    assert!(207 + 7 * (fee - 1) < 231);
    assert!(207 + 7 * fee >= 231);
    assert_eq!(always::whole_fee(24, 6), Some(4));
    assert_eq!(always::whole_fee(0, 0), Some(0));
    assert_eq!(always::whole_fee(24, 0), None);
}

#[test]
fn the_switch_fee_depends_on_the_setting_not_the_worker_move() {
    use crate::plant::Follow;

    // Half-unit losses for [7 spare, 15 spare]. Only the first receipt
    // can affect the plan. Project it forward; keep seven on a tie.
    let replay = |other: &[u64], full: bool| {
        let receipt = full.then(|| other[0]);
        let remaining = other.len() as u64 - 1;
        let change = receipt.is_some_and(|loss| remaining * loss + 2 < remaining);
        let mut held = 8_u64;
        let mut spare = 7;
        let (mut cost, mut switches, mut moves) = (0, 0, 0);
        for (tick, &loss) in other.iter().enumerate() {
            let next = if tick > 0 && change { 15 } else { 7 };
            switches += u64::from(next != spare);
            spare = next;
            cost += if spare == 7 { 1 } else { loss };
            let low = if tick < 2 { 1 } else { 9 };
            let rule = Follow {
                slack: spare,
                ..Follow::at(1)
            };
            let staff = rule.size(held, low).unwrap();
            assert_eq!(staff, if tick < 2 { 8 } else { 9 });
            moves += held.abs_diff(staff);
            held = staff;
        }
        (cost + 2 * switches, switches, moves)
    };
    for losses in [[0; 4], [2; 4], [0, 2, 2, 2]] {
        assert_eq!(replay(&losses, false), (4, 0, 1));
    }
    assert_eq!(replay(&[0; 4], true), (3, 1, 1));
    assert_eq!(replay(&[2; 4], true), (4, 0, 1));
    assert_eq!(replay(&[0; 3], true), (3, 0, 1));
    assert_eq!(replay(&[0, 2, 2, 2], true), (9, 1, 1));
}

#[test]
fn the_built_in_spare_counts_are_the_kernel_stations_at_the_middle_count() {
    use morph::cubic::{CubicStep, Orientation::Forward};
    // The forward factors at charges -2 to 2 are 1/supersilver,
    // 1/supergolden, unity, plastic and golden. Times 15 they come to
    // 6.80, 10.23, 15, 19.87 and 24.27.
    let middle = STATIONS[crate::trials::throttle::START] as f64;
    for (spare, charge) in STATIONS.into_iter().zip([-2.0, -1.0, 0.0, 1.0, 2.0]) {
        let factor = CubicStep::new(charge, Forward).unwrap().scale().factor();
        assert_eq!((middle * factor.unwrap()).round() as u64, spare);
    }
}

#[test]
fn a_change_made_midway_is_priced_against_the_entered_band_minute_by_minute_as_worked_by_hand() {
    let week = Week::new(0, &JOBS, &[1, 3]);
    // A band of 7: 10 workers clear 20 jobs in two minutes, 3 stop when
    // none wait, then 40 jobs ask for 20 and the pool falls back.
    let narrow = [
        minute(10, 10, 10),
        minute(10, 0, 0),
        minute(7, 0, 3),
        minute(7, 0, 0),
        minute(20, 20, 13),
        minute(17, 3, 3),
        minute(9, 0, 8),
    ];
    // A band of 10 keeps all 10 through the lull and starts 10 for the 40.
    let wide = [
        minute(10, 10, 10),
        minute(10, 0, 0),
        minute(10, 0, 0),
        minute(10, 0, 0),
        minute(20, 20, 10),
        minute(20, 0, 0),
        minute(10, 0, 10),
    ];
    assert_eq!(week.line(7), narrow);
    assert_eq!(week.line(10), wide);
    // Changed from 7 to 10 at minute 3 the pool still holds 7: 3 fewer
    // than 10 held pays for. At minute 4 it starts 13 where 10 held starts
    // 10. From minute 5 the two are alike: felt for two minutes.
    let price = week.price(7, &[(3, 10)]);
    let worked = Price {
        paid: -3,
        waited: 0,
        moved: 3,
        felt: 2,
        open: false,
    };
    assert_eq!(price, worked);
    assert_eq!(MOVES.map(|moving| price.at(moving)), [-3, 0, 9, 45]);
}

#[test]
fn a_change_taken_back_is_priced_against_each_band_in_its_own_minutes_as_worked_by_hand() {
    let week = Week::new(0, &JOBS, &[1, 3]);
    // To 10 at minute 1 and back to 7 at minute 3. Minutes 1 and 2 are
    // those of 10 held. At minute 3 the pool stops 3 workers to stand
    // where 7 held already stands, which stopped them at minute 2: 3
    // workers moved above the baseline in the one minute it is felt.
    let pair = week.price(7, &[(1, 10), (3, 7)]);
    let worked = Price {
        paid: 0,
        waited: 0,
        moved: 3,
        felt: 1,
        open: false,
    };
    assert_eq!(pair, worked);
    // Alone, the first change alters nothing and the return stops the 3.
    assert_eq!(week.price(7, &[(1, 10)]), Price::default());
    assert_eq!(week.price(10, &[(3, 7)]), worked);
}

#[test]
fn the_last_observed_difference_is_not_the_end_of_an_open_run() {
    // Fifteen workers clear the initial jobs. By minute 5 the two bands
    // retain ten and seven. Entering the narrower band in minute 6 stops
    // three workers. Minute 7 matches, but four matches would certify rejoin.
    let week = Week::new(3, &[30, 0, 0, 0, 0, 0, 0, 0], &[6]);
    assert_eq!(
        week.price(10, &[(6, 7)]),
        Price {
            moved: 3,
            felt: 1,
            open: true,
            ..Price::default()
        }
    );
    assert_eq!(
        week.price(7, &[(6, 7)]),
        Price {
            open: true,
            ..Price::default()
        }
    );
}

// After billing: how many would serve in 1..=warm ticks if nobody leaves?
// At zero delay the only slot holds the size used to price the next move.
fn issue(due: &mut [u64], size: u64) {
    for j in 1..due.len() {
        due[j - 1] = due[j].min(size);
    }
    *due.last_mut().unwrap() = size;
}

#[test]
fn post_bill_maturities_distinguish_exactly_the_possible_service_sequences() {
    use std::collections::BTreeSet;

    for (warm, count) in [1, 1, 5, 15, 35, 70].into_iter().enumerate() {
        let mut pool = Pool::with_warmup(warm);
        let mut services = BTreeSet::new();
        for mut code in 0..5_u64.pow(warm as u32 + 1) {
            pool.reseat(0, 0);
            let mut due = [0; 5];
            let mut bill = Did::default();
            for t in 0..=warm as u64 {
                let size = code % 5;
                code /= 5;
                pool.minute(Size::Fixed(size), warm as u64, t, 0, &mut bill);
                issue(&mut due[..warm.max(1)], size);
            }
            let held = pool.held;
            let mut served = [0; 5];
            for (j, n) in served[..warm].iter_mut().enumerate() {
                let t = (warm + 1 + j) as u64;
                let offered = pool.waiting + held;
                pool.minute(Size::Fixed(held), warm as u64, t, held, &mut bill);
                *n = offered - pool.waiting;
            }
            assert_eq!(served[..warm], due[..warm]);
            if held == 4 {
                services.insert(served);
            }
        }
        assert_eq!(services.len(), count);
    }
}

#[test]
fn post_bill_readiness_can_distinguish_too_much_or_too_little() {
    let mut pools = [0, 1, 2, 3].map(|hire| {
        let mut p = Pool::default();
        for t in 0..4 {
            let size = Size::Fixed(u64::from(t >= hire));
            p.minute(size, 3, t, 0, &mut Did::default());
        }
        p
    });
    assert_eq!(pools.each_ref().map(Pool::ready), [1, 0, 0, 0]);
    for (t, waiting) in [(4, [0, 0, 1, 1]), (5, [0, 0, 1, 2])] {
        let bills = pools.each_mut().map(|p| {
            let mut bill = Did::default();
            p.minute(Size::Fixed(1), 3, t, 1, &mut bill);
            bill
        });
        assert_eq!(pools[0], pools[1]);
        assert_eq!(bills[0], bills[1]);
        assert_eq!(bills.map(|b| b.waited), waiting);
    }
}

#[test]
fn post_bill_return_to_the_same_allowance_need_not_end_the_rent_difference() {
    for idle in [0, 1, 4, 100] {
        let mut jobs = vec![0; 7 + idle];
        jobs[0] = 30;
        let week = Week::new(3, &jobs, &[6]);
        // At tick 6 the trial releases three. That move is owed even
        // though the trial immediately joins the always-seven pool.
        let join = week.price(10, &[(6, 7)]);
        assert_eq!((join.felt, join.at(4)), (1, 12));
        let trial = week.run(&[(0, 10), (6, 7), (7, 10)]);
        assert_eq!(trial.len(), jobs.len());
        assert_eq!(trial[6], minute(7, 0, 3));
        assert_eq!(week.line(10)[6], minute(10, 0, 0));
        for (t, &receipt) in trial.iter().enumerate().skip(7) {
            assert_eq!(receipt, minute(7, 0, 0));
            assert_eq!(week.line(10)[t], minute(10, 0, 0));
        }
    }
}

// Replay both sides through the old stopping point, even when the
// next-service record or the complete pools already agree.
fn compare_stops(
    week: &Week,
    i: usize,
    from: u64,
    to: u64,
    due: &mut [Vec<u64>; 2],
) -> ([usize; 3], [bool; 3]) {
    let at = week.times[i];
    let mut pools = [from, to].map(|s| week.held(s).pools[i].clone());
    for (f, s) in due.iter_mut().zip([from, to]) {
        for m in &week.line(s)[at - f.len()..at] {
            issue(f, m.size);
        }
    }
    let mut seen = [false; 3];
    let mut examined = [0; 3];
    let mut streak = 0;
    let mut price = Price::default();
    for t in at.. {
        let arriving = week.jobs.get(t).copied();
        let live = pools
            .each_ref()
            .map(|p| arriving.is_some() || p.waiting > 0);
        if live == [false; 2] {
            price.open = true;
            break;
        }
        let [a, b] = std::array::from_fn(|j| {
            if !live[j] {
                return Minute::default();
            }
            let m = step(&mut pools[j], to, week.warm, t, arriving.unwrap_or(0));
            issue(&mut due[j], m.size);
            m
        });
        if seen[0] {
            assert_eq!(a, b);
            assert_eq!(pools[0], pools[1]);
        }
        price.add(a, b);
        if a != b {
            price.felt = t - at + 1;
        }
        let both = live == [true; 2];
        streak = if both && a == b { streak + 1 } else { 0 };
        let exact = both && a.waiting == b.waiting && due[0] == due[1];
        let full = both && pools[0] == pools[1];
        for (j, hit) in [exact, full, streak > week.warm].into_iter().enumerate() {
            examined[j] += usize::from(!seen[j]);
            seen[j] |= hit;
        }
        if seen[2] {
            assert!(exact && full);
            break;
        }
    }
    assert_eq!(price, week.price(from, &[(at, to)]));
    (examined, seen)
}

#[test]
#[ignore = "requires the prepared Google recording"]
fn post_bill_certificates_on_the_recorded_week() {
    let times: Vec<_> = hours(7).collect();
    let jobs = google_minutes().unwrap();
    let mut examined = [0; 3];
    let mut open = [0; 3];
    for warm in WARM {
        let week = Week::new(warm, &jobs, &times);
        let depth = warm.max(1) as usize;
        let mut due = [(); 2].map(|_| vec![0; depth]);
        for i in 0..times.len() {
            for from in STATIONS {
                for to in STATIONS.into_iter().filter(|&s| s != from) {
                    let (counts, seen) = compare_stops(&week, i, from, to, &mut due);
                    for j in 0..3 {
                        examined[j] += counts[j];
                        open[j] += usize::from(!seen[j]);
                    }
                }
            }
        }
    }
    println!("post-bill / whole pool / receipt streak: minutes {examined:?}, open {open:?}");
    assert_eq!(examined, [565_768, 566_084, 615_276]);
    assert_eq!(open, [35, 35, 38]);
}

#[test]
fn a_plan_that_never_changes_band_has_price_zero_in_every_part() {
    let times: Vec<usize> = hours(7).collect();
    generated(3, &times, |week| {
        for spare in STATIONS {
            for &at in times.iter().step_by(7) {
                assert_eq!(week.price(spare, &[(at, spare)]), Price::default());
            }
            let weighed = plans::weigh(week, &[(0, spare)]);
            assert_eq!((weighed.price, weighed.changes), (Price::default(), 0));
        }
    });
}

/// The plan's whole carried run less its stitched baseline at each price,
/// every minute to the end counted and nothing stopped early.
fn to_the_end(week: &Week, from: u64, plan: &[Change]) -> [i128; MOVES.len()] {
    let whole: Vec<Change> = [(0, from)]
        .into_iter()
        .chain(plan.iter().copied())
        .collect();
    let run = week.run(&whole);
    MOVES.map(|moving| {
        let cost: u128 = run.iter().map(|minute| minute.cost(moving)).sum();
        let ends = whole[1..].iter().map(|change| change.0).chain([usize::MAX]);
        let parts = whole.iter().zip(ends);
        let stitched: u128 = parts
            .map(|(&(at, spare), end)| week.span(spare, at, end - at, moving))
            .sum();
        cost as i128 - stitched as i128
    })
}

#[test]
fn a_price_summed_until_the_pools_agree_equals_the_whole_run_less_its_stitched_baseline() {
    let times = [1_500, 1_505, 4_000, 4_060, 9_900];
    let plans: [(u64, &[Change]); 5] = [
        (7, &[(1_500, 24)]),
        (24, &[(4_000, 7)]),
        (15, &[(9_900, 10)]),
        (7, &[(1_500, 24), (1_505, 7)]),
        (20, &[(4_000, 10), (4_060, 20)]),
    ];
    for warm in [0, 10] {
        generated(warm, &times, |week| {
            for (from, plan) in plans {
                let price = week.price(from, plan);
                assert_eq!(
                    MOVES.map(|moving| price.at(moving)),
                    to_the_end(week, from, plan)
                );
            }
        });
    }
}

#[test]
fn every_change_between_two_stations_at_every_sixth_hour_equals_its_whole_run_less_the_baseline() {
    let times: Vec<usize> = hours(7).step_by(6).collect();
    for warm in [1, 3] {
        generated(warm, &times, |week| {
            for &at in &times {
                for from in STATIONS {
                    for to in STATIONS.into_iter().filter(|&to| to != from) {
                        let price = week.price(from, &[(at, to)]);
                        let whole = to_the_end(week, from, &[(at, to)]);
                        assert_eq!(MOVES.map(|moving| price.at(moving)), whole);
                    }
                }
            }
        });
    }
}

#[test]
fn a_seeded_plan_repeats_and_its_every_event_moves_between_two_different_stations() {
    for gap in [1, 15, 240] {
        let plan = plans::drawn(gap, 7, 2_000);
        assert_eq!(plan, plans::drawn(gap, 7, 2_000));
        assert!(plan.iter().all(|change| STATIONS.contains(&change.1)));
        let pairs = plan.windows(2);
        assert!(pairs.clone().all(|pair| pair[0].0 < pair[1].0));
        assert!(pairs.clone().all(|pair| pair[0].1 != pair[1].1));
    }
    // One chance in one: a change in every minute after the first.
    assert_eq!(plans::drawn(1, 7, 2_000).len(), 2_000);
}

#[test]
fn an_empty_stream_has_no_minutes_and_no_price() {
    let week = Week::new(0, &[], &[]);
    assert!(STATIONS.iter().all(|&spare| week.line(spare).is_empty()));
    assert_eq!(week.price(7, &[]), Price::default());
    assert_eq!(plans::weigh(&week, &[(0, 15)]).price, Price::default());
    assert_eq!(plans::drawn(1, 1, 0), [(0, 15)]);
}

#[test]
fn a_faster_later_hire_serves_while_the_first_is_still_warming() {
    let mut pool = Pool::default();
    let mut bill = Did::default();
    pool.minute(Size::Fixed(1), 4, 0, 4, &mut bill);
    pool.minute(Size::Fixed(2), 1, 1, 0, &mut bill);
    pool.minute(Size::Fixed(2), 0, 2, 0, &mut bill);
    assert_eq!((pool.ready(), pool.waiting), (1, 3));
    pool.minute(Size::Fixed(2), 0, 3, 0, &mut bill);
    pool.minute(Size::Fixed(2), 0, 4, 0, &mut bill);
    assert_eq!((pool.ready(), pool.waiting), (2, 0));
}

#[test]
fn a_cheaper_week_can_lose_most_days_and_miss_the_wait_limit() {
    use crate::trials::throttle::station;
    use std::collections::VecDeque;

    const DAY: usize = 7;
    const PRICE: u64 = 2;
    const WARM: u64 = 1;

    fn replay(
        tape: &[u64],
        spare: u64,
        late: Option<usize>,
        skip: bool,
    ) -> (Vec<Minute>, usize, usize) {
        let mut pool = Pool::with_warmup(WARM as usize);
        let mut fifo = VecDeque::new();
        let mut worst = 0;
        let mut skipped = 0;
        let mut trace = Vec::new();
        for t in 0.. {
            if t >= tape.len() && pool.waiting == 0 && pool.held == 0 {
                break;
            }
            let arrivals = tape.get(t).copied().unwrap_or(0);
            let demand = pool.waiting + arrivals;
            let target = if late == Some(t) {
                // No current reading: hold. When it arrives next tick, the
                // new snapshot supersedes it.
                pool.held
            } else if t >= tape.len() && demand == 0 {
                0
            } else {
                station(spare, pool.held, demand)
            };
            let moved = if skip && demand == 0 && target == pool.held && pool.ready() == pool.held {
                skipped += 1;
                0
            } else {
                pool.minute(
                    Size::Fixed(target),
                    WARM,
                    t as u64,
                    arrivals,
                    &mut Did::default(),
                )
            };
            trace.push(minute(pool.held, pool.waiting, moved));
            fifo.extend(std::iter::repeat_n(t, arrivals as usize));
            for _ in 0..(demand - pool.waiting) {
                worst = worst.max(t - fifo.pop_front().unwrap());
            }
        }
        assert!(fifo.is_empty());
        (trace, worst, skipped)
    }

    let bill = |trace: &[Minute]| trace.iter().map(|m| m.cost(PRICE)).sum::<u128>();
    let same_actions = |tape: &[u64], spare, late| {
        let (steps, wait, _) = replay(tape, spare, late, false);
        let (shortcut, other_wait, skipped) = replay(tape, spare, late, true);
        assert_eq!(shortcut, steps);
        assert_eq!(other_wait, wait);
        assert!(skipped > 0);
        (steps, wait)
    };
    let training = [1, 0, 0, 0, 1, 0];
    let (actual, _) = same_actions(&training, 0, None);
    let (alternative, _) = same_actions(&training, 1, None);
    let training_bill = bill(&actual);
    let selected = u64::from(bill(&alternative) < training_bill);
    assert_eq!((training_bill, bill(&alternative), selected), (14, 11, 1));
    let shadow_bill = (actual.len() + alternative.len()) as u128;

    let tape: [u64; 7 * DAY] =
        std::array::from_fn(|t| u64::from((t / DAY < 4 && matches!(t % DAY, 1 | 6)) || t == 48));
    let late = Some(tape.len() - 1);
    let (narrow, narrow_wait) = same_actions(&tape, 0, late);
    let (wide, wide_wait) = same_actions(&tape, selected, late);
    let by_day = |trace: &[Minute]| {
        let mut days = [0; 7];
        for (t, m) in trace.iter().enumerate() {
            days[(t / DAY).min(6)] += m.cost(PRICE);
        }
        days
    };
    let a = by_day(&narrow);
    let b = by_day(&wide);
    assert_eq!(a, [11, 8, 8, 8, 3, 0, 8]);
    assert_eq!(b, [9, 7, 7, 7, 7, 7, 9]);
    assert_eq!(
        (
            training_bill + bill(&narrow),
            training_bill + shadow_bill + bill(&wide)
        ),
        (60, 81)
    );
    assert_eq!((narrow_wait, wide_wait), (2, 1));
    assert_eq!((narrow[DAY - 1].waiting, narrow[DAY].waiting), (1, 0));
    assert_eq!(
        &narrow[tape.len()..],
        &[minute(1, 1, 1), minute(1, 0, 0), minute(0, 0, 1)]
    );
    assert_eq!(&wide[tape.len()..], &[minute(0, 0, 1)]);

    let (on_time, on_time_wait) = same_actions(&tape, 0, None);
    assert_eq!(
        (on_time[tape.len() - 1], bill(&on_time), on_time_wait),
        (minute(1, 1, 1), 45, 1)
    );
    assert_eq!(narrow[tape.len() - 1], minute(0, 1, 0));
}

#[test]
fn a_frozen_timeout_can_lose_after_paying_for_its_training() {
    const DAY: usize = 12;
    #[derive(Default)]
    struct Bill {
        daily: [u128; 5],
        ticks: usize,
        starts: usize,
        idle: usize,
        wasted_holds: usize,
        late: usize,
        worst: usize,
        first_wait: [Option<usize>; 5],
    }

    // At least two minutes between jobs: at most one outstanding, even cold.
    // None uses one idle minute only after a gap of two minutes or less.
    fn replay(tape: &[u64], fixed: Option<usize>) -> Bill {
        let mut pool = Pool::with_warmup(1);
        let mut bill = Bill::default();
        let mut last = None;
        let mut held_idle = 0;
        let mut limit = 0;
        for t in 0.. {
            if t >= tape.len() && pool.waiting == 0 && pool.held == 0 {
                break;
            }
            let day = (t / DAY).min(4);
            let arrivals = tape.get(t).copied().unwrap_or(0);
            let demand = pool.waiting + arrivals;
            assert!(demand <= 1);
            if arrivals == 1 {
                limit = fixed.unwrap_or_else(|| {
                    bill.daily[day] += 2; // read and compare previous arrival
                    usize::from(last.is_some_and(|a| t - a <= 2))
                });
                last = Some(t);
            }
            let idle = demand == 0 && pool.held == 1 && t < tape.len() && held_idle < limit;
            let target = demand + u64::from(idle);
            if target == 0 && held_idle > 0 {
                bill.wasted_holds += 1;
            }
            held_idle = if idle { held_idle + 1 } else { 0 };
            bill.idle += usize::from(idle);
            bill.starts += usize::from(target > pool.held);
            let moved = pool.minute(
                Size::Fixed(target),
                1,
                t as u64,
                arrivals,
                &mut Did::default(),
            );
            bill.daily[day] += 2 + 16 * minute(pool.held, pool.waiting, moved).cost(1);
            bill.ticks += 1;
            if demand > pool.waiting {
                let arrived = last.unwrap();
                let wait = t - arrived;
                bill.first_wait[arrived / DAY].get_or_insert(wait);
                bill.worst = bill.worst.max(wait);
                bill.late += usize::from(wait > 0);
            }
        }
        bill
    }

    let training = [1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0];
    let menu = [0, 1, 4];
    let shadows = menu.map(|h| replay(&training, Some(h)));
    let costs = shadows.each_ref().map(|b| b.daily[0]);
    assert_eq!(costs, [216, 200, 248]);
    let chosen = (0..menu.len()).min_by_key(|&i| costs[i]).unwrap();
    let fit = shadows.iter().map(|b| b.ticks).sum::<usize>() + menu.len() - 1;
    let tape: [u64; 5 * DAY] = std::array::from_fn(|t| match t / DAY {
        0 | 2 => u64::from(t % DAY == 0),
        1 | 3 => u64::from(t % 2 == 0),
        _ => u64::from(t == 5 * DAY - 1),
    });
    for (rule, daily, starts, idle, wasted, total) in [
        (Some(0), [104, 312, 104, 312, 108], 9, 0, 0, 1188),
        (Some(4), [168, 248, 120, 248, 172], 4, 21, 3, 1204),
        (Some(menu[chosen]), [120, 248, 72, 248, 124], 4, 12, 3, 1098),
        (None, [106, 260, 74, 260, 126], 4, 11, 2, 1074),
    ] {
        let b = replay(&tape, rule);
        assert_eq!(b.daily, daily);
        assert_eq!(
            (b.ticks, b.starts, b.idle, b.wasted_holds),
            (62, starts, idle, wasted)
        );
        assert_eq!((b.worst, b.late), (1, starts));
        assert_eq!(
            b.first_wait,
            [1, 1, usize::from(rule == Some(0)), 1, 1].map(Some)
        );
        let extra = if rule == Some(menu[chosen]) { fit } else { 0 };
        assert_eq!(costs[2] + daily.iter().sum::<u128>() + extra as u128, total);
    }
    let sparse: [u64; 5 * DAY] = std::array::from_fn(|t| u64::from(t % DAY == 0));
    assert_eq!(replay(&sparse, Some(0)).daily, [104; 5]);
    assert_eq!(replay(&sparse, None).daily, [106; 5]);
}
