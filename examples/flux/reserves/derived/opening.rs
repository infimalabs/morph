//! Compare first-clamp opening with the ordinary eager selector, not a forecast of demand.
use super::super::{Lookback, helios};
use super::*;

mod quiet;
mod suffix;

fn open(rule: &mut Derived, menu: &[u64], count: u64) -> usize {
    let first = rule.rungs.len();
    expand(&mut rule.rungs, menu, count);
    rule.live.extend(first..rule.rungs.len());
    rule.ladder.extend(first..rule.rungs.len());
    rule.rungs.len() - first
}

fn expand(rungs: &mut Vec<Rung>, menu: &[u64], count: u64) {
    let first = rungs.len();
    let top = &rungs[first - 1];
    let low = (top.pool.waiting + count).div_ceil(crate::HORIZON);
    let needed = top.pool.held.saturating_sub(low);
    while rungs.len() < menu.len() && menu[rungs.len() - 1] < needed {
        let source = &rungs[first - 1];
        rungs.push(Rung {
            reserve: menu[rungs.len()],
            pool: source.pool.clone(),
            seen: source.seen,
            prefix: source.prefix.clone(),
        });
    }
}

#[derive(Default)]
struct Work {
    eager: usize,
    copies: usize,
    burst: usize,
}

fn initial(menu: &[u64], warm: u64, price: u64) -> Derived {
    let mut rule = Derived::new(Placement::Cubic, Moves::Hold, warm, price);
    rule.rung(menu[0]);
    rule.ladder.push(0);
    rule.live.push(0);
    rule
}

fn expanding(jobs: &[u64], menu: &[u64], warm: u64, price: u64, work: &mut Work) -> Score {
    let mut rule = initial(menu, warm, price);
    // Only the verifier retains the decisions. Expansion reads one completed count.
    let mut decisions = Vec::with_capacity(jobs.len());
    let service = replay(jobs, warm, |_, previous, _| {
        if let Some(count) = previous {
            let added = open(&mut rule, menu, count);
            work.burst = work.burst.max(added);
            rule.online += rule.advance_count(count, |_| {});
            if rule.now >= DAY {
                rule.spare = rule.chosen_reserve();
            }
        }
        decisions.push((rule.selector.rule, rule.spare));
        rule.spare
    });
    work.eager += (rule.rungs() + LOOKS) * rule.now;
    work.copies += rule.rungs() - 1;

    // An additional unopened entry must never win, even on a tie.
    let full = &menu[..(rule.rungs() + 1).min(menu.len())];
    let mut eager = Lookback::new(full, warm);
    let mut expected = decisions.into_iter();
    let check = replay(jobs, warm, |_, previous, _| {
        let spare = eager.choose(full, previous, warm, price);
        assert_eq!(
            expected.next(),
            Some((eager.shadow.lookback_index(), spare))
        );
        spare
    });
    assert!(expected.next().is_none());
    assert_eq!(service, check);
    Score::new(service, price, rule.online)
}

#[test]
fn reserve_opening_copies_before_the_clamp_not_after_it() {
    let menu = [0, 1, 2, 4, 8, 16];
    let mut rule = initial(&menu, 0, 1);
    // After the second count the top has eight workers and eight waiting.
    for (count, added) in [(16, 0), (8, 0), (0, 3), (0, 1)] {
        assert_eq!(open(&mut rule, &menu, count), added);
        rule.advance_count(count, |_| {});
    }
    // The smaller reserves still had 4, 3 and 2 jobs to clear, respectively.
    let held: Vec<_> = rule.rungs.iter().map(|r| r.pool.held).collect();
    assert_eq!(held, [2, 3, 3, 4, 8]);
    assert_eq!(rule.rungs[4].cost_between(0, 4), 16 + 8 + 16 + 8 + 8);

    let mut jobs = vec![0; 2 * DAY + 10];
    let mut work = Work::default();
    let quiet = expanding(&jobs, &menu, 3, 4, &mut work);
    assert_eq!((quiet.bill, work.copies), (0, 0));
    jobs[DAY + 1] = 200;
    jobs[DAY + 2] = 300;
    *jobs.last_mut().unwrap() = 500;
    for warm in WARM {
        let mut work = Work::default();
        let result = expanding(&jobs, &menu, warm, 4, &mut work);
        assert_eq!(work.copies, menu.len() - 1);
        assert!(work.burst > 1 && result.shadow_steps < work.eager);
        assert!(result.service.waited > 0);
    }
}

