//! Checks for the host-side mechanisms: priced work, bands, standby, queues,
//! caps, held-out comparison, stakes, trees of shares and memory.

use morph::{
    LogScale,
    credit::{Credit, Share},
    experimental::readiness::Work,
    partition::Partition,
};

use crate::{
    Card, ends,
    ga::{add, boost, close, euclid, hyperbolic, line, near, point, times, translator},
    geometric_mean, station_factor,
};

pub const CARDS: &[Card] = &[
    Card {
        id: "HOST-COST-1",
        arrow: "reading; forgets; aligns",
        witness: cost,
    },
    Card {
        id: "HOST-FLOOR-1",
        arrow: "projection; forgets",
        witness: floor,
    },
    Card {
        id: "HOST.BAND",
        arrow: "ratio + projection; forgets; multi-scale",
        witness: band,
    },
    Card {
        id: "HOST.STANDBY",
        arrow: "ratio; keeps",
        witness: standby,
    },
    Card {
        id: "HOST.QUEUE",
        arrow: "shift + projection; carries",
        witness: queue,
    },
    Card {
        id: "HOST.CAPS",
        arrow: "projection; forgets",
        witness: caps,
    },
    Card {
        id: "HOST.HOLDOUT",
        arrow: "reading; forgets",
        witness: holdout,
    },
    Card {
        id: "HOST.STAKE",
        arrow: "ratio; keeps",
        witness: stake,
    },
    Card {
        id: "HOST.TREE",
        arrow: "projection; carries; multi-scale",
        witness: tree,
    },
    Card {
        id: "HOST.MEMORY",
        arrow: "reading; forgets",
        witness: memory,
    },
];

// Price order: read, predicate, idle, warm, serving, wait, move.
const PRICES: [u64; 7] = [1, 0, 0, 0, 0, 16, 64];

fn cost() -> String {
    let work = Work {
        reads: 48,
        waits: 7,
        moves: 3,
        ..Work::default()
    };
    assert_eq!(work.bill(&PRICES), Some(352));
    // The same waiting in quarter units at a quarter of the price.
    let quarters = Work { waits: 28, ..work };
    assert_eq!(quarters.bill(&[1, 0, 0, 0, 0, 4, 64]), Some(352));
    // Work recorded in two parts bills the same as the joined record.
    let first = Work {
        reads: 48,
        waits: 2,
        ..Work::default()
    };
    let second = Work {
        waits: 5,
        moves: 3,
        ..Work::default()
    };
    assert_eq!(first.join(second), Some(work));
    assert_eq!(
        first.bill(&PRICES).zip(second.bill(&PRICES)),
        Some((80, 272))
    );

    let e = euclid(7);
    let counts = e.vector(&[48.0, 0.0, 0.0, 0.0, 0.0, 7.0, 3.0]);
    let prices = e.vector(&PRICES.map(|p| p as f64));
    assert_eq!(e.dot(&counts, &prices), 352.0);

    let full = Work {
        waits: u64::MAX,
        ..Work::default()
    };
    assert!(full.join(work).is_none());
    // Thirds of a wait would need a price of 16/3, which is not whole.
    assert_ne!(16 % 3, 0);
    "48 reads, 7 waits and 3 moves at prices 1, 16 and 64 bill 352; so do 28 quarter-waits at \
     price 4; a count past the word size is refused, and thirds of a wait have no whole price"
        .into()
}

fn floor() -> String {
    let (first, second) = ([1_u64, 1, 2, 3], [1_u64, 2, 2, 2]);
    let total = |waits: &[u64]| Work {
        waits: waits.iter().sum(),
        ..Work::default()
    };
    assert_eq!(total(&first), total(&second));
    assert_eq!(total(&first).bill(&PRICES), Some(112));
    let late = |waits: &[u64]| waits.iter().filter(|&&wait| wait > 1).count();
    assert_eq!((late(&first), late(&second)), (2, 3));

    // Equal grade-one records: every reader of the total agrees on both.
    let e = euclid(2);
    let record = |waits: &[u64]| e.vector(&[waits.iter().sum::<u64>() as f64, waits.len() as f64]);
    assert!(close(&record(&first), &record(&second), 0.0));
    "waits 1, 1, 2, 3 and waits 1, 2, 2, 2 are the same total 7 and the same bill 112, but two \
     of the first and three of the second ran past one unit: no reader of the total can count \
     late arrivals"
        .into()
}

