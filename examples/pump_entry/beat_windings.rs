//! Extra beats that separate the windings behind one spiral clock.
//!
//! In the fixed-point chart every flow `exp(t(Log k + 2πim))` has the same
//! time-one map `z ↦ kz`; the integer `m` is its winding. Whole beats agree for
//! every `m`. A fractional beat read on a nonfixed seed through a fixed
//! injective camera need not agree.
use std::f64::consts::TAU;

type C = [f64; 2];
/// A homogeneous point `[u : v]` of the projective line, `u/v` when `v ≠ 0`.
type Point = [C; 2];

const ZERO: C = [0.0, 0.0];
const ONE: C = [1.0, 0.0];

fn mul([a, b]: C, [c, d]: C) -> C {
    [a * c - b * d, a * d + b * c]
}

fn add([a, b]: C, [c, d]: C) -> C {
    [a + c, b + d]
}

fn norm2([a, b]: C) -> f64 {
    a * a + b * b
}

/// The complex root `α` of `x³ = x + 1`, the multiplier of the plastic
/// Rauzy–Thurston tile: `Re α = −ρ/2` and `|α|² = 1/ρ`.
fn rauzy() -> C {
    let rho = (0..60).fold(1.3_f64, |x, _| {
        x - (x * x * x - x - 1.0) / (3.0 * x * x - 1.0)
    });
    [-rho / 2.0, (1.0 / rho - rho * rho / 4.0).sqrt()]
}

/// When an extra beat is read, as a fraction of the whole beat.
#[derive(Clone, Copy)]
enum Beat {
    /// A reduced offset `p/q` with `q > 0`.
    Ratio(i64, i64),
    /// An offset the caller has proved irrational; no two windings alias.
    Irrational(f64),
}

impl Beat {
    fn time(self) -> f64 {
        match self {
            Self::Ratio(p, q) => p as f64 / q as f64,
            Self::Irrational(t) => t,
        }
    }

    /// Exact alias test, in integers: `e^{2πi pΔ/q} = 1` exactly when `q | Δ`.
    fn aliases(self, m: i64, n: i64) -> bool {
        match self {
            Self::Ratio(_, q) => m.rem_euclid(q) == n.rem_euclid(q),
            Self::Irrational(_) => m == n,
        }
    }
}

/// `exp(t(Log k + 2πim))`, the winding-`m` flow through `k` at time `t`.
fn flow(k: C, m: i64, beat: Beat) -> C {
    let t = beat.time();
    let turns = match beat {
        Beat::Ratio(p, q) => {
            let residue = (i128::from(p) * i128::from(m)).rem_euclid(i128::from(q));
            residue as f64 / q as f64
        }
        Beat::Irrational(_) => t * m as f64,
    };
    let modulus = k[0].hypot(k[1]).powf(t);
    let angle = t * k[1].atan2(k[0]) + TAU * turns;
    [modulus * angle.cos(), modulus * angle.sin()]
}

/// The camera `[[a, b], [c, d]]` reading the seed carried by winding `m` at `t`.
fn read([a, b, c, d]: [C; 4], [u, v]: Point, k: C, m: i64, beat: Beat) -> Point {
    let u = mul(flow(k, m, beat), u);
    [add(mul(a, u), mul(b, v)), add(mul(c, u), mul(d, v))]
}

/// Chordal distance on the Riemann sphere, in `[0, 1]` and blind to scale.
fn chord([u1, v1]: Point, [u2, v2]: Point) -> f64 {
    let cross = add(mul(u1, v2), mul([-u2[0], -u2[1]], v1));
    (norm2(cross) / ((norm2(u1) + norm2(v1)) * (norm2(u2) + norm2(v2)))).sqrt()
}

#[derive(Debug, PartialEq)]
enum Verdict {
    /// The estimated margin exceeds `2 eps`; not an interval bound.
    Separates { margin: f64 },
    /// These two windings give identical readings at every beat.
    Tie(i64, i64),
    /// The estimated margin is at most `2 eps`.
    Abstain { pair: (i64, i64), margin: f64 },
}

/// The clock seen through one camera from one seed, with known orientation.
struct Clock {
    k: C,
    seed: Point,
    camera: [C; 4],
}

impl Clock {
    fn reading(&self, m: i64, beat: Beat) -> Point {
        read(self.camera, self.seed, self.k, m, beat)
    }

