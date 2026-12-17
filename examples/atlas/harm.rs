//! Checks for the harmonic mechanisms: the six-step clock and the two-sided
//! read, the boost-and-turn number outside the forward range, readings taken
//! every few steps, and neighbor reflections.

use std::f64::consts::PI;

use morph::{
    cubic::{CubicStep, Orientation},
    experimental::{
        dial,
        joining::{long_next, long_prev, short_next},
        pump::{Hold, hold},
        reflections::word,
        shunt::{open_stub, parallel_open_stubs},
        star::{Regime, StarLadder},
        unit_law::{self, Growth},
    },
};

use crate::{
    Card,
    ga::{Alg, Mv, add, close, det, euclid, grade, near, plane, rotor, times},
    poly_mul, station_factor,
};

#[path = "harm_null.rs"]
mod null;

pub const CARDS: &[Card] = &[
    Card {
        id: "HARM.READ",
        arrow: "turn + reading; forgets",
        witness: read,
    },
    Card {
        id: "HARM.SALEM",
        arrow: "ratio + turn; keeps",
        witness: salem,
    },
    Card {
        id: "HARM.STRIDE",
        arrow: "reading; forgets",
        witness: stride,
    },
    Card {
        id: "HARM.REFLECT",
        arrow: "step; keeps",
        witness: reflect,
    },
    Card {
        id: "HARM.NULL",
        arrow: "reading; forgets",
        witness: null::expanding_blade,
    },
];

fn read() -> String {
    // A window on the six-step clock returns after six backward steps and is
    // negated after three.
    let clock = [1, 0, -1, -1, 0];
    let mut window = clock;
    for step in 1..=6 {
        window = long_prev(window).unwrap();
        assert_eq!(window == clock, step == 6);
        assert_eq!(window == clock.map(|c| -c), step == 3);
    }
    // The forward window ALSO contains a plastic triple. Lift a cubic
    // history, advance it in five slots, and compare with the cubic tick.
    let spectrum = unit_law::read(&[-1, 0, 0, 0, -1, 1]).unwrap();
    assert_eq!(spectrum.turns, [(6, 1)]);
    assert_eq!(spectrum.residual, Growth::Pisot);
    let lift = |[a, b, c]: [i64; 3]| [a, b, c, a + b, b + c];
    let cubic = [1, 2, 3];
    assert_eq!(
        long_next(lift(cubic)),
        Some(lift(short_next(cubic).unwrap()))
    );
    assert_eq!(long_next(clock).and_then(long_prev), Some(clock));
    // The backward step T obeys T⁵ + T − 1 = 0 on every window.
    let start = [2, 1, 2, 2, 3];
    let once = long_prev(start).unwrap();
    let fifth = (0..4).fold(once, |w, _| long_prev(w).unwrap());
    assert!((0..5).all(|i| fifth[i] + once[i] - start[i] == 0));

    // z = cos θ + e₁e₂ sin θ and its reverse are two lifts of one reading
    // x = z + z⁻¹; the reading x³ − 3x = 1 is twice the scalar part of z³.
    let p = plane();
    let angle = PI / 9.0;
    let (z, reversed) = (rotor(&p, -2.0 * angle), rotor(&p, 2.0 * angle));
    let power = |z: &Mv, n: usize| (1..n).fold(z.clone(), |acc, _| p.gp(&acc, z));
    let x = 2.0 * z[0];
    assert!(near(2.0 * power(&z, 3)[0], 1.0, 1e-12) && near(x * x * x - 3.0 * x, 1.0, 1e-12));
    // The two oriented samples suffice: 3·5 − 2·7 = 1.
    let [sixth, mirror] = [&z, &reversed].map(|turn| {
        let fifth = power(turn, 5);
        let sixth = p.gp(&fifth, turn);
        let seventh = p.gp(&sixth, turn);
        assert!(near(seventh[0], x * sixth[0] - fifth[0], 1e-12));
        let recovered = p.gp(&power(&fifth, 3), &power(&p.rev(&seventh), 2));
        assert!(close(&recovered, turn, 1e-12));
        sixth
    });
    assert!(near(2.0 * sixth[0], -1.0, 1e-12));
    assert!(near(sixth[0], mirror[0], 1e-12));
    assert!(near(sixth[3], -mirror[3], 1e-12));
    let Hold::Rested { state, .. } = hold(2.0, 3.0, 64) else {
        panic!("charge 3 did not settle")
    };
    assert!(near(state, x, 1e-12));
    shunt_shear();
    "the clock window 1, 0, −1, −1, 0 is negated after three backward steps and returns after \
     six; at 20 degrees the reading 2·cos(20°) = 1.8794 is the dial's rest at charge 3, and \
     the turn and its mirror image give the same reading, so the reading cannot tell them apart"
        .into()
}

