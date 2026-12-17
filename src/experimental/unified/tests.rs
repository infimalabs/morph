use super::*;
use std::vec;
use std::vec::Vec;

mod history;
use history::{algebra_trace, centered, folded_history, times_y, trace_gram, whole_trace};

const PLASTIC: f64 = 1.324_717_957_244_746;

fn value(law: &UnifiedLaw, y: f64) -> [f64; 2] {
    let [t2, t1, t0] = law.trace();
    [((y + t2) * y + t1) * y + t0, (3.0 * y + 2.0 * t2) * y + t1]
}

/// Laws across the quadrant `a > −3`, `b < 3` where the rest is read.
fn quadrant() -> impl Iterator<Item = UnifiedLaw> {
    const INSIDE: [f64; 10] = [-2.9, -2.0, -0.5, 0.0, 0.3, 1.0, 2.0, 3.0, 7.5, 40.0];
    INSIDE
        .into_iter()
        .flat_map(|a| INSIDE.map(|below| UnifiedLaw::new(a, -below).unwrap()))
}

#[test]
fn identities_hold_exactly_at_whole_coefficients() {
    for a in -6..=6 {
        for b in -6..=6 {
            let law = UnifiedLaw::new(f64::from(a), f64::from(b)).unwrap();
            let [at_two, slope_at_two] = value(&law, 2.0);
            assert_eq!(at_two, -f64::from((a + b) * (a + b)));
            assert_eq!(value(&law, -2.0)[0], -f64::from((a - b - 2) * (a - b - 2)));
            assert_eq!(slope_at_two, f64::from((a + 3) * (3 - b)));
            assert_eq!(law.reversed().trace(), law.trace());
            let [h2, h1, h0] = law.hessian();
            assert_eq!(h2 + h1 + h0, slope_at_two - at_two);
        }
    }
}

#[test]
fn folded_history_is_six_words_read_back_from_six_top_coefficients() {
    let units = (0..6).map(|k| {
        let mut slots = [[0; 3]; 2];
        slots[k / 3][k % 3] = 1;
        slots
    });
    let starts: Vec<_> = units
        .chain([[[2, 0, 0], [0, 1, 0]], [[3, -5, 1], [-7, 4, 9]]])
        .collect();
    let mut repeated = 0;
    for a in -6..=6 {
        for b in -6..=6 {
            let t @ [ta, tb, tc] = whole_trace(a, b);
            let law = crate::cubic::discriminant([-1, b, a]).unwrap();
            let trace = crate::cubic::discriminant([tc, tb, ta]).unwrap();
            assert_eq!(trace, (a + b) * (a + b) * law, "{a}, {b}");
            repeated += usize::from(trace == 0);
            // L_{a,b} L_{−b,−a}, the sextic the top-coefficient tape obeys.
            let mut sextic = [0; 7];
            for (i, x) in [-1, b, a, 1].into_iter().enumerate() {
                for (j, z) in [-1, -a, -b, 1].into_iter().enumerate() {
                    sextic[i + j] += x * z;
                }
            }
            for &slots in &starts {
                let history = folded_history(slots, t, 14);
                let tape: Vec<i128> = history.iter().map(|s| s[2]).collect();
                for w in tape.windows(7) {
                    assert_eq!(w.iter().zip(sextic).map(|(c, k)| c * k).sum::<i128>(), 0);
                }
                for n in 2..history.len() - 3 {
                    for slot in [n, n + 1] {
                        let [m0, m1, m2] = centered(tape[slot - 2..=slot + 2].try_into().unwrap());
                        let read = [m2 + ta * m1 + tb * m0, m1 + ta * m0, m0];
                        assert_eq!(read, history[slot], "{a}, {b}, {slots:?}, {slot}");
                    }
                }
            }
        }
    }
    // The balance line b = −a, which also holds every repeated root of the law.
    assert_eq!(repeated, 13);
}

#[test]
fn folded_history_trace_reader_pays_the_trace_discriminant_squared() {
    for a in -6..=6 {
        for b in -6..=6 {
            let t @ [ta, tb, tc] = whole_trace(a, b);
            let gram = trace_gram(t);
            let [[g00, g01, g02], [g10, g11, g12], [g20, g21, g22]] = gram;
            let det = g00 * (g11 * g22 - g12 * g21) - g01 * (g10 * g22 - g12 * g20)
                + g02 * (g10 * g21 - g11 * g20);
            assert_eq!(
                det,
                crate::cubic::discriminant([tc, tb, ta]).unwrap(),
                "{a}, {b}"
            );
            let history = folded_history([[1, -2, 3], [4, 0, -1]], t, 12);
            let reads: Vec<i128> = history.iter().map(|&s| algebra_trace(s, t)).collect();
            for n in 2..history.len() - 2 {
                let s = history[n];
                let gs = gram.map(|row| row.iter().zip(s).map(|(g, x)| g * x).sum::<i128>());
                assert_eq!(centered(reads[n - 2..=n + 2].try_into().unwrap()), gs);
            }
        }
    }
    // A repeated root hides (y − 2)(y − 3) at (−4, 4) exactly, at every tick.
    let t = whole_trace(-4, 4);
    for slots in [[[6, -5, 1], [0; 3]], [[0; 3], [6, -5, 1]]] {
        let history = folded_history(slots, t, 40);
        assert!(history.iter().all(|&s| algebra_trace(s, t) == 0));
        assert!(history.iter().any(|s| s[2] != 0));
    }
    // Plastic: the trace discriminant is −23 and g = 3 − 5y + y² is
    // invisible modulo 23 in either slot, while the top coefficient reads it.
    let t = whole_trace(0, -1);
    assert_eq!(t, [1, -4, -5]);
    let gram = trace_gram(t);
    assert_eq!(gram, [[3, -1, 9], [-1, 9, 2], [9, 2, 29]]);
    let g = [3, -5, 1];
    assert_eq!(
        gram.map(|row| row.iter().zip(g).map(|(x, y)| x * y).sum::<i128>()),
        [23, -46, 46]
    );
    let yg = times_y(g, t);
    assert!(
        (0..3).all(|i| (yg[i] + 6 * g[i]) % 23 == 0),
        "y g ≡ −6 g mod 23"
    );
    for slots in [[g, [0; 3]], [[0; 3], g]] {
        let history = folded_history(slots, t, 60);
        assert!(history.iter().all(|&s| algebra_trace(s, t) % 23 == 0));
        assert!(history.iter().any(|s| s[2] % 23 != 0));
    }
}

