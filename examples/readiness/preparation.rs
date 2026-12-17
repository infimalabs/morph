//! Minute-ledger simulator and one-tick preparation controls.
use super::{Tariff, Work};
use std::collections::{HashMap, VecDeque};

pub(super) const POLICIES: [&str; 5] = ["on-demand", "band-1", "timeout", "gap-preview", "oracle"];

#[derive(Clone, Copy, Default)]
pub(super) struct Tick {
    pub(super) offers: usize,
    pub(super) eviction: bool, // external removal at opening, before service; no replacement is ready
    pub(super) lag: usize,     // report for this decision ends this many ticks before its opening
}

// An opening with work always requests service. An optional speculative action
// affects empty openings only. A worker started now is ready one tick later.
pub(super) fn transition(
    held: bool,
    queue: usize,
    tick: Tick,
    prepare: bool,
) -> (bool, usize, Work) {
    let ready = held && !tick.eviction;
    let jobs = queue + tick.offers;
    let next = jobs > 0 || prepare;
    let served = usize::from(ready && jobs > 0);
    let left = jobs - served;
    let warm = next && !ready;
    (
        next,
        left,
        Work {
            idle: u64::from(next && ready && served == 0),
            warm: u64::from(warm),
            serving: served as u64,
            waits: left as u64,
            moves: u64::from(held && tick.eviction) + u64::from(next != ready),
            ..Work::default()
        },
    )
}

pub(super) fn prices(p: u64) -> [u64; 7] {
    [1, 1, 16, 16, 16, 16, 16 * p]
}

// The place of a waiting minute among the seven counts and their prices.
pub(super) const WAITS: usize = 5;

// What a rule weighs a gap with, taken from the tariff it is billed at, in the units of that
// tariff: prices for a read and a test; an idle worker minute; a restart, letting a
// worker go within a gap and starting one again, which is two moves, a warming minute and a
// waiting minute; a reopening, a worker still held at a block's end let go there and one started
// in the next block; and the break-even hold, the least whole minute at which idling has cost a
// restart. Under `prices` a restart and a reopening are each sixteen times the break-even hold of
// `2 * price + 2` minutes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Even {
    pub(super) hold: usize,
    pub(super) tariff: Tariff,
    pub(super) idle: i64,
    pub(super) restart: i64,
    pub(super) reopen: i64,
}

impl Even {
    // From the seven prices of a tariff, and whether the release at a block's end is billed its
    // move.
    pub(super) fn of(tariff: &[u64; 7], release: bool) -> Self {
        let rates = Tariff::new(*tariff, release).expect("tariff must fit the hold ledger");
        Self {
            hold: rates.hold(),
            tariff: rates,
            idle: rates.idle(),
            restart: rates.restart(),
            reopen: rates.reopen(),
        }
    }

    // The current tariff at a price.
    pub(super) fn at(price: u64) -> Self {
        Self::of(&prices(price), true)
    }

    pub(super) fn looks(self, reads: i64, tests: i64) -> i64 {
        self.tariff
            .looks(reads, tests)
            .try_into()
            .expect("observations must fit the replay ledger")
    }
}

// Information available at opening t: count receipts from completed bins only.
// The common reactive dispatcher is charged one input read and one demand test.
pub(super) fn advise(
    policy: &str,
    hist: &[Tick],
    ready: bool,
    lag: usize,
    even: usize,
) -> (bool, u64, u64) {
    if policy == "on-demand" {
        return (false, 0, 0);
    }
    if policy == "band-1" {
        return (ready, 0, 1);
    }
    if lag != 0 {
        return (false, 0, 1);
    } // stale feed: no speculative request
    let mut reads = 0;
    let mut last = None;
    // Timeout: retain through the break-even hold of empty openings following demand. Never
    // start cold.
    // Preview: when cold, try a single early start if the last gap repeats.
    for (age, tick) in hist.iter().rev().take(even).enumerate() {
        reads += 1;
        if tick.offers > 0 {
            if ready && last.is_none() {
                return (policy == "timeout" || age == 0, reads, 1 + reads);
            }
            if policy == "timeout" {
                break;
            }
            if let Some(recent) = last {
                return (age - recent == recent + 2, reads, 1 + reads);
            }
            last = Some(age);
        }
    }
    (false, reads, 1 + reads)
}

