//! Same menu, bills and direct scan in both arms. Only the physical step differs.
use super::*;
use crate::trials::cpu_us;
use std::hint::black_box;

fn unchanged(pool: &Pool, spare: u64, jobs: u64) -> bool {
    let h = pool.held;
    pool.waiting == 0
        && pool.ready() == h
        && jobs <= h
        && h.saturating_sub(spare) <= jobs.div_ceil(crate::HORIZON)
}

fn run<const SKIP: bool>(
    jobs: &[u64],
    menu: &[u64],
    warm: u64,
    price: u64,
    mut check: impl FnMut(&Derived, [usize; LOOKS], u64),
) -> (Score, usize) {
    let mut rule = initial(menu, warm, price);
    let mut choices = [0; LOOKS];
    let mut skipped = 0;
    let service = replay(jobs, warm, |_, previous, _| {
        let Some(x) = previous else { return rule.spare };
        // Newly opened entries tie the old top on past costs. None can displace
        // an earlier winner. Only after billing do we need another scan.
        open(&mut rule, menu, x);
        let mut bill = |pool: &mut Pool, spare| {
            if SKIP && unchanged(pool, spare, x) {
                skipped += 1;
                u128::from(pool.held)
            } else {
                step(pool, spare, warm, rule.now, x).cost(price)
            }
        };
        rule.selector
            .observe(|i, pool| bill(pool, menu[choices[i]]));
        for rung in &mut rule.rungs {
            let cost = bill(&mut rung.pool, rung.reserve);
            rung.record(cost);
        }
        rule.online += rule.rungs.len() + LOOKS;
        rule.now += 1;
        if rule.now.is_multiple_of(DAY) {
            rule.selector.renew();
        }
        choices = rule.choices(std::array::from_fn(|i| i));
        if rule.now >= DAY {
            rule.spare = menu[choices[rule.selector.rule]];
        }
        check(&rule, choices, x);
        rule.spare
    });
    (Score::new(service, price, rule.online), skipped)
}

fn verify(jobs: &[u64], menu: &[u64], warm: u64, price: u64) -> (Score, usize) {
    let mut ordinary = initial(menu, warm, price);
    let mut eager = Lookback::new(menu, warm);
    let (score, skipped) = run::<true>(jobs, menu, warm, price, |rule, choices, x| {
        open(&mut ordinary, menu, x);
        ordinary.online += ordinary.advance_count(x, |_| {});
        for (a, b) in rule.rungs.iter().zip(&ordinary.rungs) {
            assert_eq!(a.pool, b.pool);
            let end = rule.now % (DAY + 1);
            assert_eq!(a.prefix[end], b.prefix[end]);
        }
        assert_eq!(rule.spare, eager.choose(menu, Some(x), warm, price));
        assert_eq!(rule.selector.rule, eager.shadow.lookback_index());
        for (i, choice) in choices.into_iter().enumerate() {
            assert_eq!(choice, eager.shadow.favoured_for_rule(i));
        }
    });
    let (control, avoided) = run::<false>(jobs, menu, warm, price, |_, _, _| {});
    assert_eq!(avoided, 0);
    assert_eq!(score.shadow_steps, ordinary.online);
    assert_eq!(score.shadow_steps, control.shadow_steps);
    assert_eq!(score.service, control.service);
    assert_eq!(score.service, lookback(jobs, warm, price, menu).service);
    (score, skipped)
}

#[test]
fn quiet_minute_needs_ready_workers_and_no_backlog() {
    let mut pool = Pool::default();
    pool.reseat(10, 0);
    for (jobs, skip, bill) in [
        (6, false, 10),
        (7, true, 10),
        (10, true, 10),
        (11, false, 11),
    ] {
        let mut actual = pool.clone();
        assert_eq!(unchanged(&pool, 6, jobs), skip);
        assert_eq!(step(&mut actual, 6, 0, 0, jobs).cost(1), bill);
        assert_eq!(actual == pool, skip);
    }
    pool.reseat(10, 1);
    assert!(!unchanged(&pool, 6, 10));
    pool.reseat(5, 0);
    for (t, jobs) in [11, 0, 0].into_iter().enumerate() {
        step(&mut pool, 6, 3, t, jobs);
    }
    assert_eq!((pool.held, pool.ready(), pool.waiting), (6, 5, 0));
    assert!(!unchanged(&pool, 6, 0));
}

#[test]
fn quiet_minute_still_charges_the_losing_reserve() {
    let mut jobs = vec![0; 2 * DAY + 2];
    jobs[2 * DAY] = 12;
    for (first, waiting) in [([32, 12], 6), ([39, 8], 10)] {
        jobs[..2].copy_from_slice(&first);
        let (score, skipped) = verify(&jobs, &[0, 32], 0, 1);
        assert!(skipped > 0);
        assert_eq!(score.service.waited, waiting);
    }
}

fn paired_cpu(tapes: &[(&str, Vec<u64>)], menu: &[u64]) {
    if cpu_us().is_none() {
        println!("Process CPU unavailable; no timing claim.");
        return;
    }
    let time = |guarded| {
        let start = cpu_us().unwrap();
        for (_, jobs) in tapes {
            black_box(if guarded {
                run::<true>(jobs, menu, 3, 4, |_, _, _| {})
            } else {
                run::<false>(jobs, menu, 3, 4, |_, _, _| {})
            });
        }
        cpu_us().unwrap() - start
    };
    let mut differences = [0; 8];
    for (i, delta) in differences.iter_mut().enumerate() {
        let first = i % 2 == 0;
        let a = time(first);
        let b = time(!first);
        let d = i128::from(a) - i128::from(b);
        *delta = if first { d } else { -d };
    }
    differences.sort_unstable();
    println!(
        "guarded minus ordinary CPU us, paired median {}, range {:?}",
        (differences[3] + differences[4]) as f64 / 2.,
        differences[0]..=differences[7]
    );
}

#[test]
#[ignore = "recorded weeks and paired process CPU; run alone in release"]
fn quiet_minute_replay() {
    let menu = powers();
    let weeks = recordings();
    let mut totals = Score::default();
    let mut saved = 0;
    for (_, jobs) in &weeks {
        for warm in WARM {
            for price in MOVES {
                let (score, skipped) = verify(jobs, &menu, warm, price);
                totals.add(score);
                saved += skipped;
            }
        }
    }
    println!(
        "recorded: {} logical, {saved} skipped, {} ordinary calls, bill {}, waiting {}",
        totals.shadow_steps,
        totals.shadow_steps - saved,
        totals.bill,
        totals.service.waited
    );
    paired_cpu(&weeks, &menu);
    let busy = (1..=7 * DAY).map(|i| 1000 * i as u64).collect::<Vec<_>>();
    let (score, skipped) = verify(&busy, &menu, 3, 4);
    assert_eq!(skipped, 0);
    println!("rising: {} logical, {skipped} skipped", score.shadow_steps);
    paired_cpu(&[("rising", busy)], &menu);
}