#[test]
fn trace_roots_are_root_plus_inverse() {
    // Every positive root r of the law gives T(r + 1/r) = 0.
    for law in quadrant() {
        let rest = law.rest().unwrap();
        let x = rest.root;
        assert!(law.at(x).abs() <= 1e-9 * (1.0 + x * x * x), "{law:?}");
        let [t, slope] = value(&law, x + 1.0 / x);
        assert!(t.abs() <= 1e-9 * slope.abs().max(1.0), "{law:?}");
        assert_eq!(law.reversed().rest().unwrap().trace, rest.trace);
    }
}

#[test]
fn every_finite_law_has_its_own_root_on_the_side_its_value_at_unity_says() {
    for law in quadrant() {
        assert_eq!(law.own_root(), law.rest().unwrap().root, "{law:?}");
    }
    // Outside the quadrant: the heptagon's rests squared, those
    // inverted, and its rests less one.
    let seventh = |m: f64| 2.0 * (core::f64::consts::TAU * m / 7.0).cos();
    for (coefficients, root) in [
        ([-5.0, 6.0], seventh(2.0).powi(2)),
        ([-6.0, 5.0], seventh(2.0).powi(-2)),
        ([4.0, 3.0], seventh(1.0) - 1.0),
    ] {
        let law = UnifiedLaw::new(coefficients[0], coefficients[1]).unwrap();
        assert_eq!(law.rest(), None);
        let own = law.own_root();
        assert!((own - root).abs() < 1e-14, "{coefficients:?} {own}");
    }
    for a in -16..=16 {
        for b in -16..=16 {
            let (a, b) = (f64::from(a) / 2.0, f64::from(b) / 2.0);
            let law = UnifiedLaw::new(a, b).unwrap();
            let root = law.own_root();
            assert_eq!(root > 1.0, a + b < 0.0, "{law:?}");
            assert_eq!(root < 1.0, a + b > 0.0, "{law:?}");
            assert!(root > 0.0, "{law:?}");
            assert!(law.at(root).abs() <= 1e-9 * (1.0 + root.powi(3)), "{law:?}");
        }
    }
    let huge = UnifiedLaw::new(-1e300, -1e300).unwrap();
    assert!(huge.own_root().is_finite());
}

#[test]
fn own_root_keeps_the_rounded_bound_and_the_rest_read_through_the_trace() {
    // For x³ − s x² − 1 the root satisfies x − s = 1/x².
    // Its excess over s is far less than half a unit in the last place.
    for size in [9e307, f64::MAX] {
        assert_eq!(UnifiedLaw::new(-size, 0.0).unwrap().own_root(), size);
        let inverse = UnifiedLaw::new(0.0, size).unwrap().own_root();
        assert!((inverse * size - 1.0).abs() <= f64::EPSILON);
    }
    let near = UnifiedLaw::new(1.0, -1.00000001).unwrap();
    assert!(near.at(1.0) < 0.0);
    assert_eq!(near.rest().unwrap().root, 1.0);
    assert_eq!(near.own_root(), 1.0);
}

#[test]
fn a_forward_drive_alone_reduces_to_the_forward_trace() {
    for drive in [-2.5, -1.0, 0.0, 0.75, 1.0, 2.0, core::f64::consts::PI] {
        let law = UnifiedLaw::forward(drive).unwrap();
        assert_eq!(law.coefficients(), [0.0, -drive]);
        let [t2, t1, t0] = law.trace();
        assert_eq!([t2, t1], [drive, -(drive + 3.0)]);
        let constant = drive * drive + 2.0 * drive + 2.0;
        assert!((t0 + constant).abs() <= 1e-14 * (drive * drive + 2.0));
        assert_eq!(law.reversed(), UnifiedLaw::reciprocal(drive).unwrap());
    }
}

#[test]
fn the_heptagon_law_takes_its_own_coefficients_and_reverses_to_inverse_rests() {
    let law = UnifiedLaw::new(1.0, -2.0).unwrap();
    assert_eq!(law.coefficients(), [1.0, -2.0]);
    for x in -4_i32..=4 {
        let whole = x * x * x + x * x - 2 * x - 1;
        assert_eq!(law.at(f64::from(x)), f64::from(whole), "{x}");
    }
    let reversed = law.reversed();
    assert_eq!(reversed.coefficients(), [2.0, -1.0]);
    // The drives (1, 2) become (2, 1). Their sum and product
    // survive the fold, but their difference picks the other root.
    assert_eq!(law.trace(), [3.0, -4.0, -13.0]);
    assert_eq!(reversed.trace(), law.trace());
    assert_eq!((law.at(1.0), reversed.at(1.0)), (-1.0, 1.0));
    let (high, low) = (law.rest().unwrap(), reversed.rest().unwrap());
    assert_eq!(high.pair, [high.root, low.root]);
    assert!(high.root > 1.0 && low.root < 1.0);
    for rest in law.cyclic_rests().unwrap() {
        assert!(law.at(rest).abs() < 1e-13, "{rest}");
        assert!(reversed.at(1.0 / rest).abs() < 1e-13, "{rest}");
    }
}

