//! Fixed finite point-set probes and independent window amplitudes.
use std::f64::consts::{PI, TAU};

#[path = "diffraction/super_rulers.rs"]
mod super_rulers;

const RHO: f64 = morph::ring::Plastic::RHO;
const APERTURES: [u32; 3] = [10_000, 25_000, 50_000];
const PEAK_TOL: f64 = 1e-3;
const PLASTIC_PEAK_TOL: f64 = 5e-3;
const OFF_TOL: f64 = 1e-2;
const WINDOW_DEPTH: u32 = 128;
const WINDOW_TOL: f64 = 1e-5;
const DETUNING: f64 = 1e-8;
const OFF: [f64; 2] = [0.5, 1.234];

fn cis(turns: f64) -> [f64; 2] {
    let (s, c) = (TAU * turns).sin_cos();
    [c, s]
}

fn product([a, b]: [f64; 2], [c, d]: [f64; 2]) -> [f64; 2] {
    [a * c - b * d, a * d + b * c]
}

fn magnitude([a, b]: [f64; 2]) -> f64 {
    a.hypot(b)
}

// Visit left endpoints in order without constructing the inflated word.
fn visit(
    tile: usize,
    depth: u32,
    rules: &[&[usize]],
    emit: &mut impl FnMut(usize) -> bool,
) -> bool {
    if depth == 0 {
        return emit(tile);
    }
    rules[tile]
        .iter()
        .all(|&child| visit(child, depth - 1, rules, emit))
}

#[derive(Clone, Copy)]
struct Aperture<const N: usize> {
    length: f64,
    amplitudes: [[f64; 2]; N],
}

fn sample<const N: usize, const A: usize>(
    rules: &[&[usize]],
    seed: usize,
    depth: u32,
    lengths: &[f64],
    probes: [f64; N],
    apertures: [u32; A],
) -> [Aperture<N>; A] {
    let mut row = Aperture {
        length: 0.0,
        amplitudes: [[0.0; 2]; N],
    };
    let mut rows = [row; A];
    let mut counts = [0u32; 3];
    let mut count = 0;
    let mut cut = 0;
    visit(seed, depth, rules, &mut |tile| {
        for (value, k) in row.amplitudes.iter_mut().zip(probes) {
            let [re, im] = cis(-k * row.length);
            value[0] += re;
            value[1] += im;
        }
        counts[tile] += 1;
        count += 1;
        row.length = counts
            .iter()
            .zip(lengths)
            .map(|(&n, &length)| f64::from(n) * length)
            .sum();
        if count == apertures[cut] {
            rows[cut] = Aperture {
                length: row.length,
                amplitudes: row.amplitudes.map(|xy| xy.map(|x| x / f64::from(count))),
            };
            cut += 1;
        }
        cut < A
    });
    assert_eq!(cut, A, "inflation did not span largest aperture");
    rows
}

fn golden_probes(phi: f64) -> [f64; 5] {
    let root_five = 5.0_f64.sqrt();
    [1.0, phi * phi, 1.0 / root_five, phi / root_five, phi]
}

fn golden_window(phi: f64) -> [f64; 6] {
    let conjugate = 1.0 - phi;
    let root_five = 5.0_f64.sqrt();
    [
        1.0,
        conjugate * conjugate,
        -1.0 / root_five,
        -conjugate / root_five,
        conjugate,
        2.0,
    ]
    .map(|k_star| {
        let t = PI * phi * k_star;
        (t.sin() / t).abs()
    })
}

fn plastic_places() -> [[f64; 2]; 3] {
    let a = -RHO / 2.0;
    let alpha = [a, (RHO.recip() - a * a).sqrt()];
    [[1.0, 0.0], alpha, product(alpha, alpha)]
}

fn plastic_probe(power: u32, places: [[f64; 2]; 3]) -> (f64, [f64; 2]) {
    // μ = ρ⁻¹/(3ρ²−1) = (5−6ρ+4ρ²)/23 (Baake–Grimm, eq. 1).
    let k = RHO.powi(power as i32 - 1) / (3.0 * RHO * RHO - 1.0);
    let [a, b] = places[1];
    let [c, d] = places[2];
    let mu = [
        (5.0 - 6.0 * a + 4.0 * c) / 23.0,
        (-6.0 * b + 4.0 * d) / 23.0,
    ];
    let [re, im] = (0..power).fold(mu, |acc, _| product(acc, places[1]));
    (k, [2.0 * re, -2.0 * im])
}

