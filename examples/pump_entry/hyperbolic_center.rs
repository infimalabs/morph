use super::exact::{Q, int};
use std::array::from_fn;
use std::ops::{Add, Div, Mul, Sub};

fn cosh_distance(c: Q, dot: Q) -> Q {
    c - (c - int(1)) * dot
}

fn couplings<const N: usize>(c: Q, dot: impl Fn(usize, usize) -> Q) -> [[Q; N]; N] {
    from_fn(|i| {
        from_fn(|j| {
            if i == j {
                int(0)
            } else {
                int(1) / cosh_distance(c, dot(i, j))
            }
        })
    })
}

fn inner<const N: usize>(a: [Q; N], b: [Q; N]) -> Q {
    (0..N).fold(int(0), |sum, i| sum + a[i] * b[i])
}

fn apply<const N: usize>(matrix: &[[Q; N]; N], x: [Q; N]) -> [Q; N] {
    matrix.map(|row| inner(row, x))
}

fn check_mode<const N: usize>(matrix: &[[Q; N]; N], x: [Q; N], eigenvalue: Q) {
    assert_eq!(apply(matrix, x), x.map(|entry| entry * eigenvalue));
}

fn step<const N: usize>(
    matrix: &[[Q; N]; N],
    gain: [Q; N],
    (center, x): (Q, [Q; N]),
) -> (Q, [Q; N]) {
    let lateral = apply(matrix, x);
    (inner(gain, x), from_fn(|i| lateral[i] + gain[i] * center))
}

fn check_taps<const N: usize>(matrix: &[[Q; N]; N], dark: [Q; N], opposite: usize) {
    let gain = [int(1); N];
    let mut dark = (int(0), dark);
    let mut quiet = (int(0), [int(0); N]);
    let mut bright = (int(0), gain);
    let mut unequal = gain;
    unequal[0] = int(2);
    assert_eq!(step(matrix, unequal, dark).0, int(1));
    for _ in 0..4 {
        assert_eq!(dark.0, quiet.0);
        assert_ne!(dark.1[0] - dark.1[opposite], quiet.1[0] - quiet.1[opposite]);
        dark = step(matrix, gain, dark);
        quiet = step(matrix, gain, quiet);
        bright = step(matrix, gain, bright);
        assert!(bright.0 > int(0));
    }
    assert_eq!(dark.0, quiet.0);
}

fn axial_dot(i: usize, j: usize) -> Q {
    int(if i == j {
        1
    } else if i / 2 == j / 2 {
        -1
    } else {
        0
    })
}

fn cube_dot(i: usize, j: usize) -> Q {
    Q::new(3 - 2 * (i ^ j).count_ones() as i128, 3)
}

fn axial(c: i128) -> [[Q; 6]; 6] {
    couplings(int(c), axial_dot)
}

#[test]
fn hyperbolic_center_six_axial_objects() {
    for c in [2, 5] {
        let a = Q::new(1, c);
        let b = Q::new(1, 2 * c - 1);
        let matrix = axial(c);
        check_mode(&matrix, [int(1); 6], int(4) * a + b);
        for axis in 0..3 {
            check_mode(
                &matrix,
                from_fn(|i| {
                    int(if i / 2 == axis {
                        1 - 2 * (i % 2) as i128
                    } else {
                        0
                    })
                }),
                int(0) - b,
            );
        }
        for axis in 1..3 {
            check_mode(
                &matrix,
                from_fn(|i| int(i128::from(i / 2 == 0) - i128::from(i / 2 == axis))),
                b - int(2) * a,
            );
        }
        check_taps(&matrix, [1, -1, 0, 0, 0, 0].map(int), 1);
    }
}

