// Both instruments see the same phase-referenced C² input. Compute detector
// powers from amplitudes; do not feed the target Stokes coordinates to a meter.
type State = [[f64; 2]; 2]; // two ports, each [real, imaginary]
const PHASES: [[f64; 2]; 4] = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];

fn golden(v: State) -> [[f64; 2]; 4] {
    let j = [[1., 2.], [2., -1.]]; // √5 (2P−I)
    PHASES.map(|[c, s]| {
        std::array::from_fn(|i| {
            let q: [f64; 2] = std::array::from_fn(|k| {
                (v[i][k] - (j[i][0] * v[0][k] + j[i][1] * v[1][k]) / 5_f64.sqrt()) / 2.
            });
            let re = v[i][0] + (c - 1.) * q[0] - s * q[1];
            let im = v[i][1] + (c - 1.) * q[1] + s * q[0];
            re * re + im * im
        })
    })
}

// Interior, repeatable witness data only. Fourth reading is held out below.
fn decode([[up, down], pi, plus, _]: [[f64; 2]; 4]) -> Option<[f64; 3]> {
    let total = up + down;
    if total == 0. {
        return None;
    }
    let z = up - down;
    let back = pi[0] - pi[1];
    let x = (5. * back + 3. * z) / 4.;
    let y = (5_f64.sqrt() / 2.) * ((plus[0] - plus[1]) - (z + back) / 2.);
    Some([x, y, z].map(|s| s / total))
}

fn tetrahedron() -> [State; 4] {
    let h = 1. / 3_f64.sqrt();
    let b = (2_f64 / 3.).sqrt();
    let d = 3_f64.sqrt() / 2.;
    let lift = |c, s| [[0., h], [b * c, b * s]];
    [
        [[1., 0.], [0., 0.]],
        lift(1., 0.),
        lift(-0.5, d),
        lift(-0.5, -d),
    ]
}

fn overlap(a: State, b: State) -> [f64; 2] {
    let mut h = [0., 0.];
    for ([x, y], [u, v]) in a.into_iter().zip(b) {
        h[0] += x * u + y * v;
        h[1] += x * v - y * u;
    }
    h
}

fn norm([x, y]: [f64; 2]) -> f64 {
    x * x + y * y
}

fn tetra_powers(state: State) -> [f64; 4] {
    tetrahedron().map(|ray| norm(overlap(ray, state)))
}

fn tetra_decode(powers: [f64; 4]) -> Option<[f64; 3]> {
    let total = powers.iter().sum::<f64>() / 2.;
    if total == 0. {
        return None;
    }
    let mut result = [0.; 3];
    for ([[a, b], [c, d]], power) in tetrahedron().into_iter().zip(powers) {
        let n = [
            2. * (a * c + b * d),
            2. * (a * d - b * c),
            a * a + b * b - c * c - d * d,
        ];
        for (sum, component) in result.iter_mut().zip(n) {
            *sum += power * component;
        }
    }
    Some(result.map(|s| 1.5 * s / total))
}

#[test]
fn phase_scan_and_four_polygon_rays_agree_on_coherence() {
    let up = [[1., 0.], [0., 0.]];
    let down = [up[1], up[0]];
    let rays = tetrahedron();
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-13, "{a} vs {b}");
    for i in 0..4 {
        for j in 0..i {
            let h = overlap(rays[i], rays[j]);
            near(h[0], 0.); // real orthogonal vertex axes of the 16-cell
            near(norm(h), 1. / 3.); // nonorthogonal as complex rays
        }
    }
    let check = |p: [[f64; 2]; 4], t: [f64; 4], expected: [f64; 3]| {
        let total = p[0][0] + p[0][1];
        for [up, down] in p {
            near(up + down, total);
        }
        near(t.iter().sum::<f64>(), 2. * total);
        let [z, pi, plus, minus] = p.map(|[u, d]| u - d);
        near(minus, z + pi - plus); // prediction of the unused, signed reading
        for result in [decode(p).unwrap(), tetra_decode(t).unwrap()] {
            for (x, y) in result.into_iter().zip(expected) {
                near(x, y);
            }
        }
    };
    for (v, expected) in [
        (up, [0., 0., 1.]),
        (down, [0., 0., -1.]),
        ([[1., 0.], [1., 0.]], [1., 0., 0.]),
        ([[1., 0.], [-1., 0.]], [-1., 0., 0.]),
        ([[1., 0.], [0., 1.]], [0., 1., 0.]),
        ([[1., 0.], [0., -1.]], [0., -1., 0.]),
    ] {
        check(golden(v), tetra_powers(v), expected);
        let phased = v.map(|[x, y]| [-y, x]);
        check(golden(phased), tetra_powers(phased), expected);
    }
    // Random relative sign: average powers, not amplitudes. Same raw port
    // intensities as the coherent real and imaginary superpositions above.
    let (a, b) = ([[1., 0.], [1., 0.]], [[1., 0.], [-1., 0.]]);
    let (pa, pb) = (golden(a), golden(b));
    let (ta, tb) = (tetra_powers(a), tetra_powers(b));
    let mixture = std::array::from_fn(|i| std::array::from_fn(|j| (pa[i][j] + pb[i][j]) / 2.));
    assert_eq!(mixture[0], [1., 1.]);
    check(
        mixture,
        std::array::from_fn(|i| (ta[i] + tb[i]) / 2.),
        [0.; 3],
    );
    assert_eq!(decode(golden([[0.; 2]; 2])), None);
    assert_eq!(tetra_decode(tetra_powers([[0.; 2]; 2])), None);
}