fn window_transforms([x, y]: [f64; 2], [a, b]: [f64; 2], depth: u32) -> [[f64; 2]; 3] {
    if depth == 0 {
        // Zero-frequency masses normalized by total window area.
        return [
            [2.0 - RHO * RHO, 0.0],
            [RHO * RHO - RHO, 0.0],
            [RHO - 1.0, 0.0],
        ];
    }
    // Baake–Grimm eq. 5: apply the transpose of multiplication by α to
    // the frequency. Only the c→b contribution has a translated window.
    let [fa, fb, fc] = window_transforms([a * x + b * y, a * y - b * x], [a, b], depth - 1);
    let [re, im] = product(cis(x), fc);
    [fc, [fa[0] + re, fa[1] + im], fb].map(|value| value.map(|u| u / RHO))
}

fn plastic_window(y: [f64; 2], alpha: [f64; 2], depth: u32) -> f64 {
    let [a, b, c] = window_transforms(y, alpha, depth);
    magnitude([a[0] + b[0] + c[0], a[1] + b[1] + c[1]])
}

fn check_peaks<const N: usize, const P: usize>(
    rows: &[Aperture<N>],
    expected: [f64; P],
    tolerance: f64,
) {
    for row in rows {
        for (&value, target) in row.amplitudes.iter().zip(expected) {
            let observed = magnitude(value);
            assert!(
                (observed - target).abs() < tolerance,
                "{observed} vs {target} at L={}",
                row.length
            );
        }
    }
}

fn check_off<const N: usize>(rows: &[Aperture<N>; 3], columns: std::ops::Range<usize>) {
    for j in columns {
        let first = magnitude(rows[0].amplitudes[j]);
        let last = magnitude(rows[2].amplitudes[j]);
        assert!(
            last < OFF_TOL && last < first,
            "off-module column {j}: {first} → {last}"
        );
    }
}

fn print_rows<const N: usize, const A: usize>(
    name: &str,
    labels: &str,
    apertures: [u32; A],
    rows: &[Aperture<N>; A],
) {
    println!("{name}: N, length; |A(k)| at {labels}");
    for (n, row) in apertures.into_iter().zip(rows) {
        print!("{n:5} {:12.5}", row.length);
        for &value in &row.amplitudes {
            print!(" {:.8}", magnitude(value));
        }
        println!();
    }
}

fn check_near_miss(length: f64, [re, im]: [f64; 2], [u, v]: [f64; 2]) {
    let error = (re - u).hypot(im - v);
    assert!(DETUNING * length < 1.0 && error <= TAU * DETUNING * length);
}

fn fibonacci_replay(phi: f64) {
    let [one, square, inv_root, scaled_inv_root, extinct] = golden_probes(phi);
    let [off_a, off_b] = OFF;
    let rows = sample(
        &[&[0, 1], &[0]],
        0,
        23,
        &[phi, 1.0],
        [
            one,
            square,
            inv_root,
            scaled_inv_root,
            extinct,
            2.0,
            off_a,
            off_b,
            one + DETUNING,
        ],
        APERTURES,
    );
    let expected = golden_window(phi);
    check_peaks(&rows, expected, PEAK_TOL);
    assert!(expected[0] > PEAK_TOL && expected[5] > PEAK_TOL);
    assert!(
        rows.iter()
            .all(|row| magnitude(row.amplitudes[4]) < PEAK_TOL)
    );
    check_off(&rows, 6..8);
    for row in &rows {
        check_near_miss(row.length, row.amplitudes[0], row.amplitudes[8]);
    }
    print_rows(
        "Fibonacci",
        "1, φ², 1/√5, φ/√5, φ, 2, 1/2, 1.234, 1+10⁻⁸",
        APERTURES,
        &rows,
    );
    println!(
        "interval-window magnitudes: {expected:.8?}; detuning satisfies |ΔA| ≤ 2πδL at every aperture"
    );
}

