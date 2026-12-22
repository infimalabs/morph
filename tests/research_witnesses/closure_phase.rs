//! Integer numerators of unit-diagonal Hermitian Grams and their loop products.
use super::rank_mod_101;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Gaussian(i64, i64);

impl Gaussian {
    const ZERO: Self = Self(0, 0);
    const ONE: Self = Self(1, 0);

    fn conj(self) -> Self {
        Self(self.0, -self.1)
    }

    fn norm_sq(self) -> i64 {
        self.0 * self.0 + self.1 * self.1
    }

    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}

type Gram<const N: usize> = [[Gaussian; N]; N];
type Edge = (usize, usize, Gaussian);

fn gram<const N: usize>(denom: i64, edges: impl IntoIterator<Item = Edge>) -> Gram<N> {
    let mut g = [[Gaussian::ZERO; N]; N];
    for (i, row) in g.iter_mut().enumerate() {
        row[i] = Gaussian(denom, 0);
    }
    for (i, j, phase) in edges {
        g[i][j] = phase;
        g[j][i] = phase.conj();
    }
    g
}

fn loop_product<const N: usize>(g: &Gram<N>, cycle: &[usize]) -> Gaussian {
    cycle
        .iter()
        .copied()
        .zip(cycle.iter().copied().cycle().skip(1))
        .fold(Gaussian::ONE, |product, (i, j)| product.mul(g[i][j]))
}

fn determinant<const N: usize>(g: &Gram<N>, rows: u8, cols: u8) -> Gaussian {
    if rows == 0 {
        return Gaussian::ONE;
    }
    let row = rows.trailing_zeros() as usize;
    let mut left = cols;
    let mut det = Gaussian::ZERO;
    let mut sign = 1;
    while left != 0 {
        let bit = left & left.wrapping_neg();
        let col = bit.trailing_zeros() as usize;
        let term = g[row][col].mul(determinant(g, rows & !(1 << row), cols ^ bit));
        det.0 += sign * term.0;
        det.1 += sign * term.1;
        left ^= bit;
        sign = -sign;
    }
    det
}

// Principal-minor criterion independently checks Gram realizability and
// rank; the loop computations never use a rank or a determinant.
fn psd_rank<const N: usize>(g: &Gram<N>) -> u32 {
    (1..1 << N).fold(0, |rank, mask: u8| {
        let Gaussian(real, imag) = determinant(g, mask, mask);
        assert_eq!(imag, 0);
        assert!(real >= 0, "non-PSD principal minor {mask:b}");
        if real == 0 {
            rank
        } else {
            rank.max(mask.count_ones())
        }
    })
}

#[test]
fn closure_phase_equilateral_rays_have_different_span_and_orientation() {
    let one = Gaussian::ONE;
    let triangle = |closing| gram::<3>(2, [(0, 1, one), (1, 2, one), (2, 0, closing)]);
    let straight = triangle(one);
    let reversed = triangle(Gaussian(-1, 0));
    let positive = triangle(Gaussian(0, 1));
    let negative = triangle(Gaussian(0, -1));
    for g in [&straight, &reversed, &positive, &negative] {
        assert_eq!([g[0][1], g[1][2], g[2][0]].map(Gaussian::norm_sq), [1; 3]);
    }
    assert_eq!(
        [&straight, &reversed, &positive, &negative].map(psd_rank),
        [3, 2, 3, 3]
    );
    assert_eq!(determinant(&positive, 7, 7), determinant(&negative, 7, 7));
    assert_eq!(loop_product(&positive, &[0, 1, 2]), Gaussian(0, 1));
    assert_eq!(loop_product(&negative, &[0, 1, 2]), Gaussian(0, -1));
    assert_eq!(loop_product(&positive, &[2, 1, 0]), Gaussian(0, -1));
}

#[test]
fn closure_phase_chordless_square_changes_rank_without_changing_any_triple() {
    let one = Gaussian::ONE;
    let square = |closing| gram::<4>(2, [(0, 1, one), (1, 2, one), (2, 3, one), (3, 0, closing)]);
    let a = square(one);
    let b = square(Gaussian(-1, 0));
    assert_eq!([&a, &b].map(psd_rank), [3, 4]);
    for missing in 0..4 {
        let triple = std::array::from_fn::<_, 3, _>(|j| j + usize::from(j >= missing));
        assert_eq!(loop_product(&a, &triple), Gaussian::ZERO);
        assert!((0..1 << 3).any(|signs| {
            let signed = |j| {
                if signs & (1 << j) == 0 {
                    Gaussian::ONE
                } else {
                    Gaussian(-1, 0)
                }
            };
            triple.iter().enumerate().all(|(i, &r)| {
                triple
                    .iter()
                    .enumerate()
                    .all(|(j, &s)| a[r][s].mul(signed(i)).mul(signed(j)) == b[r][s])
            })
        }));
    }
    assert_eq!(loop_product(&a, &[0, 1, 2, 3]), one);
    assert_eq!(loop_product(&b, &[0, 1, 2, 3]), Gaussian(-1, 0));

    // Three honest downstream computers can share a single bad raw edge.
    let acquire = |g| [loop_product(g, &[0, 1, 2, 3]); 3];
    let mut damaged = a;
    damaged[3][0] = Gaussian(-1, 0);
    damaged[0][3] = damaged[3][0].conj();
    assert_eq!(acquire(&damaged), acquire(&b));
    assert_ne!(acquire(&damaged), acquire(&a));
}

