//! Increase only the hidden reading; no earlier dot is moved.

use super::{Cover, Directions, Point, deal, dot, least, spacing, unit};
use crate::experimental::{fill::BallRadii, quasicrystal::Solid};
use std::{println, vec::Vec};

const START: usize = 1000;
const COUNTS: [usize; 3] = [4096, 16_384, 100_000];

fn measure(label: &str, cover: Cover<'_>) -> f64 {
    let n = cover.points.len();
    let mut pair = f64::INFINITY;
    let mut crowded = 0;
    let mut spans = Vec::with_capacity(n);
    let mut steps = Vec::new();
    for at in 0..n {
        steps.clear();
        steps.extend(cover.steps(at).map(|v| (dot(v, v), v)));
        let sixth = steps
            .select_nth_unstable_by(5, |a, b| a.0.total_cmp(&b.0))
            .1;
        let limit = sixth.0 * (1. + 1e-8);
        assert!(limit < 9.);
        let mut d = Directions::default();
        let mut near = f64::INFINITY;
        for &(square, step) in &steps {
            if square <= limit {
                near = near.min(square);
                d.add(unit(step));
            }
        }
        pair = pair.min(near);
        crowded += usize::from(near < 0.75 * 0.75);
        spans.push(least(d));
    }
    let pair = pair.sqrt();
    let hole = BallRadii::new(&cover.points)
        .unwrap()
        .largest(|| false)
        .unwrap()
        / cover.spacing;
    let tail = *spans.select_nth_unstable_by(n / 10, f64::total_cmp).1;
    println!("{n} {label}: pair {pair:.6} crowded {crowded} hole {hole:.6} span {tail:.6}");
    pair
}

// The gap across a count cut belongs to neither child.
fn child_widths(dots: &[[f64; 4]]) -> [f64; 2] {
    let m = dots.len() / 2;
    [
        dots[m - 1][0] - dots[0][0],
        dots[dots.len() - 1][0] - dots[m][0],
    ]
}

#[test]
fn halving_the_window_by_count_can_hide_a_crowded_pair() {
    let dots = Solid::Quartic.fixed_ball(6);
    let [left, right] = child_widths(&dots);
    let r = 0.85_f64;
    let limit = 1.5 * 3_f64.sqrt() / r.powi(3);
    assert!(dots[5][0] / 2. < limit);
    assert!(left > limit && right < limit);

    // Only the right child can skip its internal comparisons.
    let mut close = None;
    for start in [0, 3] {
        for i in start..start + 3 {
            for j in start..i {
                let [_, x, y, z] = std::array::from_fn(|k| dots[i][k] - dots[j][k]);
                if x * x + y * y + z * z < r * r {
                    assert!(close.replace((j, i)).is_none());
                }
            }
        }
    }
    assert_eq!(close, Some((0, 2)));
}

// Orient any pair by hidden reading. Its difference is itself in the prefix
// whenever its length is at most one. Thus every record is visible from zero.
fn sweep(law: Solid) -> Vec<f64> {
    let dots = law.fixed_ball(COUNTS[2]);
    assert_eq!(dots[0], [0.; 4]);
    for (a, b) in law.fixed_ball(START).iter().zip(&dots) {
        assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
    }
    let floor = 1.5 * 3_f64.sqrt();
    let mut radius = f64::INFINITY;
    let mut lo = (f64::INFINITY, 0);
    let mut hi = (0., 0);
    let mut ratio = f64::INFINITY;
    let mut widest = 0_f64;
    let mut pairs = Vec::with_capacity(dots.len() - START + 1);
    for (i, &[w, x, y, z]) in dots.iter().enumerate().skip(1) {
        let n = i + 1;
        assert!(w - dots[i - 1][0] >= floor / 8. - 1e-8);
        radius = radius.min((x * x + y * y + z * z).sqrt());
        let relative = radius.powi(3) * w / floor;
        assert!(relative >= 1. - 1e-7);
        if n < START {
            continue;
        }
        let s = spacing(n);
        let pair = radius / s;
        // A cut by count need not halve the window. Use each child's
        // actual span to certify the parent crowding threshold.
        let [left, right] = child_widths(&dots[..n]);
        let width = left.max(right);
        widest = widest.max(width * (0.75 * s).powi(3) / floor);
        ratio = ratio.min(relative);
        if pair < lo.0 {
            lo = (pair, n);
        }
        if pair > hi.0 {
            hi = (pair, n);
        }
        pairs.push(pair);
        if COUNTS.contains(&n) {
            let points: Vec<Point> = dots[..n].iter().map(|&[_, x, y, z]| [x, y, z]).collect();
            let cover = Cover::unbanded(points, s);
            for at in 0..n {
                for other in cover.round(at).filter(|&j| j < at) {
                    let d2 = super::super::squared(cover.points[at], cover.points[other]);
                    if d2 < (0.75 * s).powi(2) {
                        assert!(other < n / 2 && at >= n / 2);
                    }
                }
            }
            let measured = measure("fixed", cover);
            assert!((measured - pair).abs() < 1e-7);
            let dots = law.cover(n as u32).unwrap();
            let points = dots.into_iter().map(|d| d.place).collect();
            measure("zoom", Cover::unbanded(points, spacing(n)));
        }
    }
    println!("{law:?}: min {lo:?} max {hi:?} least ratio {ratio:.9}");
    println!("largest half-count ratio {widest:.9}");
    assert!(widest < 1.);
    pairs
}

#[test]
#[ignore = "reads every fixed-ball prefix and the six closest directions at three counts"]
fn three_fixed_balls_by_hidden_reading() {
    for n in COUNTS {
        measure("crystal", Cover::new(&deal(None, n as u64)));
    }
    let pairs = [Solid::Quartic, Solid::Salem507, Solid::Salem275].map(sweep);
    let mut wins = [0; 3];
    let mut last = None;
    let mut switches = 0;
    for n in START..=COUNTS[2] {
        let gaps = pairs.each_ref().map(|law| law[n - START]);
        let winner = (0..3).max_by(|&a, &b| gaps[a].total_cmp(&gaps[b])).unwrap();
        wins[winner] += 1;
        switches += usize::from(last.is_some_and(|j| j != winner));
        last = Some(winner);
    }
    println!("largest pair: {wins:?}, changes of leader {switches}");
}