#[test]
fn finite_aperture_rejects_a_distant_probe_but_not_a_near_miss() {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let detuning = 1.0 / f64::from(1 << 20);
    let probes = [1.0, phi, phi + detuning];
    let apertures = [512, 1024];
    let noise = 0.01;
    let rows = sample(&[&[0, 1], &[0]], 0, 16, &[phi, 1.0], probes, apertures);

    // Independent direct sum: expand the literal word, then walk its lengths.
    let mut word = vec![true];
    while word.len() < apertures[1] as usize {
        word = word
            .into_iter()
            .flat_map(|long| [Some(true), long.then_some(false)].into_iter().flatten())
            .collect();
    }
    let distance = |[a, b]: [f64; 2], [c, d]: [f64; 2]| (a - c).hypot(b - d);
    for (n, row) in apertures.into_iter().zip(rows) {
        let direct = probes.map(|k| {
            let (mut x, mut re, mut im) = (0.0, 0.0, 0.0);
            for &long in &word[..n as usize] {
                let angle = -TAU * k * x;
                re += angle.cos();
                im += angle.sin();
                x += if long { phi } else { 1.0 };
            }
            [re / f64::from(n), im / f64::from(n)]
        });
        for (streamed, summed) in row.amplitudes.into_iter().zip(direct) {
            assert!(distance(streamed, summed) < 1e-9);
        }

        let [bright, extinct, detuned] = direct;
        let bound = TAU * detuning * row.length;
        assert!(bound < noise);
        assert!(distance(extinct, detuned) <= bound);
        assert!(magnitude(extinct) < noise);
        assert!(distance(bright, extinct) > 2.0 * noise);
        assert!(distance(bright, detuned) > 2.0 * noise);

        // One reading is compatible with both near candidates, not the bright one.
        let midpoint = std::array::from_fn(|i| (extinct[i] + detuned[i]) / 2.0);
        assert_eq!(
            direct.map(|a| distance(a, midpoint) <= noise),
            [false, true, true]
        );

        let intensity = direct.map(|a| magnitude(a).powi(2));
        let intensity_read = (intensity[1] + intensity[2]) / 2.0;
        assert_eq!(
            intensity.map(|i| (i - intensity_read).abs() <= noise),
            [false, true, true]
        );
    }
}

#[cfg(test)]
fn shadow_lines(
    width: i32,
    height: i32,
    (a, b): (i32, i32),
) -> std::collections::BTreeMap<i32, u128> {
    let mut rows = std::collections::BTreeMap::new();
    for i in 0..width * height {
        *rows.entry(a * (i / width) - b * (i % width)).or_default() |= 1u128 << i;
    }
    rows
}

// Expand the signed subsets, translating the reflected view up one row.
#[cfg(test)]
fn shadow_switch<const N: usize>(width: i32, menu: &[(i32, i32)]) -> [i64; N] {
    let mut delta = [0; N];
    let shift = i32::from(menu.contains(&(1, -1)));
    for mask in 0_u32..1 << menu.len() {
        let (mut x, mut y) = (0, shift);
        for (j, &(a, b)) in menu.iter().enumerate() {
            if mask & (1 << j) != 0 {
                x += a;
                y += b;
            }
        }
        delta[(width * y + x) as usize] += 1 - 2 * i64::from(mask.count_ones() % 2);
    }
    delta
}

#[test]
fn turning_shadows_can_recover_binary_dots_without_increasing_rank() {
    let lines = |direction| shadow_lines(6, 8, direction);
    let turns = [(1, 0), (0, 1), (1, 1), (1, 2), (2, 3)];
    let mut reflected = turns;
    reflected[2] = (1, -1);
    let mut fan = turns;
    fan[4] = (1, 3);
    for menu in [turns, reflected, fan] {
        let delta = shadow_switch::<48>(6, &menu);
        if menu == reflected {
            assert_eq!(delta[6 * 4 + 2], -2);
        } else {
            assert!(delta.iter().all(|v| v.abs() <= 1));
        }
        let read = |row: u128| {
            let mut pair = [0; 2];
            for (i, &v) in delta.iter().enumerate() {
                if row & (1 << i) != 0 {
                    pair[usize::from(v < 0)] += v.abs();
                }
            }
            pair
        };
        let mut pivots = [0; 48];
        let bins = [8, 6, 13, 18, if menu == fan { 23 } else { 28 }];
        for (direction, count) in menu.into_iter().zip(bins) {
            let rows = lines(direction);
            assert_eq!(rows.len(), count);
            for mut row in rows.into_values() {
                let [a, b] = read(row);
                assert_eq!(a, b);
                while row != 0 {
                    let pivot = &mut pivots[row.trailing_zeros() as usize];
                    if *pivot == 0 {
                        *pivot = row;
                        break;
                    }
                    row ^= *pivot;
                }
            }
        }
        let rank = pivots.iter().filter(|&&row| row != 0).count();
        assert_eq!(rank, if menu == fan { 46 } else { 47 });
        let mut moments = [0; 6];
        for (label, row) in lines((3, 5)) {
            let [a, b] = read(row);
            for (j, gap) in moments.iter_mut().enumerate() {
                *gap += (a - b) * i64::from(label).pow(j as u32);
            }
        }
        let steps: i64 = menu
            .map(|(a, b)| i64::from(3 * b - 5 * a))
            .into_iter()
            .product();
        assert_eq!(moments, [0, 0, 0, 0, 0, -120 * steps]);
        assert_ne!(moments[5], 0);
    }
}