#[test]
fn plastic_rests_are_read_by_the_sign_of_the_law_at_unity() {
    let forward = UnifiedLaw::forward(1.0).unwrap().rest().unwrap();
    let reciprocal = UnifiedLaw::reciprocal(1.0).unwrap().rest().unwrap();
    assert_eq!(forward.trace, reciprocal.trace);
    assert_eq!(forward.pair, reciprocal.pair);
    assert!((forward.trace - (PLASTIC + 1.0 / PLASTIC)).abs() < 1e-14);
    assert!((forward.root - PLASTIC).abs() < 1e-14);
    assert!((reciprocal.root - 1.0 / PLASTIC).abs() < 1e-14);
}

#[test]
fn entry_from_unity_lands_exactly_then_descends() {
    for law in quadrant() {
        let [a, b] = law.coefficients();
        let rest = law.rest().unwrap();
        let landing = law.tick(2.0).unwrap();
        let exact = 2.0 + (a + b) * (a + b) / ((a + 3.0) * (3.0 - b));
        assert!((landing - exact).abs() <= 1e-9 * exact, "{law:?}");
        assert!(landing >= rest.trace - 1e-12, "{law:?}");
        let mut y = landing;
        let mut ticks = 0;
        while let Some(next) = law.tick(y).filter(|&next| next < y) {
            assert!(next >= rest.trace - 1e-12 * rest.trace, "{law:?}");
            y = next;
            ticks += 1;
            assert!(ticks < 200, "{law:?}");
        }
        assert!((y - rest.trace).abs() <= 1e-12 * rest.trace, "{law:?}");
    }
}

#[test]
fn balance_line_rests_exactly_at_unity() {
    for a in [-2.999, -2.5, -1.0, 0.0, 0.7, 1.0, 4.2, 100.0] {
        let law = UnifiedLaw::new(a, -a).unwrap();
        assert_eq!(law.at(1.0), 0.0);
        let rest = law.rest().unwrap();
        assert_eq!((rest.trace, rest.pair, rest.root), (2.0, [1.0; 2], 1.0));
    }
}

#[test]
fn distance_from_unity_grows_with_the_value_at_unity() {
    let gap = 1e-4;
    for a in [-2.0, 0.0, 1.0, 3.0] {
        let slope = gap / (a + 3.0);
        let above = UnifiedLaw::new(a, -(a + gap)).unwrap().rest().unwrap();
        let below = UnifiedLaw::new(a + gap, -a).unwrap().rest().unwrap();
        let (above, below) = (above.root, below.root);
        assert!(((above - 1.0) / slope - 1.0).abs() < 1e-3, "{a}: {above}");
        assert!(((1.0 - below) / slope - 1.0).abs() < 1e-3, "{a}: {below}");
    }
}

#[test]
fn refusals() {
    assert_eq!(UnifiedLaw::new(f64::NAN, 0.0), None);
    assert_eq!(UnifiedLaw::new(0.0, f64::INFINITY), None);
    assert_eq!(UnifiedLaw::forward(f64::NEG_INFINITY), None);
    for [a, b] in [[-3.0, -1.0], [1.0, 3.0], [-4.0, 4.0], [-5.0, -2.0]] {
        assert_eq!(UnifiedLaw::new(a, b).unwrap().rest(), None, "{a}, {b}");
    }
    // T = y³ − 3y − 2 at zero coefficients has T′(1) = 0.
    assert_eq!(UnifiedLaw::new(0.0, 0.0).unwrap().tick(1.0), None);
    assert_eq!(UnifiedLaw::new(0.0, -1.0).unwrap().tick(f64::MAX), None);
    for y in [1.999, -2.0, f64::NAN, f64::INFINITY, f64::MAX] {
        assert_eq!(unfold(y), None, "{y}");
    }
    assert_eq!(unfold(2.0), Some([1.0, 1.0]));
}

fn margin(law: &UnifiedLaw, x: f64) -> f64 {
    let [a, b] = law.coefficients();
    (3.0 * x + 2.0 * a) * x + b
}

fn residual(law: &UnifiedLaw, x: f64) -> f64 {
    let [a, b] = law.coefficients();
    law.at(x).abs()
        / (x * x * x)
            .abs()
            .max(a.abs() * x * x)
            .max(b.abs() * x.abs())
            .max(1.0)
}

#[test]
fn hessian_is_the_laguerre_radicand_and_reverses_with_the_law() {
    for a in -6..=6_i32 {
        for b in -6..=6_i32 {
            let law = UnifiedLaw::new(f64::from(a), f64::from(b)).unwrap();
            let [h2, h1, h0] = law.hessian();
            let [low, middle, high] = law.reversed().hessian();
            assert_eq!([h2, h1, h0], [high, middle, low]);
            let (big_p, big_q) = (a + 3, 3 - b);
            let norm = big_p * big_p - big_p * big_q + big_q * big_q;
            assert_eq!(h2 + h1 + h0, f64::from(norm));
            let d = crate::cubic::discriminant([-1, b, a]).unwrap();
            assert_eq!(h1 * h1 - 4.0 * h2 * h0, (-3 * d) as f64);
            for x in -4..=4 {
                let x = f64::from(x);
                let curvature = 6.0 * x + 2.0 * f64::from(a);
                let radicand = 4.0 * margin(&law, x).powi(2) - 6.0 * law.at(x) * curvature;
                assert_eq!(radicand, 4.0 * ((h2 * x + h1) * x + h0), "{a}, {b}, {x}");
            }
        }
    }
}

#[test]
fn hessian_is_the_squared_margin_at_every_rest() {
    let line = [-2.5, 0.0, 1.0, 1.5, 4.0].map(|a| UnifiedLaw::new(a, a - 3.0).unwrap());
    let rests = quadrant().map(|law| (law, law.rest().unwrap().root)).chain(
        line.into_iter()
            .flat_map(|law| law.cyclic_rests().unwrap().map(|x| (law, x))),
    );
    for (law, x) in rests {
        let [h2, h1, h0] = law.hessian();
        let squared = margin(&law, x).powi(2);
        assert!(
            ((h2 * x + h1) * x + h0 - squared).abs() <= 1e-10 * squared,
            "{law:?} {x}"
        );
    }
}

