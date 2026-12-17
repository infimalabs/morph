//! Covering radius on the boundary within three spacing lengths along either pole.
use super::{Point, ball_cells::unit_ball};
use morph::{cover, turn};
use std::f64::consts::{PI, TAU};

pub(super) const WORD: u128 = 1 << 64;
pub(super) const CAP: f64 = 3.0;
pub(super) const RESOLUTION: f64 = 0.01; // width of the reported interval, in spacings
pub(super) const HALF_EXPONENTS: [u32; 15] =
    [36, 40, 44, 48, 51, 56, 59, 60, 64, 68, 72, 76, 80, 84, 88];

// Least x >= 0 with l <= a*x mod m <= r. On wrap y we seek a multiple
// of a in [l+m*y,r+m*y], i.e. (-m*y mod a) in [l mod a,r mod a]
// if the initial interval contains no multiple. Reflect so the modulus halves.
pub(super) fn first(mut a: u128, m: u128, l: u128, r: u128) -> Option<u128> {
    if l == 0 {
        return Some(0);
    }
    a %= m;
    if a == 0 {
        return None;
    }
    if 2 * a > m {
        return first(m - a, m, m - r, m - l);
    }
    let x = l.div_ceil(a);
    if x * a <= r {
        return Some(x);
    }
    let y = first(a - m % a, a, l % a, r % a)?;
    Some((l + m * y).div_ceil(a))
}

// Increasing indices whose translated height word is in the closed,
// possibly wrapping interval. After shifting to the current phase, a
// wrapping interval already contains zero: the current index is a hit.
fn returns(
    indices: std::ops::Range<u64>,
    step: u128,
    offset: u128,
    low: u128,
    high: u128,
) -> impl Iterator<Item = u64> {
    let (mut i, n) = (indices.start, indices.end);
    std::iter::from_fn(move || {
        if i >= n {
            return None;
        }
        let phase = (u128::from(i) * step + offset) % WORD;
        let l = (WORD + low - phase) % WORD;
        let r = (WORD + high - phase) % WORD;
        let skip = if l > r {
            0
        } else {
            first(step, WORD, l, r).unwrap()
        };
        if skip >= u128::from(n - i) {
            i = n;
            return None;
        }
        let hit = i + skip as u64;
        i = hit + 1;
        Some(hit)
    })
}

// The ideal step lies strictly between `lo/2^128` and `(lo+1)/2^128`.
// Keep the same 53-bit share convention as the stored turn. If the arbitrary
// precision endpoints would not determine that bucket, do not report it.
fn ideal_share(lo: u128, i: u64) -> f64 {
    let i = u128::from(i);
    let phase = lo.wrapping_mul(i);
    let bucket = phase >> 75;
    assert_eq!(bucket, phase.wrapping_add(i) >> 75);
    bucket as f64 / (1_u64 << 53) as f64
}

// Coordinates in spacing units, relative to the pole, reflected for the south.
fn candidates(
    n: u64,
    s: f64,
    reach: f64,
    south: bool,
    golden: bool,
    ideal: Option<[u128; 2]>,
) -> Vec<Point> {
    let depth = reach * s;
    let mut i = (n as f64 * (1.0 - depth).powi(3)).floor() as u64;
    i = i.saturating_sub(1); // include the radial midpoint on a rounded endpoint
    let step = u128::from(if golden {
        turn::golden(1)
    } else {
        turn::plastic(1).1
    });
    // Distance² to the pole = depth² + 4*r*height-from-pole. Include
    // the full discarded 11-bit bucket of turn::share on either boundary.
    let width = (depth * depth / (4.0 * (1.0 - depth)) * WORD as f64).ceil() as u128 + 2048;
    let (low, high) = if south {
        (WORD - width, WORD - 1)
    } else {
        (0, width)
    };
    // Start the skip clock at the ideal height of the shell's first index,
    // not at zero: the accumulated shift before the shell can be much
    // greater than the polar window. Across the remaining indices the word
    // differs from the ideal by at most one word unit per step, plus one
    // unit for truncating the starting phase. Widen both ends modulo WORD.
    let (offset, pad) = ideal.map_or((0, 0), |[_, height]| {
        let phase = height.wrapping_mul(u128::from(i)) >> 64;
        let offset = (phase + WORD - u128::from(i) * step % WORD) % WORD;
        (offset, u128::from(n - i) + 2)
    });
    let low = (low + WORD - pad) % WORD;
    let high = (high + pad) % WORD;
    let mut sites = Vec::new();
    for i in returns(i..n, step, offset, low, high) {
        let mut shares = cover::plastic(i, n);
        if let Some([longitude, height]) = ideal {
            shares[0] = ideal_share(longitude, i);
            shares[1] = ideal_share(height, i);
        } else if golden {
            shares[1] = cover::golden(i, n)[0];
        }
        let [x, y, z] = unit_ball(shares);
        sites.push([x / s, y / s, ((if south { -z } else { z }) - 1.0) / s]);
    }
    sites
}