#[derive(Default)]
pub(super) struct Run {
    pub(super) work: Work,
    drain: Work,
    pub(super) waits: Vec<usize>,
    calls: Vec<(bool, u64, u64)>, // request, then reads and tests paid, per opening
    pub(super) bets: Vec<usize>,  // actual starts or holds with neither an offer nor backlog
    hits: u64,                    // bets followed by an offer in the next bin
    pub(super) released: u64,     // 1 when a worker held as the tape ends is let go after it
}

pub(super) fn replay(tape: &[Tick], policy: &str, even: usize) -> Run {
    replay_by(tape, |t, ready| {
        advise(policy, &tape[..t], ready, tape[t].lag, even)
    })
}

// `advice(t, ready)` answers the request at opening `t` and what deciding it cost.
pub(super) fn replay_by(
    tape: &[Tick],
    mut advice: impl FnMut(usize, bool) -> (bool, u64, u64),
) -> Run {
    let mut run = Run::default();
    let mut pending = VecDeque::new();
    let mut held = false;
    let mut t = 0;
    while t < tape.len() || held || !pending.is_empty() {
        let tick = tape.get(t).copied().unwrap_or_default();
        let call = if t < tape.len() {
            advice(t, held && !tick.eviction)
        } else {
            (false, 0, 0)
        };
        run.calls.push(call);
        let (prepare, reads, tests) = call;
        if prepare && pending.is_empty() && tick.offers == 0 {
            run.bets.push(t);
            run.hits += u64::from(tape.get(t + 1).is_some_and(|next| next.offers > 0));
        }
        let (next, left, mut w) = transition(held, pending.len(), tick, prepare);
        w.reads = 1 + reads;
        w.predicates = 1 + tests;
        pending.extend(std::iter::repeat_n(t, tick.offers));
        if w.serving == 1 {
            run.waits.push(t - pending.pop_front().unwrap());
        }
        assert_eq!(left, pending.len());
        run.work = run.work.join(w).unwrap();
        if t >= tape.len() {
            run.drain = run.drain.join(w).unwrap();
        }
        held = next;
        t += 1;
    }
    assert_eq!(run.work.waits as usize, run.waits.iter().sum::<usize>());
    // Openings after the tape ends serve what still waits, and the last of them lets the held
    // worker go with nothing waiting: one move, and the dispatcher's read and test.
    run.released = u64::from(t > tape.len());
    run
}

#[path = "../support/splitmix64.rs"]
mod splitmix64;
use splitmix64::draw;

// Both shuffled controls draw slots by the same Fisher–Yates permutation.
fn shuffle(slots: &mut [usize], state: &mut u64) {
    for i in (1..slots.len()).rev() {
        slots.swap(i, (draw(state) % (i as u64 + 1)) as usize);
    }
}

// Match requests: some shuffled requests hit a backlog and do not place a bet.
fn shuffled(tape: &[Tick], preview: &Run, mut seed: u64) -> Run {
    let mut empty: Vec<usize> = (0..tape.len()).filter(|&t| tape[t].offers == 0).collect();
    shuffle(&mut empty, &mut seed);
    empty.truncate(preview.bets.len());
    replay_by(tape, |t, _| {
        let (_, reads, tests) = preview.calls[t];
        (empty.contains(&t), reads, tests)
    })
}

// Retrospective randomization conditional on this block's realized bet count.
// Select on feasibility only, never on the next offer, hits or bill.
fn matched(tape: &[Tick], preview: &Run, mut seed: u64) -> (Run, &'static str) {
    let k = preview.bets.len();
    let mut empty: Vec<_> = (0..tape.len()).filter(|&t| tape[t].offers == 0).collect();
    let mut placed = vec![false; tape.len()];
    let mut status = if k == 0 { "no-bets" } else { "forced" };
    if k > 0 && k < empty.len() {
        status = "no-alternative-found";
        for _ in 0..256 {
            shuffle(&mut empty, &mut seed);
            placed.fill(false);
            for &t in &empty[..k] {
                placed[t] = true;
            }
            if preview.bets.iter().all(|&t| placed[t]) {
                continue;
            }
            let (mut held, mut queue) = (false, 0);
            let feasible = tape.iter().zip(&placed).all(|(&tick, &bet)| {
                if bet && queue != 0 {
                    return false;
                }
                (held, queue, _) = transition(held, queue, tick, bet);
                true
            });
            if feasible {
                status = "moved";
                break;
            }
        }
    }
    if status != "moved" {
        placed.fill(false);
        for &t in &preview.bets {
            placed[t] = true;
        }
    }
    let run = replay_by(tape, |t, _| {
        let (_, reads, tests) = preview.calls[t];
        (placed[t], reads, tests)
    });
    assert_eq!(run.bets.len(), k);
    assert_eq!(run.bets != preview.bets, status == "moved");
    (run, status)
}