fn shunt_shear() {
    let alg = Alg::new(&[1.0, 0.0]);
    let e1 = alg.blade(1);
    let e0 = alg.blade(2);
    let blade = alg.gp(&e0, &e1);
    let rotor = |b| add(&alg.scalar(1.0), &times(&blade, b / 2.0));
    let t = CubicStep::new(1.0, Orientation::Reciprocal)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let children = [t.powi(2), t.powi(3)];
    let parent = open_stub(1.0, 1.0).unwrap();
    let split = parallel_open_stubs(&children, 1.0).unwrap();
    let split_rotor = alg.gp(&rotor(children[0]), &rotor(children[1]));
    let state = alg.vector(&[2.0, -3.0]);
    let expected = alg.vector(&[2.0, -3.0 + 2.0 * parent.susceptance]);
    let moved = alg.sandwich(&split_rotor, &state);
    assert!(close(&moved, &expected, 1e-14));
    assert!(close(
        &alg.sandwich(&alg.rev(&split_rotor), &moved),
        &state,
        1e-14
    ));
    assert!(close(&alg.sandwich(&split_rotor, &e0), &e0, 1e-14));
    assert!(split.slope < parent.slope);
}

fn salem_clock(sigma: f64) {
    // The five-sample parent also admits a bounded alternating history.
    let forward = |w: [i64; 5]| [w[1], w[2], w[3], w[4], 2 * w[3] + 2 * w[2] - w[0]];
    let backward = |w: [i64; 5]| [2 * w[2] + 2 * w[1] - w[4], w[0], w[1], w[2], w[3]];
    let seed = [1, 1, 1, 1, 2];
    let mut window = seed;
    // The fifth sample distinguishes clocks that the first four cannot.
    let residual = morph::experimental::joining::salem_clock_residual;
    let mut mixed = [1, 1, 1, 1, 3];
    let mut alternating = [1, -1, 1, -1, 1];
    let mut sign = 1;
    for _ in 0..60 {
        assert_eq!(residual(window), 0);
        assert_eq!(residual(mixed), sign);
        assert_eq!(
            alternating.map(i128::from),
            [sign, -sign, sign, -sign, sign]
        );
        assert_eq!(residual(alternating), 3 * sign);
        mixed = forward(mixed);
        alternating = forward(alternating);
        sign = -sign;
        window = forward(window);
    }
    assert!(near(window[4] as f64 / window[3] as f64, sigma, 1e-9));
    assert_eq!((0..60).fold(window, |w, _| backward(w)), seed);
}

fn salem_versor(sigma: f64, low: f64) -> f64 {
    // A boost by ln σ in one plane times a turn in the plane orthogonal to it
    // has characteristic polynomial x⁴ − x³ − x² − x + 1.
    let s = Alg::new(&[1.0, 1.0, 1.0, -1.0]);
    let boost = add(
        &s.scalar((sigma.ln() / 2.0).cosh()),
        &times(&s.blade(0b1001), (sigma.ln() / 2.0).sinh()),
    );
    let angle = (low / 2.0).acos();
    let turn = add(
        &s.scalar((angle / 2.0).cos()),
        &times(&s.blade(0b0110), -(angle / 2.0).sin()),
    );
    let versor = s.gp(&boost, &turn);
    let mut matrix = [[0.0; 4]; 4];
    for column in 0..4 {
        let image = s.sandwich(&versor, &s.blade(1 << column));
        for (row, line) in matrix.iter_mut().enumerate() {
            line[column] = image[1 << row];
        }
    }
    let multiply = |a: &[[f64; 4]; 4], b: &[[f64; 4]; 4]| {
        let mut out = [[0.0; 4]; 4];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        out
    };
    let second = multiply(&matrix, &matrix);
    let third = multiply(&second, &matrix);
    let fourth = multiply(&third, &matrix);
    for i in 0..4 {
        for j in 0..4 {
            let identity = f64::from(u8::from(i == j));
            let residue = fourth[i][j] - third[i][j] - second[i][j] - matrix[i][j] + identity;
            assert!(residue.abs() < 1e-9);
        }
    }
    assert!(near((0..4).map(|i| matrix[i][i]).sum::<f64>(), 1.0, 1e-12));
    // A pure boost fixes e₂; the quartic sends part of it along e₃.
    assert!(!near(matrix[2][1], 0.0, 1e-12));
    angle
}