fn band() -> String {
    let stations: Vec<u64> = [-2.0, -1.0, 0.0, 1.0, 2.0]
        .iter()
        .map(|&charge| (15.0 * station_factor(charge)).round() as u64)
        .collect();
    assert_eq!(stations, [7, 10, 15, 20, 24]);

    // A step limited to one doubling or halving takes as long up as down.
    let step = |current: f64, target: f64| target.clamp(current / 2.0, current * 2.0);
    let path = |from: f64, to: f64| {
        let mut at = from;
        let mut visited = Vec::new();
        while at != to {
            at = step(at, to);
            visited.push(at);
        }
        visited
    };
    assert_eq!(path(10.0, 80.0), [20.0, 40.0, 80.0]);
    assert_eq!(path(80.0, 10.0), [40.0, 20.0, 10.0]);
    // A fixed-size limit is not symmetric in ratio: four steps up from 10.
    let fixed = |current: f64, target: f64| target.clamp(current - 20.0, current + 20.0);
    assert_eq!(fixed(10.0, 80.0) / 10.0, 3.0);
    // The clamp forgets the target beyond the limit.
    assert_eq!(step(10.0, 25.0), step(10.0, 500.0));

    let h = hyperbolic();
    let double = boost(&h, 2.0_f64.ln());
    let three = h.gp(&h.gp(&double, &double), &double);
    assert!(close(&three, &boost(&h, 8.0_f64.ln()), 1e-12));
    "fifteen units at the five stations are 7, 10, 15, 20 and 24; with steps limited to a \
     factor 2, going from 10 to 80 and from 80 to 10 both take three steps; targets 25 and 500 \
     give the same first step, 20"
        .into()
}

fn standby() -> String {
    let (hold, wait) = (4.0, 36.0);
    let cost = |spares: f64| hold * spares + wait / spares;
    let best = (1..=12).min_by(|&a, &b| cost(f64::from(a)).total_cmp(&cost(f64::from(b))));
    assert_eq!(best, Some(3));
    assert_eq!(cost(3.0), 24.0);
    // The two cost terms always have geometric mean 12; the optimum is twice it.
    for spares in 1..=12 {
        let spares = f64::from(spares);
        assert!(near(
            geometric_mean(hold * spares, wait / spares),
            12.0,
            1e-9
        ));
        assert!(cost(spares) >= 24.0);
    }

    // Keeping warm at 3 a minute against a 12-unit cold start breaks even at 4.
    let prices = [0, 0, 0, 3, 0, 0, 12];
    let warm = |minutes| {
        Work {
            warm: minutes,
            ..Work::default()
        }
        .bill(&prices)
    };
    let cold = Work {
        moves: 1,
        ..Work::default()
    }
    .bill(&prices);
    assert!(warm(3) < cold && warm(4) == cold && warm(5) > cold);

    // On the two null directions the cost pair is a vector of fixed square
    // 4·4·36; a boost slides it along that hyperbola and the cost is its e₁ part.
    let h = hyperbolic();
    let pair = |spares: f64| {
        add(
            &times(&h.vector(&[1.0, 1.0]), hold * spares),
            &times(&h.vector(&[1.0, -1.0]), wait / spares),
        )
    };
    for spares in [1.0, 2.0, 3.0, 6.0] {
        let v = pair(spares);
        assert!(near(h.gp(&v, &v)[0], 576.0, 1e-9) && near(v[1], cost(spares), 1e-12));
    }
    let slid = h.sandwich(&boost(&h, (2.0_f64 / 3.0).ln()), &pair(2.0));
    assert!(close(&slid, &pair(3.0), 1e-9));
    "holding cost 4 per spare and waiting cost 36 shared among spares is least, 24, at 3 \
     spares; that is twice the geometric mean of the two costs, which is 12 for every number \
     of spares; staying warm at 3 a minute matches a cold start of 12 at 4 minutes"
        .into()
}

const ARRIVALS: [u64; 6] = [3, 0, 2, 4, 0, 1];

