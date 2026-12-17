//! Separate the reserve menu from the rule selecting a reserve.
pub(crate) mod adaptive;
#[cfg(test)]
mod cutoff;
pub(crate) mod derived;
mod lookbacks;
pub(crate) mod nasa;
pub(crate) mod reach;
#[cfg(test)]
#[path = "reserves/recurring.rs"]
mod recurring;
mod timing;

use super::throttle::{Cursor, LOOKS, STATIONS, band};
use crate::{DAY, Did, MOVES, Pool, WARM, step};
use std::fmt;

// All reserve comparisons share this physical day-one allowance, even if the menu changes.
const FIRST: u64 = 15;
const WIDE: [u64; 25] = integers(0);
const MIDDLE: [u64; 18] = integers(7);
const USAGE: &str = "usage: flux --reserves [time|lookbacks|--range LOW-HIGH] [PATH]";
const ARMS: [(&str, &str); 6] = [
    ("five", "lookback"),
    ("five", "daily"),
    ("0-24", "lookback"),
    ("0-24", "daily"),
    ("7-24", "daily"),
    ("zero", "held"),
];

const fn integers<const N: usize>(first: u64) -> [u64; N] {
    let mut menu = [0; N];
    let mut i = 0;
    while i < N {
        menu[i] = first + i as u64;
        i += 1;
    }
    menu
}

pub(super) fn helios() -> Result<Vec<u64>, String> {
    super::recording::counts(super::recording::HELIOS)
}

fn reserve_range(spec: &str) -> Option<Vec<u64>> {
    let (low, high) = spec.split_once('-')?;
    let (low, high): (u64, u64) = (low.parse().ok()?, high.parse().ok()?);
    let len = usize::try_from(u128::from(high.checked_sub(low)?) + 1).ok()?;
    // The rolling prefix table must have a representable allocation layout.
    std::alloc::Layout::array::<u128>(len.checked_mul(DAY + 1)?).ok()?;
    let mut menu = Vec::new();
    menu.try_reserve_exact(len).ok()?;
    menu.extend(low..=high);
    Some(menu)
}

pub(crate) fn run(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<(), String> {
    let first = args.next();
    let mode = first.as_deref().and_then(std::ffi::OsStr::to_str);
    let timed = mode == Some("time");
    let windows = mode == Some("lookbacks");
    let menu = if mode == Some("--range") {
        Some(
            args.next()
                .as_deref()
                .and_then(std::ffi::OsStr::to_str)
                .and_then(reserve_range)
                .ok_or(USAGE)?,
        )
    } else {
        None
    };
    let path = if timed || windows || menu.is_some() {
        args.next()
    } else {
        first
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    if let Some(path) = path {
        let path = std::path::Path::new(&path);
        let counts = crate::read_counts(path)?;
        let minutes = counts.len();
        if minutes <= DAY {
            return Err(format!(
                "{}: {minutes} minutes; need {DAY} for day one and at least one to score",
                path.display()
            ));
        }
        println!(
            "Input: {}: {minutes} consecutive minutes; {DAY} for day one, {} scored before drain.",
            path.display(),
            minutes - DAY
        );
        let trace = (&*path.to_string_lossy(), counts.as_slice());
        if windows {
            lookbacks::report(&[trace]);
        } else {
            report([trace], timed, menu.as_deref());
        }
    } else {
        let google = crate::google_minutes()?;
        let earth = helios()?;
        let traces = [("Google", google.as_slice()), ("Helios", earth.as_slice())];
        if windows {
            lookbacks::report(&traces);
            lookbacks::week_pairs(&traces);
        } else {
            report(traces, timed, menu.as_deref());
        }
    }
    Ok(())
}

/// Opening state of the day being scored, plus its completed arrivals.
struct Daily {
    opening: Pool,
    trial: Pool,
    arrivals: Vec<u64>,
    from: usize,
    spare: u64,
}

impl Daily {
    fn new(warm: u64) -> Self {
        Self {
            opening: Pool::with_warmup(warm as usize),
            trial: Pool::with_warmup(warm as usize),
            arrivals: Vec::with_capacity(DAY),
            from: 0,
            spare: FIRST,
        }
    }

    #[cfg(test)]
    fn bill(&mut self, spare: u64, warm: u64, price: u64) -> u128 {
        self.trial.clone_from(&self.opening);
        self.arrivals
            .iter()
            .enumerate()
            .map(|(i, &jobs)| step(&mut self.trial, spare, warm, self.from + i, jobs).cost(price))
            .sum()
    }

    // For this unit-rent/unit-wait tariff each bill minus arrivals equals
    // waiting_before + (held - served) + price * moves, hence is nonnegative.
    // All candidates see the same arrivals. A later tie cannot replace the first.
    fn cutoff(&mut self, menu: &[u64], warm: u64, price: u64) -> (u64, usize) {
        let mut winner = menu[0];
        let mut best = u128::MAX;
        let mut steps = 0;
        'candidate: for &spare in menu {
            if best == 0 {
                break;
            }
            self.trial.clone_from(&self.opening);
            let mut excess = 0;
            for (i, &jobs) in self.arrivals.iter().enumerate() {
                let bill = step(&mut self.trial, spare, warm, self.from + i, jobs).cost(price);
                debug_assert!(bill >= u128::from(jobs));
                excess += bill - u128::from(jobs);
                if excess >= best {
                    steps += i + 1;
                    continue 'candidate;
                }
            }
            steps += self.arrivals.len();
            winner = spare;
            best = excess;
        }
        (winner, steps)
    }

    #[cfg(test)]
    fn exhaustive(&mut self, menu: &[u64], warm: u64, price: u64) -> u64 {
        *menu
            .iter()
            .min_by_key(|&&spare| self.bill(spare, warm, price))
            .unwrap()
    }

    fn choose<'a>(
        &mut self,
        menu: &[u64],
        previous: Option<u64>,
        opening: impl FnOnce() -> &'a Pool,
        warm: u64,
        price: u64,
    ) -> u64 {
        self.observe_day(previous, opening, |day| day.cutoff(menu, warm, price).0)
    }

    fn observe_day<'a>(
        &mut self,
        previous: Option<u64>,
        opening: impl FnOnce() -> &'a Pool,
        select: impl FnOnce(&mut Self) -> u64,
    ) -> u64 {
        if let Some(count) = previous {
            self.arrivals.push(count);
            if self.arrivals.len() == DAY {
                self.spare = select(self);
                self.arrivals.clear();
                self.from += DAY;
                self.opening.clone_from(opening());
            }
        }
        self.spare
    }
}

