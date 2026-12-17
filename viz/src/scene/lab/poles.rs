//! Lab sphere centres before the camera, with both laws read both ways.

use super::super::{View, tests::params};
use super::{Bends, Chart, Lab, STRIDE, Scene, Source};
use core::f64::consts::{FRAC_2_SQRT_PI, PI};
use std::collections::HashMap;

/// Search just the occupied boxes of this thin shell. Compare an unordered
/// pair once, on inserting the later centre. The final check certifies that
/// no unvisited box can improve any nearest chord.
fn nearest(points: &[[f64; 3]], spacing: f64) -> Vec<f64> {
    let width = 3. * spacing;
    let mut heads = HashMap::<[i32; 3], usize>::new();
    let mut previous = Vec::with_capacity(points.len());
    let mut least = vec![f64::INFINITY; points.len()];
    for (i, &p) in points.iter().enumerate() {
        let key @ [x, y, z] = p.map(|v| (v / width).floor() as i32);
        for a in x - 1..=x + 1 {
            for b in y - 1..=y + 1 {
                for c in z - 1..=z + 1 {
                    let mut next = heads.get(&[a, b, c]).copied();
                    while let Some(j) = next {
                        let q = points[j];
                        let d = (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>();
                        least[i] = least[i].min(d);
                        least[j] = least[j].min(d);
                        next = previous[j];
                    }
                }
            }
        }
        previous.push(heads.insert(key, i));
    }
    for d in &mut least {
        assert!(*d < width * width);
        *d = d.sqrt() / spacing;
    }
    least
}

#[test]
#[ignore = "measures ten sphere layouts through a million dots"]
fn seven_and_fourteen_on_the_lab_sphere() {
    let mut scene = Scene::default();
    let mut frame = params(View::Lab);
    let radius = 0.5 * FRAC_2_SQRT_PI;
    println!("count source band dots closest crowded median");
    for count in [100_000, 1_048_576] {
        frame.count = count;
        let spacing = (4. * PI / count as f64).sqrt();
        // Each source with whether its ball ends on its sphere. Golden is
        // the cover dealt for a surface, one turn and the order; its ball
        // reads rays instead.
        for (name, source, from_ball) in [
            ("7-rests", Source::Crystal, true),
            ("14-rests", Source::FourteenRests, true),
            ("7-powers", Source::Seven, true),
            ("14-powers", Source::Fourteen, true),
            ("golden", Source::Golden, false),
        ] {
            frame.lab = Lab {
                source,
                chart: Chart::Sphere,
                bends: Bends::Stay,
                transport: 0.,
                ..Lab::default()
            };
            scene.build(&frame).unwrap();
            let centre = |p: &[f32]| {
                [
                    f64::from(p[0]) / radius,
                    (f64::from(p[1]) - radius) / radius,
                    f64::from(p[2]) / radius,
                ]
            };
            let points: Vec<_> = scene.points.chunks_exact(STRIDE).map(centre).collect();
            assert_eq!(points.len(), count as usize);
            frame.lab.chart = Chart::Ball;
            frame.lab.bends = Bends::Together(Chart::Sphere);
            frame.lab.share = 1.;
            scene.build(&frame).unwrap();
            assert_eq!(
                scene
                    .points
                    .chunks_exact(STRIDE)
                    .map(centre)
                    .eq(points.iter().copied()),
                from_ball
            );

            let distances = nearest(&points, spacing);
            let mut band = Vec::with_capacity(points.len());
            for (label, cap) in [("whole", None), ("caps", Some(true)), ("belt", Some(false))] {
                band.clear();
                for (&p, &d) in points.iter().zip(&distances) {
                    if cap.is_none_or(|inside| inside == (p[1].abs() > 0.9)) {
                        band.push(d);
                    }
                }
                let n = band.len();
                let crowded = band.iter().filter(|&&d| d < 0.75).count();
                let pair = band.iter().copied().fold(f64::INFINITY, f64::min);
                let median = *band.select_nth_unstable_by(n / 2, f64::total_cmp).1;
                println!("{count} {name} {label} {n} {pair:.6} {crowded} {median:.6}");
            }
        }
    }
}
