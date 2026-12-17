//! Checks for the dial: the tick and its entry rule, the charge read on a
//! grade, the chart between a rest and its charge, what a landing or a product
//! of two reciprocal landings forgets, what a settled dial forgets, the
//! three-cycle at charge 3, the two resets that name an unknown native law, and
//! the one law with two coefficients.

use std::f64::consts::PI;

use morph::{
    LogScale,
    cubic::{
        CubicStep,
        Orientation::{self, Forward, Reciprocal},
    },
    experimental::{
        dial,
        laguerre::MonicLaw,
        pump::{Entry, Hold, earlier, entry, hold, margin, station, tick, tick_at},
        unified::{ExactTurn, UnifiedLaw},
    },
    split,
};

use crate::{
    Card,
    ga::{
        Alg, Mv, add, boost, close, det, euclid, grade, grade_trace, hyperbolic, near, plane,
        rotor, times,
    },
    geometric_mean, poly_mul, station_factor,
};

pub const CARDS: &[Card] = &[
    Card {
        id: "DIAL.ENTRY",
        arrow: "projection; forgets",
        witness: entry_card,
    },
    Card {
        id: "DIAL.DEGREE",
        arrow: "step; keeps",
        witness: degree,
    },
    Card {
        id: "DIAL.CHART",
        arrow: "ratio; keeps",
        witness: chart,
    },
    Card {
        id: "DIAL.BACK",
        arrow: "projection; forgets",
        witness: back,
    },
    Card {
        id: "DIAL.PATH",
        arrow: "projection; carries + forgets",
        witness: path,
    },
    Card {
        id: "DIAL.CYCLE",
        arrow: "turn; keeps",
        witness: cycle,
    },
    Card {
        id: "DIAL.FAMILY",
        arrow: "reading; buys",
        witness: family,
    },
    Card {
        id: "DIAL.UNIFY",
        arrow: "ratio + reading; forgets",
        witness: unify,
    },
];

fn rest(start: f64, charge: f64) -> f64 {
    match hold(start, charge, 64) {
        Hold::Rested { state, .. } => state,
        other => panic!("{other:?}"),
    }
}

fn entry_card() -> String {
    assert_eq!(entry(1.0, 2.0), Some(Entry::Safe));
    assert_eq!(entry(1.0, 3.0), Some(Entry::Pole));
    assert_eq!(entry(1.0, PI), Some(Entry::Thrown));
    assert_eq!(entry(-1.0, 3.0), None);
    assert_eq!(tick(1.0, 2.0), Some(3.0));
    assert_eq!(tick(1.0, 3.0), None);
    assert_eq!(tick(0.5, 2.0), Some(-1.0));

    // The landing is where the tangent of y = x³ − qx − 1 meets the axis: the
    // segment from the curve point to the landing is parallel to the tangent.
    let e = euclid(2);
    for (x, q) in [(1.0, 2.0), (0.5, 2.0), (2.0, 1.0)] {
        let height = x * x * x - q * x - 1.0;
        let landing = tick(x, q).unwrap();
        let along = e.vector(&[landing - x, -height]);
        let tangent = e.vector(&[1.0, margin(x, q).unwrap()]);
        assert!(e.top(&e.wedge(&along, &tangent)).abs() < 1e-12);
    }
    // At the pole the tangent is parallel to the axis and never meets it.
    let level = e.vector(&[1.0, margin(1.0, 3.0).unwrap()]);
    assert_eq!(grade(&e.wedge(&level, &e.vector(&[1.0, 0.0])), 0.0), None);
    "from state 1 a charge of 2 is safe and lands at 3, a charge of 3 is a pole with no \
     landing, and a charge of π throws the state negative; from 0.5 a charge of 2 lands at −1; \
     a negative state is outside the rule"
        .into()
}

fn degree() -> String {
    assert!(near(station(station_factor(2.0)).unwrap(), 2.0, 1e-12));
    assert!(near(station(station_factor(1.0)).unwrap(), 1.0, 1e-12));
    assert_eq!(station(1.0), Some(0.0));
    assert_eq!(station(0.0), None);

    // The step x → x·(1, x, …) of xⁿ = qx + 1 keeps volume, and the charge is
    // its trace on blades of grade n − 1, with sign (−1)ⁿ.
    for n in 2..=7_usize {
        for q in [-2.0, 1.0, 3.0] {
            let images: Vec<Vec<f64>> = (0..n)
                .map(|i| {
                    let mut image = vec![0.0; n];
                    if i + 1 < n {
                        image[i + 1] = 1.0;
                    } else {
                        image[0] = 1.0;
                        image[1] += q;
                    }
                    image
                })
                .collect();
            let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
            assert_eq!(grade_trace(&images, n as u32 - 1), sign * q);
            assert_eq!(det(&images).abs(), 1.0);
        }
        // The same chart and entry rule in every degree: from 1 at charge 1 the
        // margin n − 1 is positive, and the rest reads back its charge.
        let (mut x, power) = (1.0_f64, n as i32);
        for _ in 0..64 {
            x = ((n as f64 - 1.0) * x.powi(power) + 1.0) / (n as f64 * x.powi(power - 1) - 1.0);
        }
        assert!(near(x.powi(power - 1) - 1.0 / x, 1.0, 1e-12));
    }
    "companion multiplication keeps lattice volume and reads q from its action on blades; \
     Newton iteration solves the positive chart but need not be invertible. For n >= 5 at \
     q=1 over Q there is neither a radical root formula nor a nonidentity polynomial root permutation"
        .into()
}

