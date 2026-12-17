//! Reverse the already rounded points, then restore owner order on readback.
use super::ball_cells::unit_ball;
use morph::{cover, experimental::fill};
use std::f64::consts::{GOLDEN_RATIO, TAU};

const N: u64 = 4096;

fn covers() -> [(&'static str, Vec<[f64; 3]>); 3] {
    [
        (
            "golden",
            cover::rests([GOLDEN_RATIO, -1. / GOLDEN_RATIO, -1.], N)
                .unwrap()
                .collect(),
        ),
        ("plastic", (0..N).map(|i| cover::plastic(i, N)).collect()),
        ("crystal", cover::crystal(N).collect()),
    ]
}

fn check<const D: usize>(
    name: &str,
    frame: &str,
    mut sites: Vec<[f64; D]>,
    read: fn(&[[f64; D]]) -> Option<Vec<f64>>,
) {
    let base = read(&sites).expect("original cover is readable");
    sites.reverse();
    let reversed = read(&sites).expect("relabelled cover is readable");
    assert_eq!(base.len(), sites.len());
    assert_eq!(reversed.len(), base.len());
    for (i, (a, b)) in base.into_iter().zip(reversed.into_iter().rev()).enumerate() {
        assert!(a.is_finite() && a >= 0.);
        assert_eq!(a.to_bits(), b.to_bits(), "{name} {frame} owner {i}");
    }
}

#[test]
fn reversing_the_deal_preserves_each_owners_radius() {
    for (name, solid) in covers() {
        let shares: Vec<_> = if name == "golden" {
            (0..N).map(|i| cover::golden(i, N)).collect()
        } else {
            solid
                .iter()
                .map(|&[turn, height, _]| [turn, height])
                .collect()
        };
        let disk = shares
            .iter()
            .map(|&[turn, area]| {
                let (sin, cos) = (turn * TAU).sin_cos();
                [cos, sin].map(|x| x * area.sqrt())
            })
            .collect();
        let sphere = shares
            .iter()
            .map(|&[turn, height]| unit_ball([turn, height, 1.]))
            .collect();
        let ball = solid.into_iter().map(unit_ball).collect();
        check(name, "disk", disk, fill::radii);
        check(name, "sphere", sphere, fill::sphere_radii);
        check(name, "ball", ball, fill::ball_radii);
    }
}