    /// Exact alias classes, but floating chordal margins. In particular, an
    /// approximate irrational time has a phase error amplified by the winding.
    fn estimate(&self, candidates: &[i64], beats: &[Beat], eps: f64) -> Verdict {
        let blind = self.seed.contains(&ZERO);
        let mut worst = None;
        for (i, &m) in candidates.iter().enumerate() {
            for &n in &candidates[i + 1..] {
                if blind || beats.iter().all(|b| b.aliases(m, n)) {
                    return Verdict::Tie(m, n);
                }
                let gap = beats
                    .iter()
                    .map(|&b| chord(self.reading(m, b), self.reading(n, b)))
                    .fold(0.0, f64::max);
                if worst.is_none_or(|(_, g)| gap < g) {
                    worst = Some(((m, n), gap));
                }
            }
        }
        let (pair, margin) = worst.expect("at least two candidates");
        if margin > 2.0 * eps {
            Verdict::Separates { margin }
        } else {
            Verdict::Abstain { pair, margin }
        }
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// The Rauzy screw read from seed `1 + i/2` through `(z + i)/(2z + 1 − i)`.
fn spiral() -> Clock {
    Clock {
        k: rauzy(),
        seed: [[1.0, 0.5], ONE],
        camera: [ONE, [0.0, 1.0], [2.0, 0.0], [1.0, -1.0]],
    }
}

#[test]
fn the_rauzy_multiplier_is_a_strict_screw() {
    let [x, y] = rauzy();
    assert!((mul([x, y], mul([x, y], [x, y]))[0] - x - 1.0).abs() < 1e-14);
    assert!((norm2([x, y]).sqrt() - 0.868_836_961_832_709_3).abs() < 1e-13); // ρ^{-1/2}
    assert!(y > 0.5 && x < -0.5); // Neither a dilation nor a half turn.
}

#[test]
fn plastic_edges_restart_the_grid_but_not_the_path_between_samples() {
    let beta = rauzy();
    let rho = norm2(beta).recip();
    let sub = |[x, y]: C, [u, v]: C| [x - u, y - v];
    let div = |x, [u, v]: C| mul(x, [u, -v]).map(|t| t / norm2([u, v]));
    let close = |x, y| assert!(norm2(sub(x, y)) < 1e-22, "{x:?} vs {y:?}");
    for n in [1, 2, 3, 4, 8] {
        let a = rho.powf(1.0 / n as f64);
        for k in -n..=n {
            let at = |i| flow(beta, k, Beat::Ratio(i, n));
            let b = at(1);
            let det = (a - 1.0) * norm2(sub(b, ONE));
            if n == 1 {
                assert!((det - 1.0).abs() < 1e-12);
            } else {
                assert!(0.0 < det && det < 1.0);
            }
            for (t, z) in [(2., [1., -0.5]), (0., ONE), (-1., ZERO), (0., ZERO)] {
                let point = |i| mul(at(i), z);
                let u = t * a - t;
                let d = sub(point(1), point(0));
                let e = sub(point(2), point(1));

                // With a calibrated step, tile one beat using only the first arrow.
                let mut chord = ZERO;
                let mut axial = 0.0;
                for _ in 0..n {
                    chord = add(mul(b, chord), d);
                    axial = a * axial + u;
                }
                for _ in 0..4 {
                    chord = mul(beta, chord);
                    axial *= rho;
                }
                close(chord, z);
                assert!((axial - t).abs() < 1e-12);

                // Without calibration, restart from the observed arrows alone.
                let start = u / (a - 1.0);
                assert!((start - t).abs() < 1e-12);
                let (mut rise, mut retreat) = (start, start);
                for i in 1..=2 * n {
                    rise *= a;
                    retreat /= a;
                    let time = i as f64 / n as f64;
                    assert!((rise - t * rho.powf(time)).abs() < 1e-12);
                    assert!((retreat - t * rho.powf(-time)).abs() < 1e-12);
                }
                if d == ZERO {
                    assert_eq!(z, ZERO);
                    assert_eq!(u == 0.0, t == 0.0);
                    continue;
                }
                assert!((d[0] * e[1] - d[1] * e[0]).abs() > 1e-6);
                let step = div(e, d);
                let mut forward = div(d, sub(step, ONE));
                let mut back = forward;
                for i in 0..=2 * n {
                    close(forward, point(i));
                    close(back, point(-i));
                    close(at(i), flow(beta, k + n, Beat::Ratio(i, n)));
                    forward = mul(step, forward);
                    back = div(back, step);
                }
            }
        }
    }

    // Same first quarter-tick arrow, distinct starts and second arrows.
    let quarter = |k| flow(beta, k, Beat::Ratio(1, 4));
    let seed = |k| div(ONE, sub(quarter(k), ONE));
    for k in 0..4 {
        // Quarter-tick logs overlap for two steps. Count their common part once.
        let at = |i| flow(beta, k, Beat::Ratio(i, 4));
        let span = |l, r| sub(at(r), at(l));
        let both = add(span(0, 3), span(1, 4));
        let whole = sub(beta, ONE);
        assert!(norm2(sub(both, whole)) > 0.1);
        close(sub(both, span(1, 3)), whole);
        close(sub(whole, span(1, 1)), add(span(0, 1), span(1, 4)));

        let x = seed(k);
        close(sub(mul(quarter(k), x), x), ONE);
        for j in 0..k {
            assert!(norm2(sub(x, seed(j))) > 0.1);
            assert!(norm2(sub(quarter(k), quarter(j))) > 0.1);
        }
    }
    let eighth = |k| flow(beta, k, Beat::Ratio(1, 8));
    close(add(eighth(0), eighth(4)), ZERO);
}

#[test]
fn a_reduced_offset_aliases_windings_exactly_mod_its_denominator() {
    let clock = spiral();
    for q in 1..=7 {
        for p in (-q..=2 * q).filter(|&p| gcd(p, q) == 1) {
            let beat = Beat::Ratio(p, q);
            for m in -12..=12 {
                for n in -12..=12 {
                    let gap = chord(clock.reading(m, beat), clock.reading(n, beat));
                    if (m - n) % q == 0 {
                        assert!(gap < 1e-13, "{p}/{q}: {m} vs {n} gap {gap}");
                    } else {
                        assert!(gap > 1e-2, "{p}/{q}: {m} vs {n} gap {gap}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_third_beat_breaks_the_half_beat_tie_and_leaves_a_tie_mod_six() {
    let clock = spiral();
    let (half, third) = (Beat::Ratio(1, 2), Beat::Ratio(1, 3));
    assert!(chord(clock.reading(0, half), clock.reading(2, half)) < 1e-13);
    assert!(chord(clock.reading(0, third), clock.reading(2, third)) > 0.1);
    assert!(chord(clock.reading(0, half), clock.reading(6, half)) < 1e-13);
    assert!(chord(clock.reading(0, third), clock.reading(6, third)) < 1e-13);
    let six: Vec<_> = (0..6).collect();
    assert!(matches!(
        clock.estimate(&six, &[half, third], 1e-3),
        Verdict::Separates { .. }
    ));
    assert_eq!(
        clock.estimate(&(0..=6).collect::<Vec<_>>(), &[half, third], 0.0),
        Verdict::Tie(0, 6)
    );
    assert_eq!(clock.estimate(&six, &[half], 0.0), Verdict::Tie(0, 2));
    // Whole beats carry no winding at all.
    assert_eq!(
        clock.estimate(&[0, 1], &[Beat::Ratio(1, 1)], 0.0),
        Verdict::Tie(0, 1)
    );
    // A margin is a certificate only against a stated error.
    let Verdict::Separates { margin } = clock.estimate(&six, &[half, third], 0.0) else {
        panic!()
    };
    assert!(matches!(
        clock.estimate(&six, &[half, third], margin / 2.0),
        Verdict::Abstain { .. }
    ));
}

#[test]
fn a_large_rational_winding_has_its_residue_class_margin() {
    let clock = spiral();
    let beat = Beat::Ratio(1, 7);
    let m = 700_000_000_000_000_001;
    assert_eq!(clock.reading(m, beat), clock.reading(1, beat));
    let Verdict::Abstain { pair, margin } = clock.estimate(&[0, m], &[beat], 0.25) else {
        panic!("the chordal gap is below twice the allowed error");
    };
    assert_eq!(pair, (0, m));
    assert!((margin - 0.373116).abs() < 1e-6);
    // Neither the winding difference nor the numerator product need fit i64.
    let thirds = Beat::Ratio(2, 3);
    assert!(thirds.aliases(i64::MIN, i64::MAX));
    assert_eq!(clock.reading(i64::MIN, thirds), clock.reading(1, thirds));
}

#[test]
fn beats_identify_the_winding_mod_the_lcm_of_their_denominators() {
    let clock = spiral();
    let classes = |beats: &[Beat]| -> i64 {
        (1..=60)
            .find(|&d| beats.iter().all(|b| b.aliases(0, d)))
            .expect("a common period")
    };
    let r = Beat::Ratio;
    assert_eq!(classes(&[r(1, 2), r(1, 3)]), 6); // Coprime: the product.
    assert_eq!(classes(&[r(1, 2), r(1, 4)]), 4); // The half beat adds nothing.
    assert_eq!(classes(&[r(1, 4), r(1, 6)]), 12);
    assert_eq!(classes(&[r(2, 3)]), classes(&[r(1, 3)])); // Numerators do not matter.
    assert_eq!(classes(&[r(1, 6)]), 6); // One sixth beat does the work of both.
    for (beats, period) in [(vec![r(1, 2), r(1, 4)], 4), (vec![r(1, 4), r(1, 6)], 12)] {
        let list: Vec<_> = (0..period).collect();
        assert!(matches!(
            clock.estimate(&list, &beats, 1e-3),
            Verdict::Separates { .. }
        ));
        assert_eq!(
            clock.estimate(&[0, period], &beats, 0.0),
            Verdict::Tie(0, period)
        );
    }
}

#[test]
fn an_irrational_beat_separates_each_pair_without_a_uniform_margin() {
    let clock = spiral();
    let golden = Beat::Irrational((5.0_f64.sqrt() - 1.0) / 2.0);
    // Exact pairwise separation: every finite list gets a positive margin...
    let margin =
        |reach: i64| match clock.estimate(&(-reach..=reach).collect::<Vec<_>>(), &[golden], 0.0) {
            Verdict::Separates { margin } => margin,
            other => panic!("{other:?}"),
        };
    let (near, far) = (margin(10), margin(100));
    assert!(near > 1e-2 && far > 1e-4 && far < near / 10.0);
    // ...but Fibonacci windings creep back: |F_n t − F_{n−1}| = φ^{−n}.
    let (mut prev, mut fib, mut last) = (1, 1, 1.0);
    for _ in 0..22 {
        (prev, fib) = (fib, prev + fib);
        let gap = chord(clock.reading(0, golden), clock.reading(fib, golden));
        assert!(gap > 0.0 && gap < last);
        last = gap;
    }
    assert_eq!(fib, 46_368);
    assert!(last < 1e-4);
    assert!(matches!(
        clock.estimate(&[0, fib], &[golden], 1e-4),
        Verdict::Abstain { .. }
    ));
}

#[test]
fn a_fixed_seed_is_blind_and_the_camera_and_orientation_are_assumptions() {
    let clock = spiral();
    let (half, third) = (Beat::Ratio(1, 2), Beat::Ratio(1, 3));
    for seed in [[ZERO, ONE], [ONE, ZERO]] {
        let fixed = Clock { seed, ..spiral() };
        for m in -6..=6 {
            assert_eq!(chord(fixed.reading(0, third), fixed.reading(m, third)), 0.0);
        }
        assert_eq!(
            fixed.estimate(&[0, 1], &[half, third], 0.0),
            Verdict::Tie(0, 1)
        );
    }
    // An injective camera keeps the alias classes; a constant one hides them.
    let bare = Clock {
        camera: [ONE, ZERO, ZERO, ONE],
        ..spiral()
    };
    let flat = Clock {
        camera: [ZERO, ONE, ZERO, ONE],
        ..spiral()
    };
    for m in 0..6 {
        for c in [&clock, &bare] {
            assert_eq!(
                chord(c.reading(0, half), c.reading(m, half)) < 1e-13,
                m % 2 == 0
            );
        }
        assert_eq!(chord(flat.reading(0, third), flat.reading(m, third)), 0.0);
    }
    // Reversed time has the same classes but a different modulus |k|^{-1/2},
    // so no winding read backward reproduces the forward half beat.
    let back = Beat::Ratio(-1, 2);
    let forward = bare.reading(0, half);
    let closest = (-50..=50)
        .map(|m| chord(forward, bare.reading(m, back)))
        .fold(f64::INFINITY, f64::min);
    assert!(closest > 1e-2);
}
