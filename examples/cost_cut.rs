//! Where to cut an ordered range when the two answers cost differently.
//!
//! ```sh
//! cargo run --release --example cost_cut
//! cargo run --release --example cost_cut -- find FILE NEEDLE [CHEAP DEAR]
//! cargo run --release --example cost_cut -- table CHEAP DEAR [BOUND]
//! ```
#[path = "stations/grid.rs"]
mod grid;
#[path = "support/probe_share.rs"]
mod probe_share;
#[path = "support/snapshot.rs"]
pub mod snapshot;
use morph::LogScale;
use morph::cubic::{CubicStep, Orientation};
use morph::partition::Partition;
use morph::split::{self, Weights};
use probe_share::{Costs, branch_masses, halving, share_rule};
use std::error::Error;

#[cfg(test)]
#[path = "cost_cut/cells.rs"]
mod cells;
#[cfg(test)]
#[path = "cost_cut/continuation.rs"]
mod continuation;
#[cfg(test)]
#[path = "cost_cut/precision.rs"]
mod precision;
// The price and cell witnesses count prefixes under their own bounds.
#[cfg(test)]
#[path = "../src/search/prefix.rs"]
mod prefix;
#[cfg(test)]
#[path = "cost_cut/prices.rs"]
mod prices;
#[cfg(test)]
#[path = "cost_cut/sparse.rs"]
mod sparse;
#[cfg(test)]
#[path = "cost_cut/tests.rs"]
mod tests;

const TRIED: usize = 4_096; // every cut is tried at every size up to here
const TOP: usize = 1_000_000; // rules are compared with the proved optimum up to here

/// Worst-case cost and cost summed over every possible answer, by range size.
struct Bill {
    worst: Vec<u32>,
    sum: Vec<u64>,
}

/// Follow one rule. `kept(n)` is how many of `n` candidates the cheap answer keeps.
fn bill(c: Costs, top: usize, kept: impl Fn(usize) -> usize) -> Bill {
    let (mut worst, mut sum) = (vec![0; top + 1], vec![0; top + 1]);
    for n in 2..=top {
        let a = kept(n);
        assert!((1..n).contains(&a));
        let b = n - a;
        worst[n] = (c.cheap as u32 + worst[a]).max(c.dear as u32 + worst[b]);
        sum[n] = (a * c.cheap + b * c.dear) as u64 + sum[a] + sum[b];
    }
    Bill { worst, sum }
}

/// Try every cut of every size: the least worst case and the least sum.
fn tried(c: Costs, top: usize) -> Bill {
    let (mut worst, mut sum) = (vec![0u32; top + 1], vec![0u64; top + 1]);
    for n in 2..=top {
        let cuts = (1..n).map(|a| (a, n - a));
        let least = cuts
            .clone()
            .map(|(a, b)| (c.cheap as u32 + worst[a]).max(c.dear as u32 + worst[b]))
            .min();
        let total = cuts
            .map(|(a, b)| (a * c.cheap + b * c.dear) as u64 + sum[a] + sum[b])
            .min();
        (worst[n], sum[n]) = (least.unwrap(), total.unwrap());
    }
    Bill { worst, sum }
}

/// Largest range always settled within each budget: one candidate below the
/// dear cost, otherwise the two smaller budgets added. Stops at `reach`.
fn capacity(c: Costs, reach: u128) -> Vec<u128> {
    let mut full: Vec<u128> = Vec::new();
    loop {
        let t = full.len();
        let next = if t < c.dear {
            1
        } else {
            full[t - c.cheap] + full[t - c.dear]
        };
        full.push(next);
        if next >= reach {
            return full;
        }
    }
}

/// Fill the cheap side only after reserving the dear side's previous full tree.
/// `full` covers the initial size; each surviving size gets its own least budget.
fn joint_cut(c: Costs, full: &[u128], n: usize) -> usize {
    let t = full.partition_point(|&count| count < n as u128);
    let reserve = full[(t - c.dear).saturating_sub(1)]; // one candidate at t = dear
    full[t - c.cheap].min(n as u128 - reserve) as usize
}

