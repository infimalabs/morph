//! Last-hole cost on a fixed golden disk. No sampling of pixels or polar cells.
#[path = "fill/inputs.rs"]
mod inputs;
#[path = "phase/words.rs"]
mod words;

use inputs::{beat_weights, centers, shuffle};
use morph::turn::golden;
use std::collections::BTreeSet;
use std::f64::consts::{PI, TAU};
use words::word;

type Point = [f64; 2];
type Arc = [f64; 2];

fn interval(arcs: &mut Vec<Arc>, mid: f64, half: f64) {
    if half >= PI {
        arcs.push([0., TAU]);
    } else {
        let start = (mid - half).rem_euclid(TAU);
        let end = start + 2. * half;
        arcs.push([start, end.min(TAU)]);
        if end > TAU {
            arcs.push([0., end - TAU]);
        }
    }
}

// Angles on a circle (origin, radius) inside a dot; outside=true takes the
// complement. Isolated tangent points do not close a positive-length gap.
fn add_arc(arcs: &mut Vec<Arc>, origin: Point, radius: f64, dot: Point, r: f64, outside: bool) {
    let dx = dot[0] - origin[0];
    let dy = dot[1] - origin[1];
    let ds = dx * dx + dy * dy;
    if ds > (radius + r).powi(2) || ds <= (radius - r).powi(2) {
        let inside = r >= radius && ds <= (r - radius).powi(2);
        if inside != outside {
            arcs.push([0., TAU]);
        }
    } else {
        let cos = ((ds + radius * radius - r * r) / (2. * radius * ds.sqrt())).clamp(-1., 1.);
        let mid = dy.atan2(dx);
        if outside {
            interval(arcs, mid + PI, (-cos).acos());
        } else {
            interval(arcs, mid, cos.acos());
        }
    }
}

fn gap(arcs: &mut [Arc], [mut lo, hi]: Arc) -> Option<f64> {
    arcs.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    for &[a, b] in arcs.iter() {
        if a > lo {
            return Some((lo + a.min(hi)) / 2.);
        }
        lo = lo.max(b);
        if lo >= hi {
            return None;
        }
    }
    Some((lo + hi) / 2.)
}

struct Cover<'a> {
    points: &'a [Point],
    weights: &'a [f64],
    // Sum of squared weights, unchanged by splits. Distances in unit disk.
    ink: f64,
}

impl Cover<'_> {
    fn radius(&self, budget: f64) -> f64 {
        (budget / self.ink).sqrt()
    }

    fn circle_gap(&self, budget: f64, radius: f64, sector: Arc) -> Option<f64> {
        let scale = self.radius(budget);
        let mut arcs = Vec::new();
        for (&p, w) in self.points.iter().zip(self.weights) {
            add_arc(&mut arcs, [0.; 2], radius, p, scale * w, false);
        }
        gap(&mut arcs, sector)
    }

    fn covers(&self, budget: f64, disk: bool) -> bool {
        if self.circle_gap(budget, 1., [0., TAU]).is_some() {
            return false;
        }
        if !disk {
            return true;
        }
        // With the rim covered, an open hole must expose a positive-length
        // arc of a dot boundary inside the disk. Only intersecting dots can
        // hide such an arc. Bin centers by their maximum interaction range.
        let scale = self.radius(budget);
        let size = 2. * scale * self.weights.iter().copied().fold(0., f64::max);
        let side = (2. / size).floor() as usize + 1;
        let bin = |x: f64| (((x + 1.) / size) as usize).min(side - 1);
        let mut bins = vec![Vec::new(); side * side];
        for (i, &[x, y]) in self.points.iter().enumerate() {
            bins[bin(y) * side + bin(x)].push(i);
        }
        let mut arcs = Vec::new();
        for (i, &p) in self.points.iter().enumerate() {
            let r = scale * self.weights[i];
            arcs.clear();
            add_arc(&mut arcs, p, r, [0.; 2], 1., true);
            let [x, y] = p.map(bin);
            for j in y.saturating_sub(1)..=(y + 1).min(side - 1) {
                for k in x.saturating_sub(1)..=(x + 1).min(side - 1) {
                    for &h in &bins[j * side + k] {
                        if h != i {
                            add_arc(
                                &mut arcs,
                                p,
                                r,
                                self.points[h],
                                scale * self.weights[h],
                                false,
                            );
                        }
                    }
                }
            }
            if gap(&mut arcs, [0., TAU]).is_some() {
                return false;
            }
        }
        true
    }

    fn check(&self, disk: bool, [lo, hi]: [f64; 2]) {
        assert!(
            !self.covers(lo, disk),
            "already covered at {lo}, disk={disk}"
        );
        assert!(self.covers(hi, disk), "still open at {hi}, disk={disk}");
    }

    fn costs(&self) -> [f64; 2] {
        [false, true].map(|disk| {
            let (mut lo, mut hi) = (0., 10.);
            assert!(self.covers(hi, disk));
            for _ in 0..48 {
                let mid = (lo + hi) * 0.5;
                if self.covers(mid, disk) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            (lo + hi) * 0.5
        })
    }
}

