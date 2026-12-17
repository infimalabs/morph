//! Five real samples at t=0,±1,...,±4. Integer weights; compare squared gains
//! on unit-energy tones, so a growing forward template gets no free amplitude.
use super::{Parts, split};

type Row = [i128; 5];
fn dot(a: Row, b: Row) -> i128 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

// The seeds always name chronological state (g0,g1) and (p0,p1,p2).
// Only the read direction changes; even the shifted fixture has |sample| <= 8.
fn templates(mut state: Parts, backward: bool) -> [Row; 2] {
    let [mut golden, mut plastic] = [[0; 5]; 2];
    for (g, p) in golden.iter_mut().zip(&mut plastic) {
        let [a, b] = state.golden;
        let [c, d, e] = state.plastic;
        *g = a;
        *p = c;
        state = if backward {
            Parts {
                golden: [b - a, a],
                plastic: [e - c, c, d],
            }
        } else {
            state.step().unwrap()
        };
    }
    [golden, plastic]
}

// Remove the known nuisance direction from the desired template. The caller
// divides by dot(w,g) to get unit response. A zero residual admits no such read.
fn null_weights(g: Row, p: Row) -> Option<Row> {
    let (pp, gp) = (dot(p, p), dot(g, p));
    if pp == 0 {
        return (dot(g, g) != 0).then_some(g);
    }
    let w = core::array::from_fn(|i| pp * g[i] - gp * p[i]);
    (dot(w, g) != 0).then_some(w)
}

// Independent least-squares check: solve every two-row system, weighting by
// its squared determinant. Their sum gives the ordinary two-column fit.
fn ordinary(y: Row, g: Row, p: Row) -> (i128, i128) {
    let (mut num, mut den) = (0, 0);
    for j in 1..5 {
        for i in 0..j {
            let d = g[i] * p[j] - g[j] * p[i];
            num += d * (y[i] * p[j] - y[j] * p[i]);
            den += d * d;
        }
    }
    (num, den)
}

fn impulse(i: usize) -> Row {
    core::array::from_fn(|j| i128::from(i == j))
}

// Read the existing component projector at the shared origin. The reverse
// tape ends at t=-4; restore chronological order and advance the split to 0.
fn family_weights(target: usize, backward: bool) -> Row {
    core::array::from_fn(|i| {
        let mut w = impulse(i).map(|x| x as i64);
        if backward {
            w.reverse();
        }
        let mut parts = split(w);
        if backward {
            for _ in 0..4 {
                parts = parts.step().unwrap();
            }
        }
        [parts.golden[0], parts.plastic[0]][target]
    })
}

// For one specified golden shape, not all golden seeds. Every row that kills
// the three independent plastic seeds is a combination of P and its shift.
fn template_over_plastic(g: Row, backward: bool) -> Row {
    let mut p = [-1, -1, 0, 1];
    if backward {
        p.reverse();
    }
    let [a, b, c, d] = p;
    let (u, v) = ([a, b, c, d, 0], [0, a, b, c, d]);
    let (gu, gv) = (dot(g, u), dot(g, v));
    // Multiply by the inverse Gram matrix [[3,-1],[-1,3]]/8. The common
    // denominator cancels at unit response. This projects g onto span(u,v).
    core::array::from_fn(|i| (3 * gu - gv) * u[i] + (3 * gv - gu) * v[i])
}

// Exact ratios until display. These five-sample fixtures yield |w_i| <= 200;
// the i128 products are local to these bounded inputs, not a numeric API.
fn ratio(n: i128, d: i128) -> f64 {
    n as f64 / d as f64
}

pub(super) fn run() {
    let seed = Parts {
        golden: [1, 1],
        plastic: [1, 0, 1],
    };
    let shifted = seed.step().unwrap();
    println!(
        "unit-energy squared gains: wanted=1; white/common are variance for unit marginal noise; last two columns change the nuisance"
    );
    println!("direction target filter | leakage white common shifted opposite-time");
    for backward in [false, true] {
        let rows = templates(seed, backward);
        for target in 0..2 {
            let (g, p) = (rows[target], rows[1 - target]);
            let moved = templates(shifted, backward)[1 - target];
            let other = templates(seed, !backward)[1 - target];
            let null = null_weights(g, p).unwrap();
            for i in 0..5 {
                let (n, d) = ordinary(impulse(i), g, p);
                assert_eq!(n * dot(null, g), null[i] * d);
            }
            let family = family_weights(target, backward);
            assert_eq!(
                (dot(null, p), dot(family, p), dot(family, moved)),
                (0, 0, 0)
            );
            let shaped =
                (target == 0).then(|| ("plastic-null", template_over_plastic(g, backward)));
            // Average the matched and one-template null AFTER equalizing
            // their target responses. Overall row scale cancels below.
            let ng = dot(null, g);
            let gg = dot(g, g);
            let half = core::array::from_fn(|i| ng * g[i] + gg * null[i]);
            for (name, w) in [
                ("matched", g),
                ("half", half),
                ("null", null),
                ("family", family),
            ]
            .into_iter()
            .chain(shaped)
            {
                let gain = dot(w, g);
                assert_ne!(gain, 0);
                let scale = gain * gain;
                let leak = |v| ratio(gg * dot(w, v).pow(2), scale * dot(v, v));
                println!(
                    "{} {} {name} | {:.4} {:.4} {:.4} {:.4} {:.4}",
                    if backward { "reverse" } else { "forward" },
                    ["golden", "plastic"][target],
                    leak(p),
                    ratio(gg * dot(w, w), scale),
                    ratio(gg * dot(w, [1; 5]).pow(2), scale),
                    leak(moved),
                    leak(other)
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejecting_all_plastic_does_not_require_recovering_every_golden_seed() {
        let seed = Parts {
            golden: [1, 1],
            plastic: [0; 3],
        };
        for (backward, num, den, exact_cost) in [(false, 320, 11, 160), (true, 7, 1, 133)] {
            let [g, _] = templates(seed, backward);
            let w = template_over_plastic(g, backward);
            let gain = dot(w, g);
            assert_ne!(gain, 0);
            assert_eq!(den * dot(g, g) * dot(w, w), num * gain * gain);
            for j in 0..3 {
                let mut source = seed;
                source.plastic[j] = 1;
                assert_eq!(dot(w, templates(source, backward)[1]), 0);
            }
            // A golden tone with origin zero must read zero for the demixer,
            // but the calibrated detector is free to respond to that tone.
            let [other, _] = templates(
                Parts {
                    golden: [0, 1],
                    ..seed
                },
                backward,
            );
            let exact = family_weights(0, backward);
            assert_ne!(dot(w, other), 0);
            assert_eq!(dot(exact, other), 0);
            assert_eq!(
                dot(g, g) * dot(exact, exact),
                exact_cost * dot(exact, g).pow(2)
            );
        }
    }

    #[test]
    fn opposite_time_reads_follow_reciprocal_not_forward_laws() {
        let seeds = Parts {
            golden: [1, 1],
            plastic: [1, 0, 1],
        };
        for backward in [false, true] {
            let [g, p] = templates(seeds, backward);
            for w in g.windows(3) {
                assert_eq!(w[2], if backward { w[0] - w[1] } else { w[0] + w[1] });
            }
            for w in p.windows(4) {
                assert_eq!(w[3], if backward { w[0] - w[2] } else { w[0] + w[1] });
            }
        }
        let [g, _] = templates(seeds, false);
        assert_eq!(null_weights(g, g.map(|x| -2 * x)), None);
        assert_eq!(null_weights(g, [0; 5]), Some(g));
    }
}