/// Run one carried pool. Day one learns but acts at the same physical reserve
/// in every arm. During drain the last reserve is kept; no new input is delivered.
fn replay(jobs: &[u64], warm: u64, recommend: impl FnMut(usize, Option<u64>, &Pool) -> u64) -> Did {
    recorded(jobs, warm, recommend, |_| {}).1
}

/// Report the headcount actually issued, including on day one and during drain.
fn recorded(
    jobs: &[u64],
    warm: u64,
    mut recommend: impl FnMut(usize, Option<u64>, &Pool) -> u64,
    mut issued: impl FnMut(u64),
) -> (Did, Did) {
    let mut pool = Pool::with_warmup(warm as usize);
    let mut day_one = Did::default();
    let mut service = Did::default();
    let mut previous = None;
    for (now, arriving) in jobs
        .iter()
        .copied()
        .map(Some)
        .chain(std::iter::repeat(None))
        .enumerate()
    {
        if arriving.is_none() && pool.waiting == 0 {
            break;
        }
        let spare = recommend(now, arriving.and(previous), &pool);
        let (spare, bill) = if now < DAY {
            (FIRST, &mut day_one)
        } else {
            (spare, &mut service)
        };
        pool.minute(band(spare), warm, now as u64, arriving.unwrap_or(0), bill);
        issued(pool.held);
        previous = arriving;
    }
    (day_one, service)
}

#[derive(Clone, Copy, Default)]
struct Score {
    service: Did,
    bill: u128,
    shadow_steps: usize,
}

impl Score {
    fn new(service: Did, price: u64, shadow_steps: usize) -> Self {
        Self {
            bill: service.paid + service.waited + u128::from(price) * service.moved(),
            service,
            shadow_steps,
        }
    }

    fn add(&mut self, other: Self) {
        self.service = self.service.then(other.service);
        self.bill += other.bill;
        self.shadow_steps += other.shadow_steps;
    }
}

impl fmt::Display for Score {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Did {
            paid,
            waited,
            started,
            stopped,
            ..
        } = self.service;
        write!(
            f,
            "{paid} | {waited} | {started} | {stopped} | {} | {}",
            self.bill, self.shadow_steps
        )
    }
}

struct Lookback {
    start: usize,
    shadow: Cursor,
    spare: u64,
}