/// The nth leaf expands a cheapest prefix at cost budget − dear. The two
/// new edges therefore increase the sum of costs by budget + cheap.
fn best(c: Costs, top: usize) -> Bill {
    let full = capacity(c, top as u128);
    let (mut worst, mut sum) = (vec![0u32; top + 1], vec![0u64; top + 1]);
    let mut budget = 0;
    for n in 2..=top {
        while full[budget] < n as u128 {
            budget += 1;
        }
        worst[n] = budget as u32;
        sum[n] = sum[n - 1] + (budget + c.cheap) as u64;
    }
    Bill { worst, sum }
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Sizes at which a rule costs more than the optimum.
struct Over {
    sizes: usize,
    first: usize,
    most: f64,
    at: usize,
}

fn over(top: usize, excess: impl Fn(usize) -> f64) -> Over {
    let mut o = Over {
        sizes: 0,
        first: 0,
        most: 0.0,
        at: 0,
    };
    for n in 2..=top {
        let e = excess(n);
        assert!(e >= 0.0);
        if e > 0.0 {
            if o.sizes == 0 {
                o.first = n;
            }
            o.sizes += 1;
            if e > o.most {
                (o.most, o.at) = (e, n);
            }
        }
    }
    o
}

impl std::fmt::Display for Over {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sizes == 0 {
            return write!(f, "never above the best");
        }
        let Over {
            sizes,
            first,
            most,
            at,
        } = self;
        write!(
            f,
            "above the best at {sizes} sizes from {first}, most {most:.4} at {at}"
        )
    }
}

fn worst_over(rule: &Bill, best: &Bill) -> Over {
    over(best.worst.len() - 1, |n| {
        f64::from(rule.worst[n] - best.worst[n])
    })
}

fn mean_over(rule: &Bill, best: &Bill) -> Over {
    over(best.sum.len() - 1, |n| {
        (rule.sum[n] - best.sum[n]) as f64 / n as f64
    })
}

/// Distance of the forced cut from the share at each full size below 2^40,
/// by budget: the cheap share of the full size minus the next smaller one.
fn remainder(c: Costs, cheap: f64) -> Vec<(usize, u128, f64)> {
    let full = capacity(c, 1 << 40);
    let off = |t: usize| full[t] as f64 * cheap - full[t - c.cheap] as f64;
    // The last capacity is the first to reach or exceed the exclusive limit.
    (c.dear..full.len() - 1)
        .map(|t| (t, full[t], off(t)))
        .collect()
}

fn drift(c: Costs, cheap: f64) -> String {
    let all = remainder(c, cheap);
    let far: Vec<_> = all.iter().filter(|r| r.2.abs() >= 0.5).collect();
    match far.first() {
        None => format!(
            "forced cut always within {:.4} of the share",
            all.iter().map(|r| r.2.abs()).fold(0.0, f64::max)
        ),
        Some((t, size, _)) => format!(
            "forced cut half a unit or more from the share at {} of {} budgets, first budget {t} (size {size})",
            far.len(),
            all.len()
        ),
    }
}

fn study(name: &str, c: Costs, odds: LogScale) {
    let parts = split::shares(odds);
    let cheap = parts[0];
    let growth = cheap.powf(-1.0 / c.cheap as f64);
    println!(
        "costs {}:{}, cut odds {name}: the cheap answer keeps {cheap:.6}; one unit of cost divides the range by {growth:.6}",
        c.cheap, c.dear
    );
    let (all, proved) = (tried(c, TRIED), best(c, TOP));
    assert_eq!(all.worst, proved.worst[..=TRIED]);
    assert_eq!(all.sum, proved.sum[..=TRIED]);
    println!(
        "  every cut tried at sizes 2..={TRIED}: the capacity rule and the cheapest-leaf tree agree at every size"
    );
    let (share, half) = (bill(c, TOP, share_rule(parts)), bill(c, TOP, halving));
    println!("     size   worst: best share half     mean: best      share       half");
    for n in [10, 100, 1_000, TRIED, 100_000, TOP] {
        let mean = |b: &Bill| b.sum[n] as f64 / n as f64;
        println!(
            "  {n:7} {:13} {:5} {:4} {:14.4} {:10.4} {:10.4}",
            proved.worst[n],
            share.worst[n],
            half.worst[n],
            mean(&proved),
            mean(&share),
            mean(&half)
        );
    }
    println!(
        "  worst case, sizes 2..={TOP}: share cut {}; halving {}",
        worst_over(&share, &proved),
        worst_over(&half, &proved)
    );
    println!(
        "  mean, sizes 2..={TOP}: share cut {}; halving {}",
        mean_over(&share, &proved),
        mean_over(&half, &proved)
    );
    println!("  full sizes below 2^40: {}", drift(c, cheap));
}

