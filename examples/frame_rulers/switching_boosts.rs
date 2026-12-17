use morph::experimental::cartan::Cartan;

// E8 simple-root coordinates, followed by the two null U coordinates.
type State = [i64; 10];
const A: [[i64; 2]; 2] = [[2, 1], [1, 1]];
const B: [[i64; 2]; 2] = [[2, -9], [-1, 5]];

fn step(root: &[i64], mut v: State, [[a, b], [c, d]]: [[i64; 2]; 2]) -> State {
    let (x, z) = (v[8], v[9]);
    let twice_y: i64 = root.iter().zip(v).map(|(g, v)| g * v).sum();
    v[0] += a * c * x + b * c * twice_y + b * d * z;
    v[8] = a * a * x + a * b * twice_y + b * b * z;
    v[9] = c * c * x + c * d * twice_y + d * d * z;
    v
}

fn pairing(e8: &Cartan, u: State, v: State) -> i64 {
    e8.rows()
        .iter()
        .zip(u)
        .map(|(row, u)| u * row.iter().zip(v).map(|(g, v)| g * v).sum::<i64>())
        .sum::<i64>()
        - u[8] * v[9]
        - u[9] * v[8]
}

#[test]
fn switching_boosts_extend_to_the_whole_lattice() {
    let e8 = Cartan::star([1, 2, 4]).unwrap();
    let root = &e8.rows()[0];
    let basis: [State; 10] = std::array::from_fn(|i| std::array::from_fn(|j| i64::from(i == j)));
    // The neighboring root has y = -1/2, outside the integral rank-three block.
    assert_eq!(step(root, basis[1], B), [-9, 1, 0, 0, 0, 0, 0, 0, 18, 5]);
    for g @ [[a, b], [c, d]] in [A, B] {
        let image = basis.map(|v| step(root, v, g));
        for i in 0..10 {
            assert_eq!(step(root, image[i], [[d, -b], [-c, a]]), basis[i]);
            for j in 0..10 {
                assert_eq!(
                    pairing(&e8, image[i], image[j]),
                    pairing(&e8, basis[i], basis[j])
                );
            }
        }
    }
    let lap = |v| step(root, step(root, v, B), A);
    for v in basis {
        assert_eq!(lap(lap(lap(v))), v);
    }
}

#[test]
fn switching_boosts_return_while_the_same_axis_stretches() {
    let e8 = Cartan::star([1, 2, 4]).unwrap();
    let root = &e8.rows()[0];
    let seed = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1];
    let lap = |v| step(root, step(root, v, B), A);
    let first = lap(seed);
    let second = lap(first);
    let third = lap(second);
    assert_eq!([seed, first, second, third].map(|v| v[8]), [1, 178, 185, 1]);
    assert_eq!(third, seed);
    // A² has the same characteristic polynomial as B. Replacing B by A²
    // changes the axes, not the stretch multipliers of the two substeps.
    let same_axis = step(root, step(root, step(root, seed, A), A), A);
    assert_eq!(same_axis[8], 233);
    assert_eq!(pairing(&e8, same_axis, same_axis), -2);
}

#[test]
fn switching_boosts_glue_the_three_beat_plane() {
    let e8 = Cartan::star([1, 2, 4]).unwrap();
    let root = &e8.rows()[0];
    let active = |x, y, z| [y, 0, 0, 0, 0, 0, 0, 0, x, z];
    let coordinates = |s: State| [s[8], s[0], s[9]];
    let fixed = active(26, 7, 2);
    let u = active(7, 1, 0);
    let v = active(8, 3, 1);
    let mixed = active(1, 0, 0);
    let lap = |s| step(root, step(root, s, B), A);
    assert_eq!(lap(fixed), fixed);
    assert_eq!(lap(u), active(-15, -4, -1)); // -u-v
    assert_eq!(lap(v), u);
    assert_eq!(pairing(&e8, fixed, fixed), -6);
    assert_eq!([u, v].map(|s| pairing(&e8, fixed, s)), [0, 0]);
    assert_eq!([u, v].map(|s| pairing(&e8, s, s)), [2, 2]);
    assert_eq!(pairing(&e8, u, v), -1);

    // Each projection has denominator three, but their sum is integral.
    let plane = active(-23, -7, -2);
    assert_eq!(
        std::array::from_fn(|i| fixed[i] + plane[i]),
        mixed.map(|x| 3 * x)
    );
    for s in [fixed, plane] {
        assert!(coordinates(s).into_iter().any(|x| x % 3 != 0));
    }
    assert_eq!(pairing(&e8, plane, plane), 6); // q(plane/3) = 1/3
    let read = |s| {
        let [x, y, z] = coordinates(s);
        let h = x - 7 * y + 13 * z;
        [h, 3 * (y - 3 * z) - h, 3 * z - 2 * h]
    };
    assert_eq!(read(mixed), [1, -1, -2]);
    for s in [fixed, u, v, mixed, lap(mixed), lap(lap(mixed))] {
        let [h, a, b] = read(s);
        assert_eq!(read(lap(s)), [h, b - a, -a]);
        assert_eq!([(a + h) % 3, (b + 2 * h) % 3], [0, 0]);
    }
}

#[test]
fn switching_boosts_form_one_block_modulo_three() {
    let e8 = Cartan::star([1, 2, 4]).unwrap();
    let root = &e8.rows()[0];
    let mut s = [0, 0, 0, 0, 0, 0, 0, 0, 1, 0];
    // Follow one length-three Jordan chain for N = lap - I.
    for expected in [[2, 0, 1], [2, 1, 2], [0, 0, 0]] {
        let next = step(root, step(root, s, B), A);
        s = std::array::from_fn(|i| (next[i] - s[i]).rem_euclid(3));
        assert_eq!([s[8], s[0], s[9]], expected);
    }
}