fn chart() -> String {
    for q in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        assert!(near(station(station_factor(q)).unwrap(), q, 1e-12));
    }
    // At charge 2 the cubic splits into the golden pair and a lone −1.
    assert_eq!(poly_mul(&[-1, -1, 1], &[1, 1]), [-1, -2, 0, 1]);
    let alternating = [1.0, -1.0, 1.0];
    let stepped = [
        alternating[1],
        alternating[2],
        alternating[0] + 2.0 * alternating[1],
    ];
    assert_eq!(stepped, alternating.map(|c| -c));

    // Compare the log midpoint only on two positive real cubes.
    let cubes = |q: f64| {
        let root = (1.0 - 4.0 * (q / 3.0).powi(3)).sqrt();
        ((1.0 + root) / 2.0, (1.0 - root) / 2.0)
    };
    let (large, small) = cubes(1.0);
    assert!(near(
        large.cbrt() + small.cbrt(),
        station_factor(1.0),
        1e-12
    ));
    assert!(near(
        geometric_mean(large, small),
        (1.0_f64 / 3.0).powf(1.5),
        1e-12
    ));
    // The two means meet at the fold 3/∛4: there the cubes are equal, and
    // past it they stop being real and the cubic has three real roots.
    let fold = morph::experimental::pump::FOLD_CHARGE;
    assert!(near((fold / 3.0).powf(1.5), 0.5, 1e-12));
    let half = 0.5;
    assert!(near(geometric_mean(half, half), half, 1e-12));
    assert_eq!(cubes(0.0), (1.0, 0.0));
    assert!(LogScale::from_factor(cubes(0.0).1).is_none());
    let (positive, negative) = cubes(-3.0);
    assert!(near(positive * negative, -1.0, 1e-12));
    assert!(LogScale::from_factor(negative).is_none());
    assert!(near(4.0 * fold.powi(3), 27.0, 1e-9));
    assert_eq!(4.0 * 2.0_f64.powi(3) - 27.0, 5.0);
    // At charge −3 the cubes are the golden number and minus its inverse.
    let golden = station_factor(2.0);
    let low = golden.cbrt() - (1.0 / golden).cbrt();
    assert!(near(rest(1.0, -3.0), low, 1e-12) && near(station(low).unwrap(), -3.0, 1e-12));
    // The static chart of the library gives the same rests outside the stable
    // range, reads the charge back and names the fold. At −3 its height is the
    // log of the golden number; at +3 it is a sixth of a turn, so the ratio
    // of the two cubes makes a third of a turn.
    let (cut, grown) = (dial::at(-3.0).unwrap(), dial::at(3.0).unwrap());
    assert!(near(cut.rest, low, 1e-12));
    assert!(near(grown.rest, 2.0 * (PI / 9.0).cos(), 1e-12));
    assert!(matches!(cut.height, dial::Height::Overdrawn(h) if near(h, golden.ln(), 1e-9)));
    assert!(matches!(grown.height, dial::Height::Turn(angle) if near(angle, PI / 3.0, 1e-9)));
    // At +3 the coordinates are 1/2 ± i·center. Only their moduli are one.
    assert!(near(0.5_f64.hypot(grown.center), 1.0, 1e-12));
    assert!(near(
        dial::charge(low, Orientation::Forward).unwrap(),
        -3.0,
        1e-12
    ));
    assert_eq!(dial::fold().height, dial::Height::Fold);
    assert!(near(dial::fold().rest, 4.0_f64.cbrt(), 1e-12));
    assert_eq!(dial::at(f64::NAN), Err(dial::Error::InvalidInput));

    // A ratio of size one splits on the line of real part 1/2: with i = e₁e₂,
    // m/(1 + m) = 1/2 + (i/2)·tan(θ/2). The library admits positive ratios only.
    let p = plane();
    for angle in [0.3_f64, 1.0, 2.5] {
        let m = rotor(&p, -angle);
        let mut denominator = m.clone();
        denominator[0] += 1.0;
        let size = p.gp(&denominator, &p.rev(&denominator))[0];
        let share = p.gp(&m, &p.rev(&denominator));
        assert!(near(share[0] / size, 0.5, 1e-12));
        assert!(near(share[3] / size, (angle / 4.0).tan() / 2.0, 1e-12));
    }
    assert!(near(
        split::shares(LogScale::from_factor(3.0).unwrap())[0],
        0.75,
        1e-12
    ));
    assert!(LogScale::from_factor(-1.0).is_none());
    "positive rests read back q; the log midpoint of positive cubes meets their arithmetic \
     mean at the fold. Zero has no finite log; at -3 the signed cube product is -1, and at +3 \
     unit modulus does not make the two complex cubes positive real factors"
        .into()
}