#[test]
fn laguerre_tick_is_its_own_mirror() {
    const LEVELS: [f64; 13] = [
        -35.0, -10.0, -4.0, -2.9, -2.0, -0.5, 0.0, 0.3, 1.0, 2.0, 3.0, 7.5, 40.0,
    ];
    let mut both = 0;
    for a in LEVELS {
        for below in LEVELS {
            let law = UnifiedLaw::new(a, -below).unwrap();
            for x in [0.01, 0.3, 1.0, 1.7, 5.0, 80.0] {
                match (law.laguerre(x), law.reversed().laguerre(1.0 / x)) {
                    (Some(next), Some(mirror)) => {
                        assert!((next * mirror - 1.0).abs() < 1e-9, "{law:?} {x}");
                        both += 1;
                    }
                    (None, None) => {}
                    other => panic!("{law:?} {x}: {other:?}"),
                }
            }
        }
    }
    assert!(both > 800, "{both}");
    // One tick from unity takes plastic within 10⁻³; the reciprocal law
    // lands on the reciprocal.
    let forward = UnifiedLaw::forward(1.0).unwrap().laguerre(1.0).unwrap();
    let reciprocal = UnifiedLaw::reciprocal(1.0).unwrap().laguerre(1.0).unwrap();
    assert!((forward - (1.0 + 3.0 / (2.0 + 2.0 * 13.0_f64.sqrt()))).abs() < 1e-15);
    assert!((forward - PLASTIC).abs() < 1e-3);
    assert!((forward * reciprocal - 1.0).abs() < 1e-15);
}

#[test]
fn laguerre_unity_pole_and_reversed_zero() {
    let law = UnifiedLaw::new(-4.0, 3.0).unwrap();
    assert_eq!(law.laguerre(1.0), None);
    let reversed = law.reversed();
    let landing = reversed.laguerre(1.0).unwrap();
    assert_eq!(landing, 0.0);
    assert_eq!(reversed.laguerre(landing), None);
}

#[test]
fn laguerre_selects_opposite_outer_rests_under_reversal() {
    // Roots 1/8, 2 and 4; the reversal has roots 1/4, 1/2 and 8.
    let law = UnifiedLaw::new(-49.0 / 8.0, 35.0 / 4.0).unwrap();
    for (law, target) in [(law, 0.125), (law.reversed(), 8.0)] {
        let mut x = 1.0;
        for _ in 0..8 {
            x = law.laguerre(x).unwrap();
        }
        assert!((x - target).abs() < 1e-14, "{x}, {target}");
    }
}

#[test]
fn laguerre_from_unity_settles_across_the_coefficient_plane() {
    for a in (-40..=40).step_by(3) {
        for b in (-38..=40).step_by(3) {
            if (a, b) == (-3, 3) {
                continue;
            }
            let law = UnifiedLaw::new(f64::from(a), f64::from(b)).unwrap();
            let mut x = 1.0;
            for tick in 0.. {
                assert!(tick < 64, "{a}, {b}");
                let next = law.laguerre(x).unwrap();
                assert!(next > 0.0, "{a}, {b}");
                let settled = (next - x).abs() <= 4.0 * f64::EPSILON * x;
                x = next;
                if settled {
                    break;
                }
            }
            assert!(residual(&law, x) < 1e-15, "{a}, {b}: {x}");
        }
    }
}

#[test]
fn cyclic_line_rests_are_one_turn_orbit_in_closed_form() {
    use core::f64::consts::PI;
    // v = −1/(1 + u) read as uv + v + 1 = 0, which stays well conditioned
    // when a rest sits near the pole −1.
    let turns = |u: f64, v: f64| (u * v + v + 1.0).abs() <= 1e-14 * ((u * v).abs() + v.abs() + 1.0);
    let close = |x: f64, y: f64| (x - y).abs() <= 1e-14 * y.abs().max(1.0);
    for a in [
        -1e6, -7.25, -2.5, -1.0, 0.0, 0.1, 0.5, 1.0, 1.5, 2.0, 4.0, 5.5, 1e6,
    ] {
        let law = UnifiedLaw::new(a, a - 3.0).unwrap();
        let [x, y, z] = law.cyclic_rests().unwrap();
        assert!(x > 0.0 && (-1.0..0.0).contains(&y) && z < -1.0, "{a}");
        assert!(turns(x, y) && turns(y, z) && turns(z, x), "{a}");
        assert!(close(x * y * z, 1.0), "{a}");
        for rest in [x, y, z] {
            assert!(residual(&law, rest) < 1e-15, "{a}: {rest}");
        }
        if a > -3.0 && a < 6.0 {
            assert!(close(x, law.rest().unwrap().root), "{a}");
        }
        let [reversed, ..] = law.reversed().cyclic_rests().unwrap();
        assert!(close(x * reversed, 1.0), "{a}");
    }
    let cosines = |n: f64, ks: [f64; 3]| ks.map(|k| 2.0 * (k * PI / n).cos());
    let rests = |a: f64| UnifiedLaw::new(a, a - 3.0).unwrap().cyclic_rests().unwrap();
    for (found, expected) in [
        (rests(1.5), [1.0, -0.5, -2.0]),
        (rests(0.0), cosines(9.0, [1.0, 5.0, 7.0])),
        (rests(1.0), cosines(7.0, [2.0, 4.0, 6.0])),
    ] {
        assert!(
            found.iter().zip(expected).all(|(&f, e)| close(f, e)),
            "{found:?}"
        );
    }
    assert_eq!(UnifiedLaw::forward(1.0).unwrap().cyclic_rests(), None);
    assert_eq!(
        UnifiedLaw::new(1.5, -1.5 - 1e-9).unwrap().cyclic_rests(),
        None
    );
}