/// Complete words of exact duration `t` on a clock whose labels last `cheap` and `dear` ticks.
fn words(c: Costs, top: usize) -> Vec<u128> {
    let mut count = vec![1u128];
    for t in 1..=top {
        let back = |d: usize| t.checked_sub(d).map_or(0, |s| count[s]);
        count.push(back(c.cheap) + back(c.dear));
    }
    count
}

/// A recent-heavy prior over 256 places. Cut by place or by mass.
fn prior(c: Costs, odds: LogScale) {
    const P: usize = 256;
    let mut before = vec![0u64];
    for k in 0..P {
        let mass = (1024.0 * 2f64.powf(k as f64 / 32.0)).round() as u64;
        before.push(before[k] + mass);
    }
    // Candidates i..j. A test at m keeps m..j on the cheap answer and i..m on the dear one.
    let pay = |i: usize, m: usize, j: usize| {
        c.cheap as u64 * (before[j] - before[m]) + c.dear as u64 * (before[m] - before[i])
    };
    let at = |i: usize, j: usize| i * (P + 1) + j;
    let mut least = vec![0u64; (P + 1) * (P + 1)];
    for len in 2..=P {
        for i in 0..=P - len {
            let j = i + len;
            let cuts = (i + 1..j).map(|m| pay(i, m, j) + least[at(i, m)] + least[at(m, j)]);
            least[at(i, j)] = cuts.min().unwrap();
        }
    }
    let places = Partition::from_ends(&before[1..]).unwrap();
    let by_place = |kept: &dyn Fn(usize) -> usize, i: usize, j: usize| j - kept(j - i);
    let by_mass = |kept: &dyn Fn(usize) -> usize, i: usize, j: usize| {
        let unit = before[j] - kept((before[j] - before[i]) as usize) as u64;
        let (k, offset) = places.locate(unit.min(before[P] - 1)).unwrap();
        let m = if 2 * offset < before[k + 1] - before[k] {
            k
        } else {
            k + 1
        };
        m.clamp(i + 1, j - 1)
    };
    fn spend(
        i: usize,
        j: usize,
        cut: &dyn Fn(usize, usize) -> usize,
        pay: &dyn Fn(usize, usize, usize) -> u64,
    ) -> u64 {
        if j - i < 2 {
            return 0;
        }
        let m = cut(i, j);
        pay(i, m, j) + spend(i, m, cut, pay) + spend(m, j, cut, pay)
    }
    let share = share_rule(split::shares(odds));
    let mean = |total: u64| total as f64 / before[P] as f64;
    println!(
        "recent-heavy prior over {P} places, costs {}:{}: expected cost best {:.4}; share of mass {:.4}; half of mass {:.4}; share of places {:.4}; half of places {:.4}",
        c.cheap,
        c.dear,
        mean(least[at(0, P)]),
        mean(spend(0, P, &|i, j| by_mass(&share, i, j), &pay)),
        mean(spend(0, P, &|i, j| by_mass(&halving, i, j), &pay)),
        mean(spend(0, P, &|i, j| by_place(&share, i, j), &pay)),
        mean(spend(0, P, &|i, j| by_place(&halving, i, j), &pay)),
    );
}

// The answer is the shortest matching prefix among lengths lo+1..=hi.
fn search(
    size: usize,
    kept: impl Fn(usize) -> usize,
    mut holds: impl FnMut(usize) -> bool,
) -> (usize, usize, usize) {
    let (mut lo, mut hi, mut passes, mut fails) = (0, size, 0, 0);
    while hi - lo > 1 {
        let m = hi - kept(hi - lo);
        if holds(m) {
            (hi, fails) = (m, fails + 1);
        } else {
            (lo, passes) = (m, passes + 1);
        }
    }
    (hi, passes, fails)
}

