//! Replay the pair isometry with literal Fourier amplitudes and fresh records.

use std::array::from_fn;

type Amp = [i32; 2];
type Word = [usize; 4];
type Edge = (usize, usize);
type Tape = Vec<Vec<(Word, Word)>>;

const ZERO: Amp = [0, 0];
const PHASE: [Amp; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const CHAIN: [Edge; 3] = [(0, 1), (1, 2), (2, 3)];

fn digits<const N: usize>(mut index: usize, base: usize) -> [usize; N] {
    from_fn(|_| {
        let digit = index % base;
        index /= base;
        digit
    })
}

fn dot<const N: usize>(a: [usize; N], b: [usize; N]) -> usize {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

fn add([a, b]: Amp, [c, d]: Amp) -> Amp {
    [a + c, b + d]
}

fn product([a, b]: Amp, [c, d]: Amp) -> Amp {
    [a * c - b * d, a * d + b * c]
}

fn conjugate([a, b]: Amp) -> Amp {
    [a, -b]
}

fn difference(parent: usize, child: usize, base: usize) -> usize {
    (base + child - parent) % base
}

// Group literal Fourier paths by the records that would survive in the environment.
fn tree_tape(base: usize, edges: &[Edge], expose_parent: bool) -> Tape {
    let mut tape = vec![Vec::new(); base.pow(edges.len() as u32 + u32::from(expose_parent))];
    for index in 0..base.pow(4) {
        let input: Word = digits(index, base);
        let mut live = input;
        let mut record = 0;
        for &(parent, child) in edges {
            record = base * record + difference(live[parent], live[child], base);
            live[child] = live[parent];
        }
        if expose_parent {
            record = base * record + input[0];
        }
        tape[record].push((input, live));
    }
    tape
}

// Both changes of basis contribute a factor base^(-2) to the amplitude.
fn z_count(tape: &Tape, input: Word, output: Word, base: usize) -> i32 {
    tape.iter()
        .map(|branch| {
            let value = branch
                .iter()
                .map(|&(before, after)| {
                    let phase = dot(after, output) + 3 * dot(before, input);
                    PHASE[(4 / base * phase) % 4]
                })
                .fold(ZERO, add);
            product(value, conjugate(value))[0]
        })
        .sum()
}

#[test]
fn outward_schedule_prepares_each_sector_without_exposing_the_root() {
    for base in [2_usize, 4] {
        let chain = tree_tape(base, &CHAIN, false);
        let star = tree_tape(base, &[(0, 2), (0, 3), (0, 1)], false);
        // Every computational column has the same normalized live Fourier
        // amplitude within its sector, up to a phase in each traced branch.
        for tape in [&chain, &star] {
            for branch in tape {
                let origin = branch.iter().find(|(_, out)| *out == [0; 4]).unwrap().0;
                let mut seen = 0;
                for &(input, out) in branch {
                    let root = out[0];
                    assert_eq!(out, [root; 4]);
                    assert_eq!(seen & (1 << root), 0);
                    seen |= 1 << root;
                    for index in 0..base.pow(4) {
                        let x: Word = digits(index, base);
                        let total: usize = x.iter().sum();
                        assert_eq!(
                            (dot(input, x) + base - dot(origin, x) % base) % base,
                            root * total % base
                        );
                    }
                }
                assert_eq!(seen, (1 << base) - 1);
            }
        }

        let exposed = tree_tape(base, &CHAIN, true);
        let middle = tree_tape(base, &CHAIN[..1], false);
        let early_child = tree_tape(base, &[CHAIN[1], CHAIN[0], CHAIN[2]], false);
        let norm = base.pow(8) as i32;
        for q in 0..base {
            let input = [q, 0, 0, 0];
            let moved = [q, 0, 1, base - 1];
            assert_eq!(z_count(&middle, input, input, base) * base as i32, norm);
            assert_eq!(z_count(&middle, input, moved, base), 0);
            // Root exposure keeps the Fourier consensus but randomizes the
            // computational total. The early child has the reverse failure.
            for index in 0..base.pow(4) {
                let output: Word = digits(index, base);
                let sector = if output.iter().sum::<usize>() % base == q {
                    norm
                } else {
                    0
                };
                for tape in [&chain, &early_child] {
                    assert_eq!(
                        z_count(tape, input, output, base) * base.pow(3) as i32,
                        sector
                    );
                }
                assert_eq!(
                    z_count(&exposed, input, output, base) * base.pow(4) as i32,
                    norm
                );
            }
        }
        let unanimous = |tape: &Tape| {
            tape.iter()
                .flatten()
                .filter(|(_, out)| *out == [out[0]; 4])
                .count()
        };
        assert_eq!(unanimous(&exposed), base.pow(4));
        assert_eq!(unanimous(&early_child), base.pow(3));
    }
}

// Rows are new tag outcomes in the Hadamard basis of the positional tag;
// columns are retained Fourier labels. The common amplitude denominator is 4.
fn reduction(coherent: bool, u: usize) -> [[Amp; 2]; 2] {
    from_fn(|t| {
        from_fn(|z| {
            (0..4)
                .map(|x| {
                    let r = x % 2;
                    let turn = if coherent { r * t } else { 0 };
                    PHASE[(u * x + 2 * (x / 2 * t + z * r) + turn) % 4]
                })
                .fold(ZERO, add)
        })
    })
}

// The environment is (pair difference, first tag, second tag); columns
// are the two retained Fourier labels. Scales are identical on both routes.
type PairColumn = [[Amp; 4]; 16];

fn pair_column(coherent: bool, early: bool, u: usize, v: usize) -> PairColumn {
    let left = reduction(coherent, u);
    let right = reduction(coherent, if early { v } else { u });
    let mut paths = [[ZERO; 4]; 16];
    for (t, left) in left.iter().enumerate() {
        for (s, right) in right.iter().enumerate() {
            for (a, &left_amp) in left.iter().enumerate() {
                for (b, &right_amp) in right.iter().enumerate() {
                    let (d, output) = if early {
                        (difference(a, b, 2), 3 * a)
                    } else {
                        (difference(u, v, 4), 2 * a + b)
                    };
                    paths[4 * d + 2 * t + s][output] = product(left_amp, right_amp);
                }
            }
        }
    }
    paths
}

fn trace(left: &PairColumn, right: &PairColumn) -> [[Amp; 4]; 4] {
    from_fn(|a| {
        from_fn(|b| {
            left.iter()
                .zip(right)
                .map(|(l, r)| product(l[a], conjugate(r[b])))
                .fold(ZERO, add)
        })
    })
}

#[test]
fn only_the_coherent_reduction_can_cross_the_pair_interaction() {
    let columns =
        |coherent, early| from_fn::<_, 16, _>(|i| pair_column(coherent, early, i / 4, i % 4));
    for (coherent, expected_differences) in [(true, 0), (false, 32)] {
        let early = columns(coherent, true);
        let late = columns(coherent, false);
        let mut differences = 0;
        for (el, ll) in early.iter().zip(&late) {
            for (er, lr) in early.iter().zip(&late) {
                differences += usize::from(trace(el, er) != trace(ll, lr));
            }
        }
        assert_eq!(differences, expected_differences);
    }

    // The computational |00> is the equal superposition of all fine labels.
    let even_pair_read = |early| {
        let columns = columns(false, early);
        let state = from_fn(|r| from_fn(|a| columns.iter().map(|x| x[r][a]).fold(ZERO, add)));
        let rho = trace(&state, &state);
        let total: i32 = (0..4).map(|a| rho[a][a][0]).sum();
        assert_eq!(total, 4_i32.pow(6));
        (rho[0][0][0] + rho[3][3][0], total)
    };
    let (before, total) = even_pair_read(true);
    let (after, _) = even_pair_read(false);
    assert_eq!(before, total);
    assert_eq!(2 * after, total);
}
