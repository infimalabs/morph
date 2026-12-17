//! Three intervals, three answer costs: `three_answers [largest size, 3..=255]`.
#[path = "stations/grid.rs"]
mod grid;
use morph::cubic::{CubicStep, Orientation};
use morph::split::Weights;
use std::error::Error;

type Triple = [usize; 3];
const INF: usize = usize::MAX;

// Zero-width answers cannot occur. Nonempty children must be solvable and smaller.
fn charge(parts: Triple, costs: Triple, earlier: &[usize]) -> usize {
    let mut worst = 0;
    for (n, c) in parts.into_iter().zip(costs) {
        if n == 0 {
            continue;
        }
        match earlier.get(n) {
            Some(&w) if w != INF => worst = worst.max(c + w),
            _ => return INF,
        }
    }
    worst
}

fn best(n: usize, costs: Triple, strict: bool, earlier: &[usize]) -> (usize, Triple) {
    let mut result = (INF, [0; 3]);
    for a in 0..=n {
        for b in 0..=n - a {
            let cuts = [a, b, n - a - b];
            if strict && cuts.iter().any(|k| k % 2 == 0) {
                continue;
            }
            let w = charge(cuts, costs, earlier);
            if w < result.0 {
                result = (w, cuts);
            }
        }
    }
    result
}

fn capacities(costs: Triple, strict: bool, bound: usize) -> Vec<usize> {
    let mut full = vec![1];
    while *full.last().unwrap() < bound {
        let t = full.len();
        let children = costs.map(|c| t.checked_sub(c).map_or(0, |s| full[s]));
        let can_branch = if strict {
            !children.contains(&0)
        } else {
            children.iter().filter(|&&v| v > 0).count() >= 2
        };
        full.push(if can_branch { children.iter().sum() } else { 1 });
    }
    full
}

fn weights(costs: Triple) -> [f64; 3] {
    let x = match costs {
        [1, 1, 1] => return [1.0; 3],
        [2, 2, 3] => CubicStep::new(2.0, Orientation::Reciprocal),
        [1, 1, 3] => CubicStep::new(-2.0, Orientation::Forward),
        _ => None,
    }
    .map(|s| s.scale().factor().unwrap())
    .unwrap_or_else(|| {
        let (mut l, mut h) = (0.0_f64, 1.0);
        for _ in 0..54 {
            let x = (l + h) / 2.0;
            if costs.iter().map(|&c| x.powi(c as i32)).sum::<f64>() < 1.0 {
                l = x;
            } else {
                h = x;
            }
        }
        (l + h) / 2.0
    });
    costs.map(|c| x.powi(c as i32))
}

fn ends(weights: &[f64; 3], budget: usize) -> Triple {
    let mut cuts = Weights::of(weights).unwrap().ends(budget as u64);
    let mut previous = 0;
    std::array::from_fn(|_| {
        let end = cuts.next().unwrap() as usize;
        let width = end - previous;
        previous = end;
        width
    })
}

// Round each quota separately; if the sum misses, make the least squared-error
// one-unit correction. Exact ties favor the first label. Return the raw sum too.
fn separate(weights: &[f64; 3], budget: usize) -> (Triple, usize) {
    let total = weights.iter().sum::<f64>();
    let ideal = weights.map(|p| (p / total) * budget as f64);
    let mut widths = ideal.map(|v| v.round_ties_even() as usize);
    let sum = widths.iter().sum();
    if sum != budget {
        assert_eq!(budget.abs_diff(sum), 1);
        let sign = if sum < budget { 1.0 } else { -1.0 };
        let error = |i: usize| sign * (ideal[i] - widths[i] as f64);
        let mut pick = 0;
        for i in 1..3 {
            if error(i) > error(pick) {
                pick = i;
            }
        }
        if sum < budget {
            widths[pick] += 1;
        } else {
            widths[pick] -= 1;
        }
    }
    (widths, sum)
}

fn expand(parts: Triple, strict: bool) -> Triple {
    if strict {
        parts.map(|k| 1 + 2 * k)
    } else {
        parts
    }
}

// Plant each boundary in the ordered range and answer both cut comparisons.
fn replay(cuts: &[Triple], costs: Triple, n: usize) -> usize {
    (0..n)
        .map(|target| {
            let (mut lo, mut len, mut paid) = (0, n, 0);
            while len > 1 {
                let widths = cuts[len];
                let (left, right) = (lo + widths[0], lo + widths[0] + widths[1]);
                let answer = usize::from(target >= left) + usize::from(target >= right);
                lo = [lo, left, right][answer];
                len = widths[answer];
                paid += costs[answer];
            }
            assert_eq!((lo, len), (target, 1));
            paid
        })
        .max()
        .unwrap()
}