fn back() -> String {
    // Two earlier states, one landing.
    assert_eq!(tick(-0.5, 0.0), Some(1.0));
    assert_eq!(tick(1.0, 0.0), Some(1.0));
    let found = earlier(1.0, 0.0);
    assert!(near(found[0].unwrap(), -0.5, 1e-9) && near(found[1].unwrap(), 1.0, 1e-6));
    // With both states kept, the charge is read back: q = 3x² − (2x³ + 1)/x′.
    let (x, q) = (2.0_f64, 1.0);
    let landing = tick(x, q).unwrap();
    assert!(near(landing, 17.0 / 11.0, 1e-15));
    assert!(near(
        3.0 * x * x - (2.0 * x * x * x + 1.0) / landing,
        q,
        1e-12
    ));
    // At −∛(1/2) every accepted tick lands at zero, independent of charge.
    let blind = -(0.5_f64.cbrt());
    assert!(
        [0.0, 1.0, 2.0]
            .iter()
            .all(|&charge| tick(blind, charge).unwrap().abs() < 1e-13)
    );

    // Each earlier state is a point whose tangent passes through the landing.
    let e = euclid(2);
    for from in [-0.5, 1.0] {
        let along = e.vector(&[1.0 - from, -(from * from * from - 1.0)]);
        let tangent = e.vector(&[1.0, margin(from, 0.0).unwrap()]);
        assert!(e.top(&e.wedge(&along, &tangent)).abs() < 1e-12);
    }
    format!(
        "states −0.5 and 1 both land at 1 under charge 0, so a landing alone does not return \
         the state; with the state kept, landing 17/11 from 2 reads back charge 1; at −∛(1/2) \
         every accepted tick lands at zero and does not identify its charge; {}",
        encounter()
    )
}

/// Two registers start at `x` and `1/x` and take one native tick each at the
/// same charge: forward on the first, reciprocal on the second.
fn encounter() -> String {
    let pair = |x: f64, q: f64| {
        let a = tick_at(x, CubicStep::new(q, Forward).unwrap())?;
        let b = tick_at(1.0 / x, CubicStep::new(q, Reciprocal).unwrap())?;
        Some((a, b))
    };
    // P − 1 = 2F_q(x)² / [x(3x² − q)(3 + 2qx)] off the two poles, at either sign.
    // No listed x meets 3x² = q or 3 + 2qx = 0.
    for q in [-2.0, -0.5, 0.0, 1.0, 2.0] {
        for x in [-1.25, -0.5, 0.25, 2.0 / 3.0, 1.0, 1.5, 2.0] {
            let slopes = x * (3.0 * x * x - q) * (3.0 + 2.0 * q * x);
            let (a, b) = pair(x, q).unwrap();
            let residual = x * x * x - q * x - 1.0;
            let exact = 2.0 * residual * residual / slopes;
            assert!(
                near(a * b - 1.0, exact, 1e-12 * (1.0 + exact.abs())),
                "{x} {q}"
            );
        }
    }
    // From unity: 15/7 at charge 2, the signed −3/5 at charge −2.
    let (a, b) = pair(1.0, 2.0).unwrap();
    assert!(near(a, 3.0, 1e-15) && near(b, 5.0 / 7.0, 1e-15) && near(a * b, 15.0 / 7.0, 1e-15));
    let (a, b) = pair(1.0, -2.0).unwrap();
    assert!(near(a, 0.6, 1e-15) && near(b, -1.0, 1e-15) && near(a * b, -0.6, 1e-15));
    assert_eq!(LogScale::from_factor(a * b), None);

    // Swapped ports: charges 1 and −3/4 from unity read (3/2, 4/5) and (4/5, 3/2).
    let (one, other) = (pair(1.0, 1.0).unwrap(), pair(1.0, -0.75).unwrap());
    assert!(near(one.0, 1.5, 1e-15) && near(one.1, 0.8, 1e-15));
    assert!(near(other.0, one.1, 1e-15) && near(other.1, one.0, 1e-15));
    // Chart H: the product port is the summed log coordinate, the label is the
    // difference, and equal and opposite log changes are its kernel.
    let h = hyperbolic();
    let port = |(a, b): (f64, f64)| h.gp(&boost(&h, a.ln()), &boost(&h, b.ln()));
    let label = |(a, b): (f64, f64)| h.gp(&boost(&h, a.ln()), &h.rev(&boost(&h, b.ln())));
    let six_fifths = boost(&h, 1.2_f64.ln());
    assert!(close(&port(one), &six_fifths, 1e-12) && close(&port(other), &six_fifths, 1e-12));
    assert!(close(&label(one), &h.rev(&label(other)), 1e-12));
    assert!(!close(&label(one), &label(other), 0.1));
    let shift = (other.0 / one.0).ln();
    assert!(close(
        &h.gp(&boost(&h, shift), &boost(&h, -shift)),
        &h.scalar(1.0),
        1e-12
    ));

    // Charge 0 fixes |ln x| only: 2 and 1/2 swap the landings 17/12 and 5/3.
    let (up, down) = (pair(2.0, 0.0).unwrap(), pair(0.5, 0.0).unwrap());
    assert!(near(up.0, 17.0 / 12.0, 1e-15) && near(up.1, 5.0 / 3.0, 1e-15));
    assert!(near(down.0, up.1, 1e-15) && near(down.1, up.0, 1e-15));
    // At charge 2 the signed rests φ, −1, −1/φ all hold product 1: the factored
    // residual (x + 1)(x² − x − 1) vanishes, so the identity leaves nothing.
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    for x in [phi, -1.0, -1.0 / phi] {
        let factored = (x + 1.0) * (x * x - x - 1.0);
        assert!(factored.abs() < 1e-15);
        let (a, b) = pair(x, 2.0).unwrap();
        assert!(near(a, x, 1e-15) && near(a * b, 1.0, 1e-15));
    }
    assert_eq!(pair(-1.0, 2.0), Some((-1.0, -1.0)));

    // Refusals: a true pole inside each family's command domain, and a charge
    // outside it.
    assert_eq!(tick_at(0.5, CubicStep::new(0.75, Forward).unwrap()), None);
    assert_eq!(
        tick_at(1.0, CubicStep::new(-1.5, Reciprocal).unwrap()),
        None
    );
    assert_eq!(CubicStep::new(3.0, Forward), None);
    "registers at x and 1/x read P = 15/7 at charge 2 and −3/5 at −2 from unity; charges 1 \
     and −3/4 swap (3/2, 4/5) with one product 6/5 and opposite labels; the signed rests of \
     charge 2 all hold P = 1"
        .into()
}

