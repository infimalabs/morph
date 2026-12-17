//! Two clocks through charts other than the ball. The floor is proved
//! under squeezes of the readings; what a chart keeps of it is the
//! crossing of its share directions, less the little the turn shears
//! reach and climb.
use super::super::window_three;
use super::{Near, ball};
use crate::cover;
use crate::experimental::bend::crossing;
use core::f64::consts::{PI, TAU};
use std::vec::Vec;

/// `√3/∛7`: how far apart two whole numbers stay under every squeeze of
/// their readings, in ideal spacings.
fn floor() -> f64 {
    3.0_f64.sqrt() / 7.0_f64.cbrt()
}

/// What `directions`, the lengths a chart gives a whole turn, the whole
/// height and the whole order at `count` dots, keep of the floor. Reach and
/// climb are each a reading less the turn, so a reading's own direction is
/// the turn's less theirs: a shear by `e`, the others' length over the
/// turn's for one unit of reading, which shortens nothing by more than
/// `(√(4 + e²) − e)/2`.
fn kept(directions: [[f64; 3]; 3], count: f64) -> f64 {
    let [turn, height, order] = directions.map(|d| d[0].hypot(d[1]).hypot(d[2]));
    if turn == 0.0 {
        return 0.0;
    }
    let shear = height.hypot(order) / (7.0 * count).sqrt() / turn;
    crossing(&directions) * ((4.0 + shear * shear).sqrt() - shear) / 2.0
}

/// A chart's share directions at `shares`, by differences a millionth of a
/// share either side, kept on `[0, 1]`.
fn directions(chart: impl Fn([f64; 3]) -> [f64; 3], shares: [f64; 3]) -> [[f64; 3]; 3] {
    [0, 1, 2].map(|k| {
        let (mut low, mut high) = (shares, shares);
        low[k] = (shares[k] - 1e-6).max(0.0);
        high[k] = (shares[k] + 1e-6).min(1.0);
        let (from, to) = (chart(low), chart(high));
        [0, 1, 2].map(|axis| (to[axis] - from[axis]) / (high[k] - low[k]))
    })
}

/// The unit ball in flat layers from pole to pole. The order is the share
/// of the ball below the dot's layer, the height the share of that layer's
/// disk inside the dot's ring, and the turn the longitude. It holds volume
/// as [`ball`] does, but a layer's rim moves as the layer rises, so the
/// order's direction leans toward the height's.
fn layers([turn, height, order]: [f64; 3]) -> [f64; 3] {
    // The ball below z holds (2 + 3z − z³)/4 of it, and 3z − z³ is
    // 2 sin 3a at z = 2 sin a.
    let z = 2.0 * ((2.0 * order - 1.0).asin() / 3.0).sin();
    let ring = ((1.0 - z * z).max(0.0) * height).sqrt();
    let (sin, cos) = (TAU * turn).sin_cos();
    [ring * cos, ring * sin, z]
}

/// **Proved**, and held here on 4,099 dots: through a linear chart every
/// two dots of `window_three`, whose shares are the turn, the reach and the
/// climb themselves, stay the floor times what the chart keeps apart.
#[test]
fn a_linear_chart_keeps_the_floor_times_its_crossing() {
    let size = 4_096.0_f64;
    let shares: Vec<[f64; 3]> = window_three(size as u64)
        .map(|(_, shares)| shares)
        .collect();
    let lean = |k: f64| [0.0, k, (1.0 - k * k).sqrt()];
    for (name, chart) in [
        ("cube", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        ("slab", [[1.0, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.7]]),
        ("rod", [[0.05, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        (
            "order leans 0.3",
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], lean(0.3)],
        ),
        (
            "order leans 0.8",
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], lean(0.8)],
        ),
        (
            "turn leans 0.6",
            [lean(0.6), [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
        ),
    ] {
        // Half size, about the origin's corner, to sit in the helper's box.
        let place = |s: &[f64; 3]| {
            [0, 1, 2].map(|axis| 0.5 * (0..3).map(|k| s[k] * chart[k][axis]).sum::<f64>())
        };
        let points: Vec<[f64; 3]> = shares.iter().map(place).collect();
        let [a, b, c] = chart;
        let volume = (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0]))
            .abs()
            / 8.0;
        let spacing = (volume / size).cbrt();
        let near = Near::new(&points, 1.5 * spacing);
        let closest = points
            .iter()
            .enumerate()
            .map(|(n, p)| near.nearest(p, n))
            .fold(f64::INFINITY, f64::min)
            / spacing;
        let (crossing, keeps) = (crossing(&chart), kept(chart, size));
        std::println!(
            "{name}: crossing {crossing:.3}, keeps {keeps:.3}, floor {:.3}, closest {closest:.3}",
            floor() * keeps
        );
        assert!(
            closest >= floor() * keeps * (1.0 - 1e-9),
            "{name}: {closest}"
        );
    }
}

