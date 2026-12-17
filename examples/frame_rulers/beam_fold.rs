//! A measured relative frame is enough; choosing two unrelated frames is not.
use super::analyzer;

type Z = [i32; 2];
const ONE: Z = [1, 0];
const ZERO: Z = [0, 0];
const UNITS: [Z; 4] = [ONE, [0, 1], [-1, 0], [0, -1]];

fn product([a, b]: Z, [c, d]: Z) -> Z {
    [a * c - b * d, a * d + b * c]
}
fn sum([a, b]: Z, [c, d]: Z) -> Z {
    [a + c, b + d]
}
fn power([a, b]: Z) -> i32 {
    a * a + b * b
}

// Balanced and quarter-shifted port differences measure the real and imaginary
// parts of conj(a)*b. Inputs are zero or Gaussian units: the half-powers in the
// existing analyzer and every conversion here are exact, with no tolerance.
fn bridge(a: Z, b: Z) -> Z {
    let [_, real, quarter] = analyzer(a.map(f64::from), b.map(f64::from));
    [
        ((real[0] - real[1]) / 2.) as i32,
        ((quarter[1] - quarter[0]) / 2.) as i32,
    ]
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Beam {
    pivot: Option<usize>, // a labeled unit leaf, even when the sum cancels
    local: Z,             // sum in that leaf's frame; never an absolute amplitude
}

impl Beam {
    fn leaf(label: usize, observed_power: Option<i32>) -> Option<Self> {
        match observed_power? {
            0 => Some(Self {
                pivot: None,
                local: ZERO,
            }),
            1 => Some(Self {
                pivot: Some(label),
                local: ONE,
            }),
            _ => None, // outside this unit-or-zero fixture
        }
    }

    fn join(self, right: Self, read: impl FnOnce(usize, usize) -> Option<Z>) -> Option<Self> {
        let Some(p) = self.pivot else {
            return Some(right);
        };
        let Some(q) = right.pivot else {
            return Some(self);
        };
        Some(Self {
            pivot: Some(p),
            local: sum(self.local, product(read(p, q)?, right.local)),
        })
    }
}

#[test]
fn nested_beam_folds_need_relative_not_absolute_phase() {
    let alphabet = [ZERO, ONE, UNITS[1], UNITS[2], UNITS[3]];
    for a in alphabet {
        for b in alphabet {
            for c in alphabet {
                let source = [a, b, c];
                let leaf = std::array::from_fn::<_, 3, _>(|i| {
                    Beam::leaf(i, Some(power(source[i]))).unwrap()
                });
                let measured = std::array::from_fn::<_, 3, _>(|i| {
                    std::array::from_fn::<_, 3, _>(|j| bridge(source[i], source[j]))
                });
                // Known independent local commands; vary a common rotation separately.
                for s in UNITS {
                    for t in UNITS {
                        let turns = [ONE, s, t];
                        let read = |i: usize, j: usize| {
                            let [x, y] = turns[i];
                            Some(product(product([x, -y], turns[j]), measured[i][j]))
                        };
                        let [left, mid, right] = leaf;
                        let lm_r = left.join(mid, read).unwrap().join(right, read).unwrap();
                        let l_mr = left.join(mid.join(right, read).unwrap(), read).unwrap();
                        assert_eq!(lm_r, l_mr);
                        for common in UNITS {
                            let literal = std::array::from_fn::<_, 3, _>(|i| {
                                product(product(common, turns[i]), source[i])
                            });
                            let total = literal.into_iter().fold(ZERO, sum);
                            assert_eq!(power(lm_r.local), power(total)); // unnormalized sum port
                            if let Some(i) = lm_r.pivot {
                                assert_eq!(product(literal[i], lm_r.local), total);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn beam_fold_distinguishes_absence_darkness_and_missing_phase() {
    let a = Beam::leaf(0, Some(1)).unwrap();
    let b = Beam::leaf(1, Some(1)).unwrap();
    let zero = Beam::leaf(0, Some(0)).unwrap();
    assert!(Beam::leaf(0, None).is_none());
    assert!(a.join(b, |_, _| None).is_none()); // powers (1,1) alone
    let output = |v| a.join(b, |_, _| Some(bridge(ONE, v))).unwrap();
    let dark = output(UNITS[2]);
    assert_eq!([power(output(ONE).local), power(dark.local)], [4, 0]);
    assert_eq!(dark.local, zero.local);
    assert_ne!(dark.pivot, zero.pivot); // a known active input survived cancellation
    assert_eq!(zero.join(b, |_, _| None), Some(b));
    for quadrature in [UNITS[1], UNITS[3]] {
        assert_eq!(power(output(quadrature).local), 2);
    }
    assert_eq!(
        [UNITS[1], UNITS[3]].map(|v| power(output(product(UNITS[1], v)).local)),
        [0, 4]
    );
}

#[test]
fn two_folded_children_run_their_own_clocks() {
    let sources = [ONE, UNITS[1], UNITS[2], UNITS[2]];
    let [a, b, c, d] = std::array::from_fn(|i| Beam::leaf(i, Some(power(sources[i]))).unwrap());
    let initial = |i: usize, j: usize| Some(bridge(sources[i], sources[j]));
    let left = a.join(b, initial).unwrap();
    let right = c.join(d, initial).unwrap();
    let between = initial(0, 2).unwrap();
    // No leaf is read again. The bridge changes; each whole child's local sum does not.
    for [x, y] in UNITS {
        for v in UNITS {
            let moved = product(product([x, -y], v), between);
            let folded = left.join(right, |_, _| Some(moved)).unwrap();
            let literal = sum(
                product([x, y], sum(sources[0], sources[1])),
                product(v, sum(sources[2], sources[3])),
            );
            assert_eq!(product([x, y], folded.local), literal);
        }
    }
}