fn compare(name: &str, jobs: &[u64], grid: &[u64], work: &mut Work) -> [Arm; 4] {
    let through = grid.partition_point(|&x| x < 96);
    let peak = jobs[..DAY].iter().max().unwrap();
    let mut five: Vec<u64> = (0..=4).map(|i| (peak * i + 2) / 4).collect();
    five.dedup();
    let mut totals = [Arm::default(); 4];
    for warm in WARM {
        for price in MOVES {
            totals[0]
                .score
                .add(expanding(jobs, grid, warm, price, work));
            // Peak is available only at midnight. Pricing its entire warm-up
            // replay gives the same selector then, not an earlier live choice.
            let controls = [&grid[..=through], &[0, 24, 48, 72, 96], &five];
            for (arm, menu) in totals[1..].iter_mut().zip(controls) {
                arm.score.add(lookback(jobs, warm, price, menu));
            }
        }
    }
    for (arm, total) in ["expand", "through 96", "wide five", "peak five"]
        .iter()
        .zip(totals)
    {
        let score = total.score;
        println!(
            "{name} {arm}: bill {}, waiting {}, steps {}, charged {}",
            score.bill,
            score.service.waited,
            score.shadow_steps,
            hundredths(total.charged())
        );
    }
    totals
}

fn powers() -> Vec<u64> {
    let mut grid = vec![0];
    grid.extend((0..23).map(|i| 1.5_f64.powi(i).round() as u64));
    grid.dedup();
    grid
}

fn recordings() -> [(&'static str, Vec<u64>); 7] {
    [
        ("Google", crate::google_minutes().unwrap()),
        ("Helios", helios().unwrap()),
        ("July 1", recording::counts(study::TRAIN).unwrap()),
        ("July 8", recording::counts(study::HOLDOUT).unwrap()),
        ("August 5", recording::counts(recording::AUGUST[0]).unwrap()),
        (
            "August 12",
            recording::counts(recording::AUGUST[1]).unwrap(),
        ),
        (
            "August 19",
            recording::counts(recording::AUGUST[2]).unwrap(),
        ),
    ]
}

#[test]
#[ignore = "cargo test --locked --offline --release --example flux reserve_opening -- --include-ignored --nocapture"]
fn reserve_opening_prices_range_and_copies() {
    let grid = powers();
    let weeks = recordings();
    let mut work = Work::default();
    let mut steps = 0;
    for (name, jobs) in &weeks {
        let [grow, fixed, _, _] = compare(name, jobs, &grid, &mut work);
        steps += grow.score.shadow_steps;
        if *name == "July 1" {
            assert!(grow.charged() > fixed.charged());
        }
        if *name == "July 8" {
            assert_eq!(grow.score.service.waited, 1_499_577);
            assert_eq!(fixed.score.service.waited, 1_834_131);
            assert!(grow.charged() < fixed.charged());
        }
    }
    println!(
        "recorded: {steps} vs {} eventual eager, {:.2}% saved, {} copies, peak {}",
        work.eager,
        100.0 * (work.eager - steps) as f64 / work.eager as f64,
        work.copies,
        work.burst
    );
    println!(
        "break-even bill per copy: {:.2}",
        (work.eager - steps) as f64 / (100 * work.copies) as f64
    );
    let earth = &weeks[1].1;
    let july = &weeks[3].1;
    let mut changed = july.clone();
    changed[..DAY].fill(0);
    let [grow, _, _, peak] = compare("silence", &changed, &grid, &mut Work::default());
    assert!(grow.charged() < peak.charged());
    changed[DAY / 2] = 1670;
    let mut spike = Work::default();
    compare("spike", &changed, &grid, &mut spike);
    println!("spike peak copies: {}", spike.burst);
    changed[..DAY].copy_from_slice(&earth[..DAY]);
    compare("Helios before July", &changed, &grid, &mut Work::default());
    changed[DAY..].copy_from_slice(&earth[DAY..]);
    changed[..DAY].copy_from_slice(&july[..DAY]);
    compare("July before Helios", &changed, &grid, &mut Work::default());
}
