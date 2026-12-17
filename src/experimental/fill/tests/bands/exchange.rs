//! Do the two widest sheet families trade places on approaching a pole?
//! cargo test --release --features experimental --lib polar_sheet_exchange -- --ignored --nocapture

use super::{Cover, PI, Point, components, deal, dot, normals, squared, widest};
use std::{println, vec::Vec};

#[derive(Clone, Copy)]
struct Fit {
    lines: [Point; 2],
    gaps: [f64; 2],
}

// Match *both* unsigned lines, never just the sign of the leader or a
// coefficient in the fitted basis. Require the same winner immediately
// outside either side of the comparison. Losing the runner there is OK.
fn exchange([before, a, b, after]: [Fit; 4], cosine: f64) -> Option<bool> {
    let near = |u: Point, v: Point| dot(u, v).abs() >= cosine;
    if !near(before.lines[0], a.lines[0]) || !near(b.lines[0], after.lines[0]) {
        return None;
    }
    let matches = |i| near(a.lines[0], b.lines[i]) && near(a.lines[1], b.lines[1 - i]);
    match (matches(0), matches(1)) {
        (true, false) => Some(false),
        (false, true) => Some(true),
        _ => None,
    }
}

#[test]
fn exchanging_gaps_is_not_turning_a_sheet_or_reversing_its_normal() {
    let fit = |angle: f64| {
        let (s, c) = angle.to_radians().sin_cos();
        Fit {
            lines: [[c, s, 0.], [-s, c, 0.]],
            gaps: [1.1, 1.],
        }
    };
    let cosine = 15_f64.to_radians().cos();
    for angle in [0., 37., 160.] {
        let a = fit(angle);
        let mut b = fit(angle + 8.);
        b.lines[0] = b.lines[0].map(|x| -x);
        assert_eq!(exchange([a, a, b, b], cosine), Some(false));
        b.lines.swap(0, 1);
        assert_eq!(exchange([a, a, b, b], cosine), Some(true));
        assert_eq!(exchange([a, a, b, a], cosine), None);
        let other = fit(angle + 45.);
        assert_eq!(exchange([a, a, other, other], cosine), None);
    }
}

#[derive(Default)]
struct Survey {
    attempted: usize,
    rejected: usize,
    tied: usize,
    windows: usize,
    matched: usize,
    // Fits and coverage for continued leaders, then exchanges.
    counts: [usize; 2],
    gaps: [f64; 2],
    square: [f64; 2],
    strict: [usize; 2],
}

impl Survey {
    fn fit(&mut self, cover: &Cover<'_>, at: usize, steps: &mut Vec<Point>) -> Option<Fit> {
        self.attempted += 1;
        steps.clear();
        steps.extend(cover.steps(at));
        let Some(sheet) = widest(steps) else {
            self.rejected += 1;
            return None;
        };
        let (Some(first), Some((second, gap))) = (sheet.normal, sheet.second) else {
            self.tied += 1;
            return None;
        };
        let local = |v| components(cover.points[at], [0., 1., 0.], v).unwrap();
        Some(Fit {
            lines: [local(first), local(second)],
            gaps: [sheet.gap, gap],
        })
    }

    fn print(&self, name: &str) {
        let [same, swaps] = self.counts;
        let gaps = self.gaps.map(|x| x / (4 * swaps) as f64);
        let rms = [0, 1].map(|i| (self.square[i] / self.counts[i] as f64).sqrt());
        println!(
            "{name}: fits {} rejected {} tied {} windows {} matched {} stable {same} swaps {swaps} strict {:?} gaps {gaps:.4?} RMS {rms:.4?}",
            self.attempted, self.rejected, self.tied, self.windows, self.matched, self.strict,
        );
    }
}

// Equal-volume probes about the boundary between the two central bins,
// independent of the fitted sites. All boxes within three spacings are
// searched; the witness distance checks that this is sufficient.
fn coverage(cover: &Cover<'_>, probes: &[Point], volume: [f64; 2], height: f64) -> f64 {
    let mut sum = 0.;
    for &[turn, latitude, depth] in probes {
        let r = (volume[0] + depth * (volume[1] - volume[0])).cbrt();
        let y = height + 0.01 * (latitude - 0.5);
        let (s, c) = (2. * PI * turn).sin_cos();
        let w = r * (1. - y * y).sqrt();
        let p = [w * c, r * y, w * s];
        let near = cover
            .around(p)
            .map(|j| squared(p, cover.points[j]))
            .fold(f64::INFINITY, f64::min);
        assert!(near < 9. * cover.spacing.powi(2));
        sum += near;
    }
    sum / (probes.len() as f64 * cover.spacing.powi(2))
}

