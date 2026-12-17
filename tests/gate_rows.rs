//! Whole numbers of a law seen through three readings and admitted by a gate on the rest,
//! in a box of readings: spacing and sheets beside the lattice that sees every reading.
//! Replay: `cargo test --test gate_rows -- --nocapture`.
use std::array::from_fn;
use std::f64::consts::{PI, TAU};

const SQUEEZES: [[f64; 3]; 6] = [
    [1., 1., 1.],
    [2., 1., 0.5],
    [0.5, 2., 1.],
    [1., 3., 1. / 3.],
    [2., 2., 0.25],
    [0.25, 2., 2.],
];

/// Row `k` reads coordinate `k` of a whole number from its readings; `slope[i]` is the
/// law's derivative at root `i`.
fn invert<const D: usize>(roots: [f64; D]) -> ([[f64; D]; D], [f64; D]) {
    let others = |i: usize| {
        roots
            .into_iter()
            .enumerate()
            .filter(move |&(j, _)| j != i)
            .map(|(_, r)| r)
    };
    let slope: [f64; D] = from_fn(|i| others(i).map(|r| roots[i] - r).product());
    // Column `i`: the polynomial that is one at root `i` and zero at the others.
    let columns: [[f64; D]; D] = from_fn(|i| {
        let mut poly = [0.; D];
        poly[0] = 1. / slope[i];
        for r in others(i) {
            for k in (1..D).rev() {
                poly[k] = poly[k - 1] - r * poly[k];
            }
            poly[0] *= -r;
        }
        poly
    });
    (from_fn(|k| from_fn(|i| columns[i][k])), slope)
}

/// The readings of every whole number `m0 + m1 t + ...` whose reading `i` lies within
/// `half[i]` of zero.
fn admitted<const D: usize>(roots: [f64; D], half: [f64; D]) -> Vec<[f64; D]> {
    let (inverse, _) = invert(roots);
    let bound: [i64; D] =
        from_fn(|k| (0..D).map(|i| inverse[k][i].abs() * half[i]).sum::<f64>() as i64 + 1);
    let power: [[f64; D]; D] = from_fn(|i| from_fn(|k| roots[i].powi(k as i32)));
    let low = bound.map(|b| -b);
    let mut m = low;
    let mut out = Vec::new();
    loop {
        let tail: [f64; D] = from_fn(|i| (1..D).map(|k| m[k] as f64 * power[i][k]).sum());
        let mut m0 = (-half[D - 1] - tail[D - 1]).ceil();
        while m0 + tail[D - 1] < half[D - 1] {
            let x = tail.map(|t| m0 + t);
            if x.iter().zip(half).take(D - 1).all(|(x, h)| x.abs() < h) {
                out.push(x);
            }
            m0 += 1.;
        }
        let Some(k) = (1..D).find(|&k| m[k] < bound[k]) else {
            return out;
        };
        m[k] += 1;
        m[1..k].copy_from_slice(&low[1..k]);
    }
}

struct Row {
    closest: f64,
    twentieth: f64,
    sheet: f64,
    direct: f64,
    cycles: f64,
}

struct Study {
    dots: usize,
    floor: f64,
    least: f64,
    rows: [Row; 6],
}

