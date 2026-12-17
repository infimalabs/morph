//! Fixed-lattice fold of the three length-two arms of affine E6.
use morph::experimental::cartan::Cartan;
use std::collections::BTreeSet;

const ORBITS: [&[usize]; 3] = [&[0], &[1, 3, 5], &[2, 4, 6]];
const TURN: [usize; 7] = [0, 3, 4, 5, 6, 1, 2];

fn lift(coords: [i64; 3]) -> [i64; 7] {
    let [hub, inner, tip] = coords;
    [hub, inner, tip, inner, tip, inner, tip]
}

#[test]
fn affine_star_fold_restricts_laps_and_has_the_untwisted_cartan_type() {
    let star = Cartan::star([2, 2, 2]).unwrap();
    let rows = star.rows();
    let gram: [[i64; 3]; 3] = ORBITS.map(|left| {
        ORBITS.map(|right| {
            left.iter()
                .flat_map(|&i| right.iter().map(move |&j| rows[i][j]))
                .sum()
        })
    });
    assert_eq!(gram, [[2, -3, 0], [-3, 6, -3], [0, -3, 6]]);
    let folded: [[i64; 3]; 3] = std::array::from_fn(|i| gram[i].map(|v| 2 * v / gram[i][i]));
    assert_eq!(folded, [[2, -3, 0], [-1, 2, -1], [0, -1, 2]]);
    assert!(folded.iter().all(|&[c, i, t]| 3 * c + 2 * i + t == 0));
    for (i, &pi) in TURN.iter().enumerate() {
        assert_eq!(TURN[TURN[pi]], i);
        for (j, &pj) in TURN.iter().enumerate() {
            assert_eq!(rows[pi][pj], rows[i][j]);
        }
    }
    for (orbit, vertices) in ORBITS.iter().enumerate() {
        for (j, &coefficient) in folded[orbit].iter().enumerate() {
            let basis = std::array::from_fn(|k| i64::from(j == k));
            let mut original = lift(basis);
            for &i in *vertices {
                let pairing: i64 = rows[i].iter().zip(original).map(|(&x, y)| x * y).sum();
                original[i] -= pairing;
            }
            let mut expected = basis;
            expected[orbit] -= coefficient;
            assert_eq!(original, lift(expected));
        }
    }
}

#[test]
fn affine_star_fold_gives_twelve_roots_and_fails_with_one_longer_arm() {
    // The finite subdiagram drops the tips. Embed a*hub+b*inner as
    // (a−2b)+bζ, with ζ²=ζ−1. Finite Coxeter product is multiplication by ζ.
    let hub = |[a, b]: [i64; 2]| [-a + 3 * b, b];
    let inner = |[a, b]: [i64; 2]| [a, a - b];
    let embed = |[a, b]: [i64; 2]| [a - 2 * b, b];
    let mut roots = BTreeSet::new();
    for (root, length) in [([1, 0], 1), ([0, 1], 3)] {
        let mut word = root;
        for _ in 0..6 {
            assert!(roots.insert(word));
            let [x, y] = embed(word);
            assert_eq!(x * x + x * y + y * y, length);
            word = hub(inner(word));
            assert_eq!(embed(word), [-y, x + y]);
        }
        assert_eq!(word, root);
    }
    for &root in &roots {
        assert!(roots.contains(&hub(root)) && roots.contains(&inner(root)));
    }

    let broken = Cartan::star([2, 2, 3]).unwrap();
    let degrees = [2, 4, 6].map(|v| broken.rows()[v].iter().filter(|&&a| a < 0).count());
    // A hub-centred three-cycle would have to preserve degree at depth two.
    assert_eq!(degrees, [1, 1, 2]);
}