fn path() -> String {
    // Before settling, the order of two charges shows.
    let first = tick(1.0, 0.0).and_then(|x| tick(x, 2.0)).unwrap();
    let second = tick(1.0, 2.0).and_then(|x| tick(x, 0.0)).unwrap();
    assert!(first == 3.0 && near(second, 55.0 / 27.0, 1e-15));
    // Both landings are in the positive basin. The charge alone does not pick it.
    let golden = station_factor(2.0);
    assert!(near(rest(first, 2.0), golden, 1e-12) && near(rest(second, 2.0), golden, 1e-12));
    assert_eq!(tick(0.5, 2.0), Some(-1.0));
    assert_eq!(tick(-1.0, 2.0), Some(-1.0));
    assert_eq!(rest(0.5, 2.0), -1.0);
    // Every move among the three upper stations is a safe entry.
    for from in [0.0, 1.0, 2.0].map(station_factor) {
        for charge in [0.0, 1.0, 2.0] {
            assert_eq!(entry(from, charge), Some(Entry::Safe));
            assert!(near(rest(from, charge), station_factor(charge), 1e-12));
        }
    }
    // A move from rest 1 straight to charge 3 is a pole, and is refused.
    assert_eq!(
        hold(1.0, 3.0, 64),
        Hold::Refused {
            state: 1.0,
            ticks: 0
        }
    );
    // The rest is a fixed point: a zero of the map's displacement, where the
    // tick is flat, so nearby routes are squeezed onto it.
    let slope = (tick(golden + 1e-4, 2.0).unwrap() - tick(golden - 1e-4, 2.0).unwrap()) / 2e-4;
    assert!(slope.abs() < 1e-3);
    // On this basin the limit is constant; it is not globally linear.
    "the two routes from unity settle at the positive rest when charge 2 is held; at that same \
     charge 0.5 and -1 both land at -1 and stay. The final charge and basin matter; a first \
     move from unity straight to charge 3 is refused"
        .into()
}

fn fifth_turn() {
    use morph::experimental::rational_turn::min_linear_dimension;
    assert_eq!(min_linear_dimension(5), Some(4));
    let step = |[a, b, c, d]: [i32; 4]| [-d, a - d, b - d, c - d];
    let p = plane();
    for j in 0..4 {
        let unit = std::array::from_fn(|i| i32::from(i == j));
        let mut v = unit;
        for k in 1..=5 {
            v = step(v);
            assert_eq!(v == unit, k == 5);
        }
        for m in [1, 2] {
            let angle = 2.0 * PI * f64::from(m) / 5.0;
            let project = |v: [i32; 4]| {
                v.iter().enumerate().fold([0.0, 0.0], |[x, y], (i, &c)| {
                    let (s, t) = (i as f64 * angle).sin_cos();
                    [x + f64::from(c) * t, y + f64::from(c) * s]
                })
            };
            let turned = p.sandwich(&rotor(&p, angle), &p.vector(&project(unit)));
            let [x, y] = project(step(unit));
            assert!(near(turned[1], x, 1e-12) && near(turned[2], y, 1e-12));
        }
    }
}

fn cycle() -> String {
    fifth_turn();
    let top = rest(2.0, 3.0);
    assert!(near(top, 2.0 * (PI / 9.0).cos(), 1e-12));
    assert!(near(top.powi(3) - 3.0 * top, 1.0, 1e-12));
    // x → 2 − x² carries each rest of charge 3 to the next and returns in three.
    let next = |x: f64| 2.0 - x * x;
    let (second, third) = (next(top), next(next(top)));
    assert!(near(second, 2.0 * (7.0 * PI / 9.0).cos(), 1e-12));
    assert!(near(third, 2.0 * (5.0 * PI / 9.0).cos(), 1e-12));
    assert!(near(next(third), top, 1e-12));
    for root in [second, third] {
        assert!(near(root.powi(3) - 3.0 * root, 1.0, 1e-12));
    }

    // Each rest is twice the e₁ part of a unit vector; the map doubles the
    // turn and reflects, θ → π − 2θ.
    let p = plane();
    let angle = PI / 9.0;
    let doubled = p.gp(&rotor(&p, angle), &rotor(&p, angle));
    let v = p.sandwich(&doubled, &p.vector(&[1.0, 0.0]));
    assert!(near(-2.0 * v[1], second, 1e-12));

    // 4q³ − 27 = 81 is the nonzero square that gives one formula with whole-number
    // coefficients. No other rational charge has one: docs/proofs/pump/swap.md maps a
    // second onto x³ + y³ = 1, which Euler's theorem for cubes rules out.
    "at charge 3 the three rests are 1.8794, −1.5321 and −0.3473, twice the cosines of 20, 140 \
     and 100 degrees; x → 2 − x² carries each to the next and returns in three; no other \
     rational charge has such a formula; a separate four-coordinate fifth turn advances two \
     planes by 72° and 144° and returns all four integer basis vectors"
        .into()
}