/// Find the first line whose prefix contains the needle. Containing it is the dear answer.
fn find(path: &str, needle: &str, c: Costs) -> Result<(), Box<dyn Error>> {
    let text = snapshot::text(path)?;
    let lines: Vec<&str> = text.lines().collect();
    if needle.is_empty() || !lines.iter().any(|line| line.contains(needle)) {
        return Err("the needle must be a nonempty text found in the file".into());
    }
    let size = lines.len();
    println!(
        "{path}: {size} lines, first line containing {needle:?}; costs {}:{}",
        c.cheap, c.dear
    );
    let share = share_rule(branch_masses(c));
    let full = capacity(c, size as u128);
    let joint = |n| joint_cut(c, &full, n);
    let rules: [(&str, &dyn Fn(usize) -> usize); 3] = [
        ("share cut", &share),
        ("halving", &halving),
        ("capacity", &joint),
    ];
    for (name, kept) in rules {
        let (mut requested, mut inspected) = (0, 0);
        let (found, passes, fails) = search(size, kept, |m| {
            requested += m;
            let hit = lines[..m].iter().position(|line| line.contains(needle));
            inspected += hit.map_or(m, |i| i + 1);
            hit.is_some()
        });
        assert!(
            lines[found - 1].contains(needle)
                && !lines[..found - 1].iter().any(|l| l.contains(needle))
        );
        // Plant the boundary at every line in turn and replay the same rule.
        let (mut worst, mut sum) = (0, 0);
        for planted in 1..=size {
            let (hit, p, f) = search(size, kept, |m| m >= planted);
            assert_eq!(hit, planted);
            worst = worst.max(p * c.cheap + f * c.dear);
            sum += p * c.cheap + f * c.dear;
        }
        let plan = bill(c, size, kept);
        assert_eq!(
            (worst as u32, sum as u64),
            (plan.worst[size], plan.sum[size])
        );
        println!(
            "  {name:9}: line {found} after {passes} cheap and {fails} dear tests, cost {}, lines requested {requested}, inspected {inspected}; over every possible line: worst {worst}, mean {:.4}",
            passes * c.cheap + fails * c.dear,
            sum as f64 / size as f64
        );
    }
    println!(
        "  least possible worst case for {size} lines: {}",
        full.len() - 1
    );
    Ok(())
}

fn costs(cheap: Option<String>, dear: Option<String>) -> Result<Costs, Box<dyn Error>> {
    let (cheap, dear) = match (cheap, dear) {
        (None, None) => (1, 2),
        (Some(a), Some(b)) => (a.parse()?, b.parse()?),
        _ => return Err("give both costs or neither".into()),
    };
    if !(1..=64).contains(&cheap) || !(cheap..=64).contains(&dear) {
        return Err("costs are whole numbers with 1 <= CHEAP <= DEAR <= 64".into());
    }
    Ok(Costs { cheap, dear })
}

fn table(c: Costs, bound: usize) {
    let (proved, share, half) = (
        best(c, bound),
        bill(c, bound, share_rule(branch_masses(c))),
        bill(c, bound, halving),
    );
    let checked = bound.min(TRIED);
    assert_eq!(tried(c, checked).worst, proved.worst[..=checked]);
    println!(
        "costs {}:{}; worst-case cost by size: best, share cut, halving",
        c.cheap, c.dear
    );
    for n in 1..=bound {
        println!(
            "{n} {} {} {}",
            proved.worst[n], share.worst[n], half.worst[n]
        );
    }
}