fn queue() -> String {
    let arrivals = ARRIVALS;
    let service = 2_i64;
    let replay = |start: i64, rounds: &[u64]| {
        rounds
            .iter()
            .fold(start, |left, &a| (left + a as i64 - service).max(0))
    };
    // A stretch of rounds is summarized by (net change, floor) and joins exactly.
    let join = |(n1, b1): (i64, i64), (n2, b2): (i64, i64)| (n1 + n2, (b1 + n2).max(b2));
    let summary = |rounds: &[u64]| {
        rounds
            .iter()
            .map(|&a| (a as i64 - service, 0))
            .reduce(join)
            .unwrap()
    };
    let apply = |(net, floor): (i64, i64), start: i64| (start + net).max(floor);
    let whole = summary(&arrivals);
    assert_eq!(
        join(summary(&arrivals[..2]), summary(&arrivals[2..])),
        whole
    );
    assert_eq!(
        join(summary(&arrivals[..4]), summary(&arrivals[4..])),
        whole
    );
    assert!((0..6).all(|start| apply(whole, start) == replay(start, &arrivals)));

    // First come, first served: waiting summed over units equals backlog summed
    // over rounds.
    let cumulative: Vec<u64> = arrivals
        .iter()
        .scan(0, |sum, a| {
            *sum += a;
            Some(*sum)
        })
        .collect();
    let arrived = Partition::from_ends(&cumulative).unwrap();
    let (mut next, mut waits, mut backlog) = (0_u64, 0_u64, 0_u64);
    for (round, &seen) in cumulative.iter().enumerate() {
        let served = (seen - next).min(service as u64);
        for unit in next..next + served {
            waits += round as u64 - arrived.locate(unit).unwrap().0 as u64;
        }
        next += served;
        backlog += seen - next;
    }
    assert_eq!((waits, backlog), (3, 3));

    // Without the floor the queue is a shift; the floor merges two starts.
    let l = line();
    let net = l.sandwich(&translator(&l, whole.0 as f64), &point(&l, 5.0));
    assert!(close(&net, &point(&l, 3.0), 1e-12));
    assert_eq!(replay(0, &[0]), replay(1, &[0]));
    "arrivals 3, 0, 2, 4, 0, 1 served two a round leave backlogs 1, 0, 0, 2, 0, 0; total \
     waiting is 3 units either way it is counted; any stretch of rounds is summarized by two \
     numbers that join exactly; an empty queue forgets whether it started at 0 or 1"
        .into()
}

fn caps() -> String {
    // Two separate caps of 2 serve less than one shared cap of 4.
    let (demand, cap) = ([3_u64, 1], 2_u64);
    let separate: u64 = demand.iter().map(|&d| d.min(cap)).sum();
    let pooled = demand.iter().sum::<u64>().min(2 * cap);
    assert_eq!((separate, pooled), (3, 4));

    // Floors first, then the slack by weight.
    let floors = [2_u64, 1, 1];
    let slack = ends(&[3.0, 2.0, 1.0], 10 - floors.iter().sum::<u64>());
    let shares: Vec<u64> = floors
        .iter()
        .enumerate()
        .map(|(i, floor)| floor + slack[i] - if i == 0 { 0 } else { slack[i - 1] })
        .collect();
    assert_eq!(shares, [5, 3, 2]);

    // Of three undominated cost pairs the middle one is never the cheapest at
    // any pair of positive prices: it lies on the wrong side of the chord.
    let points = [[0.0, 4.0], [3.0, 3.0], [4.0, 0.0]];
    for step in 1..20 {
        let price = f64::from(step) / 20.0;
        let bill = |p: [f64; 2]| price * p[0] + (1.0 - price) * p[1];
        assert!(bill(points[1]) > bill(points[0]).min(bill(points[2])));
    }
    let e = euclid(2);
    let side = e.wedge(&e.vector(&[3.0, -1.0]), &e.vector(&[4.0, -4.0]));
    assert_eq!(e.top(&side), -8.0);
    "demands 3 and 1 under two caps of 2 serve 3, under one cap of 4 serve 4; floors 2, 1, 1 \
     plus six spare units by weight 3:2:1 give 5, 3, 2; the cost pair (3, 3) is never cheapest \
     at any prices although neither (0, 4) nor (4, 0) beats it on both counts"
        .into()
}

