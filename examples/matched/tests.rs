use super::plant::Size;
use super::pool::{Divide, Outcome, completed};
use super::rules::{Absorb, Rule};
use super::{
    DIVISIONS, POOLS, Run, STRICT, cheapest, divide, fixed, follow, judge, least, share, submits,
};

fn run(pool: u64, place: usize, paid: u128, waited: u128) -> Run {
    let out = Outcome {
        paid,
        waited,
        ..Outcome::default()
    };
    Run { pool, place, out }
}

#[test]
fn the_cheapest_run_is_the_least_paid_of_those_that_waited_no_more() {
    let runs = [
        run(3, 0, 30, 50),
        run(4, 5, 40, 20),
        run(4, 1, 40, 20),
        run(5, 0, 40, 10),
        run(2, 6, 20, 21),
        run(6, 2, 60, 0),
    ];
    // Waiting as much counts as waiting no more.
    assert_eq!(cheapest(&runs, DIVISIONS, 21), Some(runs[4]));
    // On a tie in paid the smaller pool, then the earlier place.
    assert_eq!(cheapest(&runs, DIVISIONS, 20), Some(runs[2]));
    assert_eq!(cheapest(&runs, 1, 20), Some(runs[3]));
    // Only the strict places when only those are allowed.
    assert_eq!(cheapest(&runs, STRICT.len(), 49), Some(runs[2]));
    assert_eq!(cheapest(&runs, STRICT.len(), 9), Some(runs[5]));
    assert_eq!(cheapest(&runs[..5], STRICT.len(), 9), None);
    assert_eq!(cheapest(&[], DIVISIONS, u128::MAX), None);
}

#[test]
fn a_share_is_rounded_to_the_nearest_tenth_of_a_percent() {
    assert_eq!(share(1, 3), 333);
    assert_eq!(share(2, 3), 667);
    assert_eq!(share(1, 1), 1_000);
    assert_eq!(share(1, 2_000), 1);
    assert_eq!(share(556_536, 272_484), 2_042);
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_runner_at_the_week_replay_s_fixed_size_gives_the_row_it_prints() {
    // The week replay prints, beside its carried rule at a warm-up of 3, a
    // fixed pool of 24 held to the soonest limit: 10082 minutes, 241968
    // paid, 334183 waited, 67518 moved.
    let held = Divide::Strict(Rule::Hold(Absorb::Soonest));
    let out = completed(Size::Fixed(24), 3, held, &submits()).unwrap();
    let printed = (out.ticks, out.paid, out.waited, out.moved, out.peak);
    assert_eq!(printed, (10_082, 241_968, 334_183, 67_518, 24));
}

#[test]
fn on_a_day_no_fixed_pool_that_waited_no_more_paid_less_than_the_one_chosen() {
    let day = &[vec![8, 0, 3, 0], vec![0, 8, 0, 3], vec![0; 4]];
    for warm in [0, 3, 10] {
        let table = fixed(warm, day);
        // Every pool under every strict rule ends, and some widths do.
        assert!(table.len() >= usize::try_from(POOLS).unwrap() * STRICT.len());
        for (horizon, slack) in [(warm + 1, 8), (1, 0), (16, 16)] {
            let ours = least(follow(horizon, slack), warm, day);
            for places in [STRICT.len(), DIVISIONS] {
                let allowed = table.iter().filter(|run| run.place < places);
                let mut enough = allowed.filter(|run| run.out.waited <= ours.out.waited);
                match cheapest(&table, places, ours.out.waited) {
                    Some(chosen) => {
                        assert!(chosen.place < places && chosen.out.waited <= ours.out.waited);
                        assert!(enough.all(|run| run.out.paid >= chosen.out.paid));
                    }
                    None => assert!(enough.next().is_none()),
                }
            }
        }
    }
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn with_no_warm_up_a_width_can_wait_less_than_the_undivided_following_pool() {
    // Not a floor: at a horizon and slack of 16 a pool held within 2 waited
    // less on the week than the same following pool left undivided, which
    // is what width 0 does.
    let arrivals = submits();
    let whole: Vec<Vec<u64>> = arrivals.iter().map(|row| vec![row.iter().sum()]).collect();
    let size = follow(16, 16);
    let one = completed(size, 0, divide(0), &whole).unwrap();
    let afresh = completed(size, 0, divide(STRICT.len()), &arrivals).unwrap();
    let within_2 = completed(size, 0, divide(STRICT.len() + 2), &arrivals).unwrap();
    assert_eq!((afresh.paid, afresh.waited), (one.paid, one.waited));
    assert_eq!((one.paid, one.waited), (175_907, 604_420));
    assert_eq!((within_2.paid, within_2.waited), (176_525, 599_212));
    assert!(
        within_2.waited < one.waited && within_2.paid > one.paid,
        "{one:?}"
    );
    assert_eq!(least(size, 0, &arrivals).out, within_2);
}

#[test]
fn a_width_and_a_fixed_pool_kept_from_one_day_are_judged_on_the_next() {
    // With no warm-up the carried rule takes a worker for each job waiting.
    // The day before brings 3 and 1 jobs in its one minute: the following
    // pool takes 4 workers and leaves nothing at every width, so width 0 is
    // kept. No fixed pool under 4 workers leaves nothing, and 4 divided 3
    // and 1 does, paying 4: it is kept. The next day brings 1 and 1: the
    // following pool takes 2 workers and pays 2; the fixed pool pays 4.
    let kept = judge(0, &[vec![3, 1]], &[vec![1, 1]]);
    let (ours, theirs) = (kept.ours.unwrap(), kept.theirs.unwrap());
    assert_eq!(kept.width, 0);
    assert_eq!(
        (ours.ticks, ours.paid, ours.waited, ours.peak),
        (1, 2, 0, 2)
    );
    assert_eq!((theirs.pool, theirs.place), (4, 0));
    let out = theirs.out;
    assert_eq!((out.ticks, out.paid, out.waited), (1, 4, 0));
    // More jobs in a minute than the largest fixed pool run can clear in
    // it: no fixed pool waited no more, and none is kept.
    let none = judge(0, &[vec![200, 0]], &[vec![1, 1]]);
    assert_eq!((none.width, none.ours, none.theirs), (0, kept.ours, None));
}