#[test]
fn landing_from_unity_is_a_rational_square_on_sixty_degree_triangles() {
    let mut triangles = 0;
    for big_p in 1..=50_i64 {
        for big_q in 1..=50_i64 {
            let norm = big_p * big_p - big_p * big_q + big_q * big_q;
            let Some(r) = (1..=50).find(|r| r * r == norm) else {
                continue;
            };
            let law = UnifiedLaw::new((big_p - 3) as f64, (3 - big_q) as f64).unwrap();
            let (top, bottom) = (2 * big_q - big_p + 2 * r, big_p + big_q + r);
            let exact = (top * top) as f64 / (bottom * bottom) as f64;
            let landing = law.laguerre(1.0).unwrap();
            assert!(
                landing.to_bits().abs_diff(exact.to_bits()) <= 4,
                "{big_p}, {big_q}: {landing} vs {exact}"
            );
            let reciprocal = (bottom * bottom) as f64 / (top * top) as f64;
            let mirror = law.reversed().laguerre(1.0).unwrap();
            assert!(mirror.to_bits().abs_diff(reciprocal.to_bits()) <= 4);
            triangles += 1;
        }
    }
    // The 50 equilateral pairs plus scaled (3, 8, 7) and (5, 8, 7)
    // triangles in both orders.
    assert!(triangles > 50, "{triangles}");
    let forward_five = UnifiedLaw::forward(5.0).unwrap().laguerre(1.0).unwrap();
    assert!((forward_five - 2.25).abs() <= 2.0 * f64::EPSILON * 2.25);
}

#[test]
fn unity_square_is_scale_invariant_but_its_signed_root_need_not_be_positive() {
    let scale = 2.0_f64.sqrt();
    let scaled = UnifiedLaw::new(3.0 * scale - 3.0, 3.0 - 8.0 * scale).unwrap();
    assert!(
        scaled
            .laguerre(1.0)
            .unwrap()
            .to_bits()
            .abs_diff(2.25_f64.to_bits())
            <= 4
    );
    // P=-3, Q=-8 gives r=7 and s=−1/4; the landing is positive.
    let signed = UnifiedLaw::new(-6.0, 11.0).unwrap();
    assert_eq!(signed.laguerre(1.0), Some(0.0625));
}

#[test]
fn laguerre_refusals() {
    let law = UnifiedLaw::forward(1.0).unwrap();
    for x in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(law.laguerre(x), None, "{x}");
    }
    // A forward drive of −1 has H(x) = −3x² + 9x + 1 < 0 beyond x ≈ 3.11.
    assert_eq!(UnifiedLaw::forward(-1.0).unwrap().laguerre(4.0), None);
    // The cusp (x − 1)³ has H(1) = 0 and L′(1) = 0.
    assert_eq!(UnifiedLaw::new(-3.0, 3.0).unwrap().laguerre(1.0), None);
}

#[test]
fn turn_carries_every_law_to_a_multiple_of_itself_over_the_root_of_its_discriminant() {
    // Entries are formal pairs x + y·s with s² = Δ. Once s² is replaced by
    // Δ, each coefficient of either side has degree at most 10 in each of
    // a and b, so agreement on all 13 × 13 whole pairs, repeated rests
    // included, is the identity for every law.
    for a in -6..=6_i128 {
        for b in -6..=6_i128 {
            let d = crate::cubic::discriminant([-1, b, a]).unwrap();
            let mul = |u: (i128, i128), v: (i128, i128)| {
                (u.0 * v.0 + d * u.1 * v.1, u.0 * v.1 + u.1 * v.0)
            };
            let plus = |u: (i128, i128), v: (i128, i128)| (u.0 + v.0, u.1 + v.1);
            let (h2, h1, h0) = (a * a - 3 * b, 9 + a * b, b * b + 3 * a);
            let turn = [[(-h1, 1), (-2 * h0, 0)], [(2 * h2, 0), (h1, 1)]];
            // (γx + δ)³ L((αx + β)/(γx + δ)) = Σ cₖ (αx + β)ᵏ (γx + δ)³⁻ᵏ,
            // each linear factor as [constant, slope].
            let law = [-1, b, a, 1];
            let mut image = [(0, 0); 4];
            for (k, &coefficient) in law.iter().enumerate() {
                let mut term = vec![(coefficient, 0)];
                for j in 0..3 {
                    let row = turn[usize::from(j >= k)];
                    let mut next = vec![(0, 0); term.len() + 1];
                    for (i, &t) in term.iter().enumerate() {
                        next[i] = plus(next[i], mul(t, row[1]));
                        next[i + 1] = plus(next[i + 1], mul(t, row[0]));
                    }
                    term = next;
                }
                for (slot, t) in image.iter_mut().zip(term) {
                    *slot = plus(*slot, t);
                }
            }
            let multiple = (0, -8 * d);
            for (k, &coefficient) in law.iter().enumerate() {
                assert_eq!(
                    image[k],
                    mul(multiple, (coefficient, 0)),
                    "({a}, {b}) x^{k}"
                );
            }
            let product = |m: [[(i128, i128); 2]; 2], n: [[(i128, i128); 2]; 2]| {
                [0, 1].map(|i| [0, 1].map(|j| plus(mul(m[i][0], n[0][j]), mul(m[i][1], n[1][j]))))
            };
            let cube = product(turn, product(turn, turn));
            assert_eq!(cube, [[multiple, (0, 0)], [(0, 0), multiple]], "({a}, {b})");
            if (a, b) == (0, -1) {
                // Plastic over Q(√−23): the multiple is 184√−23.
                assert_eq!(d, -23);
                assert_eq!(turn, [[(-9, 1), (-2, 0)], [(6, 0), (9, 1)]]);
                assert_eq!(multiple, (0, 184));
            }
        }
    }
}

