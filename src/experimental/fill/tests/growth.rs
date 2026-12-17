//! Measured tables of "What sizes close the edge?" in
//! `docs/research/phase/fill-sizes.md`, replayed on request. Nothing
//! here is proved: [`edge_sizes`]' own rule is held by the default tests
//! beside it.

use super::{EdgeSizes, PI, centers, edge_sizes};
use std::{vec, vec::Vec};

fn fill(n: usize) -> EdgeSizes {
    edge_sizes(&centers(n as u64))
}

/// Measured, in spacings: the largest and root mean square change of a
/// surviving radius when one dot arrives, the newborn's radius, and the
/// extra ink of the larger of each pair before and after.
#[test]
#[ignore = "measured table: cargo test --release --features experimental --lib fill::tests::growth -- --ignored"]
fn one_arrival_can_change_a_surviving_radius() {
    for (n, expected) in [
        (256, [0.40981, 0.03381, 0.66108, 0.017560, 0.019030]),
        (1024, [0.23405, 0.00931, 0.77499, 0.002488, 0.002334]),
        (5000, [0.36100, 0.00655, 0.67969, 0.000841, 0.000757]),
    ] {
        let (old, new) = (fill(n), fill(n + 1));
        let (mut peak, mut sum_sq) = (0.0_f64, 0.0);
        let mut common_sq = 0.0;
        for (&old_r, &new_r) in old.radii.iter().zip(&new.radii) {
            let (a, b) = (old_r / old.spacing, new_r / new.spacing);
            peak = peak.max((a - b).abs());
            sum_sq += (a - b).powi(2);
            common_sq += a.max(b).powi(2);
        }
        let birth = new.radii[n] / new.spacing;
        let values = [
            peak,
            (sum_sq / n as f64).sqrt(),
            birth,
            old.spacing.powi(2) * common_sq - old.ink,
            new.spacing.powi(2) * (common_sq + birth * birth) - new.ink,
        ];
        for ((v, e), places) in values.into_iter().zip(expected).zip([5, 5, 5, 6, 6]) {
            assert!((v - e).abs() <= 0.5 * 10.0_f64.powi(-places), "{n}: {v}");
        }
    }
}

/// Measured, in disk areas: the ink of the least radius profile that is
/// fixed over a range of counts, over the fill's own, at each count and
/// with the newborn full before the picture zooms out. It checks no
/// covering.
#[test]
#[ignore = "measured table: cargo test --release --features experimental --lib fill::tests::growth -- --ignored"]
fn a_fixed_radius_profile_costs_this_much_over_each_range_of_counts() {
    for (lo, hi, expected) in [
        (256, 512, [0.728756, 2.664058, 2.669451]),
        (1000, 1024, [0.051232, 1.932648, 1.934547]),
        (5000, 5024, [0.018061, 1.874563, 1.874882]),
    ] {
        let mut profile = vec![0.0_f64; hi];
        let ink: Vec<_> = (lo..=hi)
            .map(|n| {
                let frame = fill(n);
                for (w, r) in profile.iter_mut().zip(frame.radii) {
                    *w = w.max(r / frame.spacing);
                }
                frame.ink
            })
            .collect();
        let (mut excess, mut endpoint, mut transition) = (0.0_f64, 0.0_f64, 0.0_f64);
        let mut total: f64 = profile[..lo - 1].iter().map(|w| w * w).sum();
        for (n, original) in (lo..=hi).zip(ink) {
            total += profile[n - 1].powi(2);
            let fixed = PI * total / n as f64;
            excess = excess.max(fixed - original);
            endpoint = endpoint.max(fixed);
            // Full newborn, before zooming out from the preceding count.
            let count_before_zoom = if n == lo { n } else { n - 1 };
            transition = transition.max(PI * total / count_before_zoom as f64);
        }
        for (v, e) in [excess, endpoint, transition].into_iter().zip(expected) {
            assert!((v - e).abs() <= 0.0000005, "{lo}..={hi}: {v}");
        }
    }
}
