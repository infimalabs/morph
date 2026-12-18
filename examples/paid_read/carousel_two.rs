//! Two physical half scans and a common terminal actuator.
use super::arc_mask;

#[cfg(test)]
#[path = "carousel_two_tests.rs"]
mod tests;

#[derive(Clone, Copy)]
struct World {
    rank: u32,
    b: bool,
    clean: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Act(bool),
    Scan(u32, [bool; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    Act(bool),
    Scan(u32, [Next; 2]),
}

struct Desk {
    n: u32,
    head: u32,
    toll: u32,
    cutoff: u32,
    dock: Option<u32>,
}

fn distance(n: u32, a: u32, b: u32) -> u32 {
    let gap = a.abs_diff(b);
    gap.min(n - gap)
}

impl Desk {
    fn travel(&self, a: u32, b: u32) -> u32 {
        distance(self.n, a, b)
    }

    fn finish(&self, site: u32) -> u32 {
        self.dock.map_or(0, |dock| self.travel(site, dock))
    }

    fn first_cost(&self, first: u32) -> u32 {
        self.travel(self.head, first) + self.toll
    }

    fn second_cost(&self, first: u32, second: u32) -> u32 {
        self.travel(first, second) + self.toll + self.finish(second)
    }
}

struct Rights<F> {
    first: u128,
    second: F, // Actual first site and physical yes/no reply.
}

fn starts(mut mask: u128) -> impl Iterator<Item = u32> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let next = mask.trailing_zeros();
        mask &= mask - 1;
        Some(next)
    })
}

fn all(n: u32) -> u128 {
    u128::MAX >> (128 - n)
}