#[test]
fn turn_cycles_the_rests_in_the_order_whose_volume_is_minus_its_root() {
    type Complex = [f64; 2];
    let mul = |u: Complex, v: Complex| [u[0] * v[0] - u[1] * v[1], u[0] * v[1] + u[1] * v[0]];
    let (plus, minus) = (
        |u: Complex, v: Complex| [u[0] + v[0], u[1] + v[1]],
        |u: Complex, v: Complex| [u[0] - v[0], u[1] - v[1]],
    );
    let forward = UnifiedLaw::forward(1.0).unwrap();
    let volume =
        |r: [Complex; 3]| mul(mul(minus(r[0], r[1]), minus(r[1], r[2])), minus(r[2], r[0]));
    let gap = |u: Complex, v: Complex| (u[0] - v[0]).hypot(u[1] - v[1]);

    // Plastic: ρ goes to the upper complex rest and that to the lower; the
    // volume of (1, r, r²) over the three is −√−23.
    let root23 = 23.0_f64.sqrt();
    let plastic = forward.turn().unwrap();
    assert_eq!(
        plastic,
        [[[-9.0, root23], [-2.0, 0.0]], [[6.0, 0.0], [9.0, root23]]]
    );
    let half = (3.0 * PLASTIC * PLASTIC - 4.0).sqrt() / 2.0;
    let rests = [
        [PLASTIC, 0.0],
        [-PLASTIC / 2.0, half],
        [-PLASTIC / 2.0, -half],
    ];
    for k in 0..3 {
        assert!(
            gap(forward.turned(rests[k]).unwrap(), rests[(k + 1) % 3]) < 1e-14,
            "{k}"
        );
    }
    assert!(gap(volume(rests), [0.0, -root23]) < 1e-13);

    // Transport the ordered orbit through inversion, without sorting the
    // new roots: its second point must now be below the real axis.
    let inverse = |[x, y]: Complex| {
        let norm = x * x + y * y;
        [x / norm, -y / norm]
    };
    let reciprocal = rests.map(inverse);
    assert!(gap(volume(reciprocal), [0.0, root23]) < 1e-12);
    assert!(gap(reciprocal[1], mul([PLASTIC, 0.0], rests[2])) < 1e-12);

    // Across the quadrant: the orbit of the positive rest is three rests,
    // closes after three turns, and has volume −√Δ.
    const INSIDE: [f64; 8] = [-2.5, -1.0, 0.0, 0.5, 1.0, 2.0, 3.5, 5.0];
    for a in INSIDE {
        for below in INSIDE {
            let b = -below;
            let law = UnifiedLaw::new(a, b).unwrap();
            // Twice each root gives a monic integer law; its three
            // squared differences scale the discriminant by 2⁶.
            let scaled = [-8, (4. * b) as i32, (2. * a) as i32];
            let d = crate::cubic::discriminant(scaled).unwrap() as f64 / 64.;
            if law.turn().is_none() {
                assert_eq!(d, 0.0, "({a}, {b})");
                continue;
            }
            let first = [law.rest().unwrap().root, 0.0];
            let second = law.turned(first).unwrap();
            let orbit = [first, second, law.turned(second).unwrap()];
            let scale = 1.0 + orbit.iter().map(|r| r[0].hypot(r[1])).fold(0.0, f64::max);
            for r in orbit {
                let value = plus(
                    mul(plus(mul(plus(r, [a, 0.0]), r), [b, 0.0]), r),
                    [-1.0, 0.0],
                );
                assert!(
                    value[0].hypot(value[1]) < 1e-11 * scale.powi(3),
                    "({a}, {b})"
                );
            }
            assert!(
                gap(law.turned(orbit[2]).unwrap(), first) < 1e-11 * scale,
                "({a}, {b})"
            );
            let root = if d > 0.0 {
                [d.sqrt(), 0.0]
            } else {
                [0.0, (-d).sqrt()]
            };
            let v = volume(orbit);
            assert!(
                gap(v, [-root[0], -root[1]]) < 1e-9 * (1.0 + d.abs()),
                "({a}, {b})"
            );
        }
    }

    // On a − b = 3 the turn is 18·(−1/(1 + x)) at (0, −3) and follows
    // `cyclic_rests`.
    let station = UnifiedLaw::forward(3.0).unwrap();
    let turn = station.turn().unwrap();
    assert_eq!(
        turn,
        [[[0.0, 0.0], [-18.0, 0.0]], [[18.0, 0.0], [18.0, 0.0]]]
    );
    let cyclic = station.cyclic_rests().unwrap();
    assert!(gap(station.turned([cyclic[0], 0.0]).unwrap(), [cyclic[1], 0.0]) < 1e-14);

    // A repeated rest is refused: (x − 1)(x + 1)² and the cusp (x − 1)³.
    assert_eq!(UnifiedLaw::new(1.0, -1.0).unwrap().turn(), None);
    assert_eq!(UnifiedLaw::new(-3.0, 3.0).unwrap().turn(), None);
}

#[test]
fn inversion_keeps_the_volume_of_a_unit_product_quartic() {
    // (x² − 4)(x² − 1/4): all differences and reciprocals are exact dyadics.
    let roots = [-2.0_f64, -0.5, 0.5, 2.0];
    let volume = |r: [f64; 4]| {
        let mut v = 1.0;
        for (j, right) in r.iter().enumerate() {
            for left in &r[..j] {
                v *= right - left;
            }
        }
        v
    };
    assert!(volume(roots) > 0.0);
    assert_eq!(volume(roots.map(f64::recip)), volume(roots));
}