fn study(costs: Triple, strict: bool, bound: usize) {
    let full = capacities(costs, strict, bound);
    let w = weights(costs);
    let mut bills: [Vec<usize>; 4] = std::array::from_fn(|_| vec![0; bound + 1]);
    let mut ends_plan = vec![[0; 3]; bound + 1];
    let mut peak = [(0, 1); 3];
    let mut witness = None;
    let mut mismatch = None;
    let (mut raw_off, mut different_costs) = (0, 0);
    let mode = if strict {
        "three nonempty"
    } else {
        "empty allowed"
    };
    println!("\ncosts {costs:?}, {mode}: n best ends thirds parts-repaired");
    println!("1 0 0 0 0");
    for n in 2..=bound {
        if strict && n % 2 == 0 {
            for b in &mut bills {
                b[n] = INF;
            }
            println!("{n} impossible");
            continue;
        }
        let (opt, opt_cut) = best(n, costs, strict, &bills[0][..n]);
        assert_eq!(opt, full.partition_point(|&c| c < n));
        bills[0][n] = opt;
        let m = if strict { (n - 3) / 2 } else { n };
        let (adjusted, sum) = separate(&w, m);
        if sum != m {
            raw_off += 1;
            mismatch.get_or_insert((n, m, sum));
        }
        let cut = expand(ends(&w, m), strict);
        ends_plan[n] = cut;
        let rules = [
            cut,
            expand(ends(&[1.0; 3], m), strict),
            expand(adjusted, strict),
        ];
        for (i, parts) in rules.into_iter().enumerate() {
            assert_eq!(parts.iter().sum::<usize>(), n);
            let b = &mut bills[i + 1];
            let cost = charge(parts, costs, &b[..n]);
            assert!(cost != INF && cost >= opt);
            b[n] = cost;
            if cost - opt > peak[i].0 {
                peak[i] = (cost - opt, n);
            }
        }
        if bills[1][n] != opt {
            witness.get_or_insert((n, opt, opt_cut, cut, bills[1][n]));
        }
        different_costs += usize::from(bills[1][n] != bills[3][n]);
        println!("{n} {opt} {} {} {}", bills[1][n], bills[2][n], bills[3][n]);
    }
    println!("max excess / first size attaining it (ends, thirds, repaired): {peak:?}");
    if let Some((n, best, ideal, actual, cost)) = witness {
        println!(
            "first ends miss: n={n}, optimal {ideal:?} costs {best}; issued {actual:?} costs {cost}"
        );
    } else {
        println!("no ends miss through {bound}");
    }
    println!(
        "independent raw quota sum missed {raw_off} times; first (size,budget,sum) {mismatch:?}; repaired cost differed from ends at {different_costs} sizes"
    );
    let n = bound - usize::from(strict && bound.is_multiple_of(2));
    let paid = replay(&ends_plan, costs, n);
    assert_eq!(paid, bills[1][n]);
    println!("planted and recovered all {n} boundaries; maximum paid {paid}");
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run(
        "ternary peak excess (optional/strict at 2:2:3 and 1:1:3, n<=81)",
        |x, _| {
            let pairs = [[2usize, 2, 3], [1, 1, 3]].map(|costs| {
                let w = costs.map(|c| x.powi(c as i32));
                let peaks = [false, true].map(|strict| {
                    let full = capacities(costs, strict, 81);
                    let mut bills = [0; 82];
                    let mut peak = 0;
                    for n in (2 + usize::from(strict)..=81).step_by(1 + usize::from(strict)) {
                        let units = if strict { (n - 3) / 2 } else { n };
                        bills[n] = charge(expand(ends(&w, units), strict), costs, &bills[..n]);
                        peak = peak.max(bills[n] - full.partition_point(|&cap| cap < n));
                    }
                    peak
                });
                format!("{}/{}", peaks[0], peaks[1])
            });
            pairs.join(";")
        },
    ) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    let bound = args.next().as_deref().unwrap_or("81").parse()?;
    if !(3..=255).contains(&bound) || args.next().is_some() {
        return Err("usage: three_answers [largest size 3..=255]".into());
    }
    for costs in [[2, 2, 3], [1, 1, 3], [1, 1, 1], [1, 2, 3]] {
        for strict in [false, true] {
            study(costs, strict, bound);
        }
    }
    Ok(())
}