// A track follows a quantile of actual volume within one band and one
// hemisphere. Two disjoint fits per bin: even a persistent apparent swap
// is not counted if a second choice of basis/sites doesn't reproduce it.
fn tracks(
    cover: &Cover<'_>,
    probes: &[Point],
    bins: &mut [Vec<usize>],
    start: usize,
    shell: bool,
    sign: f64,
) -> Survey {
    let mut survey = Survey::default();
    let mut steps = Vec::new();
    let radius = |&i: &usize| dot(cover.points[i], cover.points[i]);
    let n = 32.min(bins.iter().map(|b| b.len() / 2).min().unwrap());
    assert!(n > 0);
    for bin in bins.iter_mut() {
        bin.sort_unstable_by(|a, b| radius(a).total_cmp(&radius(b)));
    }
    let (lo, hi) = if shell {
        (0.95_f64, 1.)
    } else {
        (0.8, 0.95_f64)
    };
    let edge = |i| lo.powi(3) + (hi.powi(3) - lo.powi(3)) * i as f64 / n as f64;
    let mut track = Vec::with_capacity(bins.len());
    for q in 0..n {
        track.clear();
        for bin in bins.iter() {
            track.push([1, 3].map(|j| {
                let at = bin[(4 * q + j) * bin.len() / (4 * n)];
                survey.fit(cover, at, &mut steps)
            }));
        }
        for (i, window) in track.array_windows::<4>().enumerate() {
            survey.windows += 1;
            let sample = |j: usize| {
                let [a, b, c, d] = window.map(|pair| pair[j]);
                Some([a?, b?, c?, d?])
            };
            let (Some(one), Some(two)) = (sample(0), sample(1)) else {
                continue;
            };
            let classify = |degrees: f64| {
                let cosine = degrees.to_radians().cos();
                let result = exchange(one, cosine)?;
                if exchange(two, cosine)? != result {
                    return None;
                }
                for k in [1, 2] {
                    for j in [0, 1] {
                        if dot(one[k].lines[j], two[k].lines[j]).abs() < cosine {
                            return None;
                        }
                    }
                }
                Some(result)
            };
            if exchange(one, 15_f64.to_radians().cos()).is_some() {
                survey.matched += 1;
            }
            let Some(swapped) = classify(15.) else {
                continue;
            };
            let kind = usize::from(swapped);
            survey.counts[kind] += 1;
            if classify(10.) == Some(swapped) {
                survey.strict[kind] += 1;
            }
            if swapped {
                for j in [0, 1] {
                    survey.gaps[j] +=
                        one[1].gaps[j] + one[2].gaps[j] + two[1].gaps[j] + two[2].gaps[j];
                }
            }
            let y = sign * (start + i + 2) as f64 / 200.;
            survey.square[kind] += coverage(cover, probes, [edge(q), edge(q + 1)], y);
        }
    }
    survey
}

fn report(name: &str, shares: &[Point]) {
    let cover = Cover::new(shares);
    let probes = deal(Some([-1, -1, 0]), 64);
    println!("{} {name}", shares.len());
    let mut bands: [[Vec<usize>; 40]; 4] =
        core::array::from_fn(|_| core::array::from_fn(|_| Vec::new()));
    for (i, &p) in cover.points.iter().enumerate() {
        let r = dot(p, p).sqrt();
        if r < 0.8 || p[1].abs() < 0.8 * r {
            continue;
        }
        let band = usize::from(p[1] < 0.) + 2 * usize::from(r >= 0.95);
        let bin = (200. * p[1].abs() / r) as usize;
        bands[band][bin.min(199) - 160].push(i);
    }
    for (k, bins) in bands.iter_mut().enumerate() {
        let sign = if k % 2 == 0 { 1. } else { -1. };
        println!("{}", ["north", "south", "shell north", "shell south"][k]);
        tracks(&cover, &probes, &mut bins[..20], 160, k >= 2, sign).print("body");
        tracks(&cover, &probes, &mut bins[20..], 180, k >= 2, sign).print("cap");
    }
}

#[test]
#[ignore = "compares sustained exchanges of the widest two sheets across polar bands"]
fn polar_sheet_exchange() {
    normals::deals(report);
    for n in [100_000, 1_048_576] {
        report("7 powers", &deal(Some([-1, -2, 1]), n));
    }
}