// A nearest-site distance is 1-Lipschitz. From the middle of this
// spherical sector travel first along its meridian, then a parallel:
// in spacing units the arc length is at most radial + angular below.
pub(super) fn sector(sites: &[Point], s: f64, r: [f64; 2], a: [f64; 2], best: &mut f64) {
    let mid = (r[0] + r[1]) * 0.5;
    let angle = (a[0] + a[1]) * 0.5;
    let (sin, cos) = angle.sin_cos();
    let ring = (s * mid).sin() / s;
    let x = ring * cos;
    let y = ring * sin;
    let z = -2.0 * (0.5 * s * mid).sin().powi(2) / s;
    let nearest = sites
        .iter()
        .map(|p| (p[0] - x).powi(2) + (p[1] - y).powi(2) + (p[2] - z).powi(2))
        .fold(f64::INFINITY, f64::min)
        .sqrt();
    *best = best.max(nearest);
    let radial = 0.5 * (r[1] - r[0]);
    let angular = 0.5 * r[1] * (a[1] - a[0]);
    if nearest + radial + angular <= *best + RESOLUTION {
        return;
    }
    if radial > angular {
        for half in [[r[0], mid], [mid, r[1]]] {
            sector(sites, s, half, a, best);
        }
    } else {
        for half in [[a[0], angle], [angle, a[1]]] {
            sector(sites, s, r, half, best);
        }
    }
}

pub(super) fn cap(n: u64, south: bool, golden: bool, ideal: Option<[u128; 2]>) -> f64 {
    let s = (4.0 * PI / (3.0 * n as f64)).cbrt();
    let reach = 2.0 * CAP + 1.0;
    let sites = candidates(n, s, reach, south, golden, ideal);
    let mut best = 0.0;
    assert!(!sites.is_empty());
    sector(&sites, s, [0., CAP], [0., TAU], &mut best);
    // Every omitted site lies farther than reach from the pole. It
    // cannot improve even the upper end of this cap's distance interval.
    assert!(CAP + best + RESOLUTION < reach);
    best
}

#[test]
fn modular_first_hit_agrees_with_one_period() {
    for m in 2..18 {
        for a in 0..m {
            for l in 0..m {
                for r in l..m {
                    assert_eq!(
                        first(a, m, l, r),
                        (0..m).find(|x| (l..=r).contains(&(a * x % m)))
                    );
                }
            }
        }
    }
}

/// The two returns the notes name, on the shipped word itself: each denominator
/// of the word over 2^64 with the quotient that follows it, by Euclid.
#[test]
fn the_named_returns_are_consecutive_convergents_of_the_height_word() {
    let word = u128::from(turn::plastic(1).1);
    let (mut high, mut low) = (WORD, word);
    let (mut earlier, mut q) = (0, 1);
    let mut steps = Vec::new();
    while low != 0 && q <= 15_826_910 {
        let quotient = high / low;
        steps.push((q, quotient));
        (earlier, q) = (q, quotient * q + earlier);
        (high, low) = (low, high % low);
    }
    assert_eq!(steps[steps.len() - 2..], [(111_891, 141), (15_826_910, 80)]);
    let miss = |q: u128| {
        let rest = q * word % WORD;
        rest.min(WORD - rest) as f64 / WORD as f64
    };
    assert_eq!(format!("{:.3e}", miss(111_891)), "6.318e-8");
    assert_eq!(format!("{:.3e}", miss(15_826_910)), "7.851e-10");
}