fn family() -> String {
    let read = |x: f64, family: Orientation, charge: f64| {
        tick_at(x, CubicStep::new(charge, family).unwrap()).unwrap()
    };
    // Resets 1 and 2 both confuse forward 9/5 with reciprocal −9/8; 3 splits them.
    for (x, common) in [(1.0, 2.5), (2.0, 5.0 / 3.0)] {
        assert!(near(read(x, Forward, 1.8), common, 1e-15));
        assert!(near(read(x, Reciprocal, -1.125), common, 1e-15));
    }
    assert!(near(read(3.0, Forward, 1.8), 275.0 / 126.0, 1e-15));
    assert!(near(read(3.0, Reciprocal, -1.125), 359.0 / 162.0, 1e-15));

    // Invert the reading at 2 in each family, then let the reading at 3 decide.
    let decode = |y2: f64, y3: f64| -> Vec<(Orientation, f64)> {
        [
            (Forward, 12.0 - 17.0 / y2),
            (Reciprocal, (17.0 - 12.0 * y2) / (4.0 * y2 - 4.0)),
        ]
        .into_iter()
        .filter(|&(family, c)| {
            CubicStep::new(c, family)
                .and_then(|step| tick_at(3.0, step))
                .is_some_and(|y| near(y, y3, 1e-12))
        })
        .collect()
    };
    for (family, charge) in [
        (Forward, 0.5),
        (Reciprocal, -0.75),
        (Forward, 1.8),
        (Reciprocal, -1.125),
    ] {
        let found = decode(read(2.0, family, charge), read(3.0, family, charge));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, family);
        assert!(near(found[0].1, charge, 1e-12));
    }
    // At zero both labels drive x³ − 1: no reading separates them.
    for x in [2.0, 3.0] {
        assert_eq!(read(x, Forward, 0.0), read(x, Reciprocal, 0.0));
    }
    assert_eq!(decode(17.0 / 12.0, 55.0 / 27.0).len(), 2);

    // In the plane of the two readings each family traces a curve through the
    // unity point; continuity there already puts both labels inside every
    // fixed allowance. The charge tangents (17/144, 55/729) and (−20/144,
    // −87/729) have a nonzero outer product: the crossing is transverse, so
    // zero is a simple root of the elimination and one other collision remains.
    let h = 1e-6;
    let tangent =
        |family| [2.0, 3.0].map(|x| (read(x, family, h) - read(x, family, -h)) / (2.0 * h));
    let (f, r) = (tangent(Forward), tangent(Reciprocal));
    for (got, expected) in [
        (f[0], 17.0 / 144.0),
        (f[1], 55.0 / 729.0),
        (r[0], -20.0 / 144.0),
        (r[1], -87.0 / 729.0),
    ] {
        assert!(near(got, expected, 1e-8));
    }
    let wedge = det(&[f.to_vec(), r.to_vec()]);
    assert!(near(wedge, -379.0 / 104_976.0, 1e-8));

    // The only other collision charge lies off the dial; a reset at 1 has a pole.
    assert_eq!(CubicStep::new(379.0 / 67.0, Forward), None);
    assert_eq!(
        tick_at(1.0, CubicStep::new(-1.5, Reciprocal).unwrap()),
        None
    );
    "fresh resets at 2 and 3 name the family and charge of a held command: forward 1/2 reads \
     34/23 and 110/53, reciprocal −3/4 reads 14/9 and 193/90; resets 1 and 2 confuse forward \
     9/5 with reciprocal −9/8; the two curves cross only at unity, with outer product \
     −379/104976, so charge 0 keeps no label and a reciprocal reset at 1 meets a pole at −3/2"
        .into()
}