fn holdout() -> String {
    let work = |waits, moves| Work {
        waits,
        moves,
        ..Work::default()
    };
    let bill = |w: Work, move_price| w.bill(&[0, 0, 0, 0, 0, 16, move_price]).unwrap();
    // (baseline, candidate) on two recorded tapes.
    let tapes = [(work(5, 0), work(0, 2)), (work(4, 0), work(1, 2))];
    let wins = |move_price| {
        tapes.map(|(base, candidate)| bill(candidate, move_price) < bill(base, move_price))
    };
    assert_eq!(wins(32), [true, false]);
    assert_eq!(wins(16), [true, true]);
    assert_eq!(wins(48), [false, false]);
    let pooled =
        |pick: fn(&(Work, Work)) -> Work| tapes.iter().map(|t| bill(pick(t), 32)).sum::<u128>();
    assert_eq!(pooled(|t| t.0), pooled(|t| t.1));

    // The verdict is the sign of prices · (candidate − baseline); it flips
    // where that product is zero: move price 40 on the first tape, 24 on the second.
    let e = euclid(2);
    let flip = |difference: [f64; 2], move_price: f64| {
        e.dot(&e.vector(&difference), &e.vector(&[16.0, move_price]))
    };
    assert_eq!(
        (flip([-5.0, 2.0], 40.0), flip([-3.0, 2.0], 24.0)),
        (0.0, 0.0)
    );
    "at a move price of 32 the candidate wins the first tape 64 to 80 and loses the second 80 \
     to 64, and the pooled bills tie; it wins both below a move price of 24 and loses both \
     above 40: the choice made on one tape does not survive the other"
        .into()
}

fn stake() -> String {
    let chance = 0.75;
    // With limiting win frequency `chance`, growth is the weighted geometric mean.
    let growth = |stake: f64| {
        let log = |x: f64| LogScale::from_factor(x).unwrap();
        log(1.0 + stake)
            .fraction(chance)
            .zip(log(1.0 - stake).fraction(1.0 - chance))
            .and_then(|(win, loss)| win.compose(loss))
            .and_then(LogScale::factor)
            .unwrap()
    };
    let average = |stake: f64| chance * (1.0 + stake) + (1.0 - chance) * (1.0 - stake);
    assert!(near(growth(0.5), 1.1398, 1e-4));
    assert!(growth(0.9) < 0.92 && near(average(0.9), 1.45, 1e-12));
    let best = (1..10)
        .max_by(|&a, &b| growth(f64::from(a) / 10.0).total_cmp(&growth(f64::from(b) / 10.0)));
    assert_eq!(best, Some(5));
    // Three wins and a loss at half stake: 1.5³ · 0.5, the fourth power of the growth.
    assert!(near(growth(0.5).powi(4), 1.5 * 1.5 * 1.5 * 0.5, 1e-12));

    let h = hyperbolic();
    let round = |factor: f64| boost(&h, factor.ln());
    let four = h.gp(
        &h.gp(&round(1.5), &round(1.5)),
        &h.gp(&round(1.5), &round(0.5)),
    );
    assert!(close(&four, &boost(&h, 4.0 * growth(0.5).ln()), 1e-12));
    "if the win frequency tends to 3 in 4 at even money, staking half gives a long-run factor \
     of 1.1398 per round and is the best tenth; staking nine tenths has a larger one-round \
     expected factor, 1.45, but a long-run factor of about 0.91"
        .into()
}

fn tree() -> String {
    let half = Share::of(1, 1).unwrap();
    let (mut root, mut left, mut right) = (Credit::EVEN, Credit::EVEN, Credit::EVEN);
    let mut leaves = [0_u64; 4];
    for _ in 0..7 {
        let (to_left, next) = root.grant(1, half);
        root = next;
        let (a, next) = left.grant(to_left, half);
        left = next;
        let (c, next) = right.grant(1 - to_left, half);
        right = next;
        leaves[0] += a;
        leaves[1] += to_left - a;
        leaves[2] += c;
        leaves[3] += 1 - to_left - c;
    }
    // Every unit reaches exactly one leaf, and no leaf is a whole unit off 7/4.
    assert_eq!(leaves, [2, 2, 2, 1]);

    // A parent that keeps one unit and hands the rest down conserves its quota.
    let children = ends(&[3.0, 2.0, 1.0], 7 - 1);
    assert_eq!(1 + children[2], 7);

    // Branch totals are readers of the leaves; an average of branch averages
    // is a different reader from the average of the leaves.
    let e = euclid(4);
    let values = e.vector(&[9.0, 0.0, 5.0, 5.0]);
    let branch = |mask: [f64; 4]| e.dot(&values, &e.vector(&mask)) / 2.0;
    assert_eq!(
        (branch([1.0, 1.0, 0.0, 0.0]), branch([0.0, 0.0, 1.0, 1.0])),
        (4.5, 5.0)
    );
    assert_eq!(e.dot(&values, &e.vector(&[0.25; 4])), 4.75);
    "seven units halved twice down a tree reach the four leaves as 2, 2, 2, 1; a quota of 7 is \
     1 kept plus 3, 2, 1 handed down; leaves 9, 0 and 5, 5 have branch averages 4.5 and 5, so \
     the better branch does not hold the best leaf"
        .into()
}