fn report() -> Result<(), Box<dyn Error>> {
    let station = |q, way| CubicStep::new(q, way).map(CubicStep::scale);
    let supergolden = station(-1.0, Orientation::Reciprocal).ok_or("station")?;
    let named = [
        ("unity", 1, 1, station(0.0, Orientation::Forward)),
        ("golden", 1, 2, station(2.0, Orientation::Forward)),
        ("plastic", 2, 3, station(1.0, Orientation::Forward)),
        ("supergolden twice", 1, 3, supergolden.compose(supergolden)),
    ];
    let mut rules: Vec<(&str, LogScale)> = Vec::new();
    for (name, cheap, dear, scale) in named {
        let (c, scale) = (Costs { cheap, dear }, scale.ok_or("station")?);
        // The station is the base of the cost equation, not a fitted number.
        let [a, b] = branch_masses(c);
        assert!((scale.ln() - (a / b).ln()).abs() < 1e-12);
        study(name, c, scale);
        rules.push((name, scale));
    }
    let golden = capacity(Costs { cheap: 1, dear: 2 }, 1 << 40);
    let plastic = capacity(Costs { cheap: 2, dear: 3 }, 1 << 40);
    let clock = |cheap, dear| words(Costs { cheap, dear }, 80);
    assert!((0..58).all(|t| golden[t] == clock(1, 2)[t] && plastic[t] == clock(2, 3)[t + 2]));
    println!(
        "ranges settled within 13 golden and 21 plastic units of cost: {} and {}, the word counts of the 13- and 23-tick packet frames",
        golden[13], plastic[21]
    );
    println!("every other pair of coprime costs up to 8, sizes 2..={TOP}");
    for dear in 2..=8usize {
        for cheap in (1..dear).filter(|&cheap| gcd(cheap, dear) == 1) {
            if named.iter().any(|&(_, a, b, _)| (a, b) == (cheap, dear)) {
                continue;
            }
            let c = Costs { cheap, dear };
            let (parts, proved) = (branch_masses(c), best(c, TOP));
            let share = bill(c, TOP, share_rule(parts));
            let kept = parts[0];
            println!(
                "  {cheap}:{dear} divides by {:.6}: worst case {}; mean {}; {}",
                kept.powf(-1.0 / cheap as f64),
                worst_over(&share, &proved),
                mean_over(&share, &proved),
                drift(c, kept)
            );
        }
    }
    println!("the wrong rule for the costs, size {TOP}: worst case / mean");
    for (_, cheap, dear, _) in named {
        let c = Costs { cheap, dear };
        let cells: Vec<String> = rules
            .iter()
            .map(|&(name, scale)| {
                let b = bill(c, TOP, share_rule(split::shares(scale)));
                format!(
                    "{name} {}/{:.2}",
                    b.worst[TOP],
                    b.sum[TOP] as f64 / TOP as f64
                )
            })
            .collect();
        println!("  true costs {cheap}:{dear}: {}", cells.join("; "));
    }
    prior(Costs { cheap: 1, dear: 2 }, rules[1].1);
    find(
        "examples/support/snapshot/field-records.txt",
        "calibration checkpoint",
        Costs { cheap: 1, dear: 2 },
    )
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run(
        "binary costs (line 221 / worst of 846; worst of one million at 1:2,2:3,1:3)",
        |x, _| {
            let cut = |w: &Weights<'_>, n: usize| {
                (w.ends(n as u64).next().unwrap() as usize).clamp(1, n - 1)
            };
            let pair = [x, 1.0 - x];
            let w = Weights::of(&pair).unwrap();
            let (hit, passes, fails) = search(846, |n| cut(&w, n), |m| m >= 221);
            assert_eq!(hit, 221);
            let paid = passes + 2 * fails;
            let bills = [(1, 2), (2, 3), (1, 3)].map(|(cheap, dear)| {
                let p = x.powi(cheap as i32);
                let pair = [p, 1.0 - p];
                let w = Weights::of(&pair).unwrap();
                let costs = bill(Costs { cheap, dear }, TOP, |n| cut(&w, n));
                (costs.worst[846], costs.worst[TOP])
            });
            format!(
                "{paid}/{};{}/{}/{}",
                bills[0].0, bills[0].1, bills[1].1, bills[2].1
            )
        },
    ) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => report(),
        Some("find") => {
            let (path, needle) = (args.next(), args.next());
            let c = costs(args.next(), args.next())?;
            match (path, needle, args.next()) {
                (Some(path), Some(needle), None) => find(&path, &needle, c),
                _ => Err("usage: cost_cut find FILE NEEDLE [CHEAP DEAR]".into()),
            }
        }
        Some("table") => {
            let c = costs(args.next(), args.next())?;
            let bound: usize = args.next().as_deref().unwrap_or("64").parse()?;
            if !(1..=TOP).contains(&bound) || args.next().is_some() {
                return Err("usage: cost_cut table CHEAP DEAR [BOUND up to 1000000]".into());
            }
            table(c, bound);
            Ok(())
        }
        Some(_) => {
            Err("usage: cost_cut [find FILE NEEDLE [CHEAP DEAR] | table CHEAP DEAR [BOUND]]".into())
        }
    }
}
