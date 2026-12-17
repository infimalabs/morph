use super::super::Neighbours;
use super::{Radii, centers, radii};
use crate::cover;
use std::{collections::BTreeMap, println, vec::Vec};

#[test]
fn return_fans_give_the_same_radii_as_the_hull() {
    for n in [0, 1, 2, 3, 4, 7, 11, 34, 89, 256, 1000] {
        let points = centers(n);
        assert!(
            Neighbours::return_fans(&points).is_some(),
            "{n}: no certificate"
        );
        assert!(
            Radii::golden(n as usize)
                .map(|(_, r)| r)
                .eq(radii(&points).unwrap()),
            "{n}"
        );
    }
}

#[test]
#[ignore = "the fill timing page's million drawn sites"]
fn the_drawn_golden_disk_has_certified_fans() {
    use crate::experimental::bend::Chart;
    let n = 1 << 20;
    let [x, _, z] = Chart::Disk.place(&[0., 1.]).unwrap();
    let rim = x.hypot(z);
    let dots: Vec<_> = (0..n)
        .map(|i| {
            let [x, _, z] = Chart::Disk.place(&crate::cover::golden(i, n)).unwrap();
            [x, z].map(|v| f64::from(v as f32) / rim)
        })
        .collect();
    assert!(Neighbours::return_fans(&dots).is_some());
}

fn round_and_turn(p: &mut [f64; 2]) {
    *p = [-f64::from(p[1] as f32), f64::from(p[0] as f32)];
}

fn swap_pairs(dots: &mut [[f64; 2]]) {
    for pair in dots.chunks_exact_mut(2) {
        pair.swap(0, 1);
    }
}

#[test]
fn golden_fans_read_the_supplied_disk_in_its_rounded_frame() {
    for n in [3, 34, 4096, 100_000] {
        let mut dots = centers(n);
        for rounded in [false, true] {
            if rounded {
                for p in &mut dots {
                    round_and_turn(p);
                }
            }
            assert!(
                Neighbours::return_fans(&dots).is_some(),
                "{n}, rounded={rounded}"
            );
            same_reading(&dots);
        }
    }
}

fn same_reading(dots: &[[f64; 2]]) {
    let bits = |(i, r): (usize, f64)| (i, r.to_bits());
    assert!(
        Radii::from_golden_sites(dots.to_vec())
            .unwrap()
            .map(bits)
            .eq(Radii::new(dots).unwrap().map(bits))
    );
}

#[test]
fn a_golden_hint_reads_reordered_and_nudged_sites_in_input_order() {
    let mut dots = centers(100_000);
    swap_pairs(&mut dots);
    assert!(Neighbours::return_fans(&dots).is_none());
    same_reading(&dots);

    swap_pairs(&mut dots); // Restore the deal before changing its coordinates.
    for p in &mut dots {
        round_and_turn(p);
    }
    for p in dots.iter_mut().step_by(10) {
        p[0] = f64::from((p[0] as f32).next_up());
    }
    assert!(Neighbours::return_fans(&dots).is_some());
    same_reading(&dots);
}

#[test]
fn golden_hint_preserves_the_general_readers_domain() {
    same_reading(&[[0.25, 0.]; 2]);
    same_reading(&[[0., 3.], [0., -1.]]);
    assert!(Radii::from_golden_sites(std::vec![[f64::NAN, 0.]]).is_none());
}

/// Run the release test binary under `/usr/bin/time -l`, varying
/// `LAYOUT=golden|other` and `READER=deal|general|fans`. Subtract the
/// deal-only instruction count for the same layout from each reading.
#[test]
#[ignore = "retired-instruction replay of the constructor alone, without reading cells"]
fn golden_site_constructor_work() {
    let mut points = centers(100_000);
    if std::env::var("LAYOUT").unwrap() == "other" {
        swap_pairs(&mut points);
    }
    match std::env::var("READER").unwrap().as_str() {
        "deal" => {
            std::hint::black_box(points);
        }
        "general" => {
            std::hint::black_box(Radii::new(&points).unwrap());
        }
        "fans" => {
            std::hint::black_box(Radii::from_golden_sites(points).unwrap());
        }
        _ => panic!("expected deal, general or fans"),
    }
}

#[test]
fn a_tied_diagonal_is_not_a_strict_return_fan() {
    assert!(Neighbours::return_fans(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]).is_none());
}

#[test]
fn a_missing_nonreturn_boundary_edge_refuses_the_fans() {
    // The side joining the first and last dot supports every other dot
    // strictly above it. Four is not a Fibonacci gap.
    let dots = [
        [-0.9, 0.],
        [0., 0.],
        [0.13, 0.06],
        [-0.27, 0.7],
        [0.85, -0.01],
    ];
    assert!(Neighbours::flat(&dots).get(0).contains(&4));
    assert!(Neighbours::return_fans(&dots).is_none());
    same_reading(&dots);
}