fn check_reversal() -> (UnifiedLaw, f64) {
    let settle = |a: f64, b: f64| UnifiedLaw::new(a, b).unwrap().rest().unwrap();
    // Forward plastic lands at 25/12 from unity and settles on ρ + 1/ρ; the
    // reciprocal law shares that trace and reads 1/ρ from it.
    let plastic = settle(0.0, -1.0);
    let landing = UnifiedLaw::forward(1.0).unwrap().tick(2.0).unwrap();
    assert!(near(landing, 25.0 / 12.0, 1e-15));
    assert!(near(plastic.root, rest(1.0, 1.0), 1e-14));
    let mirror = settle(1.0, 0.0);
    assert_eq!(mirror.trace, plastic.trace);
    assert!(near(mirror.root * plastic.root, 1.0, 1e-15));
    // The heptagon law x³ + x² − 2x − 1 is (1, −2).
    assert!(near(
        settle(1.0, -2.0).root,
        2.0 * (2.0 * PI / 7.0).cos(),
        1e-14
    ));
    // A law whose coefficients add to zero rests exactly at unity.
    assert_eq!(settle(0.5, -0.5).root, 1.0);

    // On chart H the rest is boost(ln x). Twice the e₁ reading of its sandwich
    // is the trace; the reversed law is the reversed boost, which flips only
    // the e₂ part, and that part has the sign of a + b (e₂² = −1 negates its
    // dot).
    let h = hyperbolic();
    let (e1, e2) = (h.vector(&[1.0, 0.0]), h.vector(&[0.0, 1.0]));
    let image = |x: f64| h.sandwich(&boost(&h, x.ln()), &e1);
    let (seen, back) = (image(plastic.root), image(mirror.root));
    assert!(near(2.0 * h.dot(&e1, &seen), plastic.trace, 1e-14));
    assert!(near(h.dot(&e1, &seen), h.dot(&e1, &back), 1e-15));
    let side = |v| -h.dot(&e2, v);
    assert!(near(side(&seen), -side(&back), 1e-15));
    assert!(side(&seen) < 0.0 && side(&back) > 0.0);

    // Laguerre's tick commutes with that reversal. Both pumps start at unity,
    // the reversal's fixed point, and land as reversed boosts of each other;
    // the Newton landings 3/2 and 4/5 do not.
    let (forward, reciprocal) = (
        UnifiedLaw::forward(1.0).unwrap(),
        UnifiedLaw::reciprocal(1.0).unwrap(),
    );
    let (ticked, mirrored) = (
        image(forward.laguerre(1.0).unwrap()),
        image(reciprocal.laguerre(1.0).unwrap()),
    );
    assert!(near(h.dot(&e1, &ticked), h.dot(&e1, &mirrored), 1e-15));
    assert!(near(side(&ticked), -side(&mirrored), 1e-15));
    assert!(near(forward.laguerre(1.0).unwrap(), 1.325_694, 1e-6));
    let newton = |law: UnifiedLaw| {
        let [a, b] = law.coefficients();
        1.0 - law.at(1.0) / (3.0 + 2.0 * a + b)
    };
    let (pushed, pulled) = (newton(forward), newton(reciprocal));
    assert!(near(pushed, 1.5, 1e-15) && near(pulled, 0.8, 1e-15));
    assert!(near(pushed * pulled, 1.2, 1e-15));

    check_half_boost(&h, &e1, &e2);

    // The mirror holds in every degree for a law with constant −1: plastic's
    // quintic x⁵ − x⁴ − 1 from 3/2 and its reversal x⁵ + x − 1 from 2/3 land
    // as reversed boosts of each other.
    let quintic = MonicLaw::new(&[-1.0, 0.0, 0.0, 0.0, -1.0]).unwrap();
    let reversal = quintic.reversed().unwrap();
    assert_eq!(reversal.lower(), [-1.0, 1.0, 0.0, 0.0, 0.0]);
    let (out, back) = (
        image(quintic.tick(1.5).unwrap()),
        image(reversal.tick(1.0 / 1.5).unwrap()),
    );
    assert!(near(h.dot(&e1, &out), h.dot(&e1, &back), 1e-15));
    assert!(near(side(&out), -side(&back), 1e-15));
    assert!(near(quintic.tick(1.5).unwrap(), 1.323_232, 1e-6));

    (forward, plastic.root)
}

fn check_half_boost(h: &Alg, e1: &Mv, e2: &Mv) {
    // The landing from unity is a perfect square. Forward charge 5 sits on the
    // 60° triangle (3, 8, 7) and lands at (3/2)²: the half boost reads the
    // hyperbola point (13/12, −5/12), doubling it gives the landing, and
    // reversing the law reverses the whole boost.
    let five = UnifiedLaw::forward(5.0).unwrap();
    let half = boost(h, 1.5_f64.ln());
    let point = h.sandwich(&half, e1);
    assert!(near(h.dot(e1, &point), 13.0 / 12.0, 1e-15));
    assert!(near(-h.dot(e2, &point), -5.0 / 12.0, 1e-15));
    let landed = boost(h, five.laguerre(1.0).unwrap().ln());
    assert!(close(&h.gp(&half, &half), &landed, 1e-15));
    let returned = boost(h, five.reversed().laguerre(1.0).unwrap().ln());
    assert!(close(&returned, &h.rev(&landed), 1e-15));
}

fn check_turns(forward: UnifiedLaw, plastic: f64) {
    // On a − b = 3 the Hessian is a multiple of x² + x + 1, so the turn fixes
    // ω and ω̄. The chart (x − ω)/(x − ω̄) puts each real x on the unit circle;
    // the heptagon rests form an equilateral triangle, the turn −1/(1 + x) is
    // the rotor by −120°, and e₁v cubed is the turn by 2θ, cot θ = (a + b)/(3√3).
    let heptagon = UnifiedLaw::new(1.0, -2.0).unwrap();
    assert_eq!(heptagon.hessian(), [7.0; 3]);
    let e = plane();
    let circle = |x: f64| {
        let norm = x * x + x + 1.0;
        e.vector(&[
            (x * x + x - 0.5) / norm,
            -(3.0_f64.sqrt()) * (x + 0.5) / norm,
        ])
    };
    let rests = heptagon.cyclic_rests().unwrap();
    let theta = (3.0 * 3.0_f64.sqrt()).atan2(-1.0);
    let axis = e.vector(&[1.0, 0.0]);
    let e12 = e.gp(&axis, &e.vector(&[0.0, 1.0]));
    let cube = add(
        &e.scalar((2.0 * theta).cos()),
        &times(&e12, (2.0 * theta).sin()),
    );
    let turn = rotor(&e, -2.0 * PI / 3.0);
    for (k, &x) in rests.iter().enumerate() {
        assert!(near(
            x,
            2.0 * (2.0 * (k + 1) as f64 * PI / 7.0).cos(),
            1e-14
        ));
        let v = circle(x);
        assert!(near(e.dot(&v, &v), 1.0, 1e-15));
        assert!(close(
            &e.sandwich(&turn, &v),
            &circle(rests[(k + 1) % 3]),
            1e-14
        ));
        let even = e.gp(&axis, &v);
        assert!(close(&e.gp(&e.gp(&even, &even), &even), &cube, 1e-14));
    }
    check_plastic_turn(&e, &axis, forward, plastic);
    check_rational_turn(&e, &turn, circle);
}