// Finite shortest path on (ready, backlog). Identical state has identical feasible
// futures. No paid forecast; oracle pays only the common dispatch reads/tests.
fn oracle(tape: &[Tick], price: u64) -> u128 {
    let mut states = HashMap::from([((false, 0usize), 0u128)]);
    let mut best = u128::MAX;
    let tariff = prices(price);
    let mut t = 0;
    while !states.is_empty() {
        let mut next = HashMap::new();
        let tick = tape.get(t).copied().unwrap_or_default();
        for ((held, q), cost) in states {
            if t >= tape.len() && !held && q == 0 {
                best = best.min(cost);
                continue;
            }
            for &prepare in if t < tape.len() {
                &[false, true][..]
            } else {
                &[false][..]
            } {
                let (h, left, mut w) = transition(held, q, tick, prepare);
                w.reads = 1;
                w.predicates = 1;
                let value = cost + w.bill(&tariff).unwrap();
                let prior = next.entry((h, left)).or_insert(value);
                *prior = value.min(*prior);
            }
        }
        states = next;
        t += 1;
    }
    best
}

fn witness() {
    let a = Work {
        waits: 7,
        moves: 2,
        ..Work::default()
    };
    let b = Work {
        idle: 3,
        moves: 1,
        ..Work::default()
    };
    let p = prices(4);
    let c = a.join(b).unwrap();
    assert_eq!(c.bill(&p), Some(a.bill(&p).unwrap() + b.bill(&p).unwrap()));
    let mut converted = p;
    converted[5] /= 4;
    assert_eq!(
        Work {
            waits: 4 * c.waits,
            ..c
        }
        .bill(&converted),
        c.bill(&p)
    );
    // First opening empty, second has one job. At price 4 perfect preview
    // can start on the empty opening, then serve and release: three dispatch
    // reads/tests, one warm tick, one service tick, two moves and zero wait.
    let single = [
        Tick::default(),
        Tick {
            offers: 1,
            ..Tick::default()
        },
    ];
    assert_eq!(oracle(&single, 4), 6 + 16 * (1 + 1 + 2 * 4));
    let case = |counts: [usize; 4]| {
        replay(
            &counts.map(|offers| Tick {
                offers,
                ..Tick::default()
            }),
            "on-demand",
            Even::at(4).hold,
        )
    };
    let (x, y) = (case([0, 1, 3, 0]), case([0, 2, 1, 1]));
    assert_eq!(x.work, y.work);
    let misses = |r: &Run| r.waits.iter().filter(|&&d| d > 1).count();
    assert_eq!((misses(&x), misses(&y)), (2, 3));
    println!(
        "HOST-COST-1 additive/reciprocal-unit bill={} sixteenths; HOST-FLOOR-1 equal path totals, 2 vs 3 misses",
        c.bill(&p).unwrap()
    );
}

const HEADER: &str = "price regime policy reads predicates idle warm serving wait moves | bill drain_bill p95 misses regret_to_oracle";

// Print one scored row; return its bill, p95 wait, deadline misses and regret.
fn report(
    price: u64,
    name: &str,
    policy: &str,
    mut r: Run,
    bound: u128,
) -> (u128, usize, usize, u128) {
    r.waits.sort_unstable();
    let tail = if r.waits.is_empty() {
        0
    } else {
        r.waits[(95 * r.waits.len()).div_ceil(100) - 1]
    };
    let misses = r.waits.iter().filter(|&&d| d > 1).count();
    let w = r.work;
    let bill = w.bill(&prices(price)).unwrap();
    let regret = bill.checked_sub(bound).unwrap();
    println!(
        "{price} {name} {policy} {} {} {} {} {} {} {} | {bill} {} {tail} {misses} {regret}",
        w.reads,
        w.predicates,
        w.idle,
        w.warm,
        w.serving,
        w.waits,
        w.moves,
        r.drain.bill(&prices(price)).unwrap()
    );
    (bill, tail, misses, regret)
}