/// Denominators of the convergents of the actual binary step, up to n.
fn returns(step: u64, n: u64) -> Vec<usize> {
    let (mut a, mut b) = (1_u128 << 64, step as u128);
    let (mut prev, mut q) = (0, 1);
    let mut counts = std::vec![1];
    while b != 0 {
        (prev, q) = (q, prev + q * (a / b));
        if q > u128::from(n) {
            break;
        }
        counts.push(q as usize);
        (a, b) = (b, a % b);
    }
    counts
}

/// Printed timings exclude dealing points, common to both readers.
#[test]
#[ignore = "release replay of neighbour gaps, certificate and radius costs"]
fn dealt_gaps_and_reading_times() {
    use std::time::Instant;
    for n in [1000, 100_000] {
        for name in ["textbook golden", "golden", "plastic", "crystal"] {
            let place = |[a, h]: [f64; 2]| {
                let (s, c) = (core::f64::consts::TAU * a).sin_cos();
                [h.sqrt() * c, h.sqrt() * s]
            };
            let pts: Vec<_> = match name {
                "textbook golden" => (0..n)
                    .map(|i| {
                        let r = ((i as f64 + 0.5) / n as f64).sqrt();
                        let (s, c) = (i as f64
                            * (core::f64::consts::TAU * (1. - 2. / (1. + 5_f64.sqrt()))))
                        .sin_cos();
                        [r * c, r * s]
                    })
                    .collect(),
                "golden" => centers(n),
                "plastic" => (0..n)
                    .map(|i| {
                        let [a, h, _] = cover::plastic(i, n);
                        place([a, h])
                    })
                    .collect(),
                _ => cover::crystal(n).map(|[a, h, _]| place([a, h])).collect(),
            };
            let start = Instant::now();
            let near = Neighbours::flat(&pts);
            let hull = start.elapsed();
            let mut gaps = BTreeMap::<usize, usize>::new();
            let mut degree = BTreeMap::new();
            for i in 0..pts.len() {
                let mut owned = near
                    .get(i)
                    .iter()
                    .map(|&j| i.abs_diff(j))
                    .collect::<Vec<_>>();
                owned.sort_unstable();
                owned.dedup();
                *degree.entry(owned.len()).or_insert(0usize) += 1;
                for &j in near.get(i) {
                    *gaps.entry(i.abs_diff(j)).or_default() += 1;
                }
            }
            println!(
                "{name} {n}: {} distinct index gaps; distinct gaps per dot: {degree:?}",
                gaps.len()
            );
            if name != "crystal" {
                let step = if name == "plastic" {
                    crate::turn::plastic(1).0
                } else {
                    crate::turn::golden(1)
                };
                let counts = returns(step, n);
                let outside: usize = gaps
                    .iter()
                    .filter(|(g, _)| !counts.contains(g))
                    .map(|(_, links)| links)
                    .sum();
                println!(
                    "{name} {n}: {outside} of {} directed links outside angular return counts",
                    gaps.values().sum::<usize>()
                );
            }
            let read = |near: &Neighbours| {
                let mut c = super::super::disk::Cell::default();
                (0..pts.len())
                    .map(|i| c.radius(&pts, near.fan(i), i).to_bits())
                    .collect::<Vec<_>>()
            };
            let start = Instant::now();
            let expected = read(&near);
            let cuts = start.elapsed();
            println!(
                "{name} {n}: search {hull:?} / {:?} including cuts ({:.1}%); gap:directed links {gaps:?}",
                hull + cuts,
                100. * hull.as_secs_f64() / (hull + cuts).as_secs_f64()
            );
            if name == "golden" {
                let start = Instant::now();
                let near = Neighbours::return_fans(&pts).expect("golden certificate");
                let cert = start.elapsed();
                let actual = read(&near);
                println!(
                    "{name} {n}: certificate {cert:?}; including cuts {:?}",
                    start.elapsed()
                );
                assert!(actual == expected, "{n}: different radii");
            }
        }
    }
}

/// The reading whose instructions are counted from one revision to the
/// next: dealing the dots, their certificate, and every cell's radius.
#[test]
#[ignore = "measured: /usr/bin/time -l on the release test binary with --ignored --exact experimental::fill::tests::dealt::a_hundred_thousand_dealt_dots_read"]
fn a_hundred_thousand_dealt_dots_read() {
    let points = centers(100_000);
    let near = Neighbours::return_fans(&points).expect("golden certificate");
    let mut cell = super::super::disk::Cell::default();
    let sum: f64 = (0..points.len())
        .map(|i| cell.radius(&points, near.fan(i), i))
        .sum();
    println!("100,000 dealt dots: their radii sum to {sum}");
}
