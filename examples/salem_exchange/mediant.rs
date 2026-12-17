//! A splitter that refines every scale in its own chart. Each cell is the
//! image of [0, 1] under a whole-number Möbius map of determinant one, split
//! where that map sends the root's cuts. With z ↦ z + m and z ↦ z/(mz + 1)
//! carried to [0, 1], step 1 is the Farey splitter, which cuts every cell at
//! its mediant and fills the line; step 3 is a ping-pong pair that leaves a
//! gap at every scale.

use super::warp_folds::first_child;

/// x ↦ (ax + b)/(cx + d) as [[a, b], [c, d]].
type Map = [[i128; 2]; 2];

/// The fraction p/q with q > 0.
type Point = (i128, i128);

const IDENTITY: Map = [[1, 0], [0, 1]];

fn compose(f: Map, g: Map) -> Map {
    let [[a, b], [c, d]] = f;
    let [[e, h], [k, l]] = g;
    [
        [a * e + b * k, a * h + b * l],
        [c * e + d * k, c * h + d * l],
    ]
}

fn image(f: Map, (p, q): Point) -> Point {
    let [[a, b], [c, d]] = f;
    let (p, q) = (a * p + b * q, c * p + d * q);
    if q < 0 { (-p, -q) } else { (p, q) }
}

/// The two child maps of the step-m splitter on [0, 1]: z ↦ z/(mz + 1) and
/// z ↦ z + m on [0, ∞], carried over by x ↦ x/(x + 1).
fn children(step: i128) -> [Map; 2] {
    let chart = [[1, 0], [1, 1]];
    let back = [[1, 0], [-1, 1]];
    [[[1, 0], [step, 1]], [[1, step], [0, 1]]].map(|g| compose(compose(chart, g), back))
}

/// The depth-d maps, left to right; each depth-d cell is the image of [0, 1].
fn maps(step: i128, depth: u32) -> Vec<Map> {
    (0..depth).fold(vec![IDENTITY], |maps, _| {
        maps.iter()
            .flat_map(|&f| children(step).map(|g| compose(f, g)))
            .collect()
    })
}

fn cells(step: i128, depth: u32) -> Vec<[Point; 2]> {
    maps(step, depth)
        .into_iter()
        .map(|f| [image(f, (0, 1)), image(f, (1, 1))])
        .collect()
}

/// The gaps opened at depth d ≥ 1: the image of the root gap
/// (1/(m + 1), m/(m + 1)) in each depth-(d − 1) cell.
fn gaps(step: i128, depth: u32) -> Vec<[Point; 2]> {
    maps(step, depth - 1)
        .into_iter()
        .map(|f| [image(f, (1, step + 1)), image(f, (step, step + 1))])
        .collect()
}

/// The width of [lo, hi] as an unreduced fraction.
fn width([(p, q), (r, s)]: [Point; 2]) -> Point {
    (r * q - p * s, q * s)
}