// Gaps between the raw word heights of `len` consecutive indices, before
// truncating to the chart's 53-bit share. len does not exceed the period.
fn shell_gaps(step: u128, modulus: u128, len: u128) -> [(u128, u128); 3] {
    if len == 1 {
        return [(modulus, 1), (0, 0), (0, 0)];
    }
    let (mut u, mut v) = (1, 1);
    let (mut p, mut d) = (step, modulus - step);
    while u + v < len {
        if p > d {
            let k = ((p - 1) / d).min((len - 1 - u) / v);
            (u, p) = (u + k * v, p - k * d);
        } else {
            let k = ((d - 1) / p).min((len - 1 - v) / u);
            (v, d) = (v + k * u, d - k * p);
        }
    }
    [(p, len - u), (d, len - v), (p + d, u + v - len)]
}

#[test]
fn shell_gaps_match_sorted_translated_runs() {
    for step in (1..32).step_by(2) {
        for len in 1..=32 {
            let mut phases: Vec<_> = (7..7 + len).map(|i| i * step % 32).collect();
            phases.sort_unstable();
            phases.push(phases[0] + 32);
            let mut expected: Vec<_> = phases.windows(2).map(|p| p[1] - p[0]).collect();
            expected.sort_unstable();
            let mut got: Vec<_> = shell_gaps(step, 32, len)
                .into_iter()
                .flat_map(|(gap, count)| std::iter::repeat_n(gap, count as usize))
                .collect();
            got.sort_unstable();
            assert_eq!(got, expected, "step {step}, length {len}");
        }
    }
}

#[test]
#[ignore = "measured: compare the one-spacing return windows with both polar caps"]
fn polar_return_windows() {
    let volume = 4. * PI / 3.;
    let word = u128::from(turn::plastic(1).1);
    let mut windows = Vec::new();
    let (mut a, mut b, mut prev, mut q) = (WORD, word, 0, 1);
    while q <= 15_826_910 {
        let next = (a / b) * q + prev;
        if q == 111_891 || q == 15_826_910 {
            let start = volume * (q as f64 / 4.).powf(1.5);
            let end = (next as f64 / (3. * volume.cbrt())).powf(1.5);
            println!(
                "q={q} next={next}: log2 N {:.5}..{:.5}",
                start.log2(),
                end.log2()
            );
            windows.push((start, end));
        }
        (a, b, prev, q) = (b, a % b, q, next);
    }
    for half in HALF_EXPONENTS {
        let exponent = f64::from(half) / 2.;
        let n = 2.0_f64.powf(exponent).round() as u64;
        let s = (volume / n as f64).cbrt();
        let first_in_shell = (n as f64 * (1. - s).powi(3) - 0.5).ceil() as u64;
        let gap = shell_gaps(word, WORD, u128::from(n - first_in_shell))
            .into_iter()
            .filter(|&(_, count)| count > 0)
            .map(|(width, _)| width)
            .max()
            .unwrap();
        let proxy = windows
            .iter()
            .any(|&(lo, hi)| lo < n as f64 && (n as f64) < hi);
        for south in [true, false] {
            let axis_empty = candidates(n, s, 1., south, false, None)
                .iter()
                .all(|p| p.iter().map(|v| v * v).sum::<f64>() > 1.);
            let plastic = cap(n, south, false, None);
            let control = cap(n, south, true, None);
            let comparison = if plastic > control + RESOLUTION {
                "larger"
            } else if control > plastic + RESOLUTION {
                "smaller"
            } else {
                "overlap"
            };
            println!(
                "2^{exponent} {} window={proxy} gap/window={:.3} axis_empty={axis_empty} cap={plastic:.4} control={control:.4} {comparison}",
                if south { "S" } else { "N" },
                gap as f64 / WORD as f64 / (s * s / 4.)
            );
        }
    }
}