fn width(i: usize, rate: u64) -> f64 {
    let phase = (i as u64).wrapping_mul(rate);
    0.5 + 1.25 * phase.min(phase.wrapping_neg()) as f64 / (1u64 << 63) as f64
}

fn weights(n: usize, rate: u64) -> Vec<f64> {
    let mut ws: Vec<_> = (0..n).map(|i| width(i, rate)).collect();
    let rms = (ws.iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt();
    ws.iter_mut().for_each(|w| *w /= rms);
    ws
}

fn key(rate: u64) -> u64 {
    rate.min(rate.wrapping_neg())
}

#[test]
fn disk_and_rim_budgets() {
    for (n, table) in [
        (256, [[3.526, 3.534], [5.258, 5.269], [6.450, 6.461]]),
        (1024, [[3.119, 3.127], [4.672, 4.682], [7.224, 7.236]]),
        (20_000, [[3.162, 3.170], [5.797, 5.807], [7.193, 7.204]]),
    ] {
        let points = centers(n);
        let beat = beat_weights(n);
        let mut shuffled = beat.clone();
        shuffle(&mut shuffled);
        for ((weights, bounds), angle) in [vec![1.; n], beat, shuffled]
            .iter()
            .zip(table)
            .zip([0.680, 0.771, 0.298])
        {
            let c = Cover {
                points: &points,
                weights,
                ink: n as f64,
            };
            for disk in [false, true] {
                c.check(disk, bounds);
            }
            if n == 20_000 {
                let sector = [(angle - 0.0005) * TAU, (angle + 0.0005) * TAU];
                assert!(c.circle_gap(bounds[0], 1., sector).is_some());
            }
        }
    }
}

#[test]
fn cubic_station_winners() {
    let a = golden(1);
    let mut rates = BTreeSet::new();
    for q in -2..=2 {
        for inv in [false, true] {
            let t = word(q, inv);
            for s in [t, t.wrapping_neg()] {
                rates.insert(key(a.wrapping_sub(s)));
            }
        }
    }
    assert_eq!(word(2, false), word(2, true));
    assert_eq!(word(2, true), a);
    assert_eq!(word(0, false), 0);
    assert!(rates.remove(&0));
    assert_eq!(rates.len(), 14);
    for (n, rim, disk) in [
        (256, [3.474, 3.482], [3.474, 3.482]),
        (1024, [4.046, 4.055], [4.077, 4.086]),
        (20_000, [4.365, 4.374], [4.392, 4.401]),
    ] {
        let points = centers(n);
        for &rate in &rates {
            let ws = weights(n, rate);
            let c = Cover {
                points: &points,
                weights: &ws,
                ink: n as f64,
            };
            for (whole, bounds) in [(false, rim), (true, disk)] {
                let winner = if n == 256 {
                    a.wrapping_add(word(-2, false))
                } else if whole {
                    a.wrapping_add(word(-1, true))
                } else {
                    a.wrapping_sub(word(-1, true))
                };
                if rate == key(winner) {
                    c.check(whole, bounds);
                } else {
                    assert!(
                        !c.covers(bounds[1], whole),
                        "unseparated winner: {n} {rate}"
                    );
                }
            }
            if n == 20_000 && rate == key(a.wrapping_sub(word(-1, true))) {
                // Keep the dyadic probe, not its radius rounded to 0.057.
                let r = 1855. / 32768.;
                let (s, c) = (TAU * (126357. / 262144.)).sin_cos();
                assert!(points.iter().zip(&ws).all(|(&[x, y], w)| {
                    (x - r * c).powi(2) + (y - r * s).powi(2) > 4.414 / n as f64 * w * w
                }));
            }
        }
    }
}

#[test]
fn splitting_and_merging_finite_ink() {
    // PCG64(0).choice(32, 4, replace=False), once in each address band.
    let picks = [
        [8, 15, 24, 19],
        [0, 25, 5, 20],
        [21, 28, 17, 19],
        [0, 23, 20, 12],
        [21, 5, 26, 22],
        [9, 15, 31, 2],
        [21, 0, 3, 30],
        [17, 22, 11, 14],
    ];
    let points = centers(256);
    let t = word(1, true);
    for (step, changes) in [
        (
            t,
            [
                [[0.555, 0.575]; 2],
                [[-0.010, 0.010]; 2],
                [[-0.010, 0.010]; 2],
            ],
        ),
        (
            t.wrapping_neg(),
            [
                [[0.500, 0.520]; 2],
                [[-0.010, 0.010], [0.105, 0.125]],
                [[0.080, 0.100]; 2],
            ],
        ),
    ] {
        let rate = golden(1).wrapping_sub(step);
        let ws = weights(256, rate);
        let baseline = Cover {
            points: &points,
            weights: &ws,
            ink: 256.,
        }
        .costs();
        for (method, bounds) in changes.iter().enumerate() {
            let mut chosen = [false; 256];
            for (band, picks) in picks.iter().enumerate() {
                let start = 32 * band;
                let mut order: Vec<_> = (start..start + 32).collect();
                if method < 2 {
                    let score = |i| {
                        if method == 0 {
                            width(i, rate)
                        } else {
                            width(i + 1, rate) - width(i, rate)
                        }
                    };
                    order.sort_by(|&i, &j| score(j).total_cmp(&score(i)));
                }
                for k in 0..4 {
                    chosen[if method == 2 {
                        start + picks[k]
                    } else {
                        order[k]
                    }] = true;
                }
            }
            let (mut split, mut widths) = (Vec::new(), Vec::new());
            let (mut merged, mut restored) = (Vec::new(), Vec::new());
            for (i, &[x, y]) in points.iter().enumerate() {
                if !chosen[i] {
                    split.push([x, y]);
                    widths.push(ws[i]);
                    merged.push([x, y]);
                    restored.push(ws[i]);
                    continue;
                }
                let r = x.hypot(y);
                let (s, c) = (0.5 / (16. * r)).sin_cos();
                let left = [x * c + y * s, y * c - x * s];
                let right = [x * c - y * s, y * c + x * s];
                let daughter = ws[i] / 2f64.sqrt();
                split.extend([left, right]);
                widths.extend([daughter; 2]);
                let [u, v] = [left[0] + right[0], left[1] + right[1]];
                let length = left[0].hypot(left[1]) / u.hypot(v);
                merged.push([u * length, v * length]);
                restored.push(daughter.hypot(daughter));
            }
            assert!((widths.iter().map(|x| x * x).sum::<f64>() - 256.).abs() < 1e-11);
            let divided = Cover {
                points: &split,
                weights: &widths,
                ink: 256.,
            };
            let recovered = Cover {
                points: &merged,
                weights: &restored,
                ink: 256.,
            }
            .costs();
            for k in 0..2 {
                divided.check(k == 1, bounds[k].map(|delta| baseline[k] + delta));
                assert!((baseline[k] - recovered[k]).abs() < 1e-12);
            }
        }
    }
}
