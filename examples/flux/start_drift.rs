//! Estimating start time when a host changes speed within a recorded day.
use super::live_facts::{add_bands, checked, gap};
use super::thread_host::{Arm, CROWDED, Decide, Fresh, Host, INSTANT, SESSION, Starts};
use super::throttle::{DWELLS, Decision, STATIONS};
use crate::DAY;

fn step(t: usize) -> usize {
    if t < DAY + DAY / 2 { 3 } else { 10 }
}

fn pulse(t: usize) -> usize {
    if (DAY + DAY / 3..DAY + 2 * DAY / 3).contains(&t) {
        10
    } else {
        3
    }
}

fn ramp(t: usize) -> usize {
    3 + 7 * t.saturating_sub(DAY).min(DAY - 1) / (DAY - 1)
}

#[derive(Clone, Copy)]
enum Memory {
    All,
    Last,
    Ticks(usize),
}

fn estimator(told: u64, memory: Memory) -> impl FnMut(usize, Starts) -> u64 {
    let span = match memory {
        Memory::Ticks(span) => span,
        _ => 0,
    };
    let mut history = vec![(0, 0); span];
    move |t, s: Starts| {
        let (sum, count) = match memory {
            Memory::All => (s.ticks, s.count),
            Memory::Last => (s.last, u64::from(s.count != 0)),
            Memory::Ticks(span) => {
                // Difference of cumulative readings, so each completed start
                // counts once, not once per tick that reports its old value.
                let old = std::mem::replace(&mut history[t % span], (s.ticks, s.count));
                (s.ticks - old.0, s.count - old.1)
            }
        };
        if count != 0 {
            (2 * sum + count) / (2 * count)
        } else if s.count != 0 {
            s.last // no new completion in the window; retain the latest evidence
        } else {
            told
        }
    }
}

fn rule(told: u64, memory: Memory) -> Decide {
    let mut estimate = estimator(told, memory);
    let mut decision = Decision::new(told);
    Box::new(move |t, held, reading, s| {
        let warm = estimate(t, s);
        decision.tick(held, reading, warm, 0)
    })
}

