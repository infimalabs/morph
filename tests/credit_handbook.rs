//! Replay the grant handbook: exact proofs on small grids, historical controls on fixed tapes.
#[path = "credit/archive.rs"]
mod archive;
#[path = "credit/checkpoint.rs"]
mod checkpoint;
#[cfg(feature = "experimental-grants")]
#[path = "credit/exchange.rs"]
mod exchange;
#[path = "credit/grid.rs"]
mod grid;
#[path = "credit/migration.rs"]
mod migration;
#[path = "../examples/support/mt19937.rs"]
mod mt19937;
#[path = "credit/queued.rs"]
mod queued;
#[path = "credit/reports.rs"]
mod reports;
#[cfg(feature = "experimental-grants")]
#[path = "credit/resize.rs"]
mod resize;
#[path = "credit/withdrawal.rs"]
mod withdrawal;
use grid::{Grid, Rule, Run};
use morph::{
    credit::{Credit, Share, serve},
    partition::Partition,
    turn,
};
use std::collections::HashSet;

const RULES: [Rule; 5] = [
    Rule::OwedMost,
    Rule::Chain,
    Rule::LeadingGroups,
    Rule::LargestRemainder,
    Rule::RepairOnDemand,
];

fn ratio(a: i64, b: i64) -> String {
    let (mut u, mut v) = (a.abs(), b);
    while v != 0 {
        (u, v) = (v, u % v);
    }
    if b == u {
        (a / u).to_string()
    } else {
        format!("{}/{}", a / u, b / u)
    }
}

#[test]
fn identical_winners_can_leave_adjacent_checkpoints() {
    let (first, carry) = Credit::EVEN.grant(1, Share::of(1, 1).unwrap());
    assert_eq!((first, carry.bits()), (1, 0));
    for high in [1_u64, 1 << 63, u64::MAX] {
        let probe = Share::of(high.wrapping_neg(), high).unwrap();
        let grants = [high - 1, high].map(|word| {
            let share = if word == 0 {
                Share::NOTHING
            } else {
                Share::of(word, word.wrapping_neg()).unwrap()
            };
            let (second, saved) = carry.grant(1, share);
            assert_eq!((second, saved.bits()), (0, word));
            Credit::from_bits(saved.bits()).grant(1, probe).0
        });
        assert_eq!(grants, [0, 1]);
    }
}

#[test]
fn grant_threshold_differences_use_one_frozen_opening() {
    const D: u128 = 1 << 64;
    fn grant_pair(n: u128, i: u128, j: u128) -> (i32, i32) {
        fn share(p: u128) -> Share {
            match p {
                0 => Share::NOTHING,
                D => Share::ALL,
                _ => Share::of(p as u64, (D - p) as u64).unwrap(),
            }
        }
        let step = D / n;
        let opening = Credit::from_bits((i * step) as u64);
        let p = (n - j) * step;
        (
            i32::try_from(opening.grant(1, share(p)).0).unwrap(),
            i32::try_from(opening.grant(1, share(p.saturating_sub(1))).0).unwrap(),
        )
    }

    for n in [1, 2, 8, 32] {
        let (mut norm, mut before, mut after) = (0, 0, 0);
        for i in 0..n {
            let (mut weak, mut strict) = grant_pair(n, i, 0);
            assert_eq!((weak, strict), (1, i32::from(i > 0)));
            norm += weak.pow(2);
            before += (weak - strict).pow(2);
            for j in 0..n {
                let (next_weak, next_strict) = grant_pair(n, i, j + 1);
                assert_eq!(next_weak, i32::from(i > j));
                assert_eq!(next_strict, i32::from(i > j + 1));
                let delta = weak - next_weak;
                assert_eq!(delta, i32::from(i == j));
                after += (delta - (strict - next_strict)).pow(2);
                (weak, strict) = (next_weak, next_strict);
                norm += weak.pow(2);
                before += (weak - strict).pow(2);
            }
        }
        let n = n as i32;
        assert_eq!((norm, before, after), (n * (n + 1) / 2, n, 2 * n - 1));
    }

    for i in [0, 1, D / 2, D - 2, D - 1] {
        // At full width, neither `D` nor its sentinel column fits u64.
        assert_eq!(grant_pair(D, i, 0), (1, i32::from(i > 0)));
        assert_eq!(grant_pair(D, i, i), (1, 0));
        assert_eq!(grant_pair(D, i, i + 1), (0, 0));
        assert_eq!(grant_pair(D, i, D), (0, 0));
    }
}

