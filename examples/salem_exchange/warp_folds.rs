//! The circle warp at every fold at once: warps fixing 2, 4, 8, … turns
//! stacked, against the cut transport on the same weights.

use morph::{LogScale, cut::transport, experimental::arc::ProjectiveWarp};

/// The warp `tanh(rapidity)` as a map of turns: `tan πF = e^(−2λ) tan πu`.
/// It fixes turns 0 and ½ and, for positive rapidity, gathers toward 0.
pub(super) fn warp(rapidity: f64) -> ProjectiveWarp {
    ProjectiveWarp::new(rapidity.exp(), (-rapidity).exp()).unwrap()
}

/// Lift the principal point image to the same half of the closed unit cell.
fn lifted(w: ProjectiveWarp, u: f64) -> f64 {
    if u > 0.5 {
        1.0 - w.turn(1.0 - u).unwrap()
    } else {
        w.turn(u).unwrap()
    }
}

/// The n-fold warp: the warp applied to n times the turn and read back. It
/// fixes the 2n turns j/(2n) and commutes with a turn by 1/n.
fn fold(n: u32, w: ProjectiveWarp, u: f64) -> f64 {
    let n = f64::from(n);
    let k = (n * u).floor().min(n - 1.0);
    (k + lifted(w, n * u - k)) / n
}

/// `folds[0] ∘ folds[1] ∘ …`, each fold at the same rapidity: the last fold
/// moves the turns first.
fn stack(folds: &[u32], w: ProjectiveWarp, u: f64) -> f64 {
    folds.iter().rev().fold(u, |u, &n| fold(n, w, u))
}

/// Cut positions of a partition with these weights.
fn cuts(weights: &[f64]) -> Vec<f64> {
    let mut cuts = vec![0.0];
    for w in weights {
        cuts.push(cuts.last().unwrap() + w);
    }
    *cuts.last_mut().unwrap() = 1.0;
    cuts
}

/// The depth-d cells of the partition repeated inside each of its own cells.
fn nested(weights: &[f64], depth: u32) -> Vec<[f64; 2]> {
    let cuts = cuts(weights);
    (0..depth).fold(vec![[0.0, 1.0]], |cells, _| {
        cells
            .iter()
            .flat_map(|&[lo, hi]| {
                cuts.windows(2)
                    .map(move |c| [lo + (hi - lo) * c[0], lo + (hi - lo) * c[1]])
            })
            .collect()
    })
}

/// The share each depth-d cell owns once the morph moves its endpoints.
fn owned(morph: &dyn Fn(f64) -> f64, weights: &[f64], depth: u32) -> Vec<f64> {
    nested(weights, depth)
        .into_iter()
        .map(|[lo, hi]| morph(hi) - morph(lo))
        .collect()
}

/// The least and greatest share of its parent the first child of a depth-d
/// cell owns, over every depth-(d − 1) parent.
pub(super) fn first_child(morph: &dyn Fn(f64) -> f64, weights: &[f64], depth: u32) -> [f64; 2] {
    owned(morph, weights, depth)
        .chunks(weights.len())
        .map(|kids| kids[0] / kids.iter().sum::<f64>())
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], r| {
            [lo.min(r), hi.max(r)]
        })
}

/// The rapidity of the warp ½, whose stretch at turn ½ is K = 3.
fn rapidity() -> f64 {
    0.5f64.atanh()
}

