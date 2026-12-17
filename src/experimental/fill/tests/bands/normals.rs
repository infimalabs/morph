//! Unoriented normals of the widest local sheets in the ball bands.
//! Replay: cargo test --release --features experimental --lib widest_sheet_normals -- --ignored --nocapture
//!
//! Use the same three-spacing neighbourhood, basis and volume test as
//! the gap reading. Equal step lengths retain box traversal order. Of
//! the dual coefficients in [-3,3]³ keep the half whose first nonzero
//! coefficient is positive. Omit directions if the two shortest squared
//! lengths differ by at most 1e-12 of the shorter, or east is undefined.
//! No such dual ties occurred in either sample at either count.
//!
//! For each unit normal v and w let t = v·w. The two figures are the
//! square roots of the means of (3t²−1)/2 and (35t⁴−30t²+3)/8. Both
//! ignore either normal's sign. For independent uniform directions t
//! is uniform on [-1,1], so both polynomials average to zero except
//! on self pairs, where both are one. Thus the independent RMS scale
//! is 1/sqrt(n), not a confidence limit for overlapping neighbourhoods.
//! "World" uses fixed ball axes; "local" uses outward, east and north.
//! Tilt is mean twice east times north, as for the nearest links.
//! Edge reports the fraction with |v·view| ≤ 0.1, side view then pole.
//! It measures orientation only, not projected ink or occlusion.
//!
//! The samples are disjoint, one dot each per stratum of deal indices.
//! In sample order, whole-ball counts kept for crystal and 14 by powers:
//! 8,135/8,144 and 8,127/8,112 at 100,000; 8,183/8,181 and 8,177/8,176
//! at 1,048,576. The smallest cap sample kept 720 normals. In the two
//! samples of the larger crystal, the fixed-frame fourth amplitudes are
//! .111 and .107 against second amplitudes .033 and .026. Its preference
//! therefore isn't exhausted by a second-moment axis. This does not
//! identify a particular symmetry group or prove a limit with count.

use super::{Cover, Directions, Point, body, components, deal, dot, widest};
use std::{println, vec::Vec};

/// RMS amplitudes of degrees two and four. Average Legendre P_l(v·w)
/// over all ordered pairs, self pairs included. Contracting the first
/// three rows of the fourth moment gives E[vvᵀ] since |v|² = 1.
fn amplitudes(d: &Directions) -> [f64; 2] {
    let second = d
        .moment
        .iter()
        .map(|row| (row[..3].iter().sum::<f64>() / d.count as f64).powi(2))
        .sum::<f64>();
    [
        (3. * second - 1.) / 2.,
        (35. * d.fourth() - 30. * second + 3.) / 8.,
    ]
    .map(|v| v.max(0.).sqrt())
}

#[test]
fn three_equal_perpendicular_families_hide_only_from_second_moments() {
    let mut axes = Directions::default();
    for normal in [[1., 0., 0.], [0., -1., 0.], [0., 0., 1.]] {
        axes.add(normal);
    }
    let [two, four] = amplitudes(&axes);
    assert!(two < 1e-7);
    // A third of the pairs are parallel; on the others P4(0) = 3/8.
    assert!((four.powi(2) - 7. / 12.).abs() < 1e-14);
}

#[derive(Default)]
struct Band {
    sampled: usize,
    ties: usize,
    world: Directions,
    local: Directions,
    edge: [usize; 2],
}

impl Band {
    fn add(&mut self, normal: Point, local: Point) {
        self.world.add(normal);
        self.local.add(local);
        // Two orthographic views of these very sheets, along x and y.
        for (hits, cosine) in self.edge.iter_mut().zip(normal) {
            *hits += usize::from(cosine.abs() <= 0.1);
        }
    }

    fn show(&self, name: &str) {
        let n = self.world.count;
        let edge = self.edge.map(|hits| hits as f64 / n as f64);
        let tilt = self.local.tilt / n as f64;
        println!(
            "{name}: {n}/{}, {} ties; world {:.4?} local {:.4?} tilt {tilt:+.4} edge {edge:.4?}",
            self.sampled,
            self.ties,
            amplitudes(&self.world),
            amplitudes(&self.local),
        );
    }
}