#[test]
fn turning_shadows_need_only_one_run_bit_from_the_sixth_view_on() {
    // For these nonnegative directions increasing cell index follows the line.
    fn runs(mut line: u128, dots: u128) -> impl Iterator<Item = usize> {
        std::iter::from_fn(move || {
            let mut length = 0;
            while line != 0 {
                let filled = dots & (1 << line.trailing_zeros()) != 0;
                line &= line - 1;
                if filled {
                    length += 1;
                } else if length != 0 {
                    break;
                }
            }
            (length != 0).then_some(length)
        })
    }

    let turns = [(1, 0), (0, 1), (1, 1), (1, 2), (2, 3), (3, 5), (5, 8)];
    for k in 2..=6 {
        let menu = &turns[..k];
        let width = 1 + menu.iter().map(|v| v.0).sum::<i32>();
        let height = 1 + menu.iter().map(|v| v.1).sum::<i32>();
        let lines = |direction| shadow_lines(width, height, direction);
        let mut pair = [0u128; 2];
        for (i, v) in shadow_switch::<117>(width, menu).into_iter().enumerate() {
            if v != 0 {
                assert_eq!(v.abs(), 1);
                pair[usize::from(v < 0)] |= 1 << i;
            }
        }
        let [plus, minus] = pair;
        for &direction in menu {
            for line in lines(direction).into_values() {
                assert_eq!((plus & line).count_ones(), (minus & line).count_ones());
                if k < 6 {
                    assert!(runs(line, plus).eq(runs(line, minus)));
                }
            }
        }
        // The first occupied bin of the next projection changes by one.
        let next = lines(turns[k]);
        let edge = next
            .values()
            .find(|&&line| line & (plus | minus) != 0)
            .unwrap();
        assert_eq!((edge & (plus | minus)).count_ones(), 1);
        if k >= 3 {
            let bottom = lines((1, 0))[&0];
            assert_eq!((plus | minus) & 4, 0);
            assert!(!runs(bottom, plus | 4).eq(runs(bottom, minus | 4)));
        }
        if k == 6 {
            let diagonal = lines((1, 1));
            let line = diagonal[&1];
            let free = line & !(plus | minus);
            let mut background = free;
            loop {
                let singleton = pair.map(|dots| runs(line, dots | background).next() == Some(1));
                assert_ne!(singleton[0], singleton[1]);
                if background == 0 {
                    break;
                }
                background = (background - 1) & free;
            }
            // One extra row allows the switch to move up by one.
            assert!(runs(diagonal[&0], plus).eq(runs(diagonal[&0], minus)));
        }
    }
}