impl Lookback {
    fn new(menu: &[u64], warm: u64) -> Self {
        Self {
            // The actual warm-up remains at 15. A shadow that must
            // choose from a menu without 15 starts at the nearest candidate.
            start: (0..menu.len())
                .min_by_key(|&i| menu[i].abs_diff(FIRST))
                .unwrap(),
            shadow: Cursor::with_stations(warm, menu.len()),
            spare: FIRST,
        }
    }

    fn choose(&mut self, menu: &[u64], previous: Option<u64>, warm: u64, price: u64) -> u64 {
        if let Some(count) = previous {
            self.shadow.observe_on(menu, self.start, count, warm, price);
            if self.shadow.now >= DAY {
                self.spare = menu[self.shadow.favoured_index()];
            }
        }
        self.spare
    }
}

fn lookback(jobs: &[u64], warm: u64, price: u64, menu: &[u64]) -> Score {
    let mut rule = Lookback::new(menu, warm);
    let service = replay(jobs, warm, |_, previous, _| {
        rule.choose(menu, previous, warm, price)
    });
    Score::new(service, price, rule.shadow.now * (menu.len() + LOOKS))
}

fn daily(jobs: &[u64], warm: u64, price: u64, menu: &[u64]) -> Score {
    let mut rule = Daily::new(warm);
    let service = replay(jobs, warm, |_, previous, pool| {
        rule.choose(menu, previous, || pool, warm, price)
    });
    // Historical logical work at one update per candidate-minute, not CPU or visited steps.
    Score::new(service, price, rule.from * menu.len())
}

fn fixed_run(jobs: &[u64], warm: u64, reserve: u64) -> Did {
    replay(jobs, warm, |_, _, _| reserve)
}

struct FixedReference<'a> {
    menu: &'a [u64],
    by_reserve: Vec<u128>,
    per_case: u128,
}

impl<'a> FixedReference<'a> {
    fn new(menu: &'a [u64]) -> Self {
        Self {
            menu,
            by_reserve: vec![0; menu.len()],
            per_case: 0,
        }
    }

    fn add(&mut self, runs: &[Did], price: u64) -> (u64, u128) {
        let (reserve, bill) = self
            .menu
            .iter()
            .copied()
            .zip(runs)
            .zip(&mut self.by_reserve)
            .map(|((reserve, &did), total)| {
                let bill = Score::new(did, price, 0).bill;
                *total += bill;
                (reserve, bill)
            })
            .min_by_key(|&(_, bill)| bill)
            .unwrap();
        self.per_case += bill;
        (reserve, bill)
    }

    fn best_single(&self) -> (u64, u128) {
        self.menu
            .iter()
            .copied()
            .zip(self.by_reserve.iter().copied())
            .min_by_key(|&(_, bill)| bill)
            .unwrap()
    }
}

fn edge_hit(reserve: u64, low: u64, high: u64) -> Option<&'static str> {
    match (reserve == low, reserve == high) {
        (true, true) => Some("both bounds"),
        (true, false) => Some("lower bound"),
        (false, true) => Some("upper bound"),
        (false, false) => None,
    }
}