fn measure(intervals: &[[Point; 2]]) -> f64 {
    intervals
        .iter()
        .map(|&interval| {
            let (p, q) = width(interval);
            p as f64 / q as f64
        })
        .sum()
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn lcm(a: i128, b: i128) -> i128 {
    a / gcd(a, b) * b
}

/// The least N at which every depth-d Farey cell gets a whole grant: the lcm
/// of qq′ over the cells [p/q, p′/q′].
fn exact_budget(depth: u32) -> i128 {
    cells(1, depth)
        .iter()
        .fold(1, |n, &[(_, q), (_, s)]| lcm(n, q * s))
}

/// N · p/q rounded half up. Each cut is rounded once and every interval gets
/// the difference of its two rounded cuts.
fn rounded(whole: i128, (p, q): Point) -> i128 {
    (2 * whole * p + q).div_euclid(2 * q)
}

fn reserves(whole: i128, [lo, hi]: [Point; 2]) -> bool {
    rounded(whole, hi) - rounded(whole, lo) >= 1
}

/// The least N at which rounding leaves every gap opened at this depth at
/// least one whole unit.
fn least_reserve(step: i128, depth: u32) -> i128 {
    let mut gaps = gaps(step, depth);
    gaps.sort_by(|&a, &b| {
        let ((p, q), (r, s)) = (width(a), width(b));
        (p * s).cmp(&(r * q))
    });
    (1..)
        .find(|&n| gaps.iter().all(|&gap| reserves(n, gap)))
        .unwrap()
}

/// The N from which every larger N also reserves a unit in every gap opened
/// at this depth: N · width ≥ 1 puts a half-integer inside each gap.
fn sure_reserve(step: i128, depth: u32) -> i128 {
    gaps(step, depth)
        .into_iter()
        .map(|gap| {
            let (p, q) = width(gap);
            (q + p - 1) / p
        })
        .max()
        .unwrap()
}

/// Minkowski's ?⁻¹ on [0, 1]: the binary runs 0.0^(a₁−1) 1^(a₂) 0^(a₃) …
/// become the continued fraction [0; a₁, a₂, a₃, …].
fn question_mark_inverse(y: f64) -> f64 {
    if y <= 0.0 || y >= 1.0 {
        return y.clamp(0.0, 1.0);
    }
    let (mut y, mut digit, mut runs) = (y, false, vec![1.0]);
    while y > 0.0 {
        y *= 2.0;
        let bit = y >= 1.0;
        if bit {
            y -= 1.0;
        }
        if bit == digit {
            *runs.last_mut().unwrap() += 1.0;
        } else {
            runs.push(1.0);
            digit = bit;
        }
    }
    runs.iter().rev().fold(0.0, |x, a| 1.0 / (a + x))
}

type Named<'a> = (&'a str, &'a dyn Fn(f64) -> f64);

const HALVES: [f64; 2] = [0.5, 0.5];

pub(super) fn print() {
    println!("First-child share of its parent, least–greatest, on the --folds depth table:");
    let identity = |u: f64| u;
    let rows: [Named; 2] = [
        ("affine split at ½", &identity),
        ("Farey: ?⁻¹ of halving", &question_mark_inverse),
    ];
    for (name, morph) in rows {
        print!("  {name:22}");
        for depth in 1..=8 {
            let [lo, hi] = first_child(morph, &HALVES, depth);
            print!(" | {depth}: {lo:.3}–{hi:.3}");
        }
        println!();
    }
    println!("depth | exact Farey budget | step 3 kept | removed | least N | every N from");
    for depth in 1..=7 {
        println!(
            "{depth:5} | {:>18} | {:11.5} | {:7.5} | {:>7} | {:>12}",
            exact_budget(depth),
            measure(&cells(3, depth)),
            measure(&gaps(3, depth)),
            least_reserve(3, depth),
            sure_reserve(3, depth),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minkowski's ?(p/q) for 0 ≤ p/q ≤ 1 as numerator / 2^exponent, from the
    /// continued fraction [0; a₁, a₂, …]: ? = 2 Σ (−1)^(j+1) 2^−(a₁+…+aⱼ).
    fn question_mark((mut p, mut q): Point) -> (i128, u32) {
        let mut sums = Vec::new();
        let mut sum = 0;
        while p != 0 {
            sum += u32::try_from(q / p).unwrap();
            sums.push(sum);
            (p, q) = (q % p, p);
        }
        let Some(&last) = sums.last() else {
            return (0, 0);
        };
        let numerator: i128 = sums
            .iter()
            .enumerate()
            .map(|(j, &s)| {
                let sign: i128 = if j % 2 == 0 { 1 } else { -1 };
                sign << (last - s)
            })
            .sum();
        (2 * numerator, last)
    }

    #[test]
    fn every_farey_cell_is_unimodular_and_splits_at_its_mediant() {
        for depth in 1..=10_u32 {
            let cells = cells(1, depth);
            assert_eq!(cells.len(), 1 << depth);
            assert_eq!(cells[0][0], (0, 1));
            assert_eq!(cells.last().unwrap()[1], (1, 1));
            for pair in cells.windows(2) {
                assert_eq!(pair[0][1], pair[1][0]);
            }
            let next = super::cells(1, depth + 1);
            for (&[(p, q), (r, s)], kids) in cells.iter().zip(next.chunks(2)) {
                assert_eq!(r * q - p * s, 1, "depth {depth}");
                assert_eq!(width([(p, q), (r, s)]), (1, q * s));
                // The children meet at the mediant, with widths 1/(q(q+q′))
                // and 1/(q′(q+q′)).
                let mediant = (p + r, q + s);
                assert_eq!(kids, [[(p, q), mediant], [mediant, (r, s)]]);
                assert_eq!(width(kids[0]), (1, q * (q + s)));
                assert_eq!(width(kids[1]), (1, s * (q + s)));
                // q + q′ ≥ d + 2, so qq′ ≥ d + 1.
                assert!(q * s > i128::from(depth));
            }
            let widest = cells.iter().map(|&[(_, q), (_, s)]| q * s).min().unwrap();
            assert_eq!(widest, i128::from(depth) + 1);
            // The first child of a depth-(d − 1) cell holds q′/(q + q′) of
            // it, spanning [1/(d + 1), d/(d + 1)] with both ends attained.
            let d = i128::from(depth);
            let shares: Vec<Point> = super::cells(1, depth - 1)
                .iter()
                .map(|&[(_, q), (_, s)]| (s, q + s))
                .collect();
            assert!(
                shares
                    .iter()
                    .all(|&(a, b)| (d + 1) * a >= b && (d + 1) * a <= d * b)
            );
            assert!(shares.iter().any(|&(a, b)| (d + 1) * a == b));
            assert!(shares.iter().any(|&(a, b)| (d + 1) * a == d * b));
        }
    }

    #[test]
    fn the_fold_depth_table_reads_farey_cells_as_halving_moved_by_question_mark_inverse() {
        for depth in 1..=10_u32 {
            let d = f64::from(depth);
            let [lo, hi] = first_child(&question_mark_inverse, &HALVES, depth);
            assert!((lo - 1.0 / (d + 1.0)).abs() < 1e-12, "depth {depth}");
            assert!((hi - d / (d + 1.0)).abs() < 1e-12, "depth {depth}");
            assert_eq!(first_child(&|u| u, &HALVES, depth), [0.5, 0.5]);
            let cuts = cells(1, depth).into_iter().map(|cell| cell[0]);
            for (j, (p, q)) in cuts.enumerate() {
                let moved = question_mark_inverse(j as f64 / f64::from(1 << depth));
                assert!((moved - p as f64 / q as f64).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn minkowski_question_mark_sends_every_farey_cut_to_the_dyadic_grid() {
        assert_eq!(question_mark((2, 3)), (6, 3));
        for depth in 1..=10_u32 {
            let cells = cells(1, depth);
            let cuts = cells.iter().map(|cell| cell[0]).chain([(1, 1)]);
            for (j, cut) in cuts.enumerate() {
                let (numerator, exponent) = question_mark(cut);
                // numerator / 2^exponent = j / 2^depth.
                assert_eq!(numerator << depth, (j as i128) << exponent, "{cut:?}");
            }
        }
    }

    #[test]
    fn exact_grants_need_the_depth_lcm_and_no_budget_serves_every_depth() {
        let budgets: Vec<i128> = (1..=6).map(exact_budget).collect();
        assert_eq!(budgets, [2, 6, 60, 840, 360_360, 232_792_560]);
        for pair in budgets.windows(2) {
            assert_eq!(pair[1] % pair[0], 0);
        }
        for (depth, &whole) in (1..=6).zip(&budgets) {
            let grants: Vec<i128> = cells(1, depth)
                .iter()
                .map(|&[(_, q), (_, s)]| {
                    assert_eq!(whole % (q * s), 0);
                    whole / (q * s)
                })
                .collect();
            assert_eq!(grants.iter().sum::<i128>(), whole);
            // Each parent's grant is the sum of its two children's.
            let parents = cells(1, depth - 1);
            for (&[(_, q), (_, s)], pair) in parents.iter().zip(grants.chunks(2)) {
                assert_eq!(whole / (q * s), pair[0] + pair[1]);
            }
            let below = (1..=i128::from(depth) + 1).fold(1, lcm);
            assert_eq!(whole % below, 0);
        }
        // The leftmost depth-d cell is [0, 1/(d + 1)]: an exact N must be a
        // multiple of every d + 1.
        for depth in 1..=10_u32 {
            assert_eq!(cells(1, depth)[0], [(0, 1), (1, i128::from(depth) + 1)]);
        }
    }

    #[test]
    fn three_step_generators_play_ping_pong_and_one_step_generators_do_not() {
        let power = |f: Map, n: i128| {
            let [[a, b], [c, d]] = f;
            [[a, b * n], [c * n, d]]
        };
        let swap: Map = [[0, 1], [1, 0]];
        for step in 1..=4 {
            let (shift, fold) = ([[1, step], [0, 1]], [[1, 0], [step, 1]]);
            let mut sends_inside = true;
            for n in (-6..=6_i128).filter(|&n| n != 0) {
                // z/(mz + 1) is z + m seen through z ↦ 1/z, which swaps
                // |x| ≤ 2/m and |x| ≥ m/2.
                assert_eq!(
                    power(fold, n),
                    compose(compose(swap, power(shift, n)), swap)
                );
                // Shifting [−2/m, 2/m] by mn must clear (−m/2, m/2); in
                // units of 1/m, the near end is |m²n| − 2 against m²/2.
                sends_inside &= 2 * (step * step * n.abs() - 2) >= step * step;
            }
            assert_eq!(sends_inside, step >= 2, "m = {step}");
        }
        // The one-step pair satisfies (TU⁻¹T)² = −I, so it is not free.
        let t: Map = [[1, 1], [0, 1]];
        let u_inverse: Map = [[1, 0], [-1, 1]];
        let s = compose(compose(t, u_inverse), t);
        assert_eq!(compose(s, s), [[-1, 0], [0, -1]]);
    }

    const KEPT: [f64; 7] = [0.5, 0.32418, 0.23656, 0.18492, 0.15118, 0.12756, 0.11016];
    const LEAST: [i128; 6] = [1, 3, 19, 97, 1254, 12278];
    const SURE: [i128; 6] = [2, 12, 135, 1456, 15888, 173_295];

    #[test]
    fn a_gap_at_every_scale_is_not_a_whole_reserved_unit_until_n_is_large() {
        let mut kept = 1.0;
        for depth in 1..=7_u32 {
            let cells = cells(3, depth);
            let gaps = gaps(3, depth);
            for &[(p, q), (r, s)] in &cells {
                assert_eq!(r * q - p * s, 1);
            }
            // Each parent is left child, gap, right child.
            for (gap, kids) in gaps.iter().zip(cells.chunks(2)) {
                assert_eq!([kids[0][1], kids[1][0]], *gap);
                assert!(width(*gap).0 > 0);
            }
            // The cells at 0 and 1 sit at parabolic fixed points and are the
            // widest: a cell [v, v′] keeps [v, 3v + v′] and [v + 3v′, v′], so
            // q + q′ grows by at least 3 per depth and qq′ ≥ 3d + 1.
            assert_eq!(cells[0], [(0, 1), (1, 3 * i128::from(depth) + 1)]);
            let widest = cells.iter().map(|&[(_, q), (_, s)]| q * s).min().unwrap();
            assert_eq!(widest, 3 * i128::from(depth) + 1);
            let now = measure(&cells);
            assert!((kept - measure(&gaps) - now).abs() < 1e-12);
            assert!(
                (now - KEPT[depth as usize - 1]).abs() < 5e-6,
                "depth {depth}"
            );
            kept = now;
        }
        let least: Vec<i128> = (1..=6).map(|depth| least_reserve(3, depth)).collect();
        assert_eq!(least, LEAST);
        let sure: Vec<i128> = (1..=6).map(|depth| sure_reserve(3, depth)).collect();
        assert_eq!(sure, SURE);
        for (depth, (&least, &sure)) in (1..=6).zip(LEAST.iter().zip(&SURE)) {
            let gaps = gaps(3, depth);
            let all = |n| gaps.iter().all(|&gap| reserves(n, gap));
            assert!((1..least).all(|n| !all(n)));
            assert!((sure..sure + 100).all(&all));
            // From depth 3, a unit in every gap at the least N is luck: some
            // larger N below the sure bound loses it again.
            if depth >= 3 {
                assert!((least..sure).any(|n| !all(n)), "depth {depth}");
            }
        }
    }

    #[test]
    fn farey_generators_fill_the_line_and_reserve_nothing() {
        for depth in 1..=10 {
            for gap in gaps(1, depth) {
                assert_eq!(gap[0], gap[1]);
                assert!([1, 7, 1000, 232_792_560].iter().all(|&n| !reserves(n, gap)));
            }
        }
    }
}