#[test]
#[ignore = "measured: polar cap covering radii, not a whole-ball scan"]
fn plastic_polar_caps() {
    for half in HALF_EXPONENTS {
        let exponent = f64::from(half) / 2.;
        let n = 2.0_f64.powf(exponent).round() as u64;
        let [ps, pn, gs, gn] = [(true, false), (false, false), (true, true), (false, true)]
            .map(|(south, golden)| cap(n, south, golden, None));
        println!(
            "2^{exponent} ({n}): plastic S/N {ps:.4}/{pn:.4}, golden-height {gs:.4}/{gn:.4}; add at most {RESOLUTION} spacing before print rounding"
        );
    }
}

#[path = "polar_bounds.rs"]
mod polar_bounds;

#[test]
#[ignore = "exact count ranges on the two axes; redirect the listing to a file"]
fn polar_axis_ranges() {
    let spacing = polar_bounds::spacing();
    let (start, end) = (1_u64 << 18, 1_u64 << 44);
    let step = u128::from(turn::plastic(1).1);
    for south in [false, true] {
        let pole = if south { "S" } else { "N" };
        let mut ranges = Vec::new();
        let mut next = start;
        // Earlier sites have A < 32, while T >= 64. In this block
        // A >= 2^floor(k/3), and 4 A² g <= B² < 4 is necessary.
        for k in 15..44 {
            let width = (WORD >> (2 * (k / 3))) + 2048;
            let (low, high) = if south {
                (WORD - width, WORD - 1)
            } else {
                (0, width)
            };
            for i in returns((1 << k)..(2 << k), step, 0, low, high) {
                let h = (u128::from(i) * step % WORD) >> 11;
                let g = if south { (1 << 53) - h } else { h };
                let last = polar_bounds::last_count(i, g, spacing).min(end);
                let first = start.max(i + 1);
                if first <= last {
                    if next < first {
                        ranges.push((next, first - 1));
                    }
                    next = next.max(last + 1);
                }
            }
        }
        if next <= end {
            ranges.push((next, end));
        }
        for &(a, b) in &ranges {
            println!("{pole} {a}..={b}");
            assert!(start <= a && a <= b && b <= end);
        }
        for half in HALF_EXPONENTS {
            let n = 2.0_f64.powf(f64::from(half) / 2.).round() as u64;
            let s = (4. * PI / (3. * n as f64)).cbrt();
            let empty = candidates(n, s, 1., south, false, None)
                .iter()
                .all(|p| p.iter().map(|v| v * v).sum::<f64>() > 1.);
            assert_eq!(
                ranges.iter().any(|&(a, b)| a <= n && n <= b),
                empty,
                "{pole} {n}"
            );
        }
        let counts = ranges.iter().map(|&(a, b)| b - a + 1).sum::<u64>();
        println!("{pole}: {} open ranges, {counts} counts", ranges.len());
        let expected = if south {
            (4490, 1_788_557_670_786)
        } else {
            (4450, 1_516_722_604_632)
        };
        assert_eq!((ranges.len(), counts), expected);
    }
}

#[test]
#[ignore = "measured: compare the stored words with algebraic rotations"]
fn polar_caps_word_and_irrational() {
    let [longitude, plastic, golden] = polar_bounds::ideal_steps();
    for half in HALF_EXPONENTS {
        let exponent = f64::from(half) / 2.;
        let n = 2.0_f64.powf(exponent).round() as u64;
        for (name, use_golden, height) in [("plastic", false, plastic), ("golden", true, golden)] {
            for (pole, south) in [("S", true), ("N", false)] {
                let stored = cap(n, south, use_golden, None);
                let ideal = cap(n, south, use_golden, Some([longitude, height]));
                let separate = (ideal - stored).abs() > RESOLUTION;
                println!(
                    "2^{exponent} {name} {pole} word {stored:.5} ideal {ideal:.5} separate {separate}"
                );
            }
        }
    }
}