// g = 10G. The scalar diagonals of g and its entrywise cubic
// commute with everything, so this also gives M' for M = g - 10I.
fn square_velocity(g: &Gram<4>) -> Gram<4> {
    let a = g.map(|row| {
        row.map(|z| {
            let norm = z.norm_sq();
            Gaussian(norm * z.0, norm * z.1)
        })
    });
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let mut sum = Gaussian::ZERO;
            for (k, row) in a.iter().enumerate() {
                let ag = a[i][k].mul(g[k][j]);
                let ga = g[i][k].mul(row[j]);
                sum.0 += ag.0 - ga.0;
                sum.1 += ag.1 - ga.1;
            }
            Gaussian(sum.1, -sum.0) // -i[A, g]
        })
    })
}

#[test]
fn closure_phase_missing_chord_curvature_needs_a_four_edge_read() {
    let square = |closing| {
        gram::<4>(
            10,
            [
                (0, 1, Gaussian(2, 0)),
                (1, 2, Gaussian::ONE),
                (2, 3, Gaussian::ONE),
                (3, 0, closing),
            ],
        )
    };
    let reference = square(Gaussian(2, 0));
    for (closing, route_sum) in [
        (Gaussian(2, 0), Gaussian(12, 0)),
        (Gaussian(-2, 0), Gaussian::ZERO),
        (Gaussian(0, 2), Gaussian(6, -6)),
        (Gaussian(0, -2), Gaussian(6, 6)),
    ] {
        let g = square(closing);
        assert_eq!(psd_rank(&g), 4);

        let velocity = square_velocity(&g);
        for (i, row) in g.iter().enumerate() {
            let triple = std::array::from_fn::<_, 3, _>(|j| j + usize::from(j >= i));
            assert_eq!(loop_product(&g, &triple), Gaussian::ZERO);
            for (j, &edge) in row.iter().enumerate().skip(i + 1) {
                assert_eq!(edge.norm_sq(), reference[i][j].norm_sq());
                assert_eq!(velocity[i][j].mul(edge.conj()).0, 0);
            }
        }

        let growth = velocity[0][2];
        assert_eq!(Gaussian(0, 1).mul(growth), route_sum);
        let cycle = loop_product(&g, &[0, 1, 2, 3]);
        assert_eq!(2 * growth.norm_sq(), 144 + 36 * cycle.0);

        // The two imaginary closings agree passively. Predict the same
        // quarter-turn edit from the *unedited* loop, then apply it.
        if closing.0 == 0 {
            assert_eq!(2 * growth.norm_sq(), 144);
            let predicted = 144 - 36 * cycle.1;
            let mut edited = g;
            edited[3][0] = Gaussian(0, 1).mul(g[3][0]);
            edited[0][3] = edited[3][0].conj();
            assert_eq!(psd_rank(&edited), 4);
            let after = square_velocity(&edited);
            assert_eq!(2 * after[0][2].norm_sq(), predicted);
            if closing.1 > 0 {
                assert_eq!(after, [[Gaussian::ZERO; 4]; 4]);
            } else {
                assert_eq!(after[0][2], Gaussian(0, -12));
                assert_eq!(predicted, 288);
            }
        }
    }
}

const FACES: [[usize; 3]; 10] = [
    [1, 2, 3],
    [1, 2, 4],
    [1, 3, 5],
    [1, 4, 6],
    [1, 5, 6],
    [2, 3, 6],
    [2, 4, 5],
    [2, 5, 6],
    [3, 4, 5],
    [3, 4, 6],
];
const CHORDS: [(usize, usize); 10] = [
    (2, 3),
    (2, 4),
    (2, 5),
    (2, 6),
    (3, 4),
    (3, 5),
    (3, 6),
    (4, 5),
    (4, 6),
    (5, 6),
];

fn chord_row([a, b, c]: [usize; 3]) -> [i64; CHORDS.len()] {
    CHORDS.map(|edge| i64::from(edge == (a, b) || edge == (b, c)) - i64::from(edge == (a, c)))
}