fn side(a: u128, b: u128) -> Option<bool> {
    if b == 0 {
        Some(false)
    } else if a == 0 {
        Some(true)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
struct Band(u32, u32);

impl Band {
    fn meet(self, other: Self) -> Option<Self> {
        let next = Self(self.0.max(other.0), self.1.min(other.1));
        (next.0 <= next.1).then_some(next)
    }

    fn contains(self, x: u32) -> bool {
        (self.0..=self.1).contains(&x)
    }
}

struct Window {
    base: u32,
    low: Band,
    high: Band,
}

// In the ordered chart of starts covering the anchor, the starts covering
// another rank form a prefix or suffix (possibly empty or the full chart).
fn covers(n: u32, base: u32, rank: u32) -> Option<Band> {
    let m = n / 2;
    let first = (rank + 2 * n + 1 - m - base) % n;
    if first < m {
        Some(Band(first, m - 1))
    } else if first > m {
        Some(Band(0, first - m - 1))
    } else {
        None
    }
}

fn window(n: u32, fresh: u128, opposite: u128, spent: u128) -> Option<Window> {
    let m = n / 2;
    let base = (opposite.trailing_zeros() + n + 1 - m) % n;
    let antipode = |rank| (rank + m) % n;
    let mut legal = Band(0, m - 1);
    for rank in starts(opposite).chain(starts(fresh).map(antipode)) {
        legal = legal.meet(covers(n, base, rank)?)?;
    }
    let (mut left, mut right) = (legal.1, legal.0);
    for rank in starts(spent) {
        let exclude = covers(n, base, antipode(rank))?;
        if exclude.0 == 0 {
            left = left.min(exclude.1);
        } else {
            right = right.max(exclude.0);
        }
    }
    Some(Window {
        base,
        low: legal.meet(Band(0, left))?,
        high: legal.meet(Band(right, m - 1))?,
    })
}

impl Window {
    // Each chart position has two physical lifts. The polarity says which
    // physical reply names the opposite-of-clean branch.
    fn lifts(&self, n: u32, chart: u32) -> [(u32, bool); 2] {
        let s = (self.base + chart) % n;
        [(s, true), ((s + n / 2) % n, false)]
    }

    fn chart(&self, n: u32, physical: u32) -> u32 {
        (physical + n - self.base) % (n / 2)
    }

    fn pairs(&self, first: u32) -> impl Iterator<Item = Band> {
        [
            self.low.contains(first).then_some(self.high),
            self.high.contains(first).then_some(self.low),
        ]
        .into_iter()
        .flatten()
    }
}

fn mixed_plan(first: u32, yes: bool, second: u32, second_yes: bool, clean_b: bool) -> Plan {
    let mut verdicts = [!clean_b; 2];
    verdicts[usize::from(!second_yes)] = clean_b;
    let mut branches = [Next::Act(clean_b); 2];
    branches[usize::from(yes)] = Next::Scan(second, verdicts);
    Plan::Scan(first, branches)
}

fn search_mixed<F: Fn(u32, bool) -> u128>(
    desk: &Desk,
    rights: &Rights<F>,
    win: &Window,
    clean_b: bool,
) -> Option<(u32, Plan)> {
    let mut best = None;
    for first in starts(rights.first) {
        let first_chart = win.chart(desk.n, first);
        let yes = win.lifts(desk.n, first_chart)[0].0 == first;
        for band in win.pairs(first_chart) {
            for second in starts((rights.second)(first, yes)) {
                let chart = win.chart(desk.n, second);
                if !band.contains(chart) {
                    continue;
                }
                let second_yes = win.lifts(desk.n, chart)[0].0 == second;
                let cost = desk.first_cost(first) + desk.second_cost(first, second);
                consider(desk, &mut best, cost, || {
                    mixed_plan(first, yes, second, second_yes, clean_b)
                });
            }
        }
    }
    best
}

fn nearest(m: u32, from: u32, band: Band) -> u32 {
    if band.contains(from) {
        from
    } else if distance(m, from, band.0) <= distance(m, from, band.1) {
        band.0
    } else {
        band.1
    }
}

// With both lifts available and no terminal travel, only the ends of the
// first band, the head, and the ends of the destination band can minimize
// the sum of the two quotient distances.
fn endpoint_mixed(desk: &Desk, win: &Window, clean_b: bool) -> Option<(u32, Plan)> {
    let m = desk.n / 2;
    let head = win.chart(desk.n, desk.head);
    let mut best = None;
    for (from, to) in [(win.low, win.high), (win.high, win.low)] {
        for s in [from.0, from.1, head, to.0, to.1] {
            if !from.contains(s) {
                continue;
            }
            let t = nearest(m, s, to);
            let [a, b] = win.lifts(desk.n, s);
            let (first, yes) = if desk.travel(desk.head, a.0) <= desk.travel(desk.head, b.0) {
                a
            } else {
                b
            };
            let [a, b] = win.lifts(desk.n, t);
            let (second, second_yes) = if desk.travel(first, a.0) <= desk.travel(first, b.0) {
                a
            } else {
                b
            };
            let cost = desk.first_cost(first) + desk.second_cost(first, second);
            consider(desk, &mut best, cost, || {
                mixed_plan(first, yes, second, second_yes, clean_b)
            });
        }
    }
    best
}

fn consider(desk: &Desk, best: &mut Option<(u32, Plan)>, cost: u32, plan: impl FnOnce() -> Plan) {
    if cost <= desk.cutoff && best.as_ref().is_none_or(|(old, _)| cost < *old) {
        *best = Some((cost, plan()));
    }
}

fn honest_branch(
    desk: &Desk,
    a: u128,
    b: u128,
    first: u32,
    permitted: impl FnOnce() -> u128,
) -> Option<(u32, Next)> {
    if let Some(action) = side(a, b) {
        return Some((desk.finish(first), Next::Act(action)));
    }
    starts(permitted())
        .filter_map(|second| {
            let half = arc_mask(desk.n, second, desk.n / 2);
            let no = side(a & !half, b & !half)?;
            let yes = side(a & half, b & half)?;
            Some((
                desk.second_cost(first, second),
                Next::Scan(second, [no, yes]),
            ))
        })
        .min_by_key(|(cost, _)| *cost)
}

fn solve<F: Fn(u32, bool) -> u128>(
    desk: &Desk,
    rights: &Rights<F>,
    worlds: &[World],
    free_lifts: bool,
) -> Option<(u32, Plan)> {
    let (mut a, mut b, mut clean) = (0, 0, 0);
    for world in worlds {
        let bit = 1u128 << world.rank;
        if world.b {
            b |= bit;
        } else {
            a |= bit;
        }
        if world.clean {
            clean |= bit;
        }
    }
    if a | b == 0 {
        return None;
    }
    if let Some(action) = side(a, b) {
        let cost = desk.finish(desk.head);
        return (cost <= desk.cutoff).then_some((cost, Plan::Act(action)));
    }
    let (clean_a, clean_b) = (a & clean, b & clean);
    if clean_a != 0 && clean_b != 0 {
        return None;
    }
    if clean != 0 {
        let other = if clean_b != 0 { a } else { b };
        let own = if clean_b != 0 { b } else { a };
        let win = window(desk.n, clean, other, own & !clean)?;
        return if free_lifts && desk.dock.is_none() {
            endpoint_mixed(desk, &win, clean_b != 0)
        } else {
            search_mixed(desk, rights, &win, clean_b != 0)
        };
    }

    let mut best = None;
    for first in starts(rights.first) {
        let half = arc_mask(desk.n, first, desk.n / 2);
        let Some((no_cost, no)) = honest_branch(desk, a & !half, b & !half, first, || {
            (rights.second)(first, false)
        }) else {
            continue;
        };
        let Some((yes_cost, yes)) = honest_branch(desk, a & half, b & half, first, || {
            (rights.second)(first, true)
        }) else {
            continue;
        };
        let cost = desk.first_cost(first) + no_cost.max(yes_cost);
        consider(desk, &mut best, cost, || Plan::Scan(first, [no, yes]));
    }
    best
}

const FIXTURE: [World; 5] = [
    World {
        rank: 0,
        b: true,
        clean: false,
    },
    World {
        rank: 2,
        b: true,
        clean: false,
    },
    World {
        rank: 7,
        b: false,
        clean: true,
    },
    World {
        rank: 3,
        b: false,
        clean: false,
    },
    World {
        rank: 11,
        b: false,
        clean: false,
    },
];
const SITES: u32 = 12;
const HEAD: u32 = 2;

pub(super) fn cli(args: &[String]) -> Result<(), &'static str> {
    if !args.is_empty() {
        return Err("two-scan takes no arguments");
    }
    let mut desk = Desk {
        n: SITES,
        head: HEAD,
        toll: 1,
        cutoff: 6,
        dock: None,
    };
    let free = all(desk.n);
    let rights = Rights {
        first: free,
        second: |_, _| free,
    };
    let oriented = (1 << 0) | (1 << 9);
    let pinned = Rights {
        first: oriented,
        second: |_, _| oriented,
    };
    println!(
        "mixed ring: head {}, cutoff {}, toll/probe {}",
        desk.head, desk.cutoff, desk.toll
    );
    println!(
        "both physical lifts: {:?}",
        solve(&desk, &rights, &FIXTURE, true)
    );
    println!(
        "B-oriented sites only: {:?}",
        solve(&desk, &pinned, &FIXTURE, false)
    );
    desk.dock = Some(desk.head);
    println!(
        "must return to head: {:?}",
        solve(&desk, &rights, &FIXTURE, false)
    );
    println!("Act(false)=chute A, Act(true)=chute B; scan branches are [no, yes]");
    Ok(())
}
