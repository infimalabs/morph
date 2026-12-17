//! Compare native phase steps with the *actual* nearest edges of each ball.
use super::forms;
use crate::{
    cover,
    experimental::bend::{Chart, Form},
    ring::Plastic,
};
use std::vec::Vec;

fn folded(x: f64) -> f64 {
    (x - x.round_ties_even()).abs()
}

#[test]
fn plastic_impulse_and_perrin_steps() {
    let rho = Plastic::RHO;
    let d = 1. / (3. * rho * rho - 1.);
    let (mut g, mut h, mut perrin) = ([0_i64, 0, 1], [-6_i64, 9, -2], [3_i64, 0, 2]);
    let mut min = f64::INFINITY;
    let mut residue = -6_i64;
    let advance = |[a, b, c]: [i64; 3]| [b, c, a + b];
    for n in 0..80 {
        assert_eq!(h[0].rem_euclid(23), residue.rem_euclid(23));
        assert_eq!(perrin[0], 3 * g[2] - g[0]);
        if n == 48 {
            let [a, b, c] = perrin.map(|x| x as f64);
            assert!((c / rho - b).abs() < 4. * 0.87_f64.powi(49));
            assert!((c / rho.powi(2) - a).abs() < 4. * 0.87_f64.powi(48));
            assert!((c * d - g[2] as f64).abs() < 4. * 0.87_f64.powi(50));
        }
        if n < 40 && g[0] > 0 {
            min = min.min(folded(g[0] as f64 * d));
        }
        g = advance(g);
        h = advance(h);
        perrin = advance(perrin);
        residue = residue * 10 % 23;
    }
    assert!((min - 0.036346).abs() < 0.0000005 && 4. * 0.87_f64.powi(40) < 1. / 46.);
}

// A median split by cyclic axis. Only skip a subtree when even its
// splitting plane is farther than the best candidate; break ties by index.
fn edges(points: &[[f64; 3]]) -> Vec<(usize, usize)> {
    fn build(ids: &mut [usize], p: &[[f64; 3]], k: usize) {
        if ids.len() < 2 {
            return;
        }
        let mid = ids.len() / 2;
        let (lo, _, hi) = ids.select_nth_unstable_by(mid, |&a, &b| p[a][k].total_cmp(&p[b][k]));
        build(lo, p, (k + 1) % 3);
        build(hi, p, (k + 1) % 3);
    }
    fn query(ids: &[usize], p: &[[f64; 3]], i: usize, k: usize, best: &mut (f64, usize)) {
        if ids.is_empty() {
            return;
        }
        let (left, right) = ids.split_at(ids.len() / 2);
        let j = right[0];
        let right = &right[1..];
        let diff = p[i][k] - p[j][k];
        if i != j {
            let d = (0..3).map(|a| (p[i][a] - p[j][a]).powi(2)).sum();
            if (d, j) < *best {
                *best = (d, j);
            }
        }
        let (near, far) = if diff <= 0. {
            (left, right)
        } else {
            (right, left)
        };
        query(near, p, i, (k + 1) % 3, best);
        if diff * diff <= best.0 {
            query(far, p, i, (k + 1) % 3, best);
        }
    }
    let mut ids: Vec<_> = (0..points.len()).collect();
    build(&mut ids, points, 0);
    let mut edges: Vec<_> = (0..points.len())
        .map(|i| {
            let mut best = (f64::INFINITY, usize::MAX);
            query(&ids, points, i, 0, &mut best);
            (i.min(best.1), i.max(best.1))
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
    edges
}

#[test]
fn nearest_ball_edges_keep_native_addresses() {
    let ball = Form::of(Chart::Ball).prepare().unwrap();
    let [t, t2] = forms()[0];
    let rho = Plastic::RHO;
    let rate = 1. / (3. * rho * rho - 1.);
    for (n, plastic_count, heptagon_count, zero, want) in [
        (8192, 7131, 6379, 1, 0.04449091),
        (32768, 29361, 28174, 0, 0.10757434),
        (65536, 61185, 57603, 0, 0.10757434),
    ] {
        let points: Vec<_> = (0..n)
            .map(|i| ball.lay(&cover::plastic(i, n)).unwrap().0)
            .collect();
        let pairs = edges(&points);
        assert_eq!(pairs.len(), plastic_count);
        let min = pairs
            .iter()
            .map(|&(i, j)| folded((j - i) as f64 * rate))
            .fold(f64::INFINITY, f64::min);
        assert!((min - 0.02686889).abs() < 5e-9);
        let mut clocks = cover::crystal(n);
        let (addr, points): (Vec<_>, Vec<_>) = (0..n)
            .map(|_| {
                let addr = clocks.pair;
                (addr, ball.lay(&clocks.next().unwrap()).unwrap().0)
            })
            .unzip();
        let pairs = edges(&points);
        assert_eq!(pairs.len(), heptagon_count);
        let mut zero_count = 0;
        let mut least = [f64::INFINITY; 2];
        for (a, b) in pairs {
            let [i, j] = [0, 1].map(|k| addr[b][k] - addr[a][k]);
            let real = i as f64 * t + j as f64 * t2;
            let k = -real.round_ties_even() as i64;
            let nonzero = (k + 2 * i + 4 * j) % 7 != 0;
            let step = folded((i as f64 * (t - 2.) + j as f64 * (t2 - 4.)) / 7.);
            if nonzero {
                assert!(step + 1e-12 >= 1. / 14.);
            } else {
                zero_count += 1;
                assert!((step - (real + k as f64).abs() / 7.).abs() < 1e-12);
            }
            let v = &mut least[usize::from(nonzero)];
            *v = v.min(step);
        }
        assert_eq!(zero_count, zero);
        assert!(
            (least[0].min(least[1]) - want).abs() < 5e-9 && (least[1] - 0.10757434).abs() < 5e-9
        );
    }
}
