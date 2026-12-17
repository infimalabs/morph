//! Read the least-used direction before pooling different neighbourhoods.

use super::super::{normals, spacing, spiral, widest};
use super::{Cover, Directions, Point, deal, dot, unit};
use core::f64::consts::FRAC_PI_3;
use std::{println, vec::Vec};

mod fixed;

fn least(d: Directions) -> f64 {
    let (_, mean, scale, theta) = d.spectrum();
    (mean - 2. * scale * (FRAC_PI_3 - theta).cos()) / d.links as f64
}

#[test]
fn local_span_separates_a_plane_from_cubic_neighbours() {
    let mut d = Directions::default();
    for v in [[1., 0., 0.], [0., 0.6, 0.8], [0., -0.8, 0.6]] {
        d.add(v);
        d.add(v.map(|x| -x));
        if d.links == 4 {
            assert!(least(d).abs() < 1e-14);
        }
    }
    assert!((least(d) - 1. / 3.).abs() < 1e-14);
    d.add([1., 0., 0.]);
    d.add([0., 0.6, 0.8]);
    assert!((least(d) - 0.25).abs() < 1e-14);
}

/// A cut through an opposite pair leaves the outer product unchanged.
/// Check that the pair is isolated and nearly opposite in the placed data.
fn cutoff_tie(steps: &[Point], k: usize) -> bool {
    let square = |j: usize| dot(steps[j], steps[j]);
    let tied = |j| square(j) <= square(j - 1) * (1. + 1e-12);
    if !tied(k) {
        return false;
    }
    assert!(!tied(k - 1) && !tied(k + 1));
    let a = unit(steps[k - 1]);
    let b = unit(steps[k]);
    assert!(super::squared(a, b.map(|x| -x)) < 1e-20);
    true
}

#[derive(Default)]
struct Band {
    span: [Vec<f64>; 2],
    ties: [usize; 2],
    gaps: Vec<f64>,
}

impl Band {
    fn show(self, name: &str) {
        let n = self.span[0].len();
        let fits = self.gaps.len();
        let gap = super::super::median(self.gaps);
        let span = self.span.map(|mut values| {
            values.sort_unstable_by(f64::total_cmp);
            [values[n / 10], values[n / 2]]
        });
        println!(
            "{name}: {n} ties {:?} {span:.5?} gap {gap:.5} on {fits}",
            self.ties
        );
    }
}

fn report(name: &str, cover: Cover<'_>) {
    let mut whole = Band::default();
    let mut caps = Band::default();
    let mut steps = Vec::new();
    for at in normals::centres(cover.points.len(), 0) {
        let p = cover.points[at];
        let polar = p[1].abs() > 0.9 * dot(p, p).sqrt();
        steps.clear();
        steps.extend(cover.steps(at));
        let fit = widest(&mut steps);
        // Even a failed fit leaves the displacements sorted by length.
        assert!(steps.len() > 13 && dot(steps[0], steps[0]) > 0.);
        let mut d = Directions::default();
        let spans = [6, 12].map(|k| {
            for &v in &steps[d.links..k] {
                d.add(unit(v));
            }
            (least(d), cutoff_tie(&steps, k))
        });
        for band in core::iter::once(&mut whole).chain(polar.then_some(&mut caps)) {
            for (j, (value, tied)) in spans.into_iter().enumerate() {
                band.span[j].push(value);
                band.ties[j] += usize::from(tied);
            }
            if let Some(sheet) = &fit {
                band.gaps.push(sheet.gap);
            }
        }
    }
    println!("{} {name}", cover.points.len());
    whole.show("whole");
    caps.show("caps");
}

#[test]
#[ignore = "measures local span and sheet gap at the same ball centres"]
fn local_span_in_the_ball() {
    println!("centres, cutoff ties, [tenth, median] for 6 and 12, median gap, fits");
    normals::deals(|name, shares| report(name, Cover::new(shares)));
    for n in [100_000, 1_048_576] {
        report("7 powers", Cover::new(&deal(Some([-1, -2, 1]), n)));
        spiral::other_covers(n as u32, |name, _, points| {
            report(name, Cover::unbanded(points.unwrap(), spacing(n as usize)));
        });
    }
}

/// For slot j, recipients[j] names the ray that gets its volume.
fn reassign(original: &[Point], recipients: &[usize], changed: &mut [Point]) {
    let mut seen = std::vec![false; original.len()];
    for (site, &ray) in original.iter().zip(recipients) {
        assert!(!core::mem::replace(&mut seen[ray], true));
        changed[ray][2] = site[2];
    }
    assert!(seen.into_iter().all(|found| found));
    for (i, &ray) in recipients.iter().enumerate() {
        let [x, y, v] = changed[ray].map(f64::to_bits);
        assert_eq!(x, original[ray][0].to_bits());
        assert_eq!(y, original[ray][1].to_bits());
        assert_eq!(v, original[i][2].to_bits());
    }
}

fn read_slots(name: &str, shares: &[Point], probes: &[Point]) {
    let cover = Cover::new(shares);
    let crowded = normals::centres(shares.len(), 0)
        .filter(|&i| cover.nearest(i).is_some_and(|(_, d)| d < 0.75))
        .count();
    let mut sum = 0.;
    for &p in probes {
        let near = cover
            .around(p)
            .map(|j| super::squared(p, cover.points[j]))
            .fold(f64::INFINITY, f64::min);
        assert!(near < 9. * cover.spacing.powi(2));
        sum += near;
    }
    let rms = (sum / probes.len() as f64).sqrt() / cover.spacing;
    println!("{name}: crowded {crowded}, probe rms {rms:.6}");
    report(name, cover);
}

#[test]
#[ignore = "keep the rays and volume slots, changing only their pairing"]
fn same_radii_on_different_rays() {
    use crate::{cover, turn};
    let probes = super::super::ball(&super::random(8192, 0x93bfe849));
    let fourteen = [1, -2, -1];
    let roots = cover::real_rests(fourteen).unwrap();
    for n in [100_000, 1_048_576] {
        let mut shuffled: Vec<_> = (0..n as usize).collect();
        let mut golden = shuffled.clone();
        golden.sort_unstable_by_key(|&i| turn::golden(i as u64));
        let mut state = 0x13ba0d57;
        for i in (1..n).rev() {
            let j = turn::rank(super::random_word(&mut state), i + 1);
            shuffled.swap(i as usize, j as usize);
        }
        let compare = |name: &str, rays: Vec<Point>| {
            println!("{n} {name}");
            assert!(rays.windows(2).all(|pair| pair[0][2] < pair[1][2]));
            read_slots("original", &rays, &probes);
            let mut changed = rays.clone();
            for (rule, recipients) in [("golden", &golden), ("shuffled", &shuffled)] {
                reassign(&rays, recipients, &mut changed);
                read_slots(rule, &changed, &probes);
            }
        };
        compare("7 rests", deal(None, n));
        compare("14 rests", cover::rests(roots, n).unwrap().collect());
        compare("7 powers", deal(Some([-1, -2, 1]), n));
        compare("14 powers", deal(Some(fourteen), n));
    }
}