fn memory() -> String {
    let (first, second) = ([0, 0, 1, 1, 0, 0, 1, 1], [0, 0, 0, 1, 0, 1, 1, 1]);
    let lag = |bits: &[i32; 8], by: usize| (0..8 - by).map(|i| bits[i] * bits[i + by]).sum::<i32>();
    assert_eq!((lag(&first, 0), lag(&second, 0)), (4, 4));
    assert_eq!((lag(&first, 1), lag(&second, 1)), (2, 2));
    assert_eq!((lag(&first, 2), lag(&second, 2)), (0, 2));

    // Count windows in the sampled dyadic carry, not the ideal irrational word.
    let golden = station_factor(2.0);
    let share = Share::from_fraction(1.0 / (golden * golden)).unwrap();
    let mut credit = Credit::EVEN;
    let mut word = Vec::new();
    for _ in 0..300 {
        let (granted, next) = credit.grant(1, share);
        word.push(granted);
        credit = next;
    }
    for length in 1..=6 {
        let mut patterns: Vec<&[u64]> = word.windows(length).collect();
        patterns.sort();
        patterns.dedup();
        assert_eq!(patterns.len(), length + 1);
    }

    // Each lag is one reader; two records can agree on some and not on others.
    let e = euclid(3);
    let read = |bits: &[i32; 8]| e.vector(&[0, 1, 2].map(|by| f64::from(lag(bits, by))));
    let apart = add(&read(&first), &times(&read(&second), -1.0));
    assert!(close(&apart, &e.vector(&[0.0, 0.0, -2.0]), 0.0));
    "the records 00110011 and 00010111 have the same count of ones and the same count of \
     adjacent pairs but 0 against 2 pairs two apart; grants at share 0.382 show exactly n + 1 \
     patterns of every length n up to 6"
        .into()
}

#[test]
fn ordered_arrival_addresses() {
    fn compare(widths: &[u64], ranks: &[u64]) -> (usize, usize) {
        let mut total = 0;
        let ends: Vec<_> = widths
            .iter()
            .map(|width| {
                total += width;
                total
            })
            .collect();
        let view = Partition::from_ends(&ends).unwrap();
        let expanded = widths
            .iter()
            .enumerate()
            .flat_map(|(round, &width)| (0..width).map(move |offset| (round, offset)));

        let (mut scalar, mut scan) = (0, 0);
        let (mut cell, mut start, mut end) = (0, 0, 0);
        let mut high = 0;
        for &rank in ranks {
            let expected = expanded.clone().nth(rank as usize);
            let address = view.locate(rank);
            assert_eq!(address, expected);

            // Count predicate reads plus the preceding end for the offset.
            let mut reads = 0;
            let index = ends.partition_point(|&e| {
                reads += 1;
                e <= rank
            });
            reads += usize::from(index > 0 && index < ends.len());
            scalar += reads;

            // Earlier queries use scalar lookup without disturbing the scan.
            let found = if rank < high {
                scan += reads;
                address
            } else {
                high = rank;
                while rank >= end && cell < ends.len() {
                    start = end;
                    end = ends[cell];
                    cell += 1;
                    scan += 1;
                }
                (rank < end).then(|| (cell - 1, rank - start))
            };
            assert_eq!(found, expected);
        }
        println!("end reads: scalar {scalar}, scan {scan}");
        (scalar, scan)
    }

    let (scalar, scan) = compare(&ARRIVALS, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert!(scan < scalar);
    let (scalar, scan) = compare(&ARRIVALS, &[9]);
    assert!(scalar < scan);
    compare(&[2, 0, 5], &[2, 2, 7, 1, 6, 7]);
}
