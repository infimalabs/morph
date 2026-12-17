use super::{Link, RATE, TICKS, clock, grant, rate};

// Lindley's reflection of the UNCONSTRAINED cumulative difference, including tick zero.
fn reflected(arrivals: u64, opportunities: u64, minimum: &mut i64) -> u64 {
    let d = arrivals as i64 - opportunities as i64;
    *minimum = (*minimum).min(d);
    (d - *minimum) as u64
}

pub(super) fn chain() {
    const PHASES: [u64; 5] = [239, 3, 128, 42, 253];
    let p = rate(RATE);
    for prime in [false, true] {
        let mut stages = PHASES.map(clock);
        let stocks: [u64; 4] =
            std::array::from_fn(|i| u64::from(prime && PHASES[i] < PHASES[i + 1]));
        let mut queues = stocks.map(|sent| Link {
            sent,
            peak: sent,
            ..Link::default()
        });
        let mut minima = [0; 4];
        for t in 1..=TICKS {
            let mut input = grant(&mut stages[0], 1, p);
            for (i, q) in queues.iter_mut().enumerate() {
                let service = grant(&mut stages[i + 1], 1, p);
                input = q.tick(input, service);
                let potential = (t * RATE + PHASES[i + 1]) / 256;
                if prime {
                    assert_eq!(q.done, potential);
                    assert_eq!(q.sent, stocks[i] + (t * RATE + PHASES[i]) / 256);
                } else {
                    assert_eq!(q.queued(), reflected(q.sent, potential, &mut minima[i]));
                }
                assert!(q.queued() <= 1 && q.before <= 2);
            }
        }
        let peaks = queues.each_ref().map(|q| q.peak);
        println!(
            "four links, initial stock {stocks:?}: post-service peaks {peaks:?}; completed {}",
            queues[3].done
        );
    }
}

pub(super) fn fork() {
    let mut source = clock(192);
    let (mut first, mut other) = (clock(17), clock(201));
    let phases = [0, 251, 79];
    let mut clocks = phases.map(clock);
    let parts = [72, 12, 12]; // 3/8 times (3/4, 1/8, 1/8), exactly represented.
    let caps = parts.map(rate);
    let mut minima = [0; 3];
    let mut queues: [Link; 3] = std::array::from_fn(|_| Link::default());
    for t in 1..=TICKS {
        let root = grant(&mut source, 1, rate(RATE));
        let a = grant(&mut first, root, rate(192));
        let b = grant(&mut other, root - a, rate(128));
        let arrivals = [a, b, root - a - b];
        let n = (192 + t * RATE) / 256;
        let na = (17 + n * 192) / 256;
        let nb = (201 + (n - na) * 128) / 256;
        let totals = [na, nb, n - na - nb];
        for (i, q) in queues.iter_mut().enumerate() {
            q.tick(arrivals[i], grant(&mut clocks[i], 1, caps[i]));
            assert_eq!(q.sent, totals[i]);
            let potential = (phases[i] + t * parts[i]) / 256;
            assert_eq!(q.queued(), reflected(totals[i], potential, &mut minima[i]));
            assert!(q.queued() <= 2 && q.before <= 3);
        }
    }
    println!(
        "fan-out shares 3/4, 1/8, 1/8: sent {:?}, post-service peaks {:?} (bound 2 each)",
        queues.each_ref().map(|q| q.sent),
        queues.map(|q| q.peak)
    );
}

pub(super) fn throttle() {
    let schedule = |t| {
        if (TICKS / 4..TICKS / 2).contains(&t) {
            32
        } else {
            192
        }
    };
    for lag in [0, 8] {
        let (mut a, mut b) = (clock(192), clock(17));
        let (mut x, mut y, mut minimum) = (192, 17, 0);
        let mut link = Link::default();
        let mut peaks = [0; 3];
        for t in 0..TICKS {
            let src = schedule(t.saturating_sub(lag));
            let dst = schedule(t);
            x += src;
            y += dst;
            link.tick(grant(&mut a, 1, rate(src)), grant(&mut b, 1, rate(dst)));
            assert_eq!(link.sent, x / 256);
            assert_eq!(link.queued(), reflected(x / 256, y / 256, &mut minimum));
            if lag == 0 {
                assert!(link.queued() <= 1);
            }
            let epoch = usize::from(t >= TICKS / 4) + usize::from(t >= TICKS / 2);
            peaks[epoch] = peaks[epoch].max(link.queued());
        }
        println!(
            "rate 192 -> 32 -> 192 over 256, sender delay {lag}: post-service peaks {peaks:?}, ending {}",
            link.queued()
        );
    }
}