fn complex_mul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn complex_over(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let ratio = complex_mul(a, [b[0], -b[1]]);
    let norm = b[0] * b[0] + b[1] * b[1];
    [ratio[0] / norm, ratio[1] / norm]
}

fn check_plastic_turn(e: &Alg, axis: &Mv, forward: UnifiedLaw, plastic: f64) {
    // Off that line the turn needs √Δ. Forward plastic has Δ = −23, and its
    // turn [[−9 + √−23, −2], [6, 9 + √−23]] fixes the real Hessian roots
    // h± = (−9 ± √69)/6. The chart (x − h₊)/(x − h₋) puts ρ on the positive
    // axis and the three rests on an equilateral triangle about the origin;
    // the turn is the rotor by +120°, and the outer product of two edges from
    // ρ, the triangle's oriented face, is positive.
    let plastic_turn = forward.turn().unwrap();
    let mobius = |x: [f64; 2]| {
        let [[a, b], [c, d]] = plastic_turn;
        let (top, bottom) = (complex_mul(a, x), complex_mul(c, x));
        complex_over(
            [top[0] + b[0], top[1] + b[1]],
            [bottom[0] + d[0], bottom[1] + d[1]],
        )
    };
    let root69 = 69.0_f64.sqrt();
    let (inner, outer) = ((-9.0 + root69) / 6.0, (-9.0 - root69) / 6.0);
    let chart = |x: [f64; 2]| e.vector(&complex_over([x[0] - inner, x[1]], [x[0] - outer, x[1]]));
    let half = (3.0 * plastic * plastic - 4.0).sqrt() / 2.0;
    let triple = [
        [plastic, 0.0],
        [-plastic / 2.0, half],
        [-plastic / 2.0, -half],
    ];
    let third = rotor(e, 2.0 * PI / 3.0);
    for (k, &x) in triple.iter().enumerate() {
        let next = triple[(k + 1) % 3];
        assert!(close(&e.vector(&mobius(x)), &e.vector(&next), 1e-14));
        assert!(close(&e.sandwich(&third, &chart(x)), &chart(next), 1e-14));
    }
    assert!(near(e.dot(axis, &chart(triple[0])), 0.342_178, 1e-6));
    let corners = triple.map(chart);
    let edge = |k: usize| add(&corners[k], &times(&corners[0], -1.0));
    let face = e.top(&e.wedge(&edge(1), &edge(2)));
    assert!(near(face, 0.304_198, 1e-6));
}

fn check_rational_turn(e: &Alg, turn: &Mv, circle: impl Fn(f64) -> Mv) {
    // A rational turn off the line is the line's turn moved by a stretch and a
    // shift. At (−3, −4), Δ = 7² and the turn is [[−1, −1], [3, 2]]. The map
    // x ↦ (x − 1)/3 sends ω to the Hessian root h = −1/2 + i/(2√3) and the
    // rests of the line law at (−12, −15) onto this law's rests. A real affine
    // map keeps the chart: (g(x) − g(ω))/(g(x) − g(ω̄)) = (x − ω)/(x − ω̄). So
    // in the chart about h the rests sit exactly where the line law's sit about
    // ω, and the turn is the same −120° rotor.
    let moved = UnifiedLaw::new(-3.0, -4.0).unwrap();
    let exact = ExactTurn::new(-3, -4).unwrap();
    let rational = exact.rational_matrix().unwrap();
    let partner = exact.line_partner().unwrap();
    assert_eq!(
        (partner.stretch, partner.shift, partner.coefficient),
        ((1, 3), (-1, 3), (-12, 1))
    );
    assert_eq!(rational, [[-1, -1], [3, 2]]);
    let [[a, b], [c, d]] = rational.map(|row| row.map(|entry| entry as f64));
    let line = UnifiedLaw::new(-12.0, -15.0)
        .unwrap()
        .cyclic_rests()
        .unwrap();
    let centre = [-0.5, 0.5 / 3.0_f64.sqrt()];
    let about = |y: f64| {
        e.vector(&complex_over(
            [y - centre[0], -centre[1]],
            [y - centre[0], centre[1]],
        ))
    };
    for (k, &x) in line.iter().enumerate() {
        let (y, next) = ((x - 1.0) / 3.0, (line[(k + 1) % 3] - 1.0) / 3.0);
        assert!(near(moved.at(y), 0.0, 1e-12));
        assert!(near((a * y + b) / (c * y + d), next, 1e-12));
        assert!(close(&about(y), &circle(x), 1e-14));
        assert!(close(&e.sandwich(turn, &about(y)), &about(next), 1e-14));
    }
}

