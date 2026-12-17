//! Class and file placement under a supplied service range, with no final drain.

use crate::plant::{Follow, Plant, Size};
use crate::pool::{self, Divide, End, Pick};
use crate::rules::{self, Absorb, Rule, Tick};
use crate::shop::Crew;

const STRICT: Divide = Divide::Strict(Rule::Hold(Absorb::Soonest));
const WIDE: Divide = Divide::Within(4, Pick::Load);
const RESERVE: u64 = 300; // worker-ticks of inherited work per branch

pub(crate) fn print_stock(branches: usize, rate: u64) {
    println!(
        "Supplied starting stock: {RESERVE} worker-ticks per branch; {} branches at {rate} work units per worker-tick.",
        branches
    );
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Account {
    pub(crate) paid: u64,
    pub(crate) waited: u64,
    pub(crate) served: u64,
    pub(crate) shed: u64,
    pub(crate) end: u64,
    moved: u64,
}

// Each branch can admit 300 worker-ticks of work; it starts with that much
// old work. Refuse only new arrivals and never borrow another branch's queue.
pub(crate) fn open(rows: &[Vec<u64>], rate: u64, warm: u64, size: Size, divide: Divide) -> Account {
    let n = rows[0].len();
    let buffer = RESERVE * rate;
    let mut tick = Tick {
        weights: vec![buffer; n],
        cap: 8,
    };
    let mut held: Vec<_> = (0..n)
        .map(|i| 8 / n as u64 + u64::from(i < 8 % n))
        .collect();
    let mut crews = vec![Crew::default(); n];
    for (crew, &count) in crews.iter_mut().zip(&held) {
        crew.hold(count, 0, 0);
    }
    let mut out = Account::default();
    let mut total = 8;
    let mut recent = 0;
    let mut range = (6, 8);
    for (t, row) in rows.iter().enumerate() {
        if t > 0 && t % 60 == 0 {
            range = if recent >= 900 * rate {
                (9, 10)
            } else {
                (6, 8)
            };
            recent = 0;
        }
        for (waiting, &offered) in tick.weights.iter_mut().zip(row) {
            recent += offered;
            let admitted = offered.min(buffer - *waiting);
            *waiting += admitted;
            out.shed += offered - admitted;
        }
        // Same outer grant for each arm. A fixed request still doesn't adapt;
        // it can only receive the legal part. The follower retains its slack.
        tick.cap = match size {
            Size::Fixed(request) => request.clamp(range.0, range.1),
            Size::Follow(rule) => rule.size(total, range.0).unwrap().min(range.1),
        };
        let next = match divide {
            Divide::Strict(rule) => rules::divide(rule, &held, &tick),
            Divide::Within(width, pick) => pool::within(width, pick, &held, &tick),
        }
        .unwrap();
        out.moved += held
            .iter()
            .zip(&next)
            .map(|(a, b)| a.abs_diff(*b))
            .sum::<u64>();
        for ((waiting, crew), &count) in tick.weights.iter_mut().zip(&mut crews).zip(&next) {
            let ready = crew.hold(count, t as u64, t as u64 + warm);
            let served = (*waiting).min(ready * rate);
            *waiting -= served;
            out.served += served;
        }
        out.end = tick.weights.iter().sum();
        assert!(out.end > 0, "no standing work at tick {t}");
        out.waited += out.end;
        out.paid += tick.cap;
        held = next;
        total = tick.cap;
    }
    assert_eq!(
        buffer * n as u64 + rows.iter().flatten().sum::<u64>(),
        out.served + out.shed + out.end
    );
    out
}

pub(crate) fn print(rows: &[Vec<u64>], rate: u64) {
    print_stock(rows[0].len(), rate);
    let follow = Size::Follow(Follow {
        slack: 8,
        ..Follow::at(4)
    });
    let plant = Plant { rate, warm: 3 };
    // Follow/replay use whole workers on bytes/jobs. Keep their matched-wait criterion
    // for finite work. In open service also require no more refusals or unfinished work.
    let one = plant
        .run(follow, Rule::Hold(Absorb::Soonest), rows)
        .unwrap();
    let waited = one.waited();
    let fixed = (1..=if rate == 1 { 128 } else { 256 })
        .flat_map(|n| {
            [Rule::Remainders, Rule::Hold(Absorb::Soonest)]
                .map(|r| plant.run(Size::Fixed(n), r, rows).unwrap())
        })
        .filter(|f| f.waited() <= waited)
        .map(|f| f.paid)
        .min();
    println!(
        "Warm-up 3; {rate} work units per ready worker. Follow vs cheapest fixed, finite worker-ticks: {} vs {fixed:?}.",
        one.paid
    );
    let follower = open(rows, rate, 3, follow, STRICT);
    let mut matched = None;
    // All fixed requests outside 6..10 collapse onto an endpoint of the grant.
    for n in 6..=10 {
        for divide in [Divide::Strict(Rule::Remainders), STRICT] {
            let f = open(rows, rate, 3, Size::Fixed(n), divide);
            if f.waited <= follower.waited && f.shed <= follower.shed && f.end <= follower.end {
                matched = Some(matched.map_or(f.paid, |old: u64| old.min(f.paid)));
            }
        }
    }
    println!(
        "Follow vs matched fixed, open worker-ticks: {} vs {matched:?}; follower served {}, refused {}, left {}. Fixed request clipped to same grant.",
        follower.paid, follower.served, follower.shed, follower.end
    );
    if rate != 1 {
        return;
    }
    println!(
        "Classes/together/matched, same four class arrivals. Finite paid/wait vs open paid/wait/served/refused/left/moved. Fixed 24 asks for the upper grant when open."
    );
    for (name, size) in [("fixed", Size::Fixed(24)), ("follow", follow)] {
        for (rule, divide) in [("strict", STRICT), ("width 4", WIDE)] {
            let End::Done(old) = pool::run(size, 3, divide, rows).unwrap() else {
                unreachable!()
            };
            let new = open(rows, rate, 3, size, divide);
            println!(
                "{name} {rule}: {}/{} vs {}/{}/{}/{}/{}/{}",
                old.paid,
                old.waited,
                new.paid,
                new.waited,
                new.served,
                new.shed,
                new.end,
                new.moved
            );
        }
    }
}