/// **Measured** at 32,768 dots, in ideal spacings: the ball chart and flat
/// layers both hold volume, and the layers crowd where their directions
/// lean. A dot is crowded with a neighbour within 0.7.
#[test]
fn shear_and_not_stretch_crowds_two_clocks() {
    let count = 32_768_u64;
    let shares: Vec<[f64; 3]> = cover::crystal(count).collect();
    let spacing = (4.0 * PI / 3.0 / count as f64).cbrt();
    for (name, chart, crowds, square) in [
        ("ball", ball as fn([f64; 3]) -> [f64; 3], 15, 31_956),
        ("layers", layers, 531, 1_584),
    ] {
        let points: Vec<[f64; 3]> = shares.iter().map(|s| chart(*s)).collect();
        let near = Near::new(&points, 1.5 * spacing);
        // What the chart keeps at each dot, beside its nearest neighbour.
        let dots: Vec<[f64; 2]> = points
            .iter()
            .zip(&shares)
            .enumerate()
            .map(|(n, (p, s))| {
                [
                    kept(directions(chart, *s), count as f64),
                    near.nearest(p, n) / spacing,
                ]
            })
            .collect();
        let band = |low: f64, high: f64| {
            let mut band: Vec<f64> = dots
                .iter()
                .filter(|d| d[0] >= low && d[0] < high)
                .map(|d| d[1])
                .collect();
            band.sort_by(f64::total_cmp);
            let crowded = band.iter().filter(|d| **d < 0.7).count();
            (band, crowded)
        };
        for (low, high) in [
            (0.0, 0.5),
            (0.5, 0.8),
            (0.8, 0.95),
            (0.95, 0.99),
            (0.99, 2.0),
        ] {
            let (band, crowded) = band(low, high);
            std::println!(
                "{name} keeps {low} to {high}: {} dots, closest {:.3}, one in a hundred {:.3}, {crowded} crowded",
                band.len(),
                band[0],
                band[band.len() / 100],
            );
        }
        // The chart is curved and the order is a rank, so the product is
        // a first-order reading: under one dot in three hundred sits
        // below it, none by a quarter of a spacing.
        let below = dots.iter().filter(|d| d[1] < floor() * d[0]);
        let (short, deepest) = below.fold((0, 0.0_f64), |(short, deepest), d| {
            (short + 1, deepest.max(floor() * d[0] - d[1]))
        });
        std::println!("{name}: {short} dots below the product, the deepest by {deepest:.3}");
        assert!(short < 100 && deepest < 0.25, "{name}: {short} {deepest}");
        // Every crowded dot sits where the chart keeps under 0.95.
        assert_eq!(band(0.0, 2.0).1, crowds, "{name}");
        assert_eq!(band(0.0, 0.95).1, crowds, "{name}");
        // Where it keeps 0.99 or more, one dot in a hundred has a
        // neighbour at the floor and none much nearer.
        let (kept, _) = band(0.99, 2.0);
        assert_eq!(kept.len(), square, "{name}");
        let hundredth = kept[kept.len() / 100];
        assert!((hundredth - floor()).abs() < 0.005, "{name}: {hundredth}");
        assert!(kept[0] > 0.89, "{name}: {}", kept[0]);
    }
}
