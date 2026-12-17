//! Dots gathered beside one chord of the disk. A dot aside of them, and on
//! a bent disk the dots at the chord's ends, have cells bordered by nearly
//! every other dot.

use super::gathered::comparison;
use crate::experimental::fill::cells::tangent;
use crate::experimental::fill::hull::Neighbours;
use crate::experimental::fill::sphere::around;
use crate::experimental::fill::{SQUARE, curved_radii, cut, farthest, radii, sphere_radii};
use std::vec::Vec;

/// `count` dots within `half` of the chord at height 0.3, from a fixed
/// xorshift stream.
pub(super) fn sliver(count: usize, seed: u64, half: f64) -> Vec<[f64; 2]> {
    let mut state = seed;
    let mut share = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..count)
        .map(|_| [1.6 * share() - 0.8, 0.3 + half * (2.0 * share() - 1.0)])
        .collect()
}

/// The dots on the closed sphere: the directions of the disk's lift at
/// `k = 4`, a sphere of radius a half.
fn closed(dots: &[[f64; 2]]) -> Vec<[f64; 3]> {
    (dots.iter())
        .map(|&[x, y]| {
            let square = x * x + y * y;
            let mu = (1.0 - square).sqrt();
            [2.0 * x * mu, 2.0 * y * mu, 2.0 * square - 1.0]
        })
        .collect()
}

#[test]
fn a_cell_bordered_by_every_dot_reads_as_cut_by_each_in_turn() {
    // The dot aside borders every dot of the chord, and each of those is
    // bordered by its two neighbours along it, a rounding off one line.
    let mut dots = sliver(300, 13, 1e-12);
    dots.push([0.0, 0.4]);
    let close = |name: &str, found: &[f64], every: &[f64]| {
        assert_eq!(found.len(), every.len());
        for (i, (a, b)) in found.iter().zip(every).enumerate() {
            assert!((a - b).abs() <= 1e-6 * b, "{name} {i}: {a} against {b}");
        }
    };
    let (mut cell, mut spare) = (Vec::new(), Vec::new());
    let every: Vec<f64> = (dots.iter().enumerate())
        .map(|(i, &p)| {
            cell.clear();
            cell.extend_from_slice(&SQUARE);
            for (_, &q) in dots.iter().enumerate().filter(|&(j, _)| j != i) {
                cut(&mut cell, &mut spare, p, q);
            }
            farthest(&cell, p)
        })
        .collect();
    close("flat", &radii(&dots).unwrap(), &every);
    // Flat and closed compare with every-site cuts; elsewhere the vector
    // reader takes the same hull neighbours but intersects every cut.
    for k in [-100.0, -1.0, -0.75, -0.5, -0.25, 0.0, 2.0, 4.0] {
        let reference = comparison(k, &dots);
        close("bent", &curved_radii(k, &dots).unwrap(), &reference);
    }
    let sites = closed(&dots);
    let (mut by, mut cuts) = (Vec::new(), Vec::new());
    let every: Vec<f64> = (sites.iter())
        .map(|&p| {
            let square = |q: [f64; 3]| (0..3).map(|k| (q[k] - p[k]).powi(2)).sum::<f64>();
            by.clear();
            by.extend(sites.iter().enumerate().map(|(j, &q)| (square(q), j)));
            around(&sites, &by, p, tangent(p).unwrap(), &mut cuts)
        })
        .collect();
    close("sphere", &sphere_radii(&sites).unwrap(), &every);
}