fn check_lehmer_landings() {
    let e = plane();
    // A palindromic law's Laguerre pair at a point of the unit circle is closed
    // under z ↦ 1/z̄, which on chart E(2) is the vector inverse v/(v·v). For
    // Lehmer's polynomial, both landings stay on the circle or swap across it.
    let lehmer = [1.0, 1.0, 0.0, -1.0, -1.0, -1.0, -1.0, -1.0, 0.0, 1.0];
    let inverse = |v: &Mv| times(v, 1.0 / e.dot(v, v));
    let (mut kept, mut swapped) = (0, 0);
    for k in 0..399 {
        let (sin, cos) = (2.0 * PI * f64::from(k) / 399.0).sin_cos();
        let [a, b] = laguerre_pair(&lehmer, (cos, sin)).map(|(x, y)| e.vector(&[x, y]));
        assert!(close(&e.gp(&a, &inverse(&a)), &e.scalar(1.0), 1e-14));
        if close(&inverse(&a), &a, 1e-9) && close(&inverse(&b), &b, 1e-9) {
            kept += 1;
        } else {
            assert!(close(&inverse(&a), &b, 1e-9) && close(&inverse(&b), &a, 1e-9));
            swapped += 1;
        }
    }
    assert_eq!((kept, swapped), (378, 21));
}

fn unify() -> String {
    let (forward, plastic) = check_reversal();
    check_turns(forward, plastic);
    check_lehmer_landings();

    assert_eq!(UnifiedLaw::new(f64::NAN, 0.0), None);
    assert_eq!(UnifiedLaw::new(-3.0, -1.0).unwrap().rest(), None);
    assert_eq!(forward.laguerre(0.0), None);
    assert_eq!(forward.cyclic_rests(), None);
    assert_eq!(MonicLaw::new(&[1.0]), None);
    assert_eq!(MonicLaw::new(&[-1.0, 0.0]).unwrap().tick(-1.0), None);
    assert_eq!(UnifiedLaw::new(1.0, -1.0).unwrap().turn(), None);
    assert_eq!(ExactTurn::new(0, -1).unwrap().rational_matrix(), None);
    "forward plastic lands at 25/12 and settles on the trace 2.0796, read as 1.3247 because \
     a + b < 0; reciprocal plastic reads 0.7549 from the same trace; (1, −2) rests at \
     2cos(2π/7) = 1.2470 and (1/2, −1/2) at exactly 1; the e₁ reading of the boost cannot \
     tell a law from its reversal, the e₂ part has the sign of a + b, and a = −3 is refused; \
     Laguerre from unity lands at 1.3257 and 0.7543, reversed boosts of each other, where \
     Newton lands at 3/2 and 4/5; on a − b = 3 the heptagon rests sit 120° apart on the \
     circle chart, −1/(1 + x) is the −120° rotor, and each rest's chart angle tripled is \
     2θ = 201.79°; plastic's turn [[−9 + √−23, −2], [6, 9 + √−23]] fixes the Hessian roots \
     (−9 ± √69)/6, and in their chart it is the +120° rotor carrying ρ at 0.3422 to the \
     complex rests, a triangle whose oriented face 0.3042 is positive; at (−3, −4), Δ = 7² and \
     the integer turn [[−1, −1], [3, 2]] is the line's −1/(1 + x) moved by x ↦ (x − 1)/3 \
     from the line law (−12, −15): about the Hessian root −1/2 + i/(2√3) the rests sit where \
     that law's sit about ω and the turn is the same −120° rotor; forward charge 5 lands from unity at (3/2)², a doubled boost through the \
     hyperbola point (13/12, −5/12) that reversing the law reverses; in degree 5 plastic's quintic \
     from 3/2 lands at 1.3232 and its reversal from 2/3 at 0.7557, reversed boosts; \
     Lehmer's Laguerre pair at 399 circle points is closed under v ↦ v⁻¹, 378 landing on \
     the circle and 21 swapping across it"
        .into()
}

/// Laguerre's two landings `z − nf/(f′ ± √D)` of a monic real law with lower
/// coefficients `lower` at a complex point `z`, as (re, im) pairs.
fn laguerre_pair(lower: &[f64], z: (f64, f64)) -> [(f64, f64); 2] {
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let div = |a: (f64, f64), b: (f64, f64)| {
        let (re, im) = mul(a, (b.0, -b.1));
        let norm = b.0 * b.0 + b.1 * b.1;
        (re / norm, im / norm)
    };
    let (mut value, mut slope, mut half) = ((1.0, 0.0), (0.0, 0.0), (0.0, 0.0));
    for &c in lower.iter().rev() {
        let h = mul(half, z);
        half = (h.0 + slope.0, h.1 + slope.1);
        let s = mul(slope, z);
        slope = (s.0 + value.0, s.1 + value.1);
        let v = mul(value, z);
        value = (v.0 + c, v.1);
    }
    let n = lower.len() as f64;
    let (squared, product) = (mul(slope, slope), mul(value, half));
    let radicand = (
        (n - 1.0) * ((n - 1.0) * squared.0 - 2.0 * n * product.0),
        (n - 1.0) * ((n - 1.0) * squared.1 - 2.0 * n * product.1),
    );
    let r = radicand.0.hypot(radicand.1);
    let root = (
        ((r + radicand.0) / 2.0).sqrt(),
        ((r - radicand.0) / 2.0).sqrt().copysign(radicand.1),
    );
    [1.0, -1.0].map(|sign| {
        let step = div(
            (n * value.0, n * value.1),
            (slope.0 + sign * root.0, slope.1 + sign * root.1),
        );
        (z.0 - step.0, z.1 - step.1)
    })
}