/// About `count` whole numbers in a cube of the first three readings, every further
/// reading in a gate one unit wide. Lengths are in ideal spacings.
fn study<const D: usize>(roots: [f64; D], count: f64) -> Study {
    let (_, slope) = invert(roots);
    let room = slope.iter().product::<f64>().abs().sqrt();
    let spacing = room.cbrt();
    let side = (count * room).cbrt();
    let half: [f64; D] = from_fn(|i| if i < 3 { side / 2. } else { 0.5 });
    let dots = admitted(roots, half);
    // Candidate differences only: restrict visible coordinates to the centred box,
    // not its full difference box. No pair of admitted endpoints is required here.
    let least = admitted(roots, from_fn(|i| if i < 3 { side / 2. } else { 1. }))
        .iter()
        .filter(|x| x[3..].iter().all(|h| h.abs() < 1.))
        .map(|x| x[..3].iter().product::<f64>().abs())
        .filter(|&p| p > 1e-9)
        .fold(f64::INFINITY, f64::min);
    let rows = SQUEEZES.map(|s| {
        let length = |x: &[f64; D]| (0..3).map(|i| (s[i] * x[i]).powi(2)).sum::<f64>().sqrt();
        let reach = 1.5 * spacing;
        let mut steps = admitted(roots, from_fn(|i| if i < 3 { reach / s[i] } else { 1. }));
        steps.retain(|x| length(x) > 1e-9);
        steps.sort_by(|a, b| length(a).total_cmp(&length(b)));
        let mut near: Vec<f64> = dots
            .iter()
            .map(|x| {
                let fits = |d: &&[f64; D]| {
                    (0..D).all(|i| {
                        let y = x[i] + d[i];
                        if i < 3 {
                            y.abs() < half[i]
                        } else {
                            (-0.5..0.5).contains(&y)
                        }
                    })
                };
                steps.iter().find(fits).map_or(reach, length) / spacing
            })
            .collect();
        near.sort_by(f64::total_cmp);
        // Select a dual wave by its uniform-gate sinc prediction. The finite sum
        // below measures only that wave, not the maximum over finite-sample waves.
        let band: [f64; D] =
            from_fn(|i| slope[i].abs() * if i < 3 { 1.25 * s[i] / spacing } else { 1. });
        let (sheet, wave, cycles) = admitted(roots, band)
            .into_iter()
            .filter_map(|x| {
                let wave: [f64; D] = from_fn(|i| x[i] / slope[i]);
                let cycles = (0..3).map(|i| (wave[i] / s[i]).powi(2)).sum::<f64>().sqrt() * spacing;
                let sheet: f64 = wave[3..]
                    .iter()
                    .map(|h| ((PI * h).sin() / (PI * h)).powi(2))
                    .product();
                (0.75..=1.25)
                    .contains(&cycles)
                    .then_some((sheet, wave, cycles))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("a wave in the band");
        let mut phases: Vec<(f64, f64)> = dots
            .iter()
            .map(|x| (length(x), TAU * (0..3).map(|i| wave[i] * x[i]).sum::<f64>()))
            .collect();
        phases.select_nth_unstable_by(1024, |a, b| a.0.total_cmp(&b.0));
        let (re, im) = phases[..1024]
            .iter()
            .fold((0., 0.), |(re, im), (_, p)| (re + p.cos(), im + p.sin()));
        Row {
            closest: near[0],
            twentieth: near[near.len() / 20],
            sheet,
            direct: (re * re + im * im) / 1024_f64.powi(2),
            cycles,
        }
    });
    Study {
        dots: dots.len(),
        floor: 3_f64.sqrt() / spacing,
        least: 3_f64.sqrt() * least.cbrt() / spacing,
        rows,
    }
}

/// `x^4 - x^3 - 3x^2 + x + 1 = (x^2 - phi x - 1)(x^2 + x/phi - 1)`, greatest root first.
fn quartic() -> [f64; 4] {
    let phi = (1. + 5_f64.sqrt()) / 2.;
    let root = |g: f64, sign: f64| (g + sign * (g * g + 4.).sqrt()) / 2.;
    [
        root(phi, 1.),
        root(-1. / phi, 1.),
        root(phi, -1.),
        root(-1. / phi, -1.),
    ]
}

/// `t^3 + t^2 - 2t - 1`, greatest root first.
fn heptagon() -> [f64; 3] {
    from_fn(|m| 2. * (TAU * (m + 1) as f64 / 7.).cos())
}

const PLACES: [[f64; 3]; 3] = [[0.5, 0.5, 0.5], [0.25, 0.995, 0.5], [0.75, 0.5, 0.02]];
const WINDOWS: [f64; 3] = [1.25, 2.5, 5.];

/// Three shares to the unit ball: longitude, equal-area height, equal-volume radius.
fn ball(u: [f64; 3]) -> [f64; 3] {
    let (h, r) = (2. * u[1] - 1., u[2].cbrt());
    let rho = r * (1. - h * h).sqrt();
    [rho * (TAU * u[0]).cos(), rho * (TAU * u[0]).sin(), r * h]
}

struct Bent {
    members: f64,
    flat: f64,
    ball: f64,
    cycles: f64,
}

/// The same dots and the same weights before and after the ball chart, at each place and
/// window: a Gaussian of `window` ideal spacings, cut off at four widths in the ball.
/// Maximize the post-chart sum in the carried band of 0.75–1.25 cycles per spacing;
/// for the gated set the enumerated dual waves also have absolute hidden frequency ≤ 1.
fn bent<const D: usize>(roots: [f64; D], count: f64) -> [[Bent; 3]; 3] {
    let (_, slope) = invert(roots);
    let side = (count * slope.iter().product::<f64>().abs().sqrt()).cbrt();
    let dots = admitted(roots, from_fn(|i| if i < 3 { side / 2. } else { 0.5 }));
    let pitch = (2. * TAU / 3. / dots.len() as f64).cbrt();
    let chart = |x: [f64; 3]| ball(x.map(|x| x / side + 0.5));
    let positions: Vec<[f64; 3]> = dots.iter().map(|x| chart(from_fn(|i| x[i]))).collect();
    let norm = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    PLACES.map(|place| {
        let at: [f64; 3] = place.map(|u| (u - 0.5) * side);
        let centre = chart(at);
        // Column `i`: how the ball position moves per unit of reading `i`.
        let column: [[f64; 3]; 3] = from_fn(|i| {
            let step = |e: f64| {
                let mut x = at;
                x[i] += e;
                chart(x)
            };
            let (a, b) = (step(1e-4), step(-1e-4));
            from_fn(|j| (a[j] - b[j]) / 2e-4)
        });
        let dual = [
            cross(column[1], column[2]),
            cross(column[2], column[0]),
            cross(column[0], column[1]),
        ];
        let volume: f64 = (0..3).map(|j| column[0][j] * dual[0][j]).sum();
        let band: [f64; D] = from_fn(|i| {
            slope[i].abs()
                * if i < 3 {
                    1.25 * norm(column[i]) / pitch
                } else {
                    1.
                }
        });
        let waves: Vec<([f64; D], [f64; 3], f64)> = admitted(roots, band)
            .into_iter()
            .filter_map(|x| {
                let wave: [f64; D] = from_fn(|i| x[i] / slope[i]);
                let carried: [f64; 3] =
                    from_fn(|j| (0..3).map(|i| wave[i] * dual[i][j]).sum::<f64>() / volume);
                let cycles = norm(carried) * pitch;
                (0.75..=1.25)
                    .contains(&cycles)
                    .then_some((wave, carried, cycles))
            })
            .collect();
        WINDOWS.map(|window| {
            let width = window * pitch;
            let near: Vec<(f64, &[f64; D], [f64; 3])> = dots
                .iter()
                .zip(&positions)
                .filter_map(|(x, q)| {
                    let d: [f64; 3] = from_fn(|j| q[j] - centre[j]);
                    let far = d.iter().map(|d| d * d).sum::<f64>() / (width * width);
                    (far < 16.).then(|| ((-far / 2.).exp(), x, d))
                })
                .collect();
            let total: f64 = near.iter().map(|n| n.0).sum();
            let squares: f64 = near.iter().map(|n| n.0 * n.0).sum();
            let strength = |phase: &dyn Fn(&[f64; D], &[f64; 3]) -> f64| {
                let (re, im) = near.iter().fold((0., 0.), |(re, im), (w, x, d)| {
                    let p = TAU * phase(x, d);
                    (re + w * p.cos(), im + w * p.sin())
                });
                (re * re + im * im) / (total * total)
            };
            waves
                .iter()
                .map(|(wave, carried, cycles)| Bent {
                    members: total * total / squares,
                    flat: strength(&|x, _| (0..3).map(|i| wave[i] * x[i]).sum()),
                    ball: strength(&|_, d| (0..3).map(|j| carried[j] * d[j]).sum()),
                    cycles: *cycles,
                })
                .max_by(|a, b| a.ball.total_cmp(&b.ball))
                .expect("a wave in the band")
        })
    })
}

#[test]
fn one_hidden_reading_keeps_the_sheets_and_costs_spacing() {
    let phi = (1. + 5_f64.sqrt()) / 2.;
    let (quartic, heptagon) = (quartic(), heptagon());
    for count in [4181., 131_072.] {
        let gate = study(quartic, 1.03 * count);
        let lattice = study(heptagon, 1.03 * count);
        println!(
            "gate {} dots, floor {:.4}, restricted candidate minimum {:.4}; lattice {} dots, floor {:.4}, restricted candidate minimum {:.4}",
            gate.dots, gate.floor, gate.least, lattice.dots, lattice.floor, lattice.least
        );
        for study in [&gate, &lattice] {
            assert!(study.dots as f64 >= count && (study.dots as f64) < 1.04 * count);
            assert!(study.least >= study.floor - 1e-9 && study.least < study.floor + 0.004);
        }
        assert!((gate.floor - 0.5779).abs() < 1e-4 && (lattice.floor - 0.9054).abs() < 1e-4);
        for (s, (g, l)) in SQUEEZES.iter().zip(gate.rows.iter().zip(&lattice.rows)) {
            println!(
                "  squeeze {s:.3?}: gate closest {:.3} twentieth {:.3} predicted {:.3} measured {:.3} at {:.3}; lattice closest {:.3} twentieth {:.3} predicted {:.3} measured {:.3} at {:.3}",
                g.closest,
                g.twentieth,
                g.sheet,
                g.direct,
                g.cycles,
                l.closest,
                l.twentieth,
                l.sheet,
                l.direct,
                l.cycles
            );
            assert!((0.64..0.85).contains(&g.closest) && (0.90..0.98).contains(&l.closest));
            assert!(g.closest <= g.twentieth && l.closest <= l.twentieth);
            assert!((0.85..0.96).contains(&g.direct) && (g.sheet - g.direct).abs() < 0.004);
            assert!(l.sheet == 1. && l.direct > 0.999);
        }
    }
    // Readings one and three agree on golden's whole numbers, as do two and four. Every dot
    // therefore sits on a chain along readings one and three, and the chains stand over a
    // plane lattice: golden's own whole numbers p, read as (p, its conjugate).
    let mut golden = 0;
    for x in admitted(quartic, [24., 24., 24., 0.5]) {
        let p = (x[0] - x[2]) / (quartic[0] - quartic[2]);
        let q = (x[1] - x[3]) / (quartic[1] - quartic[3]);
        let b = (p - q) / 5_f64.sqrt();
        let a = p - b * phi;
        assert!((a - a.round()).abs() < 1e-9 && (b - b.round()).abs() < 1e-9);
        golden += usize::from(p.abs() < 1e-9);
    }
    println!("golden labels among them: {golden}");
    assert!(golden.abs_diff(21) <= 1, "48 / sqrt(5) is 21.5");
}

#[test]
fn the_ball_chart_fades_a_sheet_as_the_window_grows() {
    for count in [4181., 131_072.] {
        let gate = bent(quartic(), 1.03 * count);
        let lattice = bent(heptagon(), 1.03 * count);
        for (p, place) in PLACES.iter().enumerate() {
            for (w, window) in WINDOWS.iter().enumerate() {
                let (g, l) = (&gate[p][w], &lattice[p][w]);
                println!(
                    "{count} place {place:?} window {window}: gate {:.0} members flat {:.3} ball {:.3} at {:.3}; lattice {:.0} members flat {:.3} ball {:.3} at {:.3}",
                    g.members, g.flat, g.ball, g.cycles, l.members, l.flat, l.ball, l.cycles
                );
                assert!((l.flat - 1.).abs() < 1e-9);
            }
            for set in [&gate, &lattice] {
                assert!(set[p][0].ball > set[p][1].ball && set[p][1].ball > set[p][2].ball);
            }
        }
        // Mid-radius on the equator, widths 1.25 and 2.5: the gated set falls by about what
        // the lattice does.
        for w in 0..2 {
            let fall = gate[0][w].ball / gate[0][w].flat / lattice[0][w].ball;
            assert!((0.8..1.25).contains(&fall), "{fall}");
        }
        if count > 1e5 {
            let after = |set: &[[Bent; 3]; 3]| [0, 1, 2].map(|w| set[0][w].ball);
            let [a, b, c] = after(&lattice);
            assert!((0.82..0.86).contains(&a) && (0.28..0.32).contains(&b) && c < 0.04);
            let [a, b, c] = after(&gate);
            assert!((0.55..0.61).contains(&a) && (0.18..0.22).contains(&b) && c < 0.03);
        }
    }
}