#[cfg(test)]
mod clearing {
    use super::*;

    // Each boundary carries cumulative service opportunities and cumulative
    // arrival headroom above service. Return the latest witness of each dip
    // not already covered. The two cursors only advance.
    fn reads(
        bounds: &[(i64, i64)],
        net: i64,
        opening: i64,
        idle: i64,
    ) -> impl Iterator<Item = usize> {
        let floor = (opening + net).max(0) + idle;
        let mut last = 0;
        bounds.iter().filter_map(move |&(service, room)| {
            if net + service <= floor
                || bounds.last().unwrap().1 - room <= floor
                || service - bounds[last].0 <= idle
            {
                return None;
            }
            while bounds[last + 1].1 <= room + idle {
                last += 1;
            }
            Some(last)
        })
    }

    // Independent decision tree: stop and reserve the largest actual queue,
    // or buy any prefix, then let each reply choose its own continuation.
    // Three units per unused slot; never permit a shortfall.
    type World<const N: usize> = ([i64; N], i64);

    fn adaptive<const N: usize>(worlds: &mut [World<N>], fee: i64) -> i64 {
        let queues = worlds.iter().map(|w| w.1);
        let mut best = 3 * (queues.clone().max().unwrap() - queues.min().unwrap());
        for i in 0..N - 1 {
            if best <= fee {
                break;
            }
            if worlds.iter().all(|w| w.0[i] == worlds[0].0[i]) {
                continue;
            }
            worlds.sort_unstable_by_key(|w| w.0[i]);
            let worst = worlds
                .chunk_by_mut(|a, b| a.0[i] == b.0[i])
                .map(|group| adaptive(group, fee))
                .max()
                .unwrap();
            best = best.min(fee + worst);
        }
        best
    }

    // Each bit is a history. A counter answer keeps all matching histories
    // and can spend the one lie on any history still clean.
    fn affordable(
        replies: &[Vec<u64>],
        queues: &[u64],
        possible: u64,
        clean: u64,
        budget: i64,
        fee: i64,
        idle_cap: usize,
    ) -> bool {
        let live = |mask: &u64| mask & possible != 0;
        let waste = queues.iter().rposition(live).unwrap() - queues.iter().position(live).unwrap();
        if waste <= idle_cap && 3 * waste as i64 <= budget {
            return true;
        }
        budget >= fee
            && replies.iter().any(|answers| {
                // A constant truthful reply cannot buy anything in the worst
                // case. An impossible reply leaves a subset of any other branch.
                !answers.iter().any(|mask| possible & mask == possible)
                    && answers.iter().all(|mask| {
                        possible & mask == 0
                            || affordable(
                                replies,
                                queues,
                                (possible & mask) | clean,
                                clean & mask,
                                budget - fee,
                                fee,
                                idle_cap,
                            )
                    })
            })
    }

