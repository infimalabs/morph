use morph::experimental::reflections::reflect;

// [[A,B],C] with [X,Y]=XYX⁻¹Y⁻¹. Words act rightmost first.
const WORD: [(usize, i64); 10] = [
    (0, 1),
    (1, 1),
    (0, -1),
    (1, -1),
    (2, 1),
    (1, 1),
    (0, 1),
    (1, -1),
    (0, -1),
    (2, -1),
];

fn run(
    mut x: [i64; 4],
    inverse: bool,
    mut apply: impl FnMut(&mut [i64; 4], usize, i64),
) -> [i64; 4] {
    if inverse {
        for (i, sign) in WORD {
            apply(&mut x, i, -sign);
        }
    } else {
        for (i, sign) in WORD.into_iter().rev() {
            apply(&mut x, i, sign);
        }
    }
    x
}

fn trials(mut check: impl FnMut([i64; 3], bool, [i64; 4])) {
    for a in 0..=2 {
        for b in 0..=2 {
            for c in 0..=2 {
                for inverse in [false, true] {
                    for i in 0..4 {
                        let seed = std::array::from_fn(|j| i64::from(i == j));
                        check([a, b, c], inverse, seed);
                    }
                }
            }
        }
    }
}

#[test]
fn nested_commutator_pins_the_signed_trilinear_control() {
    let steps = [2, -3, 5];
    trials(|counts, inverse, seed| {
        let got = run(seed, inverse, |x, i, sign| {
            x[i] += sign * counts[i] * steps[i] * x[i + 1];
        });
        let mut expected = seed;
        let direction = if inverse { -1 } else { 1 };
        expected[0] += direction * counts.into_iter().product::<i64>() * (-30) * seed[3];
        assert_eq!(got, expected, "{counts:?}, inverse={inverse}");
    });
}

#[test]
fn nested_commutator_reads_the_marked_rank_four_path() {
    // Native labels 0–1–2–3. Use shared tap coordinates (hub, A, spare, C).
    let chart = |x: [i64; 4]| [x[2], x[1], x[0], x[3]];
    trials(|counts, inverse, seed| {
        let got = chart(run(chart(seed), inverse, |x, i, _| {
            if counts[i] % 2 != 0 {
                reflect(x, [1, 2, 3][i]).unwrap();
            }
        }));
        let [h, u, v, w] = seed;
        let expected = if counts != [1; 3] {
            seed
        } else if inverse {
            [u - w, u, v, h - w]
        } else {
            [u + w - h, u, v, u - h]
        };
        assert_eq!(got, expected, "{counts:?}, inverse={inverse}");
    });
}