fn hosts() -> [(&'static str, Host, u64); 7] {
    let drifting = |schedule: fn(usize) -> usize| Host {
        schedule: Some(schedule),
        ..SESSION
    };
    [
        ("steady 3", SESSION, 3),
        ("instant, told 0", INSTANT, 0),
        ("instant, told 3", INSTANT, 3),
        ("steady queued, one start/tick", CROWDED, 3),
        ("step 3 to 10 halfway", drifting(step), 3),
        ("3 to 10 to 3 at thirds", drifting(pulse), 3),
        ("ramp 3 to 10 over day two", drifting(ramp), 3),
    ]
}

fn measures() -> impl Iterator<Item = (String, Memory)> {
    [
        ("all starts".to_owned(), Memory::All),
        ("last start".to_owned(), Memory::Last),
    ]
    .into_iter()
    .chain(DWELLS.map(|w| {
        let unit = if w == 1 { "tick" } else { "ticks" };
        (format!("last {w} {unit}"), Memory::Ticks(w))
    }))
}

pub(crate) fn print(jobs: &[u64]) {
    let days = &jobs[..2 * DAY];
    let measures: Vec<_> = measures().collect();
    println!(
        "Numbers a caller set: 0. Same recorded days, on-time observations and work clock. A start keeps the duration in force when it begins. Windows are the rule's six existing lookbacks, in delivered ticks; an empty window takes the last completed start, no completions take the original estimate. Within a delivered batch, last means newest request."
    );
    let mut worst = vec![(f64::NEG_INFINITY, ""); measures.len()];
    for (name, host, told) in hosts() {
        let mut arms: Vec<Arm> = measures
            .iter()
            .map(|(label, memory)| {
                let m = *memory;
                (label.clone(), Box::new(move || rule(told, m)) as Fresh)
            })
            .collect();
        add_bands(&mut arms, None, 0);
        let runs = checked(days, 0, host, &arms, |_, arm| arm());
        let fixed: [u64; 2 * STATIONS.len()] =
            std::array::from_fn(|i| runs[measures.len() + i].bill());
        let best = *fixed.iter().min().unwrap();
        let all = runs[0].bill();
        println!(
            "{name}: fixed bills (five backlog, then five with arrivals due): {fixed:?}\n  measure | bill | best fixed | gap | change from all starts"
        );
        for (i, ((label, _), run)) in measures.iter().zip(&runs).enumerate() {
            let bill = run.bill();
            let over = gap(bill, best);
            let delta = i128::from(bill) - i128::from(all);
            println!(
                "  {label} | {bill} | {best} | {over:+.2}% | {delta:+}{}",
                if delta > 0 { " dearer" } else { "" }
            );
            if over > worst[i].0 {
                worst[i] = (over, name);
            }
        }
    }
    println!("Worst gap to the best fixed band over the seven hosts:");
    for ((label, _), (gap, name)) in measures.iter().zip(worst) {
        println!("  {label} | {gap:+.2}% | {name}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shop::Crew;
    use crate::trials::{
        live::{observe_queue, queued_bill, queued_cost},
        thread_host::{Clock, GRANT, live},
        throttle::{Cursor, Reading, SHADOWS, START, station},
    };
    use crate::{Minute, Tariff};

    // Parallel launches, delays 3 or 10. At the reading on tick t the
    // command at t has not yet cut the roster. Count a batch by its seats
    // above the previous size that survived every intervening cut.
    // Retain ten issued sizes and the baseline before the oldest.
    #[derive(Default)]
    struct Decoder {
        sizes: [u64; 11],
        slow: [bool; 10],
        starts: Starts,
    }

    impl Decoder {
        fn survivors(&self, t: usize, age: usize) -> u64 {
            let first = t + 11 - age;
            let floor = (first..t + 11).map(|i| self.sizes[i % 11]).min().unwrap();
            floor.saturating_sub(self.sizes[(first - 1) % 11])
        }

        fn read(&mut self, t: usize, count: u64) -> (u64, u64) {
            let long = if self.slow[t % 10] {
                self.survivors(t, 10)
            } else {
                0
            };
            let short = count - self.starts.count - long;
            let eligible = self.survivors(t, 3);
            assert!(short == 0 || short == eligible);
            self.slow[(t + 10 - 3) % 10] = eligible > short;
            self.starts.count = count;
            self.starts.ticks += 3 * short + 10 * long;
            if short + long > 0 {
                self.starts.last = if short > 0 { 3 } else { 10 };
            }
            (short, long)
        }
    }

    #[test]
    fn simultaneous_reports_and_a_cancelled_start() {
        let host = Host {
            schedule: Some(|t| if t == 0 { 10 } else { 3 }),
            ..SESSION
        };
        let mut decoder = Decoder::default();
        queued_cost(
            &[0; 11],
            0,
            host,
            |t, _, _, s| {
                let reports = decoder.read(t, s.count);
                assert_eq!(reports, if t == 10 { (2, 1) } else { (0, 0) });
                assert_eq!(
                    (decoder.starts.ticks, decoder.starts.last),
                    (s.ticks, s.last)
                );
                let n = match t {
                    1 | 2 => 2, // cut at 3, before the first possible report
                    7..=9 => 3,
                    _ => 1,
                };
                decoder.sizes[t % 11] = n;
                n
            },
            |_| {},
        );
    }

    #[test]
    fn when_to_hire_one_worker_early() {
        // A size is applied in full: eight seats fit the grant and no job
        // spans a tick. Charge from tick zero, including the pilot.
        fn trial(host: Host, due: usize, delay: usize, keep: Option<u64>) -> [u64; 3] {
            let mut jobs = [0; 8];
            jobs[due] = 8;
            let run = live(
                &jobs[..=due],
                delay,
                host,
                Clock::Work,
                |t, _, _, starts| match keep {
                    _ if t < due - 4 => u64::from(keep.is_some()),
                    Some(n) if t == due - 4 && starts.count != 0 => n,
                    _ => 8,
                },
            );
            assert_eq!(run.served, 8);
            let mut moves = 0;
            let mut held = 0;
            for &n in &run.sizes {
                moves += n.abs_diff(held);
                held = n;
            }
            let late = run.sizes.len() - (due + 1);
            [run.sizes.iter().sum(), moves, late as u64]
        }

        let hosts = [3, 4].map(|ticks| Host { ticks, ..SESSION });
        let calendar = hosts.map(|h| trial(h, 7, 0, None));
        let replace = hosts.map(|h| trial(h, 7, 0, Some(0)));
        let keep = hosts.map(|h| trial(h, 7, 0, Some(1)));
        // Rent, hires plus cuts, ticks needed after the promised tick.
        assert_eq!(calendar, [[40, 8, 0]; 2]);
        assert_eq!(replace, [[35, 10, 0], [43, 8, 0]]);
        assert_eq!(keep, [[36, 8, 0], [43, 8, 0]]);

        // One fast and one slow. Double prices to include the half-unit ties.
        let bill = |pair: [[u64; 3]; 2], movement: u64, report: u64| {
            pair.into_iter()
                .map(|[rent, moves, _]| 2 * rent + movement * moves + report)
                .sum::<u64>()
        };
        assert_eq!(bill(replace, 1, 0), bill(keep, 1, 0));
        assert_eq!(bill(replace, 4, 0), bill(calendar, 4, 0) + 4);
        assert_eq!(bill(keep, 4, 0) + 2, bill(calendar, 4, 0));
        assert_eq!(bill(keep, 4, 1), bill(calendar, 4, 0));

        for h in hosts {
            assert_eq!(trial(h, 7, 1, Some(0)), [43, 8, 0]);
            assert_eq!(trial(h, 6, 0, None), [40, 8, 0]);
            assert_eq!(trial(h, 6, 0, Some(0)), [42, 8, 0]);
        }
        let drift = Host {
            schedule: Some(|t| if t == 0 { 3 } else { 4 }),
            ..SESSION
        };
        assert_eq!(trial(drift, 7, 0, None), [40, 8, 0]);
        assert_eq!(trial(drift, 7, 0, Some(1)), [44, 8, 1]);
        assert_eq!(trial(drift, 7, 0, Some(0)), [43, 10, 1]);
    }

    #[test]
    fn which_completed_starts_survive_a_cut() {
        // One job arrives with the first reports. Cut to the oldest worker
        // and measure how many more ticks the job needs before it can run.
        fn cut<const N: usize>(sizes: [u64; N], delay: fn(usize) -> usize) -> ([u64; 3], usize) {
            let host = Host {
                schedule: Some(delay),
                ..SESSION
            };
            let mut jobs = [0; N];
            jobs[N - 1] = 1;
            let mut receipt = [0; 3];
            let run = live(&jobs, 0, host, Clock::Work, |t, _, _, s| {
                if t < N - 1 {
                    assert_eq!(s.count, 0);
                } else if t == N - 1 {
                    receipt = [s.count, s.ticks, s.last];
                }
                sizes.get(t).copied().unwrap_or(1)
            });
            assert_eq!(run.served, 1);
            (receipt, run.sizes.len() - N)
        }

        // Three delays: equal count, different sum.
        let sizes = [1, 2, 1];
        assert_eq!(cut(sizes, |_| 2), ([1, 2, 2], 0));
        assert_eq!(cut(sizes, |t| if t == 0 { 3 } else { 1 }), ([1, 1, 1], 1));

        // Four: 3 + 1 and 2 + 2 differ only in the newest report.
        let sizes = [1, 3, 4, 1];
        assert_eq!(cut(sizes, |t| [3, 4, 1][t % 3]), ([2, 4, 1], 0));
        assert_eq!(cut(sizes, |t| [4, 2, 4][t % 3]), ([2, 4, 2], 1));

        // Five: one common younger hire hides even that difference.
        let sizes = [1, 3, 4, 5, 1];
        assert_eq!(cut(sizes, |t| [4, 5, 2, 1][t % 4]), ([3, 7, 1], 0));
        assert_eq!(cut(sizes, |t| [5, 3, 5, 1][t % 4]), ([3, 7, 1], 1));
    }

    #[test]
    #[ignore = "release replay of the ten fixed bands and three observation plans"]
    fn which_fixed_band_can_the_receipts_certify() {
        let jobs = &crate::trials::reserves::helios().unwrap()[..2 * DAY];
        let host = Host {
            schedule: Some(shifted),
            ..SESSION
        };
        let mut arms = Vec::new();
        add_bands(&mut arms, None, 0);
        let mut groups = [0, 2, 3].map(|_| std::collections::BTreeMap::new());
        let mut worst = [0; 2 * STATIONS.len()];
        let mut path = Vec::new();
        for end in DAY + DAY / 3..=2 * DAY {
            END.set(end);
            let bills: [u64; 2 * STATIONS.len()] = std::array::from_fn(|i| {
                queued_cost(jobs, 0, host, arms[i].1(), |_| {}).iter().sum()
            });
            let winner = if (2622..=2623).contains(&end) { 5 } else { 1 };
            let best = bills[winner];
            for (i, cost) in bills.into_iter().enumerate() {
                assert!(i == winner || cost > best);
                if (2154..=2622).contains(&end) {
                    worst[i] = worst[i].max(cost - best);
                }
            }
            if end == 2621 || end == 2622 {
                assert_eq!(bills[1], 19731);
                assert_eq!(bills[5], if end == 2621 { 20080 } else { 19319 });
            }
            path.clear();
            for (table, paid) in groups.iter_mut().zip([0, 2, 3]) {
                let (length, record, charge) = band_receipts(jobs, host, paid, &mut path);
                if (2154..=2622).contains(&end) {
                    assert_eq!(charge, 18182 + paid as u64);
                }
                if paid == 3 {
                    let silent = |at| !record.iter().any(|&(t, _)| t == at);
                    assert_eq!(silent(2146), shifted(2143) == 10);
                    assert_eq!(silent(2624), shifted(2621) == 10);
                    assert_eq!(silent(2146) && silent(2624), winner == 5);
                }
                let (ends, winners) = table.entry((length, record)).or_insert((Vec::new(), 0u16));
                *winners |= 1 << winner;
                ends.push(end);
            }
        }
        assert_eq!((worst[1], worst[5]), (412, 453));
        assert_eq!(worst.iter().min(), Some(&412));
        for (table, paid) in groups.iter().zip([0, 2, 3]) {
            let mut mixed = table.values().filter(|(_, wins)| wins.count_ones() > 1);
            if paid < 3 {
                assert_eq!(table.len(), 17);
                assert!(mixed.next().unwrap().0.iter().copied().eq(2154..=2622));
            } else {
                assert_eq!(table.len(), 19);
            }
            assert!(mixed.next().is_none());
            println!(
                "{paid} extra worker-ticks: {} distinct records",
                table.len()
            );
        }
        assert_memory_tie(jobs, host);
    }

    fn band_receipts(
        jobs: &[u64],
        host: Host,
        paid: usize,
        path: &mut Vec<[u64; 3]>,
    ) -> (usize, Vec<(usize, u64)>, u64) {
        let mut decide = rule(3, Memory::All);
        let mut decoder = Decoder::default();
        let mut record = Vec::new();
        let mut charge = 0;
        let mut length = 0;
        observe_queue(
            jobs,
            0,
            host,
            |t, held, reading, s| {
                let mut n = decide(t, held, reading, s);
                if paid > 0 && (2621..=2621 + paid).contains(&t) {
                    n = if t == 2621 + paid { 7 } else { 8 };
                }
                let (short, long) = decoder.read(t, s.count);
                let reconstructed = (decoder.starts.ticks, decoder.starts.last);
                assert_eq!(reconstructed, (s.ticks, s.last));
                if short + long > 0 {
                    record.push((t, short + long));
                }
                decoder.sizes[t % 11] = n.min(GRANT);
                n
            },
            |_| {},
            |t, tick| {
                length += 1;
                if t >= DAY {
                    charge += tick.cost.iter().sum::<u64>();
                }
                if paid == 0 {
                    path.push(tick.cost);
                } else {
                    let mut expected = path[t];
                    expected[1] += u64::from((2621..2621 + paid).contains(&t));
                    assert_eq!(tick.cost, expected);
                }
            },
        );
        assert_eq!(length, path.len());
        (length, record, charge)
    }

    fn assert_memory_tie(jobs: &[u64], host: Host) {
        for (_, memory) in measures() {
            let transcript = |end| {
                END.set(end);
                let mut decide = rule(3, memory);
                let mut log = Vec::new();
                queued_cost(
                    jobs,
                    0,
                    host,
                    |t, held, r, s| {
                        let n = decide(t, held, r, s);
                        let r = r.unwrap();
                        if t == 2141 || t == 2621 {
                            assert!(n <= held);
                        }
                        log.push((held, r.waiting, r.previous, s.count, s.ticks, s.last, n));
                        n
                    },
                    |_| {},
                );
                log
            };
            assert_eq!(transcript(2621), transcript(2622));
        }
    }

    const THIRD: usize = DAY / 3;

    fn survey(widths: impl Iterator<Item = usize>) -> ([bool; DAY], Option<usize>) {
        let mut asks = [false; DAY];
        let mut end = 0;
        for width in widths {
            end += width;
            asks[end - 1] = true;
        }
        assert_eq!(end, 2 * THIRD);
        (asks, None)
    }

    fn calendar(outer: impl Fn(usize) -> bool) -> ([bool; DAY], Option<usize>) {
        let mut asks = [false; DAY];
        let mut pairs = 0;
        for j in 0..THIRD {
            if outer(j) {
                pairs += 1;
                asks[j] = true;
                asks[j + 2 * THIRD] = true;
            } else {
                asks[j + THIRD] = true;
            }
        }
        assert!(pairs > 0 && asks[THIRD]);
        (asks, Some(pairs))
    }

    #[test]
    #[ignore = "release replay of five surveys across all 961 slowdown placements"]
    fn locate_the_slowdown_before_choosing_a_band() {
        let widths = |hires: usize, rent: usize, blocks: usize| {
            (1..=blocks).map(move |i| {
                let mut k = hires - i;
                while 3 * i + k * (k + 5) / 2 > rent {
                    k -= 1;
                }
                k + 1
            })
        };
        // The gaps through sample K-5 must cover 951 starts. At rent 231
        // even 72 samples leave at least four starts through tick 957.
        assert_eq!(widths(44, 788, 39).sum::<usize>(), 950);
        assert_eq!(widths(75, 232, 70).sum::<usize>(), 950);
        assert_eq!(widths(77, 231, 72).sum::<usize>(), 954);

        let few = survey(widths(44, 789, 39).chain([4, 2, 1, 1, 1]));
        let cheap = survey(widths(76, 232, 71).chain([3, 1, 1]));
        let balanced = calendar(|j| (238..241).contains(&j));
        let short = calendar(|j| j % 7 >= 4);
        let early = calendar(|j| (221..224).contains(&j));
        let host = Host {
            schedule: Some(shifted),
            ..SESSION
        };
        for ((asks, pairs), deadline, expected) in [
            (few, DAY - 1, [44, 789, 37]),
            (cheap, DAY - 1, [76, 232, 19]),
            (balanced, DAY - 1, [483, 58099, 239]),
            (short, DAY - 1, [684, 2874, 4]),
            (early, 1186, [483, 58405, 256]),
        ] {
            let mut peak = [0; 3];
            let mut previous = [0; 1187];
            for x in 0..=2 * THIRD {
                let costs = survey_run(x, host, &asks, pairs, deadline, &mut previous);
                for (max, cost) in peak.iter_mut().zip(costs) {
                    *max = cost.max(*max);
                }
            }
            assert_eq!(peak, expected);
            println!("by {deadline}: max hires, rent, seats {peak:?}");
        }
    }

    fn survey_run(
        x: usize,
        host: Host,
        asks: &[bool; DAY],
        pairs: Option<usize>,
        deadline: usize,
        previous: &mut [u64],
    ) -> [u64; 3] {
        END.set(x + THIRD);
        let mut decoder = Decoder::default();
        let (mut low, mut release) = (0, 0);
        let mut scan = None;
        let mut slow = [0; 3];
        let mut first_middle = false;
        let (mut hires, mut rent, mut seats) = (0, 0, 0);
        observe_queue(
            &[0; DAY],
            0,
            host,
            |t, held, _, s| {
                if deadline == 1186 && t <= deadline {
                    if x == 703 {
                        previous[t] = s.count;
                    } else if x == 704 {
                        assert_eq!(s.count == previous[t], t < deadline);
                    }
                }
                let (fast, _) = decoder.read(t, s.count);
                if decoder.survivors(t, 3) != 0 {
                    assert!(t <= deadline);
                    let u = t - 3;
                    if pairs.is_some() {
                        if fast == 0 {
                            slow[u / THIRD] += 1;
                            first_middle |= u == THIRD;
                        }
                    } else if scan.is_some() {
                        low += usize::from(fast == 0);
                    } else if fast == 0 {
                        // Cancel even survey hires whose readings are pending.
                        release = 0;
                        scan = Some(low + THIRD..u + THIRD);
                    } else {
                        low = u + 1;
                    }
                }
                let hire = scan.as_ref().map_or(asks[t], |r| r.contains(&t));
                let n = if hire {
                    release = t + 3;
                    held + 1
                } else if t < release {
                    held
                } else {
                    0
                };
                assert!(n <= GRANT);
                decoder.sizes[t % 11] = n;
                n
            },
            |_| {},
            |_, tick| {
                hires += tick.started;
                let held = tick.cost[0] + tick.cost[1];
                rent += held;
                seats = seats.max(held);
            },
        );
        check_position(x, pairs, low, slow, first_middle);
        [hires, rent, seats]
    }

    fn check_position(
        x: usize,
        pairs: Option<usize>,
        low: usize,
        slow: [usize; 3],
        first_middle: bool,
    ) {
        let [left, middle, right] = slow;
        if let Some(a) = pairs
            && matches!(x, 479 | 481)
        {
            assert_eq!(slow, [0, THIRD - a - 1, 0]);
            assert_eq!(first_middle, x == 479);
        }
        let found = match pairs {
            None => low,
            Some(a) if left > 0 || first_middle => a - left + middle,
            Some(a) => 2 * THIRD - a - middle + right,
        };
        assert_eq!(found, x);
    }

    #[test]
    fn later_short_start_is_reported_before_older_long_start() {
        let host = Host {
            schedule: Some(|t| if t == 0 { 5 } else { 1 }),
            ..SESSION
        };
        let decide = |t: usize, _, _, s: Starts| {
            match t {
                2 => assert_eq!((s.count, s.ticks, s.last), (1, 1, 1)),
                5 => assert_eq!((s.count, s.ticks, s.last), (2, 6, 5)),
                _ => (),
            }
            if t == 0 { 1 } else { 2 }
        };
        let jobs = [0; 7];
        let run = live(&jobs, 0, host, Clock::Work, decide);
        assert_eq!(
            (run.started.count, run.started.ticks, run.started.last),
            (2, 6, 5)
        );
        queued_bill(&jobs, 0, host, Box::new(decide));
    }

    #[test]
    fn cutting_at_maturity_can_keep_a_different_worker() {
        fn overtaking(t: usize) -> usize {
            if t == 0 { 4 } else { 2 }
        }
        let drift = Some(overtaking as fn(usize) -> usize);
        for (schedule, cut, expected) in [(drift, 3, [0, 1]), (drift, 2, [0, 0]), (None, 3, [0, 0])]
        {
            let host = Host {
                schedule,
                ticks: 4,
                ..SESSION
            };
            let mut crew = Crew::default();
            observe_queue(
                &[0, 0, 0, 1],
                0,
                host,
                |t, _, _, _| if (1..cut).contains(&t) { 2 } else { 1 },
                |_| {},
                |t, tick| {
                    let [ready, warming, _] = tick.cost;
                    let kept = crew.hold(ready + warming, t as u64, host.ready_at(t) as u64);
                    if t == 3 {
                        assert_eq!([ready, kept], expected);
                    } else {
                        assert_eq!(ready, kept);
                    }
                },
            );
        }
    }

    // One predicted date per seat, in hire order. Shadows still assume
    // immediate launch, even on the host that queues starts.
    #[derive(Default)]
    struct Hires {
        dates: Vec<u64>,
        waiting: u64,
    }

    impl Hires {
        fn step(&mut self, spare: u64, t: u64, jobs: u64, warm: u64) -> Minute {
            self.waiting += jobs;
            let old = self.dates.len() as u64;
            let held = station(spare, old, self.waiting);
            self.dates.resize(held as usize, t + warm);
            let ready = self.dates.iter().filter(|&&due| due <= t).count() as u64;
            self.waiting = self.waiting.saturating_sub(ready);
            Minute {
                size: held,
                waiting: self.waiting,
                moved: held.abs_diff(old),
            }
        }
    }

    #[derive(Clone, Copy)]
    enum Cut {
        ReadyFirst,
        NewestFirst,
    }

    // The price and cut apply to the eleven shadows, never the physical
    // host. Report the chosen allowance and the size the host actually took.
    fn estimated_cost(
        jobs: &[u64],
        host: Host,
        told: u64,
        memory: Memory,
        tariff: Tariff,
        cut: Cut,
        mut applied: impl FnMut(u64, u64),
    ) -> ([u64; 3], usize) {
        let mut estimate = estimator(told, memory);
        let mut cursor = Cursor::new(told);
        let mut hires: [Hires; SHADOWS] = std::array::from_fn(|_| Hires::default());
        let spare = std::cell::Cell::new(STATIONS[START]);
        let mut changes = 0;
        let bill = queued_cost(
            jobs,
            0,
            host,
            |t, held, reading, starts| {
                let r = reading.unwrap(); // on-time readings
                let warm = estimate(t, starts);
                if let Some(jobs) = r.previous {
                    let now = cursor.now;
                    cursor.settle(|i, pool, choice| {
                        let s = STATIONS[choice];
                        let ready = crate::step(pool, s, warm, now, jobs).cost(tariff);
                        if matches!(cut, Cut::ReadyFirst) {
                            return ready;
                        }
                        // Compare on the same allowances; only the hire-order
                        // bill enters the rankings in this arm.
                        let paid = hires[i].step(s, now as u64, jobs, warm).cost(tariff);
                        changes += usize::from(ready != paid);
                        paid
                    });
                    if cursor.now >= DAY {
                        spare.set(cursor.favoured());
                    }
                }
                station(spare.get(), held, r.waiting)
            },
            |size| applied(spare.get(), size),
        );
        (bill, changes)
    }

    #[test]
    #[ignore = "requires the prepared Google recording"]
    fn estimated_starts_with_newest_hire_cut_first() {
        let jobs = &crate::google_minutes().unwrap()[..2 * DAY];
        let measures: Vec<_> = measures().collect();
        for (name, host, told) in hosts() {
            let mut scores = Vec::with_capacity(measures.len());
            for (label, memory) in &measures {
                let memory = *memory;
                let (bill, sizes) = queued_bill(jobs, 0, host, rule(told, memory));
                let mut sizes = sizes.into_iter();
                let mut changed = 0;
                let (matched, shadow_changes) = estimated_cost(
                    jobs,
                    host,
                    told,
                    memory,
                    0.into(),
                    Cut::NewestFirst,
                    |_, n| changed += usize::from(sizes.next() != Some(n)),
                );
                changed += sizes.len();
                let short = matches!(memory, Memory::Last | Memory::Ticks(1 | 5 | 15));
                if host.at_once == 1 && short {
                    assert_eq!(changed, 53);
                    assert_eq!(bill[0] + bill[1], matched[0] + matched[1] + 17);
                    assert_eq!(bill[2], matched[2] + 35);
                } else {
                    // A different shadow bill need not reach the live pool.
                    if host.at_once == 1 && matches!(memory, Memory::Ticks(60)) {
                        assert!(shadow_changes > 0);
                    }
                    assert_eq!(changed, 0, "{name}, {label}");
                    assert_eq!(matched, bill, "{name}, {label}");
                }
                let before = bill.iter().sum::<u64>();
                let after = matched.iter().sum::<u64>();
                for &(old, new) in &scores {
                    assert_eq!(before.cmp(&old), after.cmp(&new), "{name}, {label}");
                }
                scores.push((before, after));
                println!(
                    "{name}, {label}: {shadow_changes} shadow bills, {changed} sizes changed; \
                     {before} -> {after} (wait {} -> {})",
                    bill[2], matched[2]
                );
            }
        }
    }

    #[test]
    #[ignore = "requires the prepared Google recording"]
    fn repricing_estimates_is_not_reranking_them() {
        let jobs = &crate::google_minutes().unwrap()[..2 * DAY];
        let price = Tariff {
            paid: 2,
            waited: 3,
            moved: 0,
        };
        let replay = |cut, tariff| {
            let mut path = Vec::with_capacity(jobs.len());
            let [all, short] = [Memory::All, Memory::Ticks(15)].map(|memory| {
                let ([ready, warming, wait], _) =
                    estimated_cost(jobs, CROWDED, 3, memory, tariff, cut, |spare, size| {
                        if matches!(memory, Memory::Ticks(_)) {
                            path.push([spare, size]);
                        }
                    });
                [ready + warming, wait]
            });
            (all, short, path)
        };
        let [crew, hires] = [Cut::ReadyFirst, Cut::NewestFirst]
            .map(|cut| [0.into(), price].map(|tariff| replay(cut, tariff)));
        let gap = |all: [u64; 2], short: [u64; 2], rent: i64, wait: i64| {
            rent * (short[0] as i64 - all[0] as i64) + wait * (short[1] as i64 - all[1] as i64)
        };
        let [(all, short, original), (new_all, new_short, revised)] = crew;
        let [(base, matched, ordered), (again, other, reordered)] = hires;
        assert_eq!(all, base);
        assert_eq!(gap(all, short, 346, 556), 0);
        assert_eq!(gap(all, matched, 381, 539), 0);
        assert_eq!(gap(all, short, 2, 3), 74);
        assert_eq!(gap(all, matched, 2, 3), -65);
        assert_eq!((new_all, new_short), (again, other));
        let totals = [new_all, new_short].map(|[rent, wait]| 2 * rent + 3 * wait);
        assert_eq!(totals, [92_836, 91_631]);
        assert_eq!(revised, reordered);

        let first = |a: &[[u64; 2]], b: &[[u64; 2]]| {
            [0, 1].map(|i| {
                let t = a.iter().zip(b).position(|(x, y)| x[i] != y[i]).unwrap();
                (t, a[t][i], b[t][i])
            })
        };
        let order = first(&original, &ordered);
        let prices = first(&original, &revised);
        assert_eq!(order, [(1522, 15, 20), (2158, 18, 21)]);
        assert_eq!(prices, [(1440, 15, 20), (1538, 55, 59)]);
        println!("unit paths: all {all:?}, 15 ready-first {short:?}, 15 newest-first {matched:?}");
        println!("2:3 paths, either order: all {new_all:?}, 15 {new_short:?}; totals {totals:?}");
        println!("first allowance and size changes for 15: cut {order:?}, price {prices:?}");
    }

    // Host accepts a function pointer. Only the single-threaded reference
    // uses the movable pulse; the threaded control uses `pulse` itself.
    thread_local! {
        static END: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    fn shifted(t: usize) -> usize {
        let end = END.get();
        if (end - DAY / 3..end).contains(&t) {
            10
        } else {
            3
        }
    }

    // Rent and queue for the host, Crew following host sizes through the
    // host's drain, and Crew making fresh decisions through its own drain.
    fn compare(
        jobs: &[u64],
        host: Host,
        fresh: &Fresh,
        threaded: bool,
        mut observe: impl FnMut(usize, u64, [u64; 2], [u64; 2]),
    ) -> [[u64; 2]; 3] {
        let mut rows = Vec::with_capacity(jobs.len());
        observe_queue(
            jobs,
            0,
            host,
            fresh(),
            |_| {},
            |_, tick| rows.push(tick.cost),
        );
        let mut bills = [[0; 2]; 3];
        let mut copy = Crew::default();
        let mut q = 0;
        for (t, &[ready, warming, waiting]) in rows.iter().enumerate() {
            let held = ready + warming;
            let kept = copy.hold(held, t as u64, host.ready_at(t) as u64);
            q = (q + jobs.get(t).copied().unwrap_or(0)).saturating_sub(kept);
            assert!(kept >= ready && q <= waiting);
            observe(t, held, [ready, kept], [waiting, q]);
            if t >= DAY {
                bills[0][0] += held;
                bills[0][1] += waiting;
                bills[1][1] += q;
            }
        }
        bills[1][0] = bills[0][0];
        if threaded {
            let run = live(jobs, 0, host, Clock::Work, fresh());
            assert!(
                run.sizes
                    .iter()
                    .copied()
                    .eq(rows.iter().map(|r| r[0] + r[1]))
            );
            assert_eq!([run.holding + run.growing, run.waiting], bills[0]);
        }
        let mut own = Crew::default();
        let mut decide = fresh();
        let (mut held, mut waiting) = (0, 0);
        for t in 0.. {
            if t >= jobs.len() && waiting == 0 {
                break;
            }
            waiting += jobs.get(t).copied().unwrap_or(0);
            let reading = Reading {
                waiting,
                previous: (1..jobs.len()).contains(&t).then(|| jobs[t - 1]),
            };
            held = decide(t, held, Some(reading), Starts::default()).min(GRANT);
            let ready = own.hold(held, t as u64, host.ready_at(t) as u64);
            waiting = waiting.saturating_sub(ready);
            if t >= DAY {
                bills[2][0] += held;
                bills[2][1] += waiting;
            }
        }
        bills
    }

    #[test]
    #[ignore = "release replay with four threaded controls"]
    fn retirement_reverses_the_fixed_winner() {
        fn single(t: usize) -> usize {
            if (2157..2637).contains(&t) { 10 } else { 3 }
        }
        fn split(t: usize) -> usize {
            if (1631..1871).contains(&t) || (2520..2760).contains(&t) {
                10
            } else {
                3
            }
        }
        let nasa = crate::trials::recording::counts(crate::trials::recording::AUGUST[2]).unwrap();
        let google = crate::google_minutes().unwrap();
        let mut arms = Vec::new();
        add_bands(&mut arms, None, 0);
        // Arrivals due +20 on NASA; backlog +20 on Google.
        for (jobs, schedule, tight, expected) in [
            (
                &nasa,
                single as fn(usize) -> usize,
                8,
                [[57256, 57228, 57208], [57238; 3]],
            ),
            (
                &google,
                split,
                3,
                [[42328, 42256, 42241], [42309, 42274, 42251]],
            ),
        ] {
            let host = Host {
                schedule: Some(schedule),
                ..SESSION
            };
            let mut scores = [[0; 3]; 2 * STATIONS.len()];
            for (i, (name, fresh)) in arms.iter().enumerate() {
                let check = (tight..=tight + 1).contains(&i);
                let bills = compare(
                    &jobs[..2 * DAY],
                    host,
                    fresh,
                    check,
                    |t, held, ready, queue| {
                        if i == 8 && i == tight {
                            if t < 2643 {
                                assert_eq!(ready[0], ready[1]);
                                assert_eq!(queue[0], queue[1]);
                            }
                            match t {
                                2642 => assert_eq!(held, 85),
                                2643 => assert_eq!((held, ready, queue), (65, [42, 62], [20, 0])),
                                2644 => assert_eq!(queue[0] - queue[1], 8),
                                _ => (),
                            }
                        }
                    },
                );
                scores[i] = bills.map(|[rent, wait]| rent + wait);
                if check {
                    println!("{name} rent and wait: {bills:?}");
                }
            }
            assert_eq!(scores[tight..=tight + 1], expected);
            for (column, winner) in [tight + 1, tight, tight].into_iter().enumerate() {
                for (i, row) in scores.iter().enumerate() {
                    assert!(i == winner || row[column] > scores[winner][column]);
                }
            }
        }
    }

    #[test]
    #[ignore = "release replay of all pulse placements and ten threaded controls"]
    fn retirement_with_feedback() {
        let jobs = &crate::google_minutes().unwrap()[..2 * DAY];
        let mut arms = Vec::new();
        add_bands(&mut arms, None, 0);
        let mut counts = [0; 3];
        for end in DAY + DAY / 3..=2 * DAY {
            END.set(end);
            let original = end == DAY + 2 * DAY / 3;
            let host = Host {
                schedule: Some(if original { pulse } else { shifted }),
                ..SESSION
            };
            let mut scores = [[0; 2 * STATIONS.len()]; 2];
            for (i, (_, fresh)) in arms.iter().enumerate() {
                let bills = compare(jobs, host, fresh, original, |_, _, _, _| {});
                let totals = bills.map(|[rent, wait]| rent + wait);
                scores[0][i] = totals[0];
                scores[1][i] = totals[2];
                let result = match totals[2].cmp(&totals[0]) {
                    std::cmp::Ordering::Less => 0,
                    std::cmp::Ordering::Equal => 1,
                    std::cmp::Ordering::Greater => 2,
                };
                counts[result] += 1;
                if original && i == 0 {
                    assert_eq!(totals, [61180, 61167, 61166]);
                    println!("original, backlog +7: {totals:?}");
                }
                if end == 2360 && i == 1 {
                    assert_eq!(bills, [[31048, 22914], [31048, 22848], [31074, 22978]]);
                    println!("end {end}, backlog +10: {bills:?}");
                }
            }
            let [host, crew] = scores.map(|row| {
                let best = *row.iter().min().unwrap();
                row.map(|cost| cost == best)
            });
            assert_eq!(host, crew, "slowdown ending at {end}");
        }
        println!("Crew cheaper / equal / dearer: {counts:?}");
        assert_eq!(counts, [584, 8936, 90]);
    }
}