#[test]
fn turning_shadows_pack_three_shift_tests_into_two_bits() {
    let turns = [(1, 0), (0, 1), (1, 1), (1, 2), (2, 3), (3, 5)];
    // Also check the first extra row at six views, where the run bit failed.
    for (width, height, k, m) in (1..=7).map(|m| (6, 7 + m, 5, m)).chain([(9, 14, 6, 2)]) {
        let menu = &turns[..k];
        let switch = shadow_switch::<126>(width, menu);
        let lines: Vec<_> = menu
            .iter()
            .flat_map(|&v| shadow_lines(width, height, v).into_values())
            .collect();
        let stride = width as usize;
        let cells = (width * height) as usize;
        let m = m as usize;
        let column = |j: usize| 1u128 << (1 + j * stride);
        let mut pairs = Vec::new();
        // The first column forces increments in {-1,0,1}. Compare the
        // predicted overlap constraints with every actual cell, not mod 2.
        for mut code in 0..3usize.pow(m as u32) {
            let mut padded = [0i64; 3 + 7 + 3];
            let q = &mut padded[3..3 + m];
            let mut level = 0;
            for value in q.iter_mut() {
                level += (code % 3) as i64 - 1;
                code /= 3;
                *value = level;
            }
            if q.iter().all(|&v| v == 0) {
                continue;
            }
            let legal = padded
                .windows(4)
                .all(|w| w.iter().max().unwrap() - w.iter().min().unwrap() <= 1);
            let q = &padded[3..3 + m];
            let mut pair = [0u128; 2];
            let binary = (0..cells).all(|i| {
                let d: i64 = (0..m.min(1 + i / stride))
                    .map(|j| q[j] * switch[i - j * stride])
                    .sum();
                if d != 0 {
                    pair[usize::from(d < 0)] |= 1 << i;
                }
                d.abs() <= 1
            });
            assert_eq!(binary, legal);
            if !binary {
                continue;
            }
            let common = !(pair[0] | pair[1]) & ((1u128 << cells) - 1);
            for background in [0, common] {
                let [a, b] = pair.map(|p| p | background);
                for line in &lines {
                    assert_eq!((a & line).count_ones(), (b & line).count_ones());
                }
                let count = |p: u128, mask: u128| {
                    (p.count_ones() + mask.count_ones() - (p ^ mask).count_ones()) / 2
                };
                assert!((0..m).step_by(3).any(|start| {
                    let mask = (start..m.min(start + 3)).map(column).sum();
                    count(a, mask) != count(b, mask)
                }));
            }
            if m <= 4 {
                pairs.push(pair);
            }
        }
        // Search all possible single wrapped responses on the translates,
        // including ones no binary mask can realize. Use actual picture
        // differences from column zero to recover the shift coefficients.
        if m <= 4 {
            for modulus in [2i64, 4] {
                let works = (0..modulus.pow(m as u32)).any(|code| {
                    pairs.iter().all(|&[a, b]| {
                        let mut q = 0;
                        let mut delta = 0;
                        let mut digits = code;
                        for j in 0..m {
                            let bit = 1 << (j * stride);
                            q += i64::from(a & bit != 0) - i64::from(b & bit != 0);
                            delta += q * (digits % modulus);
                            digits /= modulus;
                        }
                        delta % modulus != 0
                    })
                });
                assert_eq!(works, m < modulus as usize);
            }
        }
    }
}

fn plastic_replay(phi: f64) {
    let places = plastic_places();
    let (k3, y3) = plastic_probe(3, places);
    let (k5, y5) = plastic_probe(5, places);
    for ((k, [u, v]), traces) in [((k3, y3), [1.0, 0.0, 1.0]), ((k5, y5), [1.0, 1.0, 1.0])] {
        // Tr(μρ^n) = δ_{n,3} for n=1…3, then obeys the plastic recurrence.
        for (([re, im], x), trace) in places.into_iter().zip([1.0, RHO, RHO * RHO]).zip(traces) {
            assert!(
                (k * x + u * re + v * im - trace).abs() < 1e-12,
                "wrong Euclidean dual at k={k}, x={x}"
            );
        }
    }
    let expected = [y3, y5, [2.0, 0.0], [4.0, 0.0]].map(|y| {
        let target = plastic_window(y, places[1], WINDOW_DEPTH);
        let coarse = plastic_window(y, places[1], 96);
        assert!((coarse - target).abs() < WINDOW_TOL && target > PEAK_TOL);
        target
    });
    let [_, square, inv_root, scaled_inv_root, _] = golden_probes(phi);
    let [off_a, off_b] = OFF;
    let rows = sample(
        &[&[1], &[2], &[0, 1]],
        2,
        42,
        &[1.0, RHO, RHO * RHO],
        [
            k3,
            k5,
            1.0,
            2.0,
            off_a,
            off_b,
            square,
            inv_root,
            scaled_inv_root,
        ],
        APERTURES,
    );
    print_rows(
        "Plastic",
        "μρ³, μρ⁵, 1, 2, 1/2, 1.234, φ², 1/√5, φ/√5",
        APERTURES,
        &rows,
    );
    println!(
        "Rauzy-window magnitudes (96 vs {WINDOW_DEPTH} levels within {WINDOW_TOL}): {expected:.8?}"
    );
    check_peaks(&rows, expected, PLASTIC_PEAK_TOL);
    check_peaks(&rows[2..], expected, PEAK_TOL);
    assert!(
        rows[2].amplitudes[..4]
            .iter()
            .all(|&a| magnitude(a) > PEAK_TOL)
    );
    check_off(&rows, 4..9);
}

pub(super) fn run() {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    fibonacci_replay(phi);
    plastic_replay(phi);
    super_rulers::run(phi);
}