#[test]
fn interrupted_and_moving_cuts() {
    let share = |q| Share::of(q, 4 - q).unwrap();
    let mut c = Credit::EVEN;
    let (mut received, mut target, mut reset) = (0, 0, 0);
    for ((units, q), expected) in [(4, 1), (2, 1), (6, 3)].into_iter().zip([1, 1, 4]) {
        let (a, next) = c.grant(units, share(q));
        c = next;
        received += a;
        target += (units * q) as i64;
        reset += units * u64::from(q >= 2);
        assert_eq!(a, expected);
        assert_eq!(
            i128::from(c.bits()) - (1i128 << 63),
            i128::from(target - 4 * received as i64) << 62
        );
        println!(
            "{units} @ {}: grant {a}:{} target {} issued {received} credit {}",
            ratio(q as i64, 4),
            units - a,
            ratio(target, 4),
            ratio(target - 4 * received as i64, 4)
        );
    }
    assert_eq!((received, reset), (6, 6));
    println!(
        "Carried {received}:{}; reset each unit {reset}:{}",
        12 - received,
        12 - reset
    );
    for phase in 0..4u64 {
        for q in 0..=4 {
            for units in 0..=8 {
                let initial = Credit::from_bits(phase << 62);
                let (count, end) = initial.grant(units, share(q));
                let exact = phase + q * units;
                assert_eq!((count, end.bits()), (exact / 4, (exact % 4) << 62));
                let (mut c, mut total) = (initial, 0);
                for _ in 0..units {
                    let (grant, next) = c.grant(1, share(q));
                    c = next;
                    total += grant;
                }
                assert_eq!((total, c), (count, end));
            }
        }
    }
    let even = |twice: u64| (twice >> 1) + u64::from(twice % 4 == 3);
    println!(
        "Ties-to-even grant delta: {}; independent P(no A in 8): {}",
        even(3) - even(1),
        ratio(3i64.pow(8), 4i64.pow(8))
    );
    let (mut parent, mut child, mut leaf, mut product) = (Credit::EVEN, Credit::EVEN, 0, 0);
    for t in 0..8u64 {
        let (got, next) = parent.grant(1, share(2));
        parent = next;
        let (got, next) = child.grant(got, share(4 * (t % 2)));
        child = next;
        leaf += got;
        product += t % 2;
    }
    assert_eq!((leaf, product), (0, 4));
    println!(
        "Nested: leaf {leaf}, integrated product {}",
        ratio(product as i64, 2)
    );
    for (case, expected) in [[256, 2, 6], [128, 2, 6], [129, 2, 127]]
        .into_iter()
        .enumerate()
    {
        let mut c = Credit::EVEN;
        let (mut error, mut worst) = ([0i64; 3], [0; 3]);
        for t in 1..=256u64 {
            let k = 4 * t;
            let bin = (((5 * k * k).isqrt() - k) / 2) % 4;
            assert_eq!(turn::golden(t) >> 62, bin);
            let q = match case {
                0 => 1,
                1 => {
                    if t <= 128 {
                        1
                    } else {
                        3
                    }
                }
                _ => {
                    if bin < 2 {
                        1
                    } else {
                        2
                    }
                }
            };
            let (grant, next) = c.grant(1, share(q));
            c = next;
            for (i, issued) in [u64::from(q >= 2), grant, u64::from(bin < q)]
                .into_iter()
                .enumerate()
            {
                error[i] += q as i64 - 4 * issued as i64;
                worst[i] = worst[i].max(error[i].abs());
            }
        }
        assert_eq!(worst, expected);
        println!(
            "{}: reset / carry / rotation: {}",
            ["constant", "switch after 128", "phase-aware"][case],
            worst.map(|x| ratio(x, 4)).join(" / ")
        );
    }
}

