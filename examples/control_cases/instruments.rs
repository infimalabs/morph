//! Exact unnormalized real amplitudes for computational-basis readouts.
#[derive(Clone, Copy)]
enum Flip {
    None,
    Always,
    OnOne,
}

fn project<const N: usize>(state: [i64; N], mask: usize, outcome: usize) -> [i64; N] {
    std::array::from_fn(|i| {
        if usize::from(i & mask != 0) == outcome {
            state[i]
        } else {
            0
        }
    })
}

fn mass<const N: usize>(state: [i64; N]) -> i64 {
    state.into_iter().map(|a| a * a).sum()
}

// Divide every entry by the single input mass for the joint probability.
fn joint<const N: usize>(
    state: [i64; N],
    first: usize,
    second: usize,
    flip: Flip,
) -> [[i64; 2]; 2] {
    std::array::from_fn(|a| {
        let branch = project(state, first, a);
        let x_mask = match flip {
            Flip::Always => first,
            Flip::OnOne if a == 1 => first,
            _ => 0,
        };
        let after: [i64; N] = std::array::from_fn(|i| branch[i ^ x_mask]);
        std::array::from_fn(|b| mass(project(after, second, b)))
    })
}

#[test]
fn instruments_equal_first_marginal_different_joint_laws() {
    for x in -2..=2 {
        for y in -2..=2 {
            let a = x * x;
            let b = y * y;
            if a + b == 0 {
                continue;
            }
            let measured = |f| joint([x, y], 1, 1, f);
            let repeat = measured(Flip::None);
            let always_flip = measured(Flip::Always);
            let conditional = measured(Flip::OnOne);
            assert_eq!(repeat, [[a, 0], [0, b]]);
            assert_eq!(always_flip, [[0, a], [b, 0]]);
            assert_eq!(conditional, [[a, 0], [b, 0]]);
            for table in [repeat, always_flip, conditional] {
                let marginal = table.map(|r| r.into_iter().sum::<i64>());
                assert_eq!(marginal, [a, b]);
                assert_eq!(marginal.into_iter().sum::<i64>(), mass([x, y]));
            }
        }
    }
}

#[test]
fn instruments_retained_coordinate_and_nonselective_control() {
    // First qubit is the high bit, second qubit the low bit. Both tapes
    // have the same first read; the first tap does not touch the second.
    for flip in [Flip::None, Flip::Always, Flip::OnOne] {
        let tapes = [[3, 0, 4, 0], [0, 3, 0, 4]];
        let [left, right] = tapes.map(|t| joint(t, 2, 1, flip));
        assert_eq!(left, [[9, 0], [16, 0]]);
        assert_eq!(right, [[0, 9], [0, 16]]);
        assert_eq!(
            left.map(|row| row.iter().sum::<i64>()),
            right.map(|row| row.iter().sum::<i64>())
        );
    }

    // The Hadamard's omitted 1/sqrt(2) is accounted for in the common
    // denominator. Report the later X-basis read, ignoring the first bit.
    let hadamard_counts = |[a, b]: [i64; 2]| [(a + b).pow(2), (a - b).pow(2)];
    let start = [1, 1];
    let skip = hadamard_counts(start);
    let [p, q] = [0, 1].map(|a| hadamard_counts(project(start, 1, a)));
    let ignore = [p[0] + q[0], p[1] + q[1]];
    assert_eq!(skip, [4, 0]);
    assert_eq!(ignore, [2, 2]);
    assert_eq!(ignore.iter().sum::<i64>(), 2 * mass(start));
}