fn salem() -> String {
    let high = (1.0 + 13.0_f64.sqrt()) / 2.0;
    let low = (1.0 - 13.0_f64.sqrt()) / 2.0;
    let sigma = (high + (high * high - 4.0).sqrt()) / 2.0;
    assert!(near(sigma, 1.722_083_805_739_04, 1e-12));
    share_arc(sigma);
    assert!(near(
        sigma.powi(4) - sigma.powi(3) - sigma.powi(2) - sigma + 1.0,
        0.0,
        1e-12
    ));
    assert_eq!(poly_mul(&[1, 1], &[1, -1, -1, -1, 1]), [1, 0, -2, -2, 0, 1]);
    salem_clock(sigma);
    let angle = salem_versor(sigma, low);

    // In the port realization only the SUM of surface and bulk oriented
    // areas is invariant. Check the 2-form on a basis of all six bivectors.
    let e = euclid(4);
    let area = |a: [i64; 4], b: [i64; 4]| {
        let blade = e.wedge(
            &e.vector(&a.map(|x| x as f64)),
            &e.vector(&b.map(|x| x as f64)),
        );
        blade[0b0101] + blade[0b1010]
    };
    for g in [0, 1, 2, 4] {
        let tick = |w: [i64; 4]| morph::experimental::joining::port::next(w, -g * w[2]).unwrap();
        for i in 0..4 {
            for j in i + 1..4 {
                let a = std::array::from_fn(|k| i64::from(k == i));
                let b = std::array::from_fn(|k| i64::from(k == j));
                assert_eq!(area(tick(a), tick(b)), area(a, b));
            }
        }
    }
    // Five residuals from a nominated parked tick. Three sources are
    // independent; using the bad meter for feedback is not a fourth one.
    let q = euclid(5);
    let meter = q.vector(&[1., 0., 0., 0., 1.]);
    let surface = q.vector(&[0., 1., 1., 1., 0.]);
    let bulk = q.vector(&[0., 0., 1., 0., 0.]);
    let reused = add(&meter, &times(&surface, -1.0));
    let volume = q.wedge(&q.wedge(&meter, &surface), &bulk);
    assert!(volume.iter().any(|c| *c != 0.0));
    for other in [&meter, &surface, &bulk] {
        assert!(q.wedge(&reused, other).iter().any(|c| *c != 0.0));
    }
    assert!(q.wedge(&volume, &reused).iter().all(|c| *c == 0.0));
    // A tape ending at the event sees only the shared residual endpoint.
    let endpoint = q.vector(&[1., 0., 0., 0., 0.]);
    let clipped = |v: &Mv| times(&endpoint, v[1]);
    assert_eq!(clipped(&meter), clipped(&reused));
    assert!(
        q.wedge(&clipped(&meter), &clipped(&reused))
            .iter()
            .all(|c| *c == 0.0)
    );
    // The forward station is out of range, but a reciprocal step matches the stretch.
    let charge = dial::charge(sigma, Orientation::Forward).unwrap();
    assert!(near(charge, 2.385, 1e-3));
    assert!(CubicStep::new(charge, Orientation::Forward).is_none());
    let reciprocal_charge = dial::charge(sigma, Orientation::Reciprocal).unwrap();
    let step = CubicStep::new(reciprocal_charge, Orientation::Reciprocal).unwrap();
    assert!(near(step.scale().factor().unwrap(), sigma, 1e-12));
    let rung = |y: f64| y.ln() / sigma.ln();
    assert!(near(rung(sigma + 1.0), 1.842, 1e-3) && near(rung(sigma - 1.0), -0.599, 1e-3));
    format!(
        "The quartic combines a stretch ≈ {sigma:.4} and a turn ≈ {:.1}°. The five-sample \
         rule reverses exactly and also admits a sign flip with no growth. Forward charge \
         ≈ {charge:.3} is refused; reciprocal charge ≈ {reciprocal_charge:.3} matches the \
         stretch alone. In the coupled ports the sum of oriented areas stays fixed \
         even when the motion is unbounded.",
        angle.to_degrees()
    )
}

// Two half-angle vectors represent the ends of an oriented arc. The grade-0
// and grade-2 parts of their geometric product give its dot and signed area.
fn share_arc(sigma: f64) {
    use morph::experimental::arc::warped_fraction;
    let p = plane();
    let a = (sigma - 1.0) / (sigma + 1.0);
    let squeezed = |turns: f64| {
        let (s, c) = (PI * turns).sin_cos();
        p.vector(&[(1.0 + a) * c, (1.0 - a) * s])
    };
    for (start, width) in [(0.125, 1.0 / 3.0), (0.875, 0.75)] {
        let product = p.gp(&squeezed(start), &squeezed(start + width));
        assert!(near(product[3], (1.0 - a * a) * (PI * width).sin(), 1e-14));
        assert!(near(
            product[3].atan2(product[0]) / PI,
            warped_fraction(a, start, width).unwrap(),
            1e-14
        ));
    }
    assert_eq!(warped_fraction(1.0, 0.0, 0.5), None);
}