const POLE: Point = [0., 1., 0.];

/// Keep the neighbour identities. Rebuild the basis and dual after moving
/// all steps; do not merely rotate the normal we want to check. The two
/// motions preserve the order of the sums of squares, including ties.
fn control(steps: &mut [Point], p: Point, normal: Point, local: Point) {
    let rotate = |[x, y, z]: Point| [y, -x, z];
    let reflect = |[x, y, z]: Point| [x, y, -z];
    let same_line = |v, w| assert!((dot(v, w).abs() - 1.).abs() < 1e-12);
    for v in steps.iter_mut() {
        *v = rotate(*v);
    }
    let turned = widest(steps).unwrap().normal.unwrap();
    same_line(turned, rotate(normal));
    same_line(components(rotate(p), rotate(POLE), turned).unwrap(), local);
    // Reflect the rotated ball. East reverses, so east × north changes
    // sign even though the distribution's two amplitudes cannot.
    for v in steps.iter_mut() {
        *v = reflect(*v);
    }
    let mirrored = widest(steps).unwrap().normal.unwrap();
    same_line(mirrored, reflect(turned));
    let [r, e, n] = local;
    same_line(
        components(reflect(rotate(p)), rotate(POLE), mirrored).unwrap(),
        [r, -e, n],
    );
}

pub(super) const COUNT: usize = 8192;

/// One centre per equal stratum of deal indices. Repeat on the opposite
/// half of each stratum to expose sensitivity to which centres were read.
pub(super) fn centres(n: usize, offset: usize) -> impl Iterator<Item = usize> {
    let mut state = 0x76ef74c7_u64;
    let edge = move |i: usize| i * (n / COUNT) + i * (n % COUNT) / COUNT;
    (0..COUNT).map(move |i| {
        let start = edge(i);
        let width = edge(i + 1) - start;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        start + (state as usize % width + offset * (width / 2)) % width
    })
}

fn sample(cover: &Cover<'_>, offset: usize) {
    let mut bands: [Band; 3] = Default::default();
    let mut steps = Vec::new();
    for at in centres(cover.points.len(), offset) {
        let band = if body(&cover.shares[at]) { 1 } else { 2 };
        let p = cover.points[at];
        bands[0].sampled += 1;
        bands[band].sampled += 1;
        steps.clear();
        steps.extend(cover.steps(at));
        let Some(sheet) = widest(&mut steps) else {
            continue;
        };
        let Some(normal) = sheet.normal else {
            bands[0].ties += 1;
            bands[band].ties += 1;
            continue;
        };
        let Some(local) = components(p, POLE, normal) else {
            continue;
        };
        control(&mut steps, p, normal, local);
        bands[0].add(normal, local);
        bands[band].add(normal, local);
    }
    for (band, name) in bands.iter().zip(["whole", "body", "caps"]) {
        band.show(name);
    }
}

fn report(name: &str, shares: &[Point]) {
    let cover = Cover::new(shares);
    // Unlike the normal samples, this counts every cap dot. Its nearest
    // neighbour can be anywhere, not necessarily in the same band.
    let mut caps = 0;
    let mut crowded = 0;
    for (at, share) in shares.iter().enumerate() {
        if !body(share) {
            caps += 1;
            crowded += usize::from(cover.nearest(at).is_some_and(|(_, d)| d < 0.75));
        }
    }
    println!("{} {name}: crowded in caps {crowded}/{caps}", shares.len());
    for offset in [0, 1] {
        println!("sample {offset}: kept/sampled, moments 2 and 4");
        sample(&cover, offset);
    }
}

pub(super) fn deals(report: impl Fn(&str, &[Point])) {
    let law = [1, -2, -1];
    let roots = crate::cover::real_rests(law).unwrap();
    for count in [100_000, 1_048_576] {
        report("crystal", &deal(None, count));
        report("14 powers", &deal(Some(law), count));
        let rests: Vec<_> = crate::cover::rests(roots, count).unwrap().collect();
        report("14 rests", &rests);
    }
}

#[test]
#[ignore = "measures sheet normals on the ball; checks rotation and reflection"]
fn widest_sheet_normals() {
    deals(report);
}