#[test]
fn gathered_outlines_match_the_rim_cut_by_every_site() {
    use crate::experimental::bend::{Chart, Form};
    use crate::experimental::fill::cells;
    use core::f64::consts::TAU;

    let frame = Form::of(Chart::Disk).prepare().unwrap();
    let mut dots = sliver(300, 13, 1e-12);
    dots.push([0.0, 0.4]);
    let shares: Vec<_> = dots
        .iter()
        .map(|&[x, y]| [(y.atan2(x) / TAU).rem_euclid(1.0), x * x + y * y])
        .collect();
    let lay = |s: &[f64; 2]| {
        let [x, _, z] = frame.lay(s).unwrap().0;
        [x, z]
    };
    let sites: Vec<_> = shares.iter().map(lay).collect();
    let rim: Vec<_> = (0..256)
        .map(|i| lay(&[f64::from(i) / 256.0, 1.0]))
        .collect();
    let found = cells(&frame, &shares).unwrap();
    let reverse = cells(&frame, &shares.iter().rev().copied().collect::<Vec<_>>()).unwrap();
    for (i, outline) in found.iter().enumerate() {
        let back = reverse.get(shares.len() - 1 - i).unwrap();
        assert_eq!(outline.len(), back.len(), "cell {i}");
        for (a, b) in outline.iter().zip(back) {
            assert_eq!(a.at.map(f64::to_bits), b.at.map(f64::to_bits), "cell {i}");
            assert_eq!(a.across, b.across.map(|j| shares.len() - 1 - j), "cell {i}");
        }
    }
    let (mut cell, mut spare) = (Vec::new(), Vec::new());
    for (i, outline) in found.iter().enumerate() {
        cell.clone_from(&rim);
        for &q in &sites {
            cut(&mut cell, &mut spare, sites[i], q);
        }
        let meets = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) <= 1e-6;
        let corners = || outline.iter().map(|c| [c.at[0], c.at[2]]);
        assert!(
            corners().all(|a| cell.iter().any(|&b| meets(a, b))),
            "extra corner at {i}"
        );
        assert!(
            cell.iter().all(|&b| corners().any(|a| meets(a, b))),
            "missing corner at {i}"
        );
    }
}

/// Measured natively in release, in seconds per reader, and for the flat
/// reader the share of its time that is the neighbour search.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib fill::tests::chord -- --ignored --nocapture"]
fn dots_beside_one_chord_take_this_long_per_reader() {
    let count = std::env::var("COUNT").map_or(131_072, |c| c.parse().unwrap());
    let dots = sliver(count, 18, 1e-12);
    let sphere = closed(&dots);
    let start = std::time::Instant::now();
    let near = Neighbours::flat(&dots);
    std::println!(
        "flat neighbour search: {:.3} s, {} neighbours",
        start.elapsed().as_secs_f64(),
        (0..count).map(|i| near.get(i).len()).sum::<usize>()
    );
    let timed = |name: &str, read: &dyn Fn() -> Option<Vec<f64>>| {
        let start = std::time::Instant::now();
        let found = read().unwrap();
        let most = found.iter().copied().fold(0.0, f64::max);
        std::println!(
            "{name}: {:.3} s, largest {most}",
            start.elapsed().as_secs_f64()
        );
    };
    timed("radii", &|| radii(&dots));
    timed("curved_radii(-1)", &|| curved_radii(-1.0, &dots));
    timed("sphere_radii", &|| sphere_radii(&sphere));
}

#[test]
#[ignore = "timing; run in release"]
fn disk_outline_times_on_spread_dots_and_one_chord() {
    use crate::{
        cover,
        experimental::{
            bend::{Chart, Form},
            fill::cells,
        },
    };
    use core::f64::consts::TAU;
    let frame = Form::of(Chart::Disk).prepare().unwrap();
    let count = 32_768;
    let golden = (0..count)
        .map(|i| cover::golden(i, count))
        .collect::<Vec<_>>();
    let chord = sliver(count as usize, 18, 1e-12)
        .into_iter()
        .map(|[x, y]| [(y.atan2(x) / TAU).rem_euclid(1.0), x * x + y * y])
        .collect::<Vec<_>>();
    for (name, shares) in [("golden", golden), ("chord", chord)] {
        let start = std::time::Instant::now();
        let found = cells(&frame, &shares).unwrap();
        std::println!(
            "{name}: {:?}, {} corners",
            start.elapsed(),
            found.iter().map(<[_]>::len).sum::<usize>()
        );
    }
}