type Named = (&'static str, Box<dyn Fn(f64) -> f64>);

/// The morphs compared: the warp, two stacks of folds 1, 2, 4, 8 in either
/// order, and the cut transport with the warp's multiplier 1/K at turn 0.
fn morphs() -> [Named; 4] {
    let w = warp(rapidity());
    let power = LogScale::from_factor(1.0 / 3.0).unwrap();
    [
        ("warp, fold 1", Box::new(move |u| fold(1, w, u))),
        (
            "stack 1∘2∘4∘8",
            Box::new(move |u| stack(&[1, 2, 4, 8], w, u)),
        ),
        (
            "stack 8∘4∘2∘1",
            Box::new(move |u| stack(&[8, 4, 2, 1], w, u)),
        ),
        (
            "transport, power 1/3",
            Box::new(move |x| transport(x, power).unwrap()),
        ),
    ]
}

const WEIGHTS: [&[f64]; 2] = [&[0.5, 0.5], &[1.0 / 2.0, 1.0 / 3.0, 1.0 / 6.0]];

pub(super) fn print() {
    println!("Warp ½ (K = 3) at folds 1, 2, 4, 8 against cut transport at power 1/3.");
    println!("Per depth: least and greatest share of its parent a first child owns.");
    for weights in WEIGHTS {
        println!("weights {weights:.4?}");
        for (name, morph) in &morphs() {
            let top = owned(morph.as_ref(), weights, 1);
            print!("  {name:22} depth 1 {top:.4?}");
            for depth in 2..=8 {
                let [lo, hi] = first_child(morph.as_ref(), weights, depth);
                print!(" | {depth}: {lo:.3}–{hi:.3}");
            }
            println!();
        }
    }
    // Integer grants by rounding each moved cut once: every cell, at every
    // depth, gets the difference of its two rounded cuts.
    let w = warp(rapidity());
    let morph = |u| stack(&[1, 2, 4, 8], w, u);
    let whole = 1000.0;
    let mut worst = 0.0f64;
    for weights in WEIGHTS {
        for depth in 1..=6 {
            for [lo, hi] in nested(weights, depth) {
                let grant = (whole * morph(hi)).round() - (whole * morph(lo)).round();
                worst = worst.max((grant - whole * (morph(hi) - morph(lo))).abs());
            }
        }
    }
    println!("1000 units, stack 1∘2∘4∘8, both partitions to depth 6: worst grant error {worst:.3}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::arc::warped_fraction;
    use std::f64::consts::PI;

    const TURNS: [f64; 9] = [0.0, 0.03, 0.125, 0.25, 0.4, 0.5, 0.61, 0.875, 0.99];

    #[test]
    fn the_warp_is_a_tangent_scaling_whose_rapidities_add() {
        for a in [-0.9, -0.5, 0.25, 0.5, 0.9] {
            let l = f64::atanh(a);
            let w = warp(l);
            assert_eq!([0.0, 0.5, 1.0].map(|u| lifted(w, u)), [0.0, 0.5, 1.0]);
            let ordered = [0.49, 0.5, 0.51, 0.99, 1.0].map(|u| lifted(w, u));
            assert!(ordered.windows(2).all(|pair| pair[0] < pair[1]));
            let k = (2.0 * l).exp();
            for u in TURNS {
                let read = if u == 0.0 {
                    0.0
                } else {
                    warped_fraction(a, 0.0, u).unwrap()
                };
                assert!((lifted(w, u) - read).abs() < 1e-13, "{a} {u}");
                // Density: K/(K² cos² πu + sin² πu), the Poisson kernel.
                let (sin, cos) = (PI * u).sin_cos();
                let density = k / (k * k * cos * cos + sin * sin);
                let poisson = (1.0 - a * a) / (1.0 + 2.0 * a * (2.0 * PI * u).cos() + a * a);
                assert!((density - poisson).abs() < 1e-12 * poisson.max(1.0));
                let h = 1e-6;
                if u > h && u < 1.0 - h {
                    let slope = (lifted(w, u + h) - lifted(w, u - h)) / (2.0 * h);
                    assert!((slope - density).abs() < 1e-6 * density.max(1.0), "{a} {u}");
                }
                for b in [-0.3, 0.6] {
                    let m = f64::atanh(b);
                    let composed = lifted(w, lifted(warp(m), u));
                    let added = lifted(warp(l + m), u);
                    assert!((composed - added).abs() < 1e-13);
                    let c = (a + b) / (1.0 + a * b);
                    assert!((added - lifted(warp(c.atanh()), u)).abs() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn the_n_fold_warp_fixes_2n_turns_and_folds_commute_only_with_themselves() {
        let l = rapidity();
        let w = warp(l);
        for n in 1..=8 {
            for j in 0..=2 * n {
                let turn = f64::from(j) / f64::from(2 * n);
                assert!((fold(n, w, turn) - turn).abs() < 1e-15, "{n} {j}");
            }
            for u in TURNS.iter().map(|u| u / f64::from(n)) {
                let step = 1.0 / f64::from(n);
                if n > 1 {
                    assert!((fold(n, w, u + step) - fold(n, w, u) - step).abs() < 1e-14);
                }
                // The lift: n times the folded turn is the warp of n times the turn.
                let image = (f64::from(n) * fold(n, w, u)).fract();
                assert!((image - lifted(w, (f64::from(n) * u).fract())).abs() < 1e-13);
                assert!(
                    (fold(n, w, fold(n, warp(-0.4), u)) - fold(n, warp(l - 0.4), u)).abs() < 1e-14
                );
            }
        }
        for (m, n) in [(1, 2), (1, 3), (2, 3), (2, 4), (4, 8)] {
            // The coarser fold moves the finer fold's fixed turn 1/(2n) …
            let fixed = 0.5 / f64::from(n);
            assert!((fold(m, w, fixed) - fixed).abs() > 1e-3, "{m} {n}");
            // … so the two do not commute.
            let gap = TURNS
                .iter()
                .map(|&u| (fold(m, w, fold(n, w, u)) - fold(n, w, fold(m, w, u))).abs())
                .fold(0.0, f64::max);
            assert!(gap > 1e-3, "{m} {n} {gap}");
        }
    }

    // The cross-ratio of four circle points in the tangent chart. Sine
    // brackets cancel the chart denominators, including at a pole.
    fn cross_ratio([a, b, c, d]: [f64; 4]) -> f64 {
        let bracket = |x, y| f64::sin(PI * (x - y));
        bracket(c, a) * bracket(d, b) / (bracket(c, b) * bracket(d, a))
    }

    // Return the four-cut estimate in units of 2π².
    fn four_cut_read(f: impl Fn(f64) -> f64, h: f64) -> f64 {
        let cuts = [0.0, h, 2.0 * h, 3.0 * h];
        let distortion = cross_ratio(cuts.map(f)) / cross_ratio(cuts) - 1.0;
        3.0 * distortion / (PI * h).powi(2)
    }

    #[test]
    fn four_cuts_separate_folds_at_the_same_slope() {
        for (n, expected) in [(1, 0.0), (2, 8.0 / 3.0), (4, 40.0 / 3.0), (8, 56.0)] {
            let w = warp(rapidity());
            let f = |u| fold(n, w, u);
            let mut previous = f64::INFINITY;
            for h in [1.0 / 256.0, 1.0 / 512.0, 1.0 / 1024.0, 1.0 / 2048.0] {
                let read = four_cut_read(f, h);
                let error = (read - expected).abs();
                if n == 1 {
                    assert!(error < 1e-8, "{h} {read}");
                } else {
                    assert!(error < 0.4 * previous, "{n} {h} {read}");
                }
                previous = error;
                // Rotate, then warp the observer's chart independently.
                let observed = four_cut_read(|u| lifted(warp(-0.2), f(u) + 0.125), h);
                assert!((observed - read).abs() < 1e-5, "{n} {h} {observed}");
                assert!(four_cut_read(|u| fold(n, warp(0.0), u), h).abs() < 1e-8);
            }
            assert!(previous < 0.002 * (1.0 + expected), "{n} {previous}");
        }
    }

    #[test]
    fn four_cuts_read_composition_order_without_a_slope_difference() {
        let w = warp(rapidity());
        let r = 0.5 * 2.0f64.ln();
        for (m, n, right, forward, backward) in [
            (2, 4, r, 143.0 / 12.0, 47.0 / 12.0),
            (2, 2, r, 3.0 * (1.0 - 1.0 / 36.0), 3.0 * (1.0 - 1.0 / 36.0)),
            (2, 4, 0.0, 8.0 / 3.0, 8.0 / 3.0),
        ] {
            let h = 1.0 / 2048.0;
            let right = warp(right);
            let mn = four_cut_read(|u| fold(m, w, fold(n, right, u)), h);
            let nm = four_cut_read(|u| fold(n, right, fold(m, w, u)), h);
            assert!((mn - forward).abs() < 0.002, "{m} {n} {mn}");
            assert!((nm - backward).abs() < 0.002, "{m} {n} {nm}");
            if forward == backward {
                assert!((mn - nm).abs() < 1e-8, "{mn} {nm}");
            }
        }
    }

    #[test]
    fn transport_is_the_warp_on_one_half_turn_read_through_one_minus_e_to_minus_tan() {
        // h(u) = 1 − exp(−tan πu) carries the warp at stretch K onto the
        // transport at power 1/K on (0, ½).
        let read = |u: f64| -(-(PI * u).tan()).exp_m1();
        for a in [0.25, 0.5, 0.8] {
            let l = f64::atanh(a);
            let power = LogScale::from_factor((-2.0 * l).exp()).unwrap();
            for u in [0.01, 0.1, 0.2, 0.3, 0.4, 0.45] {
                let moved = transport(read(u), power).unwrap();
                assert!((moved - read(lifted(warp(l), u))).abs() < 1e-14, "{a} {u}");
            }
        }
    }

    #[test]
    fn neither_stack_nor_transport_refines_every_depth_alike() {
        let morphs = morphs();
        let range = |m: usize, w: usize, d: u32| first_child(morphs[m].1.as_ref(), WEIGHTS[w], d);
        // The warp fixes ½: the dyadic halves keep their shares, and its
        // depth-2 cell next to 0 owns arctan(1/3)/π.
        let top = owned(morphs[0].1.as_ref(), WEIGHTS[0], 1);
        assert!((top[0] - 0.5).abs() < 1e-15);
        let near = owned(morphs[0].1.as_ref(), WEIGHTS[0], 2)[0];
        assert!((near - (1.0f64 / 3.0).atan() / PI).abs() < 1e-15);
        // Smooth at every turn, the warp leaves fine cells at their weights.
        let [lo, hi] = range(0, 0, 8);
        assert!(lo > 0.49 && hi < 0.51);
        // The stacks still split cells unevenly at depth 8, by an amount
        // that depends on the order of the folds.
        let [lo, hi] = range(2, 0, 8);
        assert!(lo < 0.3 && hi > 0.7);
        assert!((range(1, 0, 2)[0] - range(2, 0, 2)[0]).abs() > 0.1);
        assert_ne!(
            owned(morphs[1].1.as_ref(), WEIGHTS[1], 1),
            owned(morphs[2].1.as_ref(), WEIGHTS[1], 1)
        );
        // Transport is a power law at 1: inside the last cell at every depth
        // the first child owns the same 1 − 2^(−1/3), and the first cells tend to ½.
        let power = 1.0 - 2.0f64.powf(-1.0 / 3.0);
        for depth in 2..=8 {
            let shares = owned(morphs[3].1.as_ref(), WEIGHTS[0], depth);
            let last = &shares[shares.len() - 2..];
            assert!(
                (last[0] / (last[0] + last[1]) - power).abs() < 1e-12,
                "{depth}"
            );
        }
        let [_, hi] = range(3, 0, 8);
        assert!((hi - 0.5).abs() < 0.01);
    }
}
