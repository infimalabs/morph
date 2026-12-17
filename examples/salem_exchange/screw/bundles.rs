//! Forward observations in the pole chart of the shared quartic.
use super::{Cx, cdiv, cmul, csub};
use crate::{TAU, shared_quartic};

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9, "{actual} vs {expected}");
}

fn same(actual: Cx, expected: Cx) {
    let (x, y) = csub(actual, expected);
    close(x.hypot(y), 0.0);
}

fn unit(angle: f64) -> Cx {
    (angle.cos(), angle.sin())
}

fn add(sum: &mut Cx, (x, y): Cx) {
    sum.0 += x;
    sum.1 += y;
}

#[derive(Default)]
struct Reading {
    time: f64,
    axial: f64,
    transverse: Cx,
    chart_sum: Cx,
    scalar: f64,
    contrast: Cx,
    alternating: Cx,
}

// Every ray starts on the equator at unit energy. A set bit reverses
// just its turn. In the unequal-rate control ray zero gets twice the boost.
fn read(m: usize, reversed: usize, fast: bool, h: f64, angle: f64) -> Reading {
    let mut out = Reading::default();
    for j in 0..m {
        let phase = TAU * j as f64 / m as f64;
        let turn = if reversed & (1 << j) == 0 {
            angle
        } else {
            -angle
        };
        let boost = if fast && j == 0 { 2.0 * h } else { h };
        let (t, z) = (boost.cosh(), boost.sinh());
        let p = unit(phase + turn);
        // 1/(t-z) = t+z here; avoid cancellation near the pole.
        let chart = ((t + z) * p.0, (t + z) * p.1);
        out.time += t;
        out.axial += z;
        add(&mut out.transverse, p);
        add(&mut out.chart_sum, chart);
        if j == 0 {
            out.scalar = chart.0;
        }
        let aligned = cmul(unit(-phase), chart);
        add(&mut out.contrast, aligned);
        let sign = if j % 2 == 0 { 1.0 } else { -1.0 };
        add(&mut out.alternating, (sign * aligned.0, sign * aligned.1));
    }
    out
}

// The selected phases sum to zero iff their indicator polynomial
// vanishes at a primitive m-th root. Divide by Φ_m, highest term first.
fn remainder(bits: usize, m: usize, factor: &[i32]) -> [i32; 12] {
    let mut a: [i32; 12] = std::array::from_fn(|j| ((bits >> j) & 1) as i32);
    for end in (factor.len()..=m).rev() {
        let lead = a[end - 1];
        for (v, c) in a[end - factor.len()..end].iter_mut().zip(factor) {
            *v -= lead * c;
        }
    }
    a
}

#[test]
fn which_reverse_groups_keep_the_centre_on_axis() {
    let (scale, theta) = shared_quartic();
    for (m, factor, expected, distinct) in [
        (3, &[1, 1, 1][..], 2, 7),
        (6, &[1, -1, 1], 10, 19),
        (7, &[1; 7], 2, 127),
        (8, &[1, 0, 0, 0, 1], 16, 81),
        (12, &[1, 0, -1, 0, 1], 100, 361),
    ] {
        let mut count = 0;
        let mut sums = std::collections::BTreeMap::new();
        for bits in 0..1 << m {
            let key = remainder(bits, m, factor);
            let cancels = key == [0; 12];
            count += usize::from(cancels);
            let r = read(m, bits, false, scale.ln(), theta);
            same(*sums.entry(key).or_insert(r.transverse), r.transverse);
            let (x, y) = r.transverse;
            assert_eq!(x.hypot(y) < 1e-9, cancels);
            let norm = (r.time.powi(2) - r.axial.powi(2) - x * x - y * y).sqrt();
            assert!(norm > 0.0);
            if cancels {
                close(r.axial / norm, scale.ln().sinh());
                same(r.chart_sum, (0.0, 0.0));
            }
        }
        assert_eq!(count, expected);
        assert_eq!(sums.len(), distinct);
        // Precision cost of distinguishing the exact classes by the mean.
        let mut gap = f64::INFINITY;
        for (i, &a) in sums.values().enumerate() {
            for &b in sums.values().take(i) {
                let (x, y) = csub(a, b);
                gap = gap.min(x.hypot(y) / m as f64);
            }
        }
        assert!(gap > 1e-9);
        println!("{m} rays: {count} balanced, {distinct} distinct, least gap {gap:.8}");
    }
}

#[test]
fn the_labelled_contrast_recovers_what_the_sum_loses() {
    let (scale, theta) = shared_quartic();
    let k = cmul((scale, 0.0), unit(theta));
    let chart = (2.0, -3.0);
    for m in [3, 6, 7, 8, 12] {
        let all = (1 << m) - 1;
        let mut previous = (m as f64, 0.0);
        for n in 1..=6 {
            let h = f64::from(n) * scale.ln();
            let angle = f64::from(n) * theta;
            let observe = |mask| read(m, mask, false, h, angle);
            let (left, right) = (observe(0), observe(all));
            close(left.scalar, right.scalar);
            same(left.transverse, right.transverse);
            close(left.axial, right.axial);
            close((left.axial / left.time).atanh(), h);
            let current = left.contrast;
            same(cdiv(cmul(chart, current), cmul(chart, previous)), k);
            same(right.contrast, (current.0, -current.1));
            assert!(current.1.abs() > 1e-6);
            previous = current;

            // The same initial polygon, only one faster axial motion.
            let fast = read(m, 0, true, h, angle);
            same(fast.transverse, (0.0, 0.0));
            let extra = (2.0 * h).exp() - h.exp();
            same(fast.chart_sum, cmul((extra, 0.0), unit(angle)));
            if m % 2 == 0 {
                let a = observe(0xaaa & all);
                let b = observe(0x555 & all);
                same(a.transverse, (0.0, 0.0));
                same(a.contrast, b.contrast);
                same(a.alternating, (0.0, current.1));
                same(b.alternating, (0.0, -current.1));
            }
        }
        // A half-turn sampled once per step hides the sign even with labels.
        let half = |mask| read(m, mask, false, scale.ln(), TAU / 2.0);
        same(half(0).contrast, half(all).contrast);
    }
}

#[test]
fn the_pole_angle_does_not_fix_a_length_unit() {
    let (scale, theta) = shared_quartic();
    let r = read(3, 0, false, scale.ln(), theta);
    let pole_angle = (r.axial / r.time).acos();
    for radius in [1.0, 2.0 * std::f64::consts::SQRT_2] {
        let distance = radius * (r.time / 3.0).acosh();
        close(
            radius * pole_angle.tan(),
            radius / (distance / radius).sinh(),
        );
    }
}