fn star_fixed(signs: usize) -> Gram<6> {
    let star = (1..6).map(|j| (0, j, Gaussian::ONE));
    let chords = CHORDS.into_iter().enumerate().map(|(k, (i, j))| {
        (
            i - 1,
            j - 1,
            if signs & (1 << k) == 0 {
                Gaussian::ONE
            } else {
                Gaussian(-1, 0)
            },
        )
    });
    gram(6, star.chain(chords))
}

#[test]
fn closure_phase_full_real_rank_can_leave_a_discrete_unknown() {
    // Full rank modulo a prime certifies full real rank, not index one
    // over the integers. Independently replay every normalized sign menu.
    assert_eq!(rank_mod_101(FACES.map(chord_row)), CHORDS.len());
    let feasible = (0..1 << CHORDS.len()).map(star_fixed).filter(|g| {
        FACES
            .iter()
            .all(|face| loop_product(g, &face.map(|j| j - 1)) == Gaussian::ONE)
    });
    let mut extra = [0; 2];
    for g in feasible {
        assert_eq!(psd_rank(&g), 6);
        assert!(g.iter().enumerate().all(|(i, row)| {
            row.iter()
                .enumerate()
                .all(|(j, &x)| i == j || x.norm_sq() == 1)
        }));
        let side = loop_product(&g, &[0, 1, 4]); // 125 is absent from FACES.
        assert_eq!(side.1, 0);
        extra[usize::from(side.0 == 1)] += 1;
    }
    assert_eq!(extra, [1, 1]);
}

// Each route delivers the ten signs first, then a stamped 125 diagnostic.
// A set bit means a negative phase. The fault stamp is not the route index.
const DIAGNOSTIC: u16 = 1 << FACES.len();

#[derive(Clone, Copy)]
struct CopyReport {
    source: u8,
    word: u16,
    diagnostic_at: u8,
}

fn signed_readout(g: &Gram<6>) -> (u16, bool) {
    let negative = |face: [usize; 3]| loop_product(g, &face.map(|j| j - 1)).0 < 0;
    let mut word = DIAGNOSTIC * u16::from(negative([1, 2, 5]));
    for (i, &face) in FACES.iter().enumerate() {
        word |= u16::from(negative(face)) << i;
    }
    (word, negative([1, 2, 6]))
}

// Independent of the lattice test: try every signed Gram and count distinct
// source mismatches across all of its delivered reports.
fn possible_targets(worlds: &[(u16, bool)], reports: &[CopyReport], cutoff: u8) -> [bool; 2] {
    let mut possible = [false; 2];
    for &(expected, target) in worlds {
        let mut bad = 0_u8;
        for report in reports {
            let mut mismatch = expected ^ report.word;
            if report.diagnostic_at > cutoff {
                mismatch &= !DIAGNOSTIC;
            }
            if mismatch != 0 {
                bad |= 1 << report.source;
            }
        }
        if bad.count_ones() <= 1 {
            possible[usize::from(target)] = true;
        }
    }
    possible
}

#[test]
fn closure_phase_corrects_sources_not_routes() {
    let worlds = std::array::from_fn::<_, { 1 << CHORDS.len() }, _>(|mask| {
        let g = star_fixed(mask);
        let phase = |face: [usize; 3]| loop_product(&g, &face.map(|j| j - 1));
        let inferred = phase([1, 2, 5])
            .mul(phase([1, 5, 6]))
            .mul(phase([2, 5, 6]).conj());
        assert_eq!(inferred, phase([1, 2, 6]));
        signed_readout(&g)
    });
    let decode = |reports: &[CopyReport], cutoff| possible_targets(&worlds, reports, cutoff);
    for (word, negative) in [(0, false), (DIAGNOSTIC, true)] {
        assert!(worlds.contains(&(word, negative)));
        let bank = [0, 1, 2].map(|source| CopyReport {
            source,
            word,
            diagnostic_at: source + 1,
        });
        let only_truth = [!negative, negative];
        assert_eq!(decode(&bank, 0), [true; 2]);
        assert_eq!(decode(&bank, 1), [true; 2]);
        assert_eq!(decode(&bank, 2), only_truth);
        assert_eq!(decode(&[bank[0]; 3], 3), [true; 2]);

        let mut split = bank;
        split[0].word ^= DIAGNOSTIC;
        assert_eq!(decode(&split[..2], 2), [true; 2]);
        assert_eq!(decode(&split, 2), [true; 2]);
        assert_eq!(decode(&split, 3), only_truth);

        for source in 0..bank.len() {
            let mut received = bank;
            for replacement in 0..2 * DIAGNOSTIC {
                received[source].word = replacement;
                assert_eq!(decode(&received, 3), only_truth);
            }
        }
    }
}