#[test]
fn hyperbolic_center_loaded_axial_ports() {
    // Independent shifted solve at μ=4, g=1: check each vertex equation,
    // including the last site on every arm, not just the eliminated port.
    let mu = int(4);
    let h = |len| (0..len).fold(int(0), |r, _| int(1) / (mu - r));
    for c in [2, 5] {
        let matrix = axial(c);
        let odd = [1, -1, 0, 0, 0, 0].map(int);
        for arms in [&[][..], &[1, 2, 4], &[1, 2, 6]] {
            let load = arms.iter().fold(mu, |b, &len| b - h(len));
            for (pattern, uniform) in [([int(1); 6], true), (odd, false)] {
                let nu = apply(&matrix, pattern)[0];
                let (center, amp) = if uniform {
                    // Unit center drive, no external port drive.
                    let denom = mu * (load - nu) - int(6);
                    ((load - nu) / denom, int(1) / denom)
                } else {
                    // Opposite port drives, no center drive.
                    (int(0), int(1) / (load - nu))
                };
                let ports = pattern.map(|v| amp * v);
                let (incident, lateral) = step(&matrix, [int(1); 6], (center, ports));
                assert_eq!(mu * center - incident, int(i128::from(uniform)));
                assert_eq!(
                    ports[0] - ports[1],
                    if uniform { int(0) } else { int(2) * amp }
                );
                for i in 0..6 {
                    let mut input = lateral[i];
                    for &len in arms {
                        let mut parent = ports[i];
                        let mut site = parent * h(len);
                        input = input + site;
                        for _ in 0..len {
                            (parent, site) = (site, mu * site - parent);
                        }
                        assert_eq!(site, int(0)); // Dirichlet one beyond the tip
                    }
                    assert_eq!(
                        mu * ports[i] - input,
                        if uniform { int(0) } else { pattern[i] }
                    );
                }
            }
        }
        let a = Q::new(1, c);
        let b = Q::new(1, 2 * c - 1);
        let edge = Q::new(-1, 6);
        assert_eq!(int(0) - b > edge, c == 5);
        assert!(b - int(2) * a < edge);
        if c == 5 {
            // c_long=17 is exactly at μ=2; only longer cuts have the dark pole above 2.
            for len in [16, 17, 18] {
                assert_eq!((int(0) - b).cmp(&(edge + Q::new(1, len + 1))), len.cmp(&17));
            }
        }
        // A common center drive sees the bare bright pole shift up as the
        // arms are added and lengthened. The infinite load uses the decaying root.
        let nu = (int(4) * a + b).f64();
        let bright = |cut: Option<usize>| {
            let (mut lo, mut hi) = (2.0_f64, 8.0_f64);
            for _ in 0..54 {
                let m = (lo + hi) * 0.5;
                let tail = match cut {
                    Some(len) => (0..len).fold(0.0, |r, _| 1.0 / (m - r)),
                    None => 2.0 / (m + (m * m - 4.0).sqrt()),
                };
                let load = m - 1.0 / m - m / (m * m - 1.0) - tail;
                if m * (load - nu) > 6.0 {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            (hi + lo) * 0.5
        };
        let bare = (nu + (nu * nu + 24.0).sqrt()) * 0.5;
        let short = bright(Some(2));
        let long = bright(Some(8));
        let infinite = bright(None);
        assert!(bare < short && short < long && long < infinite);
        assert!(infinite - long < 1e-7);
    }
}

#[test]
fn hyperbolic_center_eight_cube_objects() {
    for c in [2, 5] {
        let a = Q::new(3, 2 * c + 1);
        let b = Q::new(3, 4 * c - 1);
        let d = Q::new(1, 2 * c - 1);
        let spectrum = [
            int(3) * (a + b) + d,
            a - b - d,
            d - a - b,
            int(3) * (b - a) - d,
        ];
        let matrix = couplings::<8>(int(c), cube_dot);
        for mask in 0_usize..8 {
            let x = from_fn(|i: usize| int(1 - 2 * i128::from((i & mask).count_ones() & 1)));
            check_mode(&matrix, x, spectrum[mask.count_ones() as usize]);
            if mask == 1 {
                check_taps(&matrix, x, 7);
            }
        }
    }
}

#[test]
fn hyperbolic_center_lateral_distance_differs_from_flat() {
    for c in [2, 5] {
        let r = int(c).f64().sqrt().acosh();
        for dot in [-3, -1, 0, 1] {
            let dot = Q::new(dot, 3);
            let hyperbolic = cosh_distance(int(c), dot).f64().acosh();
            let flat = r * (2.0 * (1.0 - dot.f64())).sqrt();
            if dot == int(-1) {
                assert!((hyperbolic - flat).abs() < 1e-14);
            } else {
                assert!(hyperbolic > flat && hyperbolic < 2.0 * r);
            }
        }
    }
}

fn axial_even_readback<T>(w: [T; 3], d: [T; 3], two: T, [z0, z1, z2, z3]: [T; 4]) -> [T; 3]
where
    T: Copy + Add<Output = T> + Div<Output = T> + Mul<Output = T> + Sub<Output = T>,
{
    let [u, v, t] = w.map(|x| x * x);
    let sum = u + v + t;
    let weighted = u * d[0] + v * d[1] + t * d[2];
    let m0 = z1 / two;
    let m1 = z2 / two - sum * (z0 + z1);
    let m2 = z3 / two - sum * (z1 + z2) - weighted * (z0 + z1);
    from_fn(|i| {
        let j = d[(i + 1) % 3];
        let k = d[(i + 2) % 3];
        (m2 - (j + k) * m1 + j * k * m0) / (w[i] * (d[i] - j) * (d[i] - k))
    })
}

fn axial_at_radii(q: [Q; 6]) -> ([[Q; 6]; 6], [Q; 6]) {
    let one = int(1);
    let two = int(2);
    let cosh = q.map(|q| (one / q + q) / two);
    let sinh = q.map(|q| (one / q - q) / two);
    let matrix = from_fn(|i| {
        from_fn(|j| {
            if i == j {
                int(0)
            } else {
                let perpendicular = cosh[i] * cosh[j];
                one / if i / 2 == j / 2 {
                    perpendicular + sinh[i] * sinh[j]
                } else {
                    perpendicular
                }
            }
        })
    });
    (matrix, cosh.map(|x| one / x))
}

fn axial_tape(q: [Q; 6], sites: [Q; 6]) -> [Q; 4] {
    let (matrix, gain) = axial_at_radii(q);
    let mut state = (int(1), sites);
    from_fn(|_| {
        let read = state.0;
        state = step(&matrix, gain, state);
        read
    })
}

#[test]
fn hyperbolic_center_unequal_radii_unhide_only_even_channels() {
    let pair = |s: [Q; 3]| from_fn(|i| s[i / 2]);
    let [a, b, c] = [2, 3, 4].map(|n| Q::new(1, n));
    let blank = [int(0); 6];
    for (radii, hidden) in [([a, a, a], [1, 0, -1]), ([a, a, b], [1, -1, 0])] {
        assert_eq!(
            axial_tape(pair(radii), pair(hidden.map(int))),
            axial_tape(pair(radii), blank)
        );
    }
    let repeated = pair([a, a, b]);
    assert_ne!(
        axial_tape(repeated, pair([1, 0, 0].map(int))),
        axial_tape(repeated, pair([0, 0, 1].map(int)))
    );

    let radii = pair([a, b, c]);
    let (matrix, gain) = axial_at_radii(radii);
    let w = from_fn(|i| gain[2 * i]);
    let d = from_fn(|i| matrix[2 * i][2 * i + 1] - int(2) * w[i] * w[i]);
    let means = [2, -1, 3].map(int);
    let clean = axial_tape(radii, pair(means));
    for axis in 0..3 {
        let odd = from_fn(|i| {
            int(if i / 2 == axis {
                1 - 2 * (i % 2) as i128
            } else {
                0
            })
        });
        let sites = from_fn(|i| means[i / 2] + odd[i]);
        let (_, advanced) = step(&matrix, gain, (int(0), odd));
        assert_eq!(axial_tape(radii, sites), clean);
        assert_eq!(
            advanced[2 * axis] - advanced[2 * axis + 1],
            int(0) - int(2) * matrix[2 * axis][2 * axis + 1]
        );
    }
    assert_eq!(axial_even_readback(w, d, int(2), clean), means);
    let broken_pair = [b, a, b, b, c, c];
    let one_odd = [1, -1, 0, 0, 0, 0].map(int);
    assert_eq!(
        axial_tape(broken_pair, one_odd)[1] - axial_tape(broken_pair, blank)[1],
        Q::new(-1, 5)
    );
}

#[test]
fn hyperbolic_center_morphic_radii_follow_generic_rank_and_conditioning() {
    let plastic = super::rest(1.0).ln();
    let golden = (1.0 + 5.0_f64.sqrt()).ln() - 2.0_f64.ln();
    let control = [0.0, 0.2, 0.7];
    let mut control_gain = 0.0;
    for gaps in [
        [0.0, plastic, 2.0 * plastic],
        [0.0, golden, 2.0 * golden],
        [0.0, plastic, golden],
        control,
        [0.0, 0.2, 0.20001],
    ] {
        let r = gaps.map(|gap| 1.0 + gap);
        let w = r.map(|r| r.cosh().recip());
        let opposite = r.map(|r| (2.0 * r).cosh().recip());
        let d = from_fn(|i| opposite[i] - 2.0 * w[i] * w[i]);
        let start = [2.0, -1.0, 3.0];
        let (mut hub, mut means) = (1.0, start);
        let tape = from_fn(|_| {
            let next = 2.0 * (0..3).map(|i| w[i] * means[i]).sum::<f64>();
            means = from_fn(|i| {
                let j = (i + 1) % 3;
                let k = (i + 2) % 3;
                opposite[i] * means[i] + w[i] * (hub + 2.0 * (w[j] * means[j] + w[k] * means[k]))
            });
            std::mem::replace(&mut hub, next)
        });
        let readback = axial_even_readback(w, d, 2.0, tape);
        for (actual, expected) in readback.into_iter().zip(start) {
            assert!((actual - expected).abs() < 1e-8);
        }
        // Perturb only the last center sample, leaving the earlier samples exact.
        let [a, b, c, last] = tape;
        let perturbed = axial_even_readback(w, d, 2.0, [a, b, c, last + 1e-7]);
        let amplification = (0..3)
            .map(|i| (perturbed[i] - readback[i]).abs() / 1e-7)
            .fold(0.0_f64, f64::max);
        println!("radius offsets {gaps:?}: last-reading error gain {amplification:.3e}");
        if gaps == control {
            control_gain = amplification;
        } else if gaps[2] - gaps[1] < 1e-4 {
            assert!(amplification > 1000.0 * control_gain);
        }
    }
}

#[test]
fn hyperbolic_center_marks_have_a_nonuniform_boundary_limit() {
    fn trace<const N: usize>(
        s: Q,
        dot: impl Fn(usize, usize) -> Q,
        dark: [Q; N],
        limit_common: Q,
        limit_dark: Q,
    ) -> (Q, Q) {
        let one = int(1);
        let kernel = couplings::<N>(one + s, &dot);
        let boundary: [[Q; N]; N] = from_fn(|i| {
            from_fn(|j| {
                if i == j {
                    return int(0);
                }
                let chord = one - dot(i, j);
                assert!(chord.f64() >= Q::new(2, 3).f64());
                let limit = one / chord;
                assert_eq!(limit - s * kernel[i][j], one / (chord * (one + s * chord)));
                limit
            })
        });
        check_mode(&boundary, [one; N], limit_common);
        check_mode(&boundary, dark, limit_dark);
        let raw = inner(kernel[0], [one; N]);
        let signed = s * inner(kernel[0], dark);
        println!(
            "{N} marks, S={:.0}: raw common {:.6}, scaled common {:.6}, scaled signed {:.6}",
            s.f64(),
            raw.f64(),
            (s * raw).f64(),
            signed.f64(),
        );
        (raw, signed)
    }

    let mut previous_raw = [f64::INFINITY; 2];
    let mut previous_radius = 0.0;
    for s in [16, 64] {
        let s = int(s);
        let r = ((int(1) + s).f64().sqrt().acosh() / 2.0).tanh();
        assert!(previous_radius < r && r < 1.0);
        previous_radius = r;
        let reports = [
            trace(
                s,
                axial_dot,
                [1, -1, 0, 0, 0, 0].map(int),
                Q::new(9, 2),
                Q::new(-1, 2),
            ),
            trace(
                s,
                cube_dot,
                from_fn::<_, 8, _>(|i| int(1 - 2 * (i & 1) as i128)),
                Q::new(29, 4),
                Q::new(1, 4),
            ),
        ];
        for (last, (raw, signed)) in previous_raw.iter_mut().zip(reports) {
            assert!(raw.f64() < *last);
            assert_ne!(signed, int(0));
            *last = raw.f64();
        }
        // As S grows, two distinct angular marks can approach each other.
        // A gap of 1/S in dot product keeps the raw weight exactly 1/2.
        let shrinking = couplings::<2>(int(1) + s, |_, _| int(1) - int(1) / s);
        assert_eq!(shrinking[0][1], Q::new(1, 2));
        assert_eq!(s * shrinking[0][1], s / int(2));
    }
}

const PLANES: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];

#[derive(Debug, PartialEq, Eq)]
struct AngularField {
    constant: Q,
    odd: [Q; 3],
    diagonal: [Q; 3],
    mixed: [Q; 3],
}

impl AngularField {
    fn at(&self, direction: [Q; 3]) -> Q {
        let squares = direction.map(|x| x * x);
        let products = PLANES.map(|(i, j)| direction[i] * direction[j]);
        self.constant
            + inner(self.odd, direction)
            + inner(self.diagonal, squares)
            + inner(self.mixed, products)
    }
}

fn oblique((i, j): (usize, usize)) -> [Q; 3] {
    let mut direction = [int(0); 3];
    direction[i] = Q::new(3, 5);
    direction[j] = Q::new(4, 5);
    direction
}

fn reconstruct(axes: [[Q; 2]; 3], diagonals: [Q; 3]) -> AngularField {
    let means = axes.map(|[positive, negative]| (positive + negative) / int(2));
    let constant = (means[0] + means[1] + means[2]) / int(3);
    let mut field = AngularField {
        constant,
        odd: axes.map(|[positive, negative]| (positive - negative) / int(2)),
        diagonal: means.map(|mean| mean - constant),
        mixed: [int(0); 3],
    };
    field.mixed = from_fn(|k| (diagonals[k] - field.at(oblique(PLANES[k]))) / Q::new(12, 25));
    field
}

#[test]
fn compactified_axes_need_three_oblique_taps() {
    let mut field = AngularField {
        constant: Q::new(3, 2),
        odd: [2, -7, 4].map(int),
        diagonal: [3, -4, 1].map(int),
        mixed: [int(0); 3],
    };
    let axis_reads = |field: &AngularField| {
        from_fn(|i| {
            [1, -1].map(|sign| {
                let mut axis = [int(0); 3];
                axis[i] = int(sign);
                field.at(axis)
            })
        })
    };
    let axes = axis_reads(&field);
    let axial_only = PLANES.map(|plane| field.at(oblique(plane)));
    field.mixed = [Q::new(1, 3), int(-2), Q::new(5, 2)];
    assert_eq!(axis_reads(&field), axes);
    let oblique_reads = PLANES.map(|plane| field.at(oblique(plane)));
    for (zero_mixed, with_mixed) in axial_only.into_iter().zip(oblique_reads) {
        assert_ne!(zero_mixed, with_mixed);
    }
    assert_eq!(reconstruct(axes, oblique_reads), field);
}

fn plastic() -> f64 {
    ((9.0 + 69.0_f64.sqrt()) / 18.0).cbrt() + ((9.0 - 69.0_f64.sqrt()) / 18.0).cbrt()
}

#[test]
fn compactified_axes_keep_normalized_plastic_tail() {
    let rho = plastic();
    let tail_factor = rho.sqrt().recip();
    let step_over_ell = rho.ln() / 2.0;
    let amplitude = -3.5;
    let mut previous = f64::INFINITY;
    let mut last_secant = 0.0;
    for j in [0, 1, 4, 16, 64] {
        let radius = (f64::from(j) * step_over_ell / 2.0).tanh();
        let s = (1.0 - radius) / (1.0 + radius);
        let raw = amplitude * tail_factor.powi(j);
        assert!((raw / s - amplitude).abs() < 2e-12);
        assert!(raw.abs() < previous);
        previous = raw.abs();
        last_secant = raw / (radius - 1.0);
        assert!((last_secant + amplitude / (1.0 + radius)).abs() < 1e-12);
    }
    assert!(previous < 0.001);
    assert!((last_secant + amplitude / 2.0).abs() < 0.001);
}

// Signed depth gap d₁ − d₂ = ℓ log(h₂/h₁) from closed intervals of the boundary
// factor. The corners (u₁, l₂) and (l₁, u₂) attain the bounds, so they are sharp.
fn depth_gap(ell: f64, [l1, u1]: [f64; 2], [l2, u2]: [f64; 2]) -> Option<[f64; 2]> {
    (l1 > 0.0 && l2 > 0.0).then(|| [ell * (l2 / u1).ln(), ell * (u2 / l1).ln()])
}

// A sign is read only when the interval excludes zero.
fn gap_sign(gap: Option<[f64; 2]>) -> Option<f64> {
    match gap? {
        [lo, _] if lo > 0.0 => Some(1.0),
        [_, hi] if hi < 0.0 => Some(-1.0),
        _ => None,
    }
}

#[test]
fn marked_boundary_rays_keep_a_depth_difference() {
    let (rho, phi, ell) = (plastic(), (1.0 + 5.0_f64.sqrt()) / 2.0, 1.7);
    // Both landmarks recede on one marked bearing: d(n) = a + n ℓ log m.
    let depth = |a: f64, m: f64, n: i32| a + f64::from(n) * ell * m.ln();
    let radius = |d: f64| (d / (2.0 * ell)).tanh();
    let factor = |d: f64| (1.0 - radius(d)) / (1.0 + radius(d));
    let (a1, a2) = (1.0, 0.3);
    let pair = |m1: f64, m2: f64, n: i32| (depth(a1, m1, n), depth(a2, m2, n));

    for n in [0, 5, 20] {
        let (d1, d2) = pair(rho, phi, n);
        for d in [d1, d2] {
            assert!((factor(d) / (-d / ell).exp() - 1.0).abs() < 1e-12);
        }
        let gap = -ell * (factor(d1) / factor(d2)).ln();
        assert!((gap - (d1 - d2)).abs() < 1e-12);
    }
    // Same bearing, nearly the same coordinate, very different depths.
    let (d1, d2) = pair(rho, phi, 20);
    assert!((radius(d1) - radius(d2)).abs() < 0.01 && d1 - d2 < -6.0);

    // Two synchronized reads separate each slope log m from its intercept a.
    let fit = |m: f64, a: f64| {
        let [early, late] = [2, 7].map(|n| factor(depth(a, m, n)).ln());
        let slope = (early - late) / 5.0;
        (slope, -ell * (early + 2.0 * slope))
    };
    for (m, a) in [(rho, a1), (phi, a2)] {
        let (slope, intercept) = fit(m, a);
        assert!((slope - m.ln()).abs() < 1e-12 && (intercept - a).abs() < 1e-12);
    }

    // A common rescaling cannot hold both: their ratio grows by φ/ρ every tick.
    // Near the sphere 1 − r cancels in f64, so h carries relative error ≈ 2⁻⁵³/(1 − r).
    let tol = 1e-6;
    let ratio = |n: i32| {
        let (d1, d2) = pair(rho, phi, n);
        factor(d1) / factor(d2)
    };
    for n in [0, 10, 39] {
        assert!((ratio(n + 1) / ratio(n) - phi / rho).abs() < tol);
    }
    assert!(ratio(0) < 1.0 && ratio(40) > 1000.0);
    // Rescaling each by its own supplied rate keeps the calibrated offset;
    // supplying the wrong rate drifts, so the rate is not inferred.
    for n in [0, 20, 40] {
        let (d1, d2) = pair(rho, phi, n);
        let own = [rho.powi(n) * factor(d1), phi.powi(n) * factor(d2)];
        assert!((own[0] / (-a1 / ell).exp() - 1.0).abs() < tol);
        assert!((own[1] / (-a2 / ell).exp() - 1.0).abs() < tol);
    }
    let (_, d2) = pair(rho, phi, 40);
    assert!(rho.powi(40) * factor(d2) < 1e-3 * (-a2 / ell).exp());
    // Same-rate control: one common rescaling keeps both offsets.
    for n in [0, 20, 40] {
        let (d1, d2) = pair(rho, rho, n);
        let common = rho.powi(n);
        assert!((common * factor(d1) / (-a1 / ell).exp() - 1.0).abs() < tol);
        assert!((common * factor(d2) / (-a2 / ell).exp() - 1.0).abs() < tol);
    }

    // Bounded reads with absolute error ε in h.
    let eps = 1e-3;
    let read = |d: f64| [(factor(d) - eps).max(0.0), factor(d) + eps];
    for (n, sign) in [(0, 1.0), (5, -1.0)] {
        let (d1, d2) = pair(rho, phi, n);
        let gap = depth_gap(ell, read(d1), read(d2)).unwrap();
        assert!(gap[0] <= d1 - d2 && d1 - d2 <= gap[1]);
        assert_eq!(gap_sign(Some(gap)), Some(sign));
    }
    // Equal rates keep the gap but the interval widens as h shrinks.
    let widths = [0, 10].map(|n| {
        let (d1, d2) = pair(rho, rho, n);
        let gap = depth_gap(ell, read(d1), read(d2)).unwrap();
        assert!(gap[0] <= d1 - d2 && d1 - d2 <= gap[1]);
        gap[1] - gap[0]
    });
    assert!(widths[1] > 10.0 * widths[0]);
    // Touching threshold: a lower endpoint of exactly zero leaves the sign open.
    let touching = depth_gap(ell, [0.2, 0.25], [0.25, 0.3]);
    assert_eq!(touching.map(|[lo, _]| lo), Some(0.0));
    assert_eq!(gap_sign(touching), None);
    assert_eq!(
        gap_sign(depth_gap(ell, [0.2, 0.25], [0.26, 0.3])),
        Some(1.0)
    );
    // Near the boundary the golden landmark's error interval reaches zero: no finite gap.
    let (d1, d2) = pair(rho, phi, 20);
    assert!(factor(d2) < eps && read(d2)[0] == 0.0);
    assert_eq!(depth_gap(ell, read(d1), read(d2)), None);
    assert_eq!(gap_sign(depth_gap(ell, read(d1), read(d2))), None);
}