#[test]
fn sphere_puts_real_states_on_the_equator_and_conjugates_at_mirrored_latitudes() {
    for k in -40..=40 {
        let x = f64::from(k) / 4.0;
        let [angle, latitude] = sphere([x, 0.0]);
        assert_eq!(latitude, 0.0, "{x}");
        assert!(
            (angle - 2.0 * x.atan() / core::f64::consts::PI).abs() < 1e-15,
            "{x}"
        );
        for y in [0.25, 1.0, 3.0] {
            let [north, south] = [y, -y].map(|im| sphere([x, im]));
            assert_eq!((north[0], north[1]), (south[0], -south[1]), "{x} {y}");
            assert!(0.0 < north[1] && north[1] <= 1.0, "{x} {y}");
        }
    }
    // Every finite state reads finitely; the far reals sit at ±1.
    assert_eq!(sphere([f64::MAX, 0.0]), [1.0, 0.0]);
    assert_eq!(sphere([-f64::MAX, 0.0]), [-1.0, 0.0]);
    for z in [[0.0, f64::MAX], [f64::MAX, -f64::MAX], [1e300, 1e-300]] {
        let [angle, latitude] = sphere(z);
        assert!(angle.abs() <= 1.0 && latitude.abs() < 1e-300, "{z:?}");
    }
    // hypot(MAX, MAX) overflows, but the latitude is still representable.
    for sign in [-1.0, 1.0] {
        let [angle, latitude] = sphere([f64::MAX, sign * f64::MAX]);
        let expected = (sign / f64::MAX) / core::f64::consts::FRAC_PI_2;
        assert_eq!(angle, 1.0);
        assert!((latitude - expected).abs() <= 2.0 * f64::from_bits(1));
    }

    // Far states turn near α/γ, the image of infinity, without overflow.
    let law = UnifiedLaw::forward(1.0).unwrap();
    for z in [[1e200, 0.0], [f64::MAX, 0.0], [-f64::MAX, f64::MAX]] {
        let far = law.turned(z).unwrap();
        assert!((far[0] + 1.5).abs() < 1e-12 && (far[1] - 23.0_f64.sqrt() / 6.0).abs() < 1e-12);
    }
    let reciprocal = UnifiedLaw::forward(3.0).unwrap(); // −1/(1+z)
    assert_eq!(reciprocal.turned([-1.0, 0.0]), None);
    assert_eq!(
        reciprocal.turned([f64::MAX, 0.0]),
        Some([-1.0 / f64::MAX, 0.0])
    );
    for z in [[f64::INFINITY, 0.0], [0.0, f64::NAN]] {
        assert_eq!(law.turned(z), None);
    }

    // Plastic's turned rests: ρ on the equator, its complex pair mirrored.
    let rho = [law.rest().unwrap().root, 0.0];
    let upper = law.turned(rho).unwrap();
    let lower = law.turned(upper).unwrap();
    let [on, north, south] = [rho, upper, lower].map(sphere);
    assert_eq!(on[1], 0.0);
    assert!((north[0] - south[0]).abs() < 1e-14 && (north[1] + south[1]).abs() < 1e-14);
    assert!(north[1] > 0.0);

    // Three real rests: the turn's entries are real, so real states stay
    // on the equator exactly.
    let heptagon = UnifiedLaw::new(1.0, -2.0).unwrap();
    for x in [-3.0, -0.5, 0.0, 0.7, 2.0] {
        assert_eq!(sphere(heptagon.turned([x, 0.0]).unwrap())[1], 0.0, "{x}");
    }
}

#[test]
fn plastic_class_field_witnesses_match_the_classical_values() {
    // Classical, not new: the coefficient of qᵐ in q∏(1 − qⁿ)(1 − q²³ⁿ) at a
    // prime ℓ ≠ 23 is the number of roots of x³ − x − 1 modulo ℓ, minus 1.
    const N: usize = 200;
    let mut series = vec![0_i64; N];
    series[0] = 1;
    for n in 1..N {
        for step in [n, 23 * n] {
            for m in (step..N).rev() {
                series[m] -= series[m - step];
            }
        }
    }
    for prime in (2..N).filter(|&n| (2..n).all(|d| n % d != 0) && n != 23) {
        let roots = (0..prime)
            .filter(|&x| (x * x % prime * x + prime * prime - x - 1) % prime == 0)
            .count() as i64;
        assert_eq!(series[prime - 1], roots - 1, "ℓ = {prime}");
    }
    // Weber's 𝔣(√−23) = q^(−1/48) ∏(1 + q^(n − 1/2)) with q = e^(−2π√23)
    // is √2·ρ.
    let t = core::f64::consts::PI * 23.0_f64.sqrt();
    let weber = (t / 24.0).exp()
        * (1..4)
            .map(|n| 1.0 + (-t * f64::from(2 * n - 1)).exp())
            .product::<f64>();
    assert!((weber - core::f64::consts::SQRT_2 * PLASTIC).abs() < 1e-15);
}

/// `(γx + δ)³ L((αx + β)/(γx + δ))` for the integer law `L`, low degree
/// first.
fn moved(law: [i128; 4], [[alpha, beta], [gamma, delta]]: [[i128; 2]; 2]) -> [i128; 4] {
    let mut image = [0; 4];
    for (k, &coefficient) in law.iter().enumerate() {
        let mut term = vec![coefficient];
        for j in 0..3 {
            let (slope, constant) = if j < k { (alpha, beta) } else { (gamma, delta) };
            let mut next = vec![0; term.len() + 1];
            for (i, &t) in term.iter().enumerate() {
                next[i] += t * constant;
                next[i + 1] += t * slope;
            }
            term = next;
        }
        for (slot, t) in image.iter_mut().zip(term) {
            *slot += t;
        }
    }
    image
}

#[test]
fn exact_turn_matches_the_float_branch_on_small_whole_coefficients() {
    for a in -6..=6 {
        for b in -6..=6 {
            let float = UnifiedLaw::new(f64::from(a), f64::from(b)).unwrap().turn();
            let exact = ExactTurn::new(a, b).map(|t| {
                let d = t.discriminant();
                let s = (d.abs() as f64).sqrt();
                t.entries().map(|row| {
                    row.map(|[x, y]| {
                        if d > 0 {
                            [x as f64 + y as f64 * s, 0.0]
                        } else {
                            [x as f64, y as f64 * s]
                        }
                    })
                })
            });
            assert_eq!(exact, float, "({a},{b})");
        }
    }
}

