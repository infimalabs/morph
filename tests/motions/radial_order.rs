//! A fixed-direction control for the hollow-volume fill, in unit-sphere radii.
use super::{PI, Point, distance, polar_fill};
use morph::cover;
use morph::experimental::layered::{Round, cover_layered};

fn endpoints(d: f64, u: f64, v: f64) -> f64 {
    let (r, s) = (u.cbrt(), v.cbrt());
    (s - r).powi(2) + r * s * d
}

// x=r/s increases from (u/v)^(1/3) to 1 as the hollow fraction increases.
// In this coordinate the sign of the squared-distance derivative is monotone.
fn least_squared(d: f64, u: f64, v: f64) -> f64 {
    let (u, v) = (u.min(v), u.max(v));
    if u == v {
        return endpoints(d, u, v);
    }
    let c = 1.0 - 0.5 * d;
    let derivative = |x: f64| (1.0 - u) * (x - c) + (1.0 - v) * x * x * (1.0 - c * x);
    let mut lo = (u / v).cbrt();
    if derivative(lo) >= 0.0 {
        return endpoints(d, u, v);
    }
    let mut hi = 1.0;
    for _ in 0..52 {
        let x = (lo + hi) * 0.5;
        if derivative(x) > 0.0 {
            hi = x;
        } else {
            lo = x;
        }
    }
    let x = (lo + hi) * 0.5;
    // Write 1-u-(1-v)x³ as a sum, also near x=1.
    let s = ((v - u) / ((v - u) + (1.0 - v) * (1.0 - x) * (1.0 + x + x * x))).cbrt();
    s * s * ((1.0 - x).powi(2) + x * d)
}

fn slot(i: usize, n: usize) -> f64 {
    (i as f64 + 0.5) / n as f64
}
fn golden(i: usize, n: usize) -> Point {
    let [a, h] = cover::golden(i as u64, n as u64);
    polar_fill([a, h, 0.5], 0.0).1
}
fn gap(n: Point, m: Point) -> f64 {
    distance(n, m).powi(2)
}

// Bounds throughout a hollow-volume interval, independent of the stationary
// equation. As h grows, both radii increase but their difference decreases.
fn above_on_interval(d: f64, u: f64, v: f64, lo: f64, hi: f64, threshold: f64) -> bool {
    let radii = |h: f64| ((u + h * (1.0 - u)).cbrt(), (v + h * (1.0 - v)).cbrt());
    let (r, s) = radii(lo);
    let (a, b) = radii(hi);
    if (a - b).powi(2) + r * s * d > threshold + 1e-12 {
        return true;
    }
    if (r - s).powi(2) + r * s * d <= threshold || hi - lo < 1e-12 {
        return false;
    }
    let mid = 0.5 * (hi + lo);
    above_on_interval(d, u, v, lo, mid, threshold) && above_on_interval(d, u, v, mid, hi, threshold)
}

#[test]
fn eight_ranks_attain_the_solid_endpoint_upper_bound() {
    const N: usize = 8;
    let ranks = [0, 5, 6, 7, 2, 3, 1, 4];
    let mut sorted = ranks;
    sorted.sort_unstable();
    assert_eq!(sorted, core::array::from_fn(|i| i));
    let rays: [_; N] = core::array::from_fn(|i| golden(i, N));
    let lower = 0.8214679_f64.powi(2);
    let upper = 0.8214681_f64.powi(2);
    // If two particular ranks already violate the target at the endpoint,
    // no assignment containing them can meet that target for the whole fill.
    let mut forbidden = [[[0u8; N]; N]; N];
    for i in 0..N {
        for j in 0..i {
            let d = gap(rays[i], rays[j]);
            let (u, v) = (slot(ranks[i], N), slot(ranks[j], N));
            assert!(above_on_interval(d, u, v, 0.0, 1.0, lower));
            assert!(least_squared(d, u, v) > lower);
            for (a, mask) in forbidden[i][j].iter_mut().enumerate() {
                for b in 0..N {
                    if endpoints(d, slot(a, N), slot(b, N)) < upper - 1e-12 {
                        *mask |= 1 << b;
                    }
                }
            }
        }
    }
    fn feasible(i: usize, used: u8, ranks: &mut [usize; N], forbidden: &[[[u8; N]; N]; N]) -> bool {
        if i == N {
            return true;
        }
        for a in 0..N {
            if used & (1 << a) != 0 || (0..i).any(|j| forbidden[i][j][a] & (1 << ranks[j]) != 0) {
                continue;
            }
            ranks[i] = a;
            if feasible(i + 1, used | (1 << a), ranks, forbidden) {
                return true;
            }
        }
        false
    }
    assert!(!feasible(0, 0, &mut [0; N], &forbidden));
}

fn score(dots: &[(Point, f64)]) -> [f64; 3] {
    let mut least = [f64::INFINITY; 3];
    for (i, &(n, u)) in dots.iter().enumerate() {
        for &(m, v) in &dots[..i] {
            let d = gap(n, m);
            for (min, q) in least
                .iter_mut()
                .zip([d, least_squared(d, u, v), endpoints(d, u, v)])
            {
                *min = min.min(q);
            }
        }
    }
    let n = dots.len() as f64;
    let [surface, whole, solid] = least.map(f64::sqrt);
    [
        surface / (4.0 * PI / n).sqrt(),
        whole,
        solid / (4.0 * PI / (3.0 * n)).cbrt(),
    ]
}

#[test]
fn reversing_radius_rank_retains_the_surface_but_not_the_best_solid() {
    for n in [64, 256, 257] {
        // At non-powers of two sort just the present indices, so ranks are
        // still a permutation. No count-specific search or fitted phase.
        let mut reversed: Vec<_> = (0..n).collect();
        reversed.sort_unstable_by_key(|i: &usize| i.reverse_bits());
        let mut rank = vec![0; n];
        for (r, i) in reversed.into_iter().enumerate() {
            rank[i] = r;
        }
        let scores: [_; 4] = core::array::from_fn(|rule| {
            let dots: Vec<_> = (0..n)
                .map(|i| {
                    if rule < 2 {
                        return (golden(i, n), slot(if rule == 0 { i } else { rank[i] }, n));
                    }
                    let shares = if rule == 2 {
                        cover::plastic(i as u64, n as u64)
                    } else {
                        let [a, b, r] =
                            cover_layered(i as u64, n as u64, &[&Round::Ball(3)]).unwrap();
                        [a, b, r.powi(3)]
                    };
                    (polar_fill(shares, 0.0).1, shares[2])
                })
                .collect();
            score(&dots)
        });
        println!(
            "{n} [surface / area spacing, whole-fill chord, solid / volume spacing]: {scores:.6?}"
        );
        let [plain, reversed, three, layered] = scores;
        assert_eq!(plain[0], reversed[0]);
        assert!(plain[0] > 0.87 && reversed[1] > plain[1].max(three[1]).max(layered[1]));
        assert!(reversed[2] > plain[2] && reversed[2] < three[2].min(layered[2]));
    }
}