fn closure<const N: usize>(grid: u64) {
    fn cuts<const N: usize>(
        ends: &mut [u64; N],
        i: usize,
        lo: u64,
        grid: u64,
        out: &mut Vec<[u64; N]>,
    ) {
        if i + 1 == N {
            out.push(*ends);
            return;
        }
        for cut in lo..=grid {
            ends[i] = cut;
            cuts(ends, i + 1, cut, grid, out);
        }
    }
    let mut ends = Vec::new();
    cuts(&mut [grid; N], 0, 0, grid, &mut ends);
    let views: Vec<_> = ends
        .iter()
        .map(|e| Partition::from_ends(e).unwrap())
        .collect();
    // Maximum sum of the largest k balances, indexed by k - 1.
    let mut bounds = [0_i64; N];
    for j in (2..=N).rev() {
        let scores = bounds[j - 1] + grid as i64;
        bounds[j - 2] = scores * (j - 1) as i64 / j as i64;
    }
    let mut seen = HashSet::from([[0i64; N]]);
    let mut frontier = vec![[0; N]];
    let (mut min, mut max) = (0, 0);
    while let Some(state) = frontier.pop() {
        min = min.min(state[0]);
        max = max.max(state[N - 1]);
        let mut top = 0;
        for (i, &v) in state.iter().rev().enumerate() {
            top += v;
            assert!(top <= bounds[i]);
        }
        for &view in &views {
            let mut after = state;
            serve(&mut after, view).unwrap();
            // Relabeling recipients doesn't change the sorted successor on a tied maximum.
            after.sort_unstable();
            if seen.insert(after) {
                frontier.push(after);
            }
        }
    }
    assert_eq!(min, grid.div_ceil(N as u64) as i64 - grid as i64);
    assert_eq!(max, bounds[0]);
    if N == 4 && grid == 24 {
        assert_eq!(seen.len(), 1821);
    }
    println!(
        "{N} recipients on {grid}: {} states, worst owed {} ahead {}",
        seen.len(),
        ratio(max, grid as i64),
        ratio(min, grid as i64)
    );
}

#[test]
fn all_reachable_grid_balances() {
    closure::<2>(12);
    closure::<3>(12);
    closure::<4>(12);
    closure::<3>(24);
}

#[test]
fn all_reachable_balances_of_four_on_twenty_fourths() {
    closure::<4>(24);
}

#[test]
fn reachable_balances_without_common_divisibility() {
    closure::<1>(7);
    closure::<4>(1);
    closure::<4>(5);
}

#[test]
fn eight_recipients_fit_one_tick_beyond_the_harmonic_cutoff() {
    let limit = 1_u128 << 63;
    let safe = (limit * 280).div_ceil(761) as u64;
    assert_eq!(u128::from(safe) * 761 / 280, limit);
    for total in [safe, safe + 1] {
        let mut owed = [0_i64; 8];
        for first in 0..7 {
            // Level the waiting scores, giving any extra ticks to earlier indices.
            let mut left = total + owed[first..].iter().map(|&b| b as u64).sum::<u64>();
            let mut ends = [0; 8];
            let mut end = 0;
            for i in first..8 {
                let score = left.div_ceil((8 - i) as u64);
                left -= score;
                end += score - owed[i] as u64;
                ends[i] = end;
            }
            assert_eq!(end, total);
            let pick = serve(&mut owed, Partition::from_ends(&ends).unwrap());
            assert_eq!(pick, Some(first));
        }
        let peak = u128::from(total) + owed[7] as u128;
        if total == safe {
            assert_eq!(peak, limit - 1);
        } else {
            assert!(peak >= limit);
        }
        let before = owed;
        let mut ends = [0; 8];
        ends[7] = total;
        let last = serve(&mut owed, Partition::from_ends(&ends).unwrap());
        assert_eq!(last, (total == safe).then_some(7));
        assert_eq!(owed, before);
    }
}

fn units(thousandths: i64) -> String {
    format!("{}.{:03}", thousandths / 1000, thousandths % 1000)
}

fn print_result(rule: Rule, [owed, ahead, taken, burst]: [i64; 4]) {
    println!(
        "  {rule:?}: owed {}, ahead {}, absolute {}, {taken} taken back, at most {burst} in one turn",
        units(owed),
        units(-ahead),
        units(owed.max(-ahead)),
    );
}

/// Print every rule on one shared tape. Largest remainder minimizes both the largest
/// debt and the largest lead at every prefix, so no rule can beat it on either.
fn compare(runs: &[Run; RULES.len()]) -> [[i64; 4]; RULES.len()] {
    for (rule, run) in RULES.iter().zip(runs) {
        assert!(runs[3].no_worse_than(run));
        print_result(*rule, run.result());
    }
    runs.each_ref().map(Run::result)
}