#[test]
fn rational_turn_cycles_the_rests_exactly_when_the_discriminant_is_a_square() {
    let (mut off_line, mut on_line) = (0, 0);
    for a in -30..=30 {
        for b in -30..=30 {
            let (x, y) = (i128::from(a), i128::from(b));
            let d = crate::cubic::discriminant([-1, b, a]).unwrap();
            let root = (d as f64).sqrt().round() as i128;
            let square = d > 0 && root * root == d;
            let law = [-1, y, x, 1];
            let Some(turn) = ExactTurn::new(a, b).and_then(|t| t.rational_matrix()) else {
                assert!(!square, "({a}, {b})");
                continue;
            };
            assert!(square, "({a}, {b})");
            let entries = turn.as_flattened();
            assert_eq!(
                crate::experimental::rational_turn::mobius_order(
                    turn.map(|row| row.map(|e| i64::try_from(e).unwrap()))
                ),
                Some(3)
            );
            assert!(turn[0][0] + turn[1][1] > 0, "({a}, {b})");
            let largest = entries.iter().map(|v| v.abs()).max().unwrap();
            assert!(
                !(2..=largest).any(|k| entries.iter().all(|v| v % k == 0)),
                "({a}, {b}) is not primitive"
            );
            // The turn carries L to a nonzero multiple of itself, so it
            // permutes the rests; it has order 3 and fixes none, so it
            // cycles them.
            let image = moved(law, turn);
            let multiple = image[3];
            assert_ne!(multiple, 0);
            for (k, (&term, &coefficient)) in image.iter().zip(&law).enumerate() {
                assert_eq!(term, multiple * coefficient, "({a}, {b}) x^{k}");
            }
            let rational_rest =
                law.iter().sum::<i128>() == 0 || law.iter().rev().fold(0, |v, &k| -v + k) == 0;
            if a - b == 3 {
                assert_eq!(turn, [[0, -1], [1, 1]]);
                assert_eq!(ExactTurn::new(a, b).unwrap().line_partner(), None);
                on_line += 1;
            } else if !rational_rest {
                off_line += 1;
            }
        }
    }
    assert_eq!((off_line, on_line), (38, 58));
    assert_eq!(
        ExactTurn::new(-3, -4).unwrap().rational_matrix(),
        Some([[-1, -1], [3, 2]])
    );
    let plastic = ExactTurn::new(0, -1).unwrap();
    assert_eq!(plastic.discriminant(), -23);
    assert_eq!(plastic.entries(), [[[-9, 1], [-2, 0]], [[6, 0], [9, 1]]]);
    assert_eq!(plastic.rational_matrix(), None);
    assert_eq!(ExactTurn::new(1, -1), None);
    assert_eq!(ExactTurn::new(0, -2).unwrap().line_partner(), None);
    // The least and greatest whole coefficients are read without overflow.
    for [a, b] in [
        [i32::MIN, i32::MIN],
        [i32::MAX, i32::MIN],
        [i32::MIN, i32::MAX],
    ] {
        let turn = ExactTurn::new(a, b).unwrap();
        let [h2, h1, h0] = turn.hessian;
        assert_eq!(3 * turn.discriminant(), 4 * h2 * h0 - h1 * h1);
    }
}

#[test]
fn every_rational_turn_off_the_line_is_the_line_moved_by_a_stretch_and_shift() {
    for a in -30..=30 {
        for b in -30..=30 {
            if a - b == 3 {
                continue;
            }
            let Some(exact) = ExactTurn::new(a, b) else {
                continue;
            };
            let Some(turn) = exact.rational_matrix() else {
                continue;
            };
            let (x, y) = (i128::from(a), i128::from(b));
            let d = exact.discriminant();
            let s = (d as f64).sqrt().round() as i128;
            let (h2, h1) = (x * x - 3 * y, 9 + x * y);
            assert!(h2 > 0, "({a}, {b})");
            // h = (−h₁ + s√−3)/(2h₂); g(x) = (A x + B)/D with A = 2s,
            // B = s − h₁, D = 2h₂ sends ω = (−1 + √−3)/2 to h.
            let (stretch, shift, scale) = (2 * s, s - h1, 2 * h2);
            // D³ L((A y + B)/D) is A³ times a law of the line: constant −1
            // and y² coefficient minus y coefficient 3.
            let line = moved([-1, y, x, 1], [[stretch, shift], [0, scale]]);
            assert_eq!(line[3], stretch.pow(3), "({a}, {b})");
            assert_eq!(line[0], -line[3], "({a}, {b})");
            assert_eq!(line[2] - line[1], 3 * line[3], "({a}, {b})");
            let partner = exact.line_partner().unwrap();
            for ((n, d), expected_n, expected_d) in [
                (partner.stretch, stretch, scale),
                (partner.shift, shift, scale),
                (partner.coefficient, line[2], line[3]),
            ] {
                assert!(d > 0 && super::super::unit_law::gcd(n.unsigned_abs(), d as u128) == 1);
                assert_eq!(n * expected_d, d * expected_n);
            }
            // The turn is g σ g⁻¹ with σ = [[0, −1], [1, 1]], up to a
            // positive factor.
            let conjugate = [
                [
                    shift * scale,
                    -(stretch * stretch - stretch * shift + shift * shift),
                ],
                [scale * scale, scale * (stretch - shift)],
            ];
            for (row, turn_row) in conjugate.iter().zip(turn) {
                for (&entry, turn_entry) in row.iter().zip(turn_row) {
                    assert_eq!(
                        entry * turn[1][0],
                        turn_entry * conjugate[1][0],
                        "({a}, {b})"
                    );
                }
            }
            assert!(turn[1][0] > 0);
        }
    }
}