fn stride() -> String {
    // The newest value after j·k short steps, as a reader of the first window.
    let rows = |k: usize| -> Vec<Vec<f64>> {
        (0..3)
            .map(|j| {
                [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
                    .iter()
                    .map(|&unit| {
                        let end = (0..j * k).fold(unit, |w, _| short_next(w).unwrap());
                        end[2] as f64
                    })
                    .collect()
            })
            .collect()
    };
    // The three readers span the whole lattice at strides 1 to 5, and a
    // sublattice of index 5 at stride 6: their wedge is the index.
    let index: Vec<f64> = (1..=6).map(|k| det(&rows(k)).abs()).collect();
    assert_eq!(index, [1.0, 1.0, 1.0, 1.0, 1.0, 5.0]);
    assert_eq!(
        rows(6),
        [[0.0, 0.0, 1.0], [2.0, 3.0, 2.0], [9.0, 16.0, 12.0]]
    );

    let e = euclid(3);
    let readings = |window: [f64; 3]| {
        rows(6)
            .iter()
            .map(|r| e.dot(&e.vector(r), &e.vector(&window)))
            .collect::<Vec<f64>>()
    };
    assert_eq!(readings([1.0, 1.0, 1.0]), [1.0, 7.0, 37.0]);
    // Decoding needs two divisions by 5; a reading that fails them is caught.
    let decode = |y: [i64; 3]| {
        let (p, q) = (y[1] - 2 * y[0], y[2] - 12 * y[0]);
        let (a, b) = (16 * p - 3 * q, 2 * q - 9 * p);
        (a % 5 == 0 && b % 5 == 0).then_some([a / 5, b / 5, y[0]])
    };
    assert_eq!(decode([1, 7, 37]), Some([1, 1, 1]));
    assert_eq!(decode([1, 7, 38]), None);
    // An error of exactly 5 passes the test and decodes to a wrong window.
    assert_eq!(decode([1, 7, 42]), Some([-2, 3, 1]));
    "read every sixth step, the window 1, 1, 1 gives 1, 7, 37; such readings fill only one \
     fifth of all whole-number triples, so 1, 7, 38 is caught as impossible while 1, 7, 42 \
     passes and decodes to a wrong window; at strides 1 to 5 every triple is possible and \
     nothing is caught"
        .into()
}

fn reflect() -> String {
    // On a star, vertex 0 is the hub; an update replaces a value by the sum of
    // its neighbors minus itself.
    fn update(x: &mut [i64], vertex: usize) {
        let neighbors = if vertex == 0 {
            x[1..].iter().sum::<i64>()
        } else {
            x[0]
        };
        x[vertex] = neighbors - x[vertex];
    }
    fn lap(x: &mut [i64]) {
        (0..x.len()).for_each(|vertex| update(x, vertex));
    }
    let form = |x: &[i64]| x.iter().map(|v| v * v).sum::<i64>() - x[0] * x[1..].iter().sum::<i64>();
    // Each update is its own inverse and keeps the form.
    let mut x = vec![3, -1, 4, 1];
    let before = (x.clone(), form(&x));
    update(&mut x, 0);
    assert_eq!(form(&x), before.1);
    update(&mut x, 0);
    assert_eq!(x, before.0);
    // Three leaves: a lap returns after six.
    for _ in 0..6 {
        lap(&mut x);
        assert_eq!(form(&x), before.1);
    }
    assert_eq!(x, before.0);
    // The hub-seeded orbit approaches the growing mode on the equal-leaf plane.
    let mut wide = vec![1_i64, 0, 0, 0, 0, 0];
    let mut hubs = Vec::new();
    for _ in 0..15 {
        lap(&mut wide);
        hubs.push(wide[0] as f64);
        assert_eq!(form(&wide), 1);
    }
    // Its limiting ratio is the square of the dial's rest at charge 2.
    let golden = station_factor(2.0);
    assert!(near(hubs[14] / hubs[13], golden * golden, 1e-9));

    let contrast = [0, 1, -1, 0, 0, 0];
    let mut leaves = contrast;
    lap(&mut leaves);
    assert_eq!(leaves, contrast.map(|x| -x));
    lap(&mut leaves);
    assert_eq!(leaves, contrast);

    // On a two-vertex path the update is the reflection −a x a, with the two
    // unit vectors 120 degrees apart; the lap is a turn of order three.
    let p = plane();
    let a = p.vector(&[1.0, 0.0]);
    let b = p.vector(&[-0.5, 0.75_f64.sqrt()]);
    let embed = |x: [f64; 2]| add(&times(&a, x[0]), &times(&b, x[1]));
    let mirror = |axis: &Mv, v: &Mv| times(&p.gp(&p.gp(axis, v), axis), -1.0);
    let start = [2.0, 5.0];
    let after_a = [start[1] - start[0], start[1]];
    let after_b = [after_a[0], after_a[0] - after_a[1]];
    assert!(close(&mirror(&a, &embed(start)), &embed(after_a), 1e-12));
    assert!(close(&mirror(&b, &embed(after_a)), &embed(after_b), 1e-12));
    let both = p.gp(&b, &a);
    let cubed = p.gp(&p.gp(&both, &both), &both);
    assert!(close(&cubed, &p.scalar(1.0), 1e-12) || close(&cubed, &p.scalar(-1.0), 1e-12));
    rung_rotors();
    let stretch = star_sandwich();
    let lehmer = signature_passage();
    format!(
        "replacing a value by its neighbors' sum minus itself undoes itself and keeps the form \
         Σx² − Σ(neighbor products); round a star with three leaves the lap returns after six, \
         with five leaves the growing mode stretches by 2.618 per lap, but a zero-sum leaf \
         contrast returns after two; on two vertices it is a mirror reflection and \
         the lap is a third of a turn; on the E8 tree the lap is four plane rotors at 2πm/30 for \
         m = 1, 7, 11, 13, all at odd half-turns after 15 laps, so that lap alone is −I; on the \
         hyperbolic star with arms 2, 2, 3 the product of its eight root vectors is one versor \
         in signature (7, 1) whose sandwich stretches a null vector by {stretch:.6}, the \
         Coxeter polynomial's root from `StarLadder`; lengthening the E8 tree's long arm turns \
         its last basis square from +1 through 0 to −1, so the same sandwich returns after 30 \
         laps at rank 8, shears along the null vector at rank 9 and stretches a light ray by \
         Lehmer's {lehmer:.6} at rank 10"
    )
}

/// A tree's simple roots as vectors in the tree's own form. Factoring the
/// Cartan form as Uᵀ·diag(d)·U gives orthogonal basis vectors whose squares
/// are the signs of d, and each simple root is a vector of square 2 with
/// coordinates √|d|·U. A reflection is v ↦ −α·v·α/2, so the lap, the product
/// of all the reflections, is the sandwich by the product α₀α₁⋯ of the roots
/// divided by 2^rank. Only the last pivot may vanish; its basis vector then
/// has square zero and coordinate U. Returns the algebra, the pivots and the
/// lap's images of the basis vectors.
fn root_frame(rank: usize, edges: &[(usize, usize)]) -> (Alg, Vec<f64>, Vec<Vec<f64>>) {
    let mut form = vec![vec![0.0; rank]; rank];
    for (i, row) in form.iter_mut().enumerate() {
        row[i] = 2.0;
    }
    for &(i, j) in edges {
        form[i][j] = -1.0;
        form[j][i] = -1.0;
    }
    let (mut rest, mut pivots, mut upper) = (
        form.clone(),
        vec![0.0_f64; rank],
        vec![vec![0.0; rank]; rank],
    );
    for k in 0..rank {
        pivots[k] = rest[k][k];
        if pivots[k].abs() < 1e-9 {
            assert_eq!(k, rank - 1, "only the last pivot may vanish");
            (pivots[k], upper[k][k]) = (0.0, 1.0);
            break;
        }
        for j in k..rank {
            upper[k][j] = rest[k][j] / pivots[k];
        }
        for i in k + 1..rank {
            for j in k + 1..rank {
                rest[i][j] -= rest[i][k] * rest[k][j] / pivots[k];
            }
        }
    }
    let squares: Vec<f64> = pivots
        .iter()
        .map(|&d| if d == 0.0 { 0.0 } else { d.signum() })
        .collect();
    let s = Alg::new(&squares);
    let scale = |d: f64| if d == 0.0 { 1.0 } else { d.abs().sqrt() };
    let roots: Vec<Mv> = (0..rank)
        .map(|i| {
            s.vector(
                &(0..rank)
                    .map(|k| scale(pivots[k]) * upper[k][i])
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    for (i, a) in roots.iter().enumerate() {
        for (j, b) in roots.iter().enumerate() {
            assert!(near(s.dot(a, b), form[i][j], 1e-12));
        }
    }
    let versor = roots
        .iter()
        .fold(s.scalar(1.0), |acc, root| s.gp(&acc, root));
    let size = f64::from(1_u32 << rank);
    assert!(close(
        &s.gp(&versor, &s.rev(&versor)),
        &s.scalar(size),
        1e-9
    ));
    // Each reflection carries a sign, so the lap is (−1)^rank·V·x·Ṽ/2^rank,
    // of determinant (−1)^rank.
    let sign = if rank.is_multiple_of(2) { 1.0 } else { -1.0 };
    // Column k is the image of basis vector k, a vector again.
    let images: Vec<Vec<f64>> = (0..rank)
        .map(|k| {
            let image = times(&s.sandwich(&versor, &s.blade(1 << k)), sign / size);
            assert_eq!(grade(&image, 1e-9), Some(1));
            (0..rank).map(|m| image[1 << m]).collect()
        })
        .collect();
    assert!(near(det(&images), sign, 1e-9));
    (s, pivots, images)
}

/// The image of `v` under the map whose columns are `images`.
fn apply_images(images: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    (0..v.len())
        .map(|m| (0..v.len()).map(|k| images[k][m] * v[k]).sum())
        .collect()
}

/// Power iteration from the all-ones vector: the stretch and its direction.
fn stretch_of(images: &[Vec<f64>]) -> (f64, Vec<f64>) {
    let mut v = vec![1.0; images.len()];
    let mut stretch = 0.0;
    for _ in 0..400 {
        let next = apply_images(images, &v);
        let size = next.iter().map(|x| x * x).sum::<f64>().sqrt();
        stretch = size / v.iter().map(|x| x * x).sum::<f64>().sqrt();
        v = next.iter().map(|x| x / size).collect();
    }
    (stretch, v)
}

// The hyperbolic star with arms 2, 2 and 3, the smallest by rank, in its own
// form, signature (7, 1). Returns its stretch.
fn star_sandwich() -> f64 {
    // The arm of three from its tip, the hub, the arm of two, then the other
    // arm of two. Every leading block before the last is a finite diagram, so
    // only the last pivot is negative.
    let edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (3, 6), (6, 7)];
    let rank = 8;
    let (s, pivots, images) = root_frame(rank, &edges);
    assert!(pivots[..rank - 1].iter().all(|&d| d > 0.0) && pivots[rank - 1] < 0.0);
    let apply = |v: &[f64]| apply_images(&images, v);
    // The star's Coxeter polynomial annihilates the sandwich (Cayley–Hamilton),
    // checked on each basis vector by Horner's rule.
    let ladder = StarLadder::new(2, 2).unwrap();
    let law = ladder.rung(3).unwrap();
    for k in 0..rank {
        let mut sum = vec![0.0; rank];
        for &coefficient in law.iter().rev() {
            sum = apply(&sum);
            sum[k] += coefficient as f64;
        }
        assert!(sum.iter().all(|x| x.abs() < 1e-9), "basis vector {k}");
    }
    // Power iteration: the stretch, on a direction of square zero.
    let (stretch, v) = stretch_of(&images);
    assert!(near(stretch, ladder.stretch(3).unwrap(), 1e-12));
    assert!(near(s.dot(&s.vector(&v), &s.vector(&v)), 0.0, 1e-12));
    assert!(stretch < ladder.limit());
    stretch
}

// The E_n tree, a chain 0–1–⋯–(n−2) with node n − 1 on node 2, at n = 8, 9
// and 10. Its leading minors along the chain are 2, 3, …, n and its
// determinant is 9 − n, so the first n − 1 pivots are (k + 2)/(k + 1) and the
// last is (9 − n)/n: the last basis vector's square passes from +1 through 0
// to −1. The lap is a rotation, a shear along the null vector, then a boost.
// Returns the rank-ten stretch.
fn signature_passage() -> f64 {
    let mut lehmer = 0.0;
    let ladder = StarLadder::new(1, 2).unwrap();
    for n in 8..=10_usize {
        let arm = n as u32 - 4;
        let unity = ladder.unity(arm);
        assert_eq!(unity, 9 - n as i64);
        let edges: Vec<(usize, usize)> =
            (1..n - 1).map(|i| (i - 1, i)).chain([(2, n - 1)]).collect();
        let (s, pivots, images) = root_frame(n, &edges);
        for (k, &d) in pivots.iter().enumerate() {
            let expected = if k + 1 < n {
                (k + 2) as f64 / (k + 1) as f64
            } else {
                (9.0 - n as f64) / n as f64
            };
            assert!(near(d, expected, 1e-12), "E{n} pivot {k}");
        }
        let unit = |j: usize| -> Vec<f64> { (0..n).map(|i| f64::from(u8::from(i == j))).collect() };
        let power = |v: Vec<f64>, k: usize| (0..k).fold(v, |v, _| apply_images(&images, &v));
        let returned = |k: usize| {
            (0..n).all(|j| {
                power(unit(j), k)
                    .iter()
                    .zip(unit(j))
                    .all(|(x, y)| near(*x, y, 1e-9))
            })
        };
        match ladder.regime(arm) {
            // Euclidean: the lap is a rotation that returns after 30.
            Regime::Rotates => assert!(unity > 0 && returned(30) && !returned(15)),
            // Null: the vector of square zero is the radical, the lap fixes
            // it, and 30 laps add to every vector a multiple of it, not all
            // zero: a shear, growing linearly.
            Regime::Balances => {
                assert_eq!(unity, 0);
                assert!(!returned(1));
                let fixed = power(unit(n - 1), 1);
                assert!(
                    fixed
                        .iter()
                        .zip(unit(n - 1))
                        .all(|(x, y)| near(*x, y, 1e-9))
                );
                let drift: Vec<Vec<f64>> = (0..n)
                    .map(|j| {
                        let image = power(unit(j), 30);
                        image.iter().zip(unit(j)).map(|(x, y)| x - y).collect()
                    })
                    .collect();
                assert!(
                    drift
                        .iter()
                        .all(|d| d[..n - 1].iter().all(|x| x.abs() < 1e-9))
                );
                assert!(drift.iter().any(|d| d[n - 1].abs() > 0.5));
            }
            // Lorentzian: one boost, Lehmer's number on a light ray.
            Regime::Grows => {
                assert!(unity < 0);
                let (stretch, v) = stretch_of(&images);
                assert!(near(stretch, ladder.stretch(arm).unwrap(), 1e-12));
                assert!(near(s.dot(&s.vector(&v), &s.vector(&v)), 0.0, 1e-12));
                lehmer = stretch;
            }
        }
    }
    lehmer
}

/// An update replaces the value at `vertex` by its neighbors' sum minus
/// itself; a lap updates every vertex in order. Returns the lap's matrix.
fn lap_matrix(size: usize, edges: &[(usize, usize)]) -> Vec<Vec<i64>> {
    let mut lap = identity(size);
    for vertex in 0..size {
        let mut update = identity(size);
        update[vertex][vertex] = -1;
        for &(a, b) in edges {
            if a == vertex {
                update[vertex][b] = 1;
            } else if b == vertex {
                update[vertex][a] = 1;
            }
        }
        lap = mat_mul(&update, &lap);
    }
    lap
}

fn identity(size: usize) -> Vec<Vec<i64>> {
    (0..size)
        .map(|i| (0..size).map(|j| i64::from(i == j)).collect())
        .collect()
}

fn mat_mul(a: &[Vec<i64>], b: &[Vec<i64>]) -> Vec<Vec<i64>> {
    (0..a.len())
        .map(|i| {
            (0..b[0].len())
                .map(|j| (0..b.len()).map(|k| a[i][k] * b[k][j]).sum())
                .collect()
        })
        .collect()
}

/// The first powers at which an integer map of finite order is −I and I;
/// the first is 0 if it never reaches −I.
fn flip_and_return(map: &[Vec<i64>]) -> (usize, usize) {
    let one = identity(map.len());
    let minus: Vec<Vec<i64>> = one
        .iter()
        .map(|row| row.iter().map(|x| -x).collect())
        .collect();
    let (mut power, mut flip) = (one.clone(), 0);
    for k in 1.. {
        power = mat_mul(map, &power);
        if power == minus && flip == 0 {
            flip = k;
        }
        if power == one {
            return (flip, k);
        }
    }
    unreachable!()
}

// The rank-eight rung: the lap on the E8 tree and the companion of the
// ladder's E₈ = Φ₃₀ both split over the reals into four planes turning by
// 2πm/30, m = 1, 7, 11, 13. The 15th power puts every plane at an odd
// half-turn, so it is −I; the golden pair {1, 11} and its conjugate {7, 13}
// carry the Coxeter quartics of the two 600-cells.
fn rung_rotors() {
    // x⁶F + R = (x − 1)E₈ with F = x³ − x − 1 and R = x³ + x² − 1, lowest
    // power first.
    let rung = [1_i64, 1, 0, -1, -1, -1, 0, 1, 1];
    assert_eq!(poly_mul(&[-1, 1], &rung), [-1, 0, 1, 1, 0, 0, -1, -1, 0, 1]);
    // Companion: column j is the image of xʲ under multiplication by x.
    let mut companion = vec![vec![0_i64; 8]; 8];
    for j in 0..8 {
        if j < 7 {
            companion[j + 1][j] = 1;
        }
        companion[j][7] = -rung[j];
    }
    // The E8 tree: a chain of seven with one leaf on its third vertex.
    let lap = lap_matrix(8, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (2, 7)]);
    let seed = [3, -1, 4, 2, -5, 8, 0, 1];
    let mut marked = seed;
    let ascending = [0, 1, 2, 3, 4, 5, 6, 7];
    word(&mut marked, &ascending).unwrap();
    for (v, row) in marked.iter().zip(&lap) {
        assert_eq!(*v, row.iter().zip(seed).map(|(c, x)| c * x).sum::<i64>());
    }
    let mut descending = ascending;
    descending.reverse();
    let mut inverse_lap = seed;
    word(&mut inverse_lap, &descending).unwrap();
    assert_ne!(marked, inverse_lap);
    word(&mut marked, &descending).unwrap();
    assert_eq!(marked, seed);
    // Equal traces of the first eight powers give equal characteristic
    // polynomials: the lap is a Coxeter element with the companion's law.
    let trace = |m: &[Vec<i64>]| (0..m.len()).map(|i| m[i][i]).sum::<i64>();
    let (mut laps, mut ticks) = (identity(8), identity(8));
    for _ in 0..8 {
        laps = mat_mul(&lap, &laps);
        ticks = mat_mul(&companion, &ticks);
        assert_eq!(trace(&laps), trace(&ticks));
    }
    assert_eq!(flip_and_return(&companion), (15, 30));
    assert_eq!(flip_and_return(&lap), (15, 30));
    // The E7 tree flips after nine laps and returns after 18.
    let e7 = lap_matrix(7, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (2, 6)]);
    assert_eq!(flip_and_return(&e7), (9, 18));
    companion_rotors(&companion);
}

fn rotor_basis(
    exponents: [u32; 4],
    angle: impl Fn(u32) -> f64,
    apply: impl Fn(&[f64]) -> Vec<f64>,
) -> Vec<Vec<f64>> {
    // Plane m is spanned by v = ∏(C² − t′C + I)e₀ over the other three
    // traces t′ = 2cos(2πm′/30), and by Cv.
    let mut basis = Vec::new();
    for &m in &exponents {
        let mut v = vec![0.0; 8];
        v[0] = 1.0;
        for &other in exponents.iter().filter(|&&o| o != m) {
            let t = 2.0 * angle(other).cos();
            let cv = apply(&v);
            let ccv = apply(&cv);
            v = (0..8).map(|i| ccv[i] - t * cv[i] + v[i]).collect();
        }
        let cv = apply(&v);
        basis.push(v);
        basis.push(cv);
    }
    basis
}

fn companion_rotors(companion: &[Vec<i64>]) {
    let exponents = [1_u32, 7, 11, 13];
    let angle = |m: u32| 2.0 * PI * f64::from(m) / 30.0;
    let c: Vec<Vec<f64>> = companion
        .iter()
        .map(|row| row.iter().map(|&x| x as f64).collect())
        .collect();
    let apply = |v: &[f64]| -> Vec<f64> {
        c.iter()
            .map(|row| row.iter().zip(v).map(|(a, b)| a * b).sum())
            .collect()
    };
    let basis = rotor_basis(exponents, angle, apply);
    // In plane coordinates a·v + b·Cv ↦ (a + b·cos θ, b·sin θ), C turns by θ.
    let to_rotor_chart = |x: &[f64]| -> Vec<f64> {
        let ab = solve(&basis, x);
        (0..4)
            .flat_map(|k| {
                let (a, b, turn) = (ab[2 * k], ab[2 * k + 1], angle(exponents[k]));
                [a + b * turn.cos(), b * turn.sin()]
            })
            .collect()
    };
    let from_rotor_chart = |y: &[f64]| -> Vec<f64> {
        let mut x = vec![0.0; 8];
        for (k, &m) in exponents.iter().enumerate() {
            let b = y[2 * k + 1] / angle(m).sin();
            let a = y[2 * k] - b * angle(m).cos();
            for (i, xi) in x.iter_mut().enumerate() {
                *xi += a * basis[2 * k][i] + b * basis[2 * k + 1][i];
            }
        }
        x
    };
    // One rotor per plane, cos(θ/2) − e₂ₖe₂ₖ₊₁·sin(θ/2); they commute.
    let space = euclid(8);
    let rotors: Vec<Mv> = exponents
        .iter()
        .enumerate()
        .map(|(k, &m)| {
            let half = angle(m) / 2.0;
            add(
                &space.scalar(half.cos()),
                &times(&space.blade(0b11 << (2 * k)), -half.sin()),
            )
        })
        .collect();
    let whole = rotors[1..]
        .iter()
        .fold(rotors[0].clone(), |acc, r| space.gp(&acc, r));
    let act = |r: &Mv, y: &[f64]| -> Vec<f64> {
        let image = space.sandwich(r, &space.vector(y));
        (0..8).map(|i| image[1 << i]).collect()
    };
    let unit = |j: usize| -> Vec<f64> { (0..8).map(|i| f64::from(u8::from(i == j))).collect() };
    // The four rotors reproduce the integer companion on every basis vector.
    for j in 0..8 {
        let image = from_rotor_chart(&act(&whole, &to_rotor_chart(&unit(j))));
        assert!(image.iter().zip(&c).all(|(x, row)| near(*x, row[j], 1e-9)));
    }
    // Orient each plane so the first lap turns through +2πm/30. Measure
    // the signed third turn on an axis using the companion itself.
    for (k, sign) in [1.0, 1.0, -1.0, 1.0].into_iter().enumerate() {
        let axis = from_rotor_chart(&unit(2 * k));
        let end = to_rotor_chart(&(0..10).fold(axis, |v, _| apply(&v)));
        assert!(near(end[2 * k], -0.5, 1e-9));
        assert!(near(end[2 * k + 1], sign * 3_f64.sqrt() / 2.0, 1e-9));
    }
    check_rotor_period(&space, &whole, &rotors);
    check_quartics(angle);
}

fn check_rotor_period(space: &Alg, whole: &Mv, rotors: &[Mv]) {
    // Only the 15th power is −I, and there every plane rotor is ±e₂ₖe₂ₖ₊₁,
    // an odd half-turn.
    let mut power = space.scalar(1.0);
    for k in 1..=15 {
        power = space.gp(&power, whole);
        let flips = (0..8).all(|j| {
            let image = space.sandwich(&power, &space.blade(1 << j));
            (0..8).all(|i| near(image[1 << i], -f64::from(u8::from(i == j)), 1e-9))
        });
        assert_eq!(flips, k == 15);
    }
    for (k, r) in rotors.iter().enumerate() {
        let fifteenth = (1..15).fold(r.clone(), |acc, _| space.gp(&acc, r));
        assert!(near(fifteenth[0], 0.0, 1e-9));
        assert!(near(fifteenth[0b11 << (2 * k)].abs(), 1.0, 1e-9));
    }
}

fn check_quartics(angle: impl Fn(u32) -> f64) {
    // Planes {1, 11} carry x⁴ + (1 − φ)(x³ + x² + x) + 1 and planes {7, 13}
    // its conjugate with φ; ζ ↦ ζ⁷ carries one exponent set to the other.
    let golden = station_factor(2.0);
    let quartic = |m: u32, n: u32| {
        let (p, q) = (2.0 * angle(m).cos(), 2.0 * angle(n).cos());
        [-(p + q), 2.0 + p * q]
    };
    let [a, b] = quartic(1, 11);
    assert!(near(a, 1.0 - golden, 1e-12) && near(b, 1.0 - golden, 1e-12));
    let [a, b] = quartic(7, 13);
    assert!(near(a, golden, 1e-12) && near(b, golden, 1e-12));
    let mut twisted: Vec<u32> = [1, 11, 19, 29].iter().map(|m| m * 7 % 30).collect();
    twisted.sort_unstable();
    assert_eq!(twisted, [7, 13, 17, 23]);
}

/// Coordinates of `x` in the given basis, by Gauss–Jordan elimination with
/// partial pivoting.
fn solve(basis: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut rows: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut row: Vec<f64> = basis.iter().map(|column| column[i]).collect();
            row.push(x[i]);
            row
        })
        .collect();
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs()))
            .unwrap();
        rows.swap(col, pivot);
        let pivot_row = rows[col].clone();
        for (_, row) in rows.iter_mut().enumerate().filter(|(r, _)| *r != col) {
            let factor = row[col] / pivot_row[col];
            for (target, source) in row.iter_mut().zip(&pivot_row) {
                *target -= factor * source;
            }
        }
    }
    rows.iter()
        .enumerate()
        .map(|(i, row)| row[n] / row[i])
        .collect()
}