fn report<const N: usize>(traces: [(&str, &[u64]); N], timed: bool, explicit: Option<&[u64]>) {
    if timed {
        return timing::print(&traces);
    }
    let wide = explicit.unwrap_or(&WIDE);
    let (low, high) = (wide[0], wide[wide.len() - 1]);
    let range_name = explicit.map(|_| format!("{low}-{high}"));
    let name = range_name.as_deref().unwrap_or("0-24");
    let mut arms = ARMS;
    arms[2].0 = name;
    arms[3].0 = name;
    let mut runs = Vec::with_capacity(wide.len());
    let mut totals = [[Score::default(); ARMS.len()]; N];
    println!("Day one at 15 spare, then each rule through drain; no forced retirement.");
    println!(
        "Trace | warm-up | move price | menu | selector | rent | waiting | starts | stops | bill | shadow steps"
    );
    for ((trace, jobs), total) in traces.into_iter().zip(&mut totals) {
        let mut fixed = FixedReference::new(wide);
        let mut comparisons = [[0usize; 3]; ARMS.len()];
        for warm in WARM {
            // Reprice each held trajectory four ways instead of replaying it.
            runs.clear();
            runs.extend(wide.iter().map(|&reserve| fixed_run(jobs, warm, reserve)));
            let zero = if low == 0 {
                runs[0]
            } else {
                fixed_run(jobs, warm, 0)
            };
            for price in MOVES {
                let (reserve, bill) = fixed.add(&runs, price);
                println!(
                    "{trace} | {warm} | {price} | best fixed {name}: reserve {reserve}, bill {bill}"
                );
                if let Some(edge) = explicit.and_then(|_| edge_hit(reserve, low, high)) {
                    println!(
                        "{trace} | {warm} | {price} | fixed {name} edge hit: {edge} ({reserve})"
                    );
                }
                let scores = [
                    lookback(jobs, warm, price, &STATIONS),
                    daily(jobs, warm, price, &STATIONS),
                    lookback(jobs, warm, price, wide),
                    daily(jobs, warm, price, wide),
                    daily(jobs, warm, price, &MIDDLE),
                    Score::new(zero, price, 0),
                ];
                for (((menu, rule), score), sum) in arms.into_iter().zip(scores).zip(&mut *total) {
                    println!("{trace} | {warm} | {price} | {menu} | {rule} | {score}");
                    sum.add(score);
                }
                for (counts, score) in comparisons.iter_mut().zip(scores) {
                    let index = match score.bill.cmp(&bill) {
                        std::cmp::Ordering::Less => 0,
                        std::cmp::Ordering::Equal => 1,
                        std::cmp::Ordering::Greater => 2,
                    };
                    counts[index] += 1;
                }
            }
        }
        let (reserve, single) = fixed.best_single();
        println!(
            "{trace} | fixed {name} in hindsight: per-case sum {}, single reserve {reserve} bill {single}",
            fixed.per_case
        );
        if let Some(edge) = explicit.and_then(|_| edge_hit(reserve, low, high)) {
            println!("{trace} | single fixed {name} edge hit: {edge} ({reserve})");
        }
        println!(
            "Trace | menu | selector | bill | waiting | less / same / more than per-case fixed {name}"
        );
        for (((menu, rule), score), [less, same, more]) in
            arms.into_iter().zip(total.iter()).zip(comparisons)
        {
            println!(
                "{trace} | {menu} | {rule} | {} | {} | {less} / {same} / {more}",
                score.bill, score.service.waited
            );
        }
    }
    println!("\nReserve matching: totals across all 16 cases");
    println!("Trace | menu | selector | rent | waiting | starts | stops | bill | shadow steps");
    for ((trace, _), total) in traces.into_iter().zip(totals) {
        for ((menu, rule), score) in arms.into_iter().zip(total) {
            println!("{trace} | {menu} | {rule} | {score}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Week, trials::ranking};

    // At the start of day three the last zero has reached the selector.
    fn quiet_opening(menu: &[u64], price: u64, first: [u64; 2]) -> (Lookback, Pool) {
        let mut rule = Lookback::new(menu, 0);
        let mut live = Pool::default();
        for t in 0..2 * DAY {
            let jobs = first.get(t).copied().unwrap_or(0);
            step(&mut live, rule.spare, 0, t, jobs);
            rule.choose(menu, Some(jobs), 0, price);
        }
        assert_eq!((rule.shadow.now, rule.spare), (2 * DAY, 0));
        assert_eq!(live, Pool::default());
        (rule, live)
    }

    #[test]
    fn losing_reserve_outlasts_the_longest_window() {
        let menu = [0, 32];
        for (opening, held, expected) in [([32, 12], 16, (32, 6, 0)), ([39, 8], 20, (0, 3, 3))] {
            let (mut rule, mut live) = quiet_opening(&menu, 1, opening);
            let (high, _) = rule.shadow.quiet_pair([120, 134, 134, 134, 134, 134]);
            assert_eq!((high.ready(), high.held, high.waiting), (held, held, 0));

            let t = rule.shadow.now;
            let low = step(&mut live, rule.spare, 0, t, 12);
            assert_eq!(low.cost(1), 18);
            let high = step(&mut high.clone(), 32, 0, t, 12);
            assert_eq!(high.cost(1), u128::from(held));
            let spare = rule.choose(&menu, Some(12), 0, 1);
            let next = step(&mut live, spare, 0, t + 1, 0);
            assert_eq!((spare, next.size, next.waiting), expected);
        }
    }

    #[test]
    fn losing_reserve_can_encode_a_byte_after_two_days() {
        const M: u64 = 1 << 19;
        let menu = [0, M];
        let v = |i: u64| M / 2 + 256 * i + (255 - i);
        let workers = |i| 2 * (M - v(i));
        let bill = u128::from(4 * M - 9);
        for i in 0..256 {
            let h = workers(i);
            let (mut rule, mut live) = quiet_opening(&menu, 0, [2 * h, 2 * v(i) - h]);
            let (high, prefix) = rule.shadow.quiet_pair([bill; LOOKS]);
            assert_eq!(prefix, bill);
            assert_eq!((high.ready(), high.held, high.waiting), (h, h, 0));
            let t = rule.shadow.now;

            // Fork just the two candidates: the elected one-minute rule cannot
            // change during the probe. Compare each h to itself and every smaller a.
            for a in (i..256).map(workers) {
                let mut upper = high.clone();
                let mut lower = Pool::default();
                let burst = 2 * (a - 1);
                let low = step(&mut lower, 0, 0, t, burst);
                assert_eq!(low.cost(0), step(&mut upper, M, 0, t, burst).cost(0));
                for jobs in [1, 2] {
                    let mut acting = lower.clone();
                    let low = step(&mut acting, 0, 0, t + 1, jobs);
                    let high = step(&mut upper.clone(), M, 0, t + 1, jobs);
                    let wins = high.cost(0) < low.cost(0);
                    assert_eq!(wins, jobs == 2 && h == a);
                    let issued = step(&mut acting, menu[usize::from(wins)], 0, t + 2, 0);
                    let expected = if wins { a / 2 + 1 } else { a.div_ceil(4) };
                    assert_eq!(issued.size, expected);
                }
            }

            // No first backlog: a large second count alone cannot make high win.
            for x in [0, 1] {
                let mut probe = Lookback {
                    shadow: rule.shadow.clone(),
                    ..rule
                };
                assert_eq!(probe.choose(&menu, Some(x), 0, 0), 0);
                assert_eq!(probe.choose(&menu, Some(h + 1), 0, 0), 0);
            }

            // At a's first possible split, one fewer job ties. The next
            // larger h still loses. Test both ends of the horizon range.
            for a in (i..=(i + 1).min(255)).map(workers) {
                for (cap, n) in [(2 * (a + 1) / 3, 2), (a / 2 + 1, 19)] {
                    crossing(&rule, menu, h, a, cap, n);
                }
                if a == workers(255) {
                    crossing(&rule, menu, h, a, 200_000, 6);
                }
            }

            // Even after another election, the next smaller cap never
            // makes high competitive. Check every window, not just its winner.
            if i == 255 {
                let mut shadow = rule.shadow.clone();
                for _ in 0..=DAY {
                    shadow.observe_on(&menu, rule.start, h / 2, 0, 0);
                    for k in 0..LOOKS {
                        assert_eq!(shadow.favoured_for_rule(k), 0);
                    }
                }
                assert_eq!(shadow.first_pool().waiting, h / 2 - 1);
            }

            // The full selector must actually issue the distinguishing command.
            let burst = 2 * (h - 1);
            step(&mut live, rule.spare, 0, t, burst);
            assert_eq!(rule.choose(&menu, Some(burst), 0, 0), 0);
            step(&mut live, rule.spare, 0, t + 1, 2);
            assert_eq!(rule.choose(&menu, Some(2), 0, 0), M);
            assert_eq!(step(&mut live, rule.spare, 0, t + 2, 0).size, h / 2 + 1);
        }
    }

    fn crossing(rule: &Lookback, menu: [u64; 2], h: u64, a: u64, cap: u64, n: usize) {
        let mut probe = Lookback {
            shadow: rule.shadow.clone(),
            ..*rule
        };
        let mut live = Pool::default();
        for t in 1..n {
            let low = step(&mut live, 0, 0, probe.shadow.now, cap);
            let ceiling = 2 * cap - cap.div_ceil(1 << (t - 1));
            assert_eq!(low.cost(0), u128::from(ceiling));
            assert!(ceiling <= a);
            assert_eq!(probe.choose(&menu, Some(cap), 0, 0), 0);
        }
        let tie = a - live.waiting;
        assert!(tie < cap);
        let t = probe.shadow.now;
        for jobs in [tie, tie + 1] {
            let mut fork = Lookback {
                shadow: probe.shadow.clone(),
                ..probe
            };
            let spare = fork.choose(&menu, Some(jobs), 0, 0);
            let mut pool = live.clone();
            let low = step(&mut pool, 0, 0, t, jobs);
            let wins = jobs > tie && h == a;
            let cheapest = low.cost(0).min(h.into());
            assert_eq!(fork.shadow.cheapest_since(t), (usize::from(wins), cheapest));
            assert_eq!(spare, if wins { menu[1] } else { 0 });
            let issued = step(&mut pool, spare, 0, t + 1, 0);
            assert_eq!(issued.size, if wins { a / 2 + 1 } else { a.div_ceil(4) });
        }
    }

    #[test]
    #[ignore = "requires the prepared Google and Helios recordings"]
    fn dense_fixed_reserve_bills_use_the_common_day_one_and_drain() {
        for (jobs, expected) in [
            (crate::google_minutes().unwrap(), 3_796_900),
            (helios().unwrap(), 566_586),
        ] {
            let mut fixed = FixedReference::new(&WIDE);
            for warm in WARM {
                let runs = WIDE.map(|reserve| fixed_run(&jobs, warm, reserve));
                for price in MOVES {
                    fixed.add(&runs, price);
                }
            }
            assert_eq!(fixed.per_case, expected);
        }
    }

    #[test]
    fn explicit_menu_reports_a_fixed_winner_at_its_upper_bound() {
        let mut jobs = vec![0; DAY + 4];
        jobs[DAY..].copy_from_slice(&[12, 0, 12, 0]);
        let menu = reserve_range("1-3").unwrap();
        let mut fixed = FixedReference::new(&menu);
        let runs: Vec<_> = menu.iter().map(|&n| fixed_run(&jobs, 0, n)).collect();
        let (winner, bill) = fixed.add(&runs, 16);
        assert_eq!(winner, 3);
        assert_eq!(fixed.best_single(), (winner, bill));
        assert_eq!(edge_hit(winner, menu[0], menu[2]), Some("upper bound"));
    }

    #[test]
    fn original_five_reproduce_every_unattended_bill() {
        for jobs in [vec![15; DAY + 1], crate::tests::stimulus(2 * DAY)] {
            for warm in WARM {
                let week = Week::new(warm, &jobs, &[]);
                for price in MOVES {
                    assert_eq!(
                        lookback(&jobs, warm, price, &STATIONS).bill,
                        ranking::case(&week, price).chosen,
                        "warm-up {warm}, move price {price}"
                    );
                }
            }
        }
    }

    #[test]
    fn morning_uses_only_the_completed_day_and_starts_at_the_same_reserve() {
        let mut jobs = vec![0; DAY + 2];
        jobs[0] = 20;
        for today in [0, 1_000] {
            jobs[DAY] = today;
            jobs[DAY + 1] = today;
            let mut rule = Daily::new(0);
            replay(&jobs, 0, |now, previous, pool| {
                // Even an always-zero recommendation cannot change day one's
                // physical spare of 15: after the burst ten idle workers remain.
                let spare = rule.choose(&WIDE, previous, || pool, 0, 0);
                if now == DAY {
                    assert_eq!((pool.held, pool.waiting, spare), (10, 0, 0));
                }
                if now < DAY { 0 } else { spare }
            });
        }
    }

    #[test]
    fn yesterday_starts_with_the_real_backlog_and_warming_workers() {
        let mut jobs = vec![0; DAY + 1];
        jobs[DAY - 1] = 4;
        let mut rule = Daily::new(2);
        replay(&jobs, 2, |now, previous, pool| {
            let spare = rule.choose(&WIDE, previous, || pool, 2, 0);
            if now == DAY {
                // A zero-arrival tick at that opening holds two workers, neither ready,
                // and all four jobs still wait. An all-ready or empty replay differs.
                rule.arrivals.push(0);
                assert_eq!(rule.bill(0, 2, 0), 6);
                rule.opening.reseat(2, 4);
                assert_eq!(rule.bill(0, 2, 0), 4);
                rule.opening.reseat(0, 0);
                assert_eq!(rule.bill(0, 2, 0), 0);
                rule.arrivals.clear();
            }
            spare
        });
    }

    #[test]
    fn the_last_arrival_pays_for_its_warmup_and_drain_without_retirement() {
        let mut jobs = vec![0; DAY + 1];
        jobs[DAY] = 1;
        let score = daily(&jobs, 2, 4, &WIDE);
        let Did {
            paid,
            waited,
            started,
            stopped,
            ..
        } = score.service;
        assert_eq!(
            (paid, waited, started, stopped, score.bill),
            (3, 2, 1, 0, 9)
        );
    }
}