#[test]
fn adaptive_shrinking_support() {
    for n in [2, 3, 4, 8, 16, 64] {
        let g = Grid::new(n);
        println!("Shrinking support, {n} recipients, each rule drawing its own tape:");
        let mut tape = Vec::new();
        let own = RULES.map(|rule| {
            let mut run = Run::new(&g, n, rule);
            let mut waiting = vec![1; n];
            while waiting.iter().sum::<usize>() > 1 {
                if let Rule::OwedMost = rule {
                    tape.push(waiting.clone());
                }
                let grants = run.turn(&waiting);
                for (w, &grant) in waiting.iter_mut().zip(grants) {
                    if grant > 0 {
                        *w = 0;
                    }
                }
            }
            let limit = run.check_shrinking(n);
            println!("  limit {}", units(limit));
            print_result(rule, run.result());
            run.result()
        });
        println!(
            "  The owed-most tape, {} turns, replayed into every rule:",
            tape.len()
        );
        let mut runs = RULES.map(|r| Run::new(&g, n, r));
        for weights in &tape {
            for run in &mut runs {
                run.turn(weights);
            }
        }
        let paired = compare(&runs);
        if n == 64 {
            assert_eq!(
                [own, paired],
                [
                    [
                        [3744, -984, 0, 0],
                        [3744, -984, 0, 0],
                        [414, -984, 75, 10],
                        [243, -984, 53, 9],
                        [968, -984, 23, 23]
                    ],
                    [
                        [3744, -984, 0, 0],
                        [1053, -984, 0, 0],
                        [968, -984, 297, 15],
                        [685, -984, 49, 4],
                        [968, -984, 33, 23]
                    ],
                ]
            );
        }
    }
}

#[test]
fn fixed_shares_five_three_one() {
    let g = Grid::new(3);
    let mut runs = RULES.map(|r| Run::new(&g, 3, r));
    for _ in 0..900 {
        for run in &mut runs {
            run.turn(&[5, 3, 1]);
        }
    }
    println!("Fixed shares 5:3:1, 900 turns:");
    // The best fit at every prefix is unique and takes a unit back once per nine turns.
    assert_eq!(
        compare(&runs),
        [
            [667, -556, 0, 0],
            [556, -667, 0, 0],
            [667, -667, 100, 1],
            [556, -556, 100, 1],
            [667, -556, 0, 0]
        ]
    );
}

fn redraw(rng: &mut mt19937::Random, weights: &mut [usize]) {
    for w in &mut *weights {
        *w = (rng.below(8) * rng.below(2)) as usize;
    }
    weights[rng.below(weights.len() as u32) as usize] += 1;
}

/// Replay every rule on one seeded tape: random weights redrawn each turn, or for
/// three recipients shares in step with the chain.
fn redrawn(n: usize, expected: [[i64; 4]; RULES.len()]) {
    let g = Grid::new(n);
    let mut runs = RULES.map(|r| Run::new(&g, n, r));
    let mut rng = mt19937::Random::integer(n as i64);
    let mut weights = vec![0; n];
    for t in 0..if n == 3 { 1000 } else { 20000 } {
        if n == 3 {
            weights.copy_from_slice(&[1, t % 2, 1 - t % 2]);
        } else {
            redraw(&mut rng, &mut weights);
        }
        for run in &mut runs {
            run.turn(&weights);
        }
    }
    println!(
        "{n} recipients, {}",
        if n == 3 { "in step" } else { "redrawn" }
    );
    assert_eq!(compare(&runs), expected);
}

#[test]
fn redrawn_weights_and_in_step_chain() {
    redrawn(
        4,
        [
            [992, -733, 0, 0],
            [33514, -28235, 0, 0],
            [994, -996, 2660, 1],
            [732, -733, 1411, 1],
            [750, -733, 176, 1],
        ],
    );
    redrawn(
        16,
        [
            [944, -825, 0, 0],
            [33321, -19412, 0, 0],
            [996, -998, 38182, 6],
            [724, -825, 3637, 3],
            [894, -825, 1, 1],
        ],
    );
    redrawn(
        3,
        [
            [500, -500, 0, 0],
            [250000, -250000, 0, 0],
            [500, -500, 250, 1],
            [500, -500, 250, 1],
            [500, -500, 0, 0],
        ],
    );
}

#[test]
fn redrawn_weights_for_sixty_four_recipients() {
    redrawn(
        64,
        [
            [675, -911, 0, 0],
            [14048, -26666, 0, 0],
            [999, -999, 197301, 19],
            [672, -911, 4438, 4],
            [675, -911, 0, 0],
        ],
    );
}