    fn one_lie<const N: usize>(worlds: &[World<N>], bounds: &[(i64, i64)]) {
        let mut replies = vec![vec![0; 4]; N - 1];
        let mut queues = [0; 3];
        for (i, (counts, queue)) in worlds.iter().enumerate() {
            queues[*queue as usize] |= 1 << i;
            for (answers, &count) in replies.iter_mut().zip(counts) {
                answers[count as usize] |= 1 << i;
            }
        }
        let all = (1 << worlds.len()) - 1;
        // Price a read above all possible idle waste to check the pure
        // read limits independently, including the zero-query case.
        for (cap, count) in [7, 3, 0].into_iter().enumerate() {
            let allowed = |n: i64| affordable(&replies, &queues, all, all, 7 * n + 6, 7, cap);
            assert!(allowed(count));
            if count > 0 {
                assert!(!allowed(count - 1));
            }
        }
        let fits = |budget, fee| affordable(&replies, &queues, all, all, budget, fee, 2);
        for (fee, best, fixed) in [(1, 5, 6), (2, 6, 6)] {
            let bill = (0..=2)
                .map(|idle| {
                    let k = reads(bounds, 0, 0, idle).count() as i64;
                    fee * (2 * k + i64::from(k != 0)) + 3 * idle
                })
                .min();
            assert_eq!(bill, Some(fixed));
            assert!(!fits(best - 1, fee));
            assert!(fits(best, fee));
        }

        // Exercise the cheaper plan with every lie position and value on
        // the clock, including a lie on the repeated check and no lie.
        let exact = reads(bounds, 0, 0, 0).collect::<Vec<_>>();
        let [tick] = reads(bounds, 0, 0, 1).collect::<Vec<_>>()[..] else {
            panic!("expected one useful witness")
        };
        for &(counts, queue) in worlds {
            for bad in 0..=2 {
                for reply in 0..=3 {
                    let mut paid = 0;
                    let mut suffix = |t: usize| {
                        paid += 1;
                        let count = if paid == bad { reply } else { counts[t - 1] };
                        bounds[t].0 - count
                    };
                    let first = suffix(tick);
                    let order = if first == suffix(tick) {
                        first.max(0) + 1
                    } else {
                        exact.iter().copied().map(suffix).max().unwrap().max(0)
                    };
                    assert!(order >= queue);
                    assert!(paid + 3 * (order - queue) <= 5);
                }
            }
        }
    }

    fn check<const N: usize>(service: [u64; N], cap: u64, opening: u64) {
        let mut bounds = vec![(0, 0)];
        for c in service {
            let &(down, up) = bounds.last().unwrap();
            bounds.push((down + c as i64, up + (cap - c) as i64));
        }
        let mut worlds = (0..(cap + 1).pow(N as u32))
            .map(|mut tape| {
                let mut link = Link {
                    sent: opening,
                    ..Link::default()
                };
                let arrivals = service.map(|c| {
                    link.tick(tape % (cap + 1), c);
                    tape /= cap + 1;
                    (link.sent - opening) as i64
                });
                (arrivals, link.queued() as i64)
            })
            .collect::<Vec<_>>();
        worlds.sort_unstable_by_key(|w| w.0[N - 1]);
        for group in worlds.chunk_by_mut(|a, b| a.0[N - 1] == b.0[N - 1]) {
            let net = group[0].0[N - 1] - bounds[N].0;
            let low = (opening as i64 + net).max(0);
            let mut costs = [i64::MAX; 3];
            for idle in 0.. {
                let taps: Vec<_> = reads(&bounds, net, opening as i64, idle).collect();
                for (arrivals, queue) in group.iter() {
                    let mut reserve = low;
                    for &t in &taps {
                        reserve = reserve.max(net + bounds[t].0 - arrivals[t - 1]);
                    }
                    reserve += idle;
                    assert!((*queue..=queue + idle).contains(&reserve));
                }
                for (cost, fee) in costs.iter_mut().zip(1..) {
                    *cost = (*cost).min(fee * taps.len() as i64 + 3 * idle);
                }
                if taps.is_empty() {
                    break;
                }
            }
            assert_eq!(costs, [1, 2, 3].map(|fee| adaptive(group, fee)));
            if cap == 1 && opening == 0 && net == 0 {
                assert_eq!(costs, [3, 5, 6]);
                one_lie(group, &bounds);
                // Even sampling every other tick can miss the first wasted grant.
                for first in [0, 1] {
                    let tape = [first, 1, 1, 2, 2, 3, 3, 3];
                    assert!(group.iter().any(|(a, q)| a[..] == tape && *q == 1 - first));
                }
            }
        }
    }

    #[test]
    fn paid_prefixes_match_adaptive_clearing() {
        let mut source = clock(192);
        let service = [(); 8].map(|_| grant(&mut source, 1, rate(RATE)));
        assert_eq!(service, [1, 0, 0, 1, 0, 1, 0, 0]);
        for opening in 0..=3 {
            check(service, 1, opening);
            check([1; 5], 2, opening);
        }
    }
}