// `--blocks`: the same rules on minute-count tapes from stdin, one cold block per line.
pub(super) fn blocks() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{HEADER}");
    for price in [1, 16] {
        let even = Even::at(price).hold;
        for (seed, line) in input.lines().enumerate() {
            let mut fields = line.split_whitespace();
            let name = fields.next().unwrap();
            let tape: Vec<Tick> = fields
                .map(|count| Tick {
                    offers: count.parse().unwrap(),
                    ..Tick::default()
                })
                .collect();
            let bound = oracle(&tape, price);
            println!("{price} {name} oracle-bound {bound}");
            for &policy in &POLICIES[..3] {
                report(price, name, policy, replay(&tape, policy, even), bound);
            }
            let preview = replay(&tape, POLICIES[3], even);
            let control = shuffled(&tape, &preview, seed as u64);
            let (matched, status) = matched(&tape, &preview, seed as u64);
            println!("{price} {name} matched-status {status}");
            for (policy, r) in [
                (POLICIES[3], preview),
                ("shuffled-preview", control),
                ("matched-preview", matched),
            ] {
                println!(
                    "{price} {name} {policy} bets {} hits {}",
                    r.bets.len(),
                    r.hits
                );
                report(price, name, policy, r, bound);
            }
        }
    }
}

pub(super) fn generated() {
    println!(
        "Six generated workloads, initially cold. Keep one ready or request one-tick warm-up. Deadline wait<=1; candidate must not exceed on-demand misses or p95 in ANY block; bill <=110% of cheapest causal rival in EVERY block. Move prices 1,16; all bills in 1/16 ticks."
    );
    let regimes = [
        ("cold", [0, 0, 0, 0, 1, 0, 0, 0]),
        ("burst", [0, 3, 3, 3, 0, 0, 0, 0]),
        ("reversal", [2, 2, 0, 0, 0, 0, 2, 2]),
        ("delayed", [0, 1, 0, 1, 0, 1, 0, 1]),
        ("empty", [0; 8]),
        ("resized", [1, 1, 0, 0, 1, 1, 0, 1]),
    ]
    .map(|(name, counts)| {
        (
            name,
            std::array::from_fn::<_, 8, _>(|t| Tick {
                offers: counts[t],
                eviction: name == "resized" && t == 4,
                lag: usize::from(name == "delayed" && t >= 3),
            }),
        )
    });
    witness();
    println!("{HEADER}");
    for price in [1, 16] {
        let even = Even::at(price).hold;
        let mut passes = true;
        let mut worst = [0; 4];
        for (name, tape) in &regimes {
            let bound = oracle(tape, price);
            println!("{price} {name} oracle-bound {bound}");
            let mut best_rival = u128::MAX;
            let mut floor = (0, 0);
            for (i, &policy) in POLICIES[..4].iter().enumerate() {
                let r = replay(tape, policy, even);
                let cut = tape.len() / 2;
                let mut changed = *tape;
                for x in &mut changed[cut..] {
                    x.offers += 1;
                    x.eviction = !x.eviction;
                    x.lag += 1;
                }
                assert_eq!(r.calls[..cut], replay(&changed, policy, even).calls[..cut]);
                let (bill, tail, misses, regret) = report(price, name, policy, r, bound);
                worst[i] = worst[i].max(regret);
                if i == 0 {
                    floor = (misses, tail);
                }
                if i < 3 {
                    best_rival = best_rival.min(bill);
                } else {
                    passes &= misses <= floor.0 && tail <= floor.1 && 10 * bill <= 11 * best_rival;
                }
            }
        }
        println!(
            "price={price} worst-regime additive regrets {:?}={worst:?}; gap-preview model gate: {}",
            &POLICIES[..4],
            if passes {
                "PASS (model only)"
            } else {
                "NO CANDIDATE"
            }
        );
    }
}

#[test]
fn priced_preparation_can_lose_even_when_it_saves_waiting() {
    let tape = [0, 0, 0, 3].map(|offers| Tick {
        offers,
        ..Tick::default()
    });
    let demand = replay_by(&tape, |_, _| (false, 0, 0));
    let preview = |fee| replay_by(&tape, |t, _| (t == 2, fee, fee));
    let cheap = preview(1);
    let dear = preview(7);
    assert_eq!(cheap.waits, [0, 1, 2]);
    assert_eq!(dear.waits, cheap.waits);
    assert_eq!(demand.waits, [1, 2, 3]);
    let bill = |run: &Run| run.work.bill(&prices(1)).unwrap();
    assert!(bill(&cheap) < bill(&demand) && bill(&dear) > bill(&demand));
}
