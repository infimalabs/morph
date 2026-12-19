//! Literal traces of the four-site zero-sum states. All amplitudes are unnormalized.

const SITES: usize = 4;
const WORDS: usize = 1 << SITES;
const MAX_TAG_WORDS: usize = 3_usize.pow(SITES as u32);
type State = [[i32; MAX_TAG_WORDS]; WORDS];
type Density = [[i32; WORDS]; WORDS];
type Permutation = [usize; 3];

const IDENTITY: Permutation = [0, 1, 2];
const BINARY: [Permutation; 2] = [IDENTITY, [1, 0, 2]];
const TERNARY: [Permutation; 6] = [
    IDENTITY,
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];
// At six, label by 2*x mod 3 (equivalent to x mod 3).
const CRT_ODD: [Permutation; SITES] = [[2, 0, 1]; SITES];

fn digits(mut word: usize, base: usize) -> [usize; SITES] {
    std::array::from_fn(|_| {
        let digit = word % base;
        word /= base;
        digit
    })
}

fn legal_words(modulus: usize) -> impl Iterator<Item = [usize; SITES]> {
    (0..modulus.pow(SITES as u32))
        .map(move |word| digits(word, modulus))
        .filter(move |word| word.iter().sum::<usize>().is_multiple_of(modulus))
}

fn split(word: [usize; SITES], width: usize, odd: [Permutation; SITES]) -> (usize, usize) {
    word.into_iter()
        .zip(odd)
        .rev()
        .fold((0, 0), |(r, y), (x, p)| {
            let bit = x % 2;
            let tag = x / 2;
            (2 * r + bit, width * y + if bit == 0 { tag } else { p[tag] })
        })
}

fn state(width: usize, odd: [Permutation; SITES]) -> State {
    let mut state = [[0; MAX_TAG_WORDS]; WORDS];
    for word in legal_words(2 * width) {
        let (r, y) = split(word, width, odd);
        state[r][y] += 1;
    }
    state
}

// The 4→2 repair applies H to each tag, then applies i to the local
// (residue, tag) = (1, 1) component. The omitted H scale is 1/√2 per site.
fn hadamard(row: &mut [i32], site: usize) {
    let half = 1 << site;
    for pair in row.chunks_exact_mut(2 * half) {
        let (low, high) = pair.split_at_mut(half);
        for (a, b) in low.iter_mut().zip(high) {
            (*a, *b) = (*a + *b, *a - *b);
        }
    }
}

fn repair_tags(state: &mut State) {
    for row in state {
        for site in 0..SITES {
            hadamard(&mut row[..WORDS], site);
        }
    }
}

// Z and X projectors are real, so only this part of the trace contributes.
fn real_phase(tag: usize, r: usize, s: usize) -> i32 {
    let phase = (tag & r).count_ones().wrapping_sub((tag & s).count_ones());
    [1, 0, -1, 0][phase as usize % 4]
}

fn trace<const PHASED: bool>(state: &State, tag_words: usize) -> Density {
    std::array::from_fn(|r| {
        std::array::from_fn(|s| {
            state[r][..tag_words]
                .iter()
                .zip(&state[s])
                .enumerate()
                .map(|(tag, (&a, &b))| a * b * if PHASED { real_phase(tag, r, s) } else { 1 })
                .sum()
        })
    })
}

fn assert_z(rho: &Density, scale: i32) {
    for (r, row) in rho.iter().enumerate() {
        let expected = if r.count_ones().is_multiple_of(2) {
            scale / (WORDS as i32 / 2)
        } else {
            0
        };
        assert_eq!(row[r], expected);
    }
}

fn x_unanimous(mut rho: Density) -> i32 {
    // Rotate the four residue bits on both sides, not a sum over predicted carry classes.
    for row in &mut rho {
        for site in 0..SITES {
            hadamard(row, site);
        }
    }
    [0, WORDS - 1]
        .into_iter()
        .map(|outcome| {
            let mut col = std::array::from_fn::<_, WORDS, _>(|r| rho[r][outcome]);
            for site in 0..SITES {
                hadamard(&mut col, site);
            }
            col[outcome]
        })
        .sum()
}

fn assert_x(rho: Density, scale: i32, numerator: i32, denominator: i32) {
    assert_eq!(
        denominator * x_unanimous(rho),
        numerator * scale * WORDS as i32
    );
}

fn relabelings(width: usize, permutations: &[Permutation]) -> i32 {
    let mut best = 0;
    let tag_words = width.pow(SITES as u32);
    let norm = (2 * width).pow(SITES as u32 - 1) as i32;
    // Fix each even permutation to identity by renaming its output tags in BOTH arms.
    let n = permutations.len();
    for i in 0..n.pow(SITES as u32) {
        let odd = digits(i, n).map(|j| permutations[j]);
        let rho = trace::<false>(&state(width, odd), tag_words);
        assert_z(&rho, norm);
        best = best.max(x_unanimous(rho));
    }
    best
}

#[test]
fn positional_carry_and_best_relative_permutations_differ_by_modulus() {
    let cases = [
        (2_usize, &BINARY[..], 5, 8, 5, 8),
        (3, &TERNARY[..], 19, 32, 1, 1),
    ];
    for (width, permutations, pos_n, pos_d, best_n, best_d) in cases {
        let norm = (2 * width).pow(SITES as u32 - 1) as i32;
        let tag_words = width.pow(SITES as u32);
        let positional = trace::<false>(&state(width, [IDENTITY; SITES]), tag_words);
        assert_x(positional, norm, pos_n, pos_d);
        assert_eq!(
            best_d * relabelings(width, permutations),
            best_n * norm * WORDS as i32
        );

        // A fully dephased source feeds one basis word at a time, not a coherent sum.
        let mut dephased = [[0; WORDS]; WORDS];
        for word in legal_words(2 * width) {
            let (r, _) = split(word, width, [IDENTITY; SITES]);
            dephased[r][r] += 1;
        }
        assert_z(&dephased, norm);
        assert_x(dephased, norm, 1, 8);
    }

    let crt = trace::<false>(&state(3, CRT_ODD), MAX_TAG_WORDS);
    assert_x(crt, 6_i32.pow(SITES as u32 - 1), 1, 1);
}

#[test]
fn tag_repair_needs_the_original_tags() {
    let norm = 4_i32.pow(SITES as u32 - 1);
    let mut input = state(2, [IDENTITY; SITES]);
    let discarded = trace::<false>(&input, WORDS);
    repair_tags(&mut input);
    let repaired = trace::<true>(&input, WORDS);
    assert_z(&repaired, norm * WORDS as i32);
    assert_x(repaired, norm * WORDS as i32, 1, 1);

    // Try the very same gate after loss with fresh |0000> tags. Applying the
    // tag Hadamards gives unit numerators on all tag words, not the old correlations.
    let late = std::array::from_fn(|r| {
        std::array::from_fn(|s| {
            discarded[r][s] * (0..WORDS).map(|tag| real_phase(tag, r, s)).sum::<i32>()
        })
    });
    assert_z(&late, norm * WORDS as i32);
    assert_x(late, norm * WORDS as i32, 21, 64);

    // At six the late CRT relabeling instead records each residue in a fresh
    // zero tag. Trace out these new tags as well.
    let six = trace::<false>(&state(3, [IDENTITY; SITES]), MAX_TAG_WORDS);
    let fresh = std::array::from_fn::<_, WORDS, _>(|r| split(digits(r, 2), 3, CRT_ODD).1);
    let late_crt = std::array::from_fn(|r| {
        std::array::from_fn(|s| if fresh[r] == fresh[s] { six[r][s] } else { 0 })
    });
    let norm = 6_i32.pow(SITES as u32 - 1);
    assert_z(&late_crt, norm);
    assert_x(late_crt, norm, 1, 8);
}

#[test]
fn every_local_basis_label_keeps_its_residue_not_its_digit() {
    for (width, permutations) in [(2, &BINARY[..]), (3, &TERNARY[..])] {
        for &p in permutations {
            for site in 0..SITES {
                let mut seen = [false; 6];
                for (x, bit) in [0, 1, 0, 1, 0, 1].into_iter().enumerate().take(2 * width) {
                    let mut word = [0; SITES];
                    word[site] = x;
                    let (r, tag) = split(word, width, [p; SITES]);
                    assert_eq!(r, bit << site);
                    assert!(!std::mem::replace(
                        &mut seen[digits(tag, width)[site] * 2 + bit],
                        true
                    ));
                    if width == 2 {
                        let mut basis = [[0; MAX_TAG_WORDS]; WORDS];
                        basis[r][tag] = 1;
                        repair_tags(&mut basis);
                        let reduced = trace::<true>(&basis, WORDS);
                        assert_eq!(reduced[r][r], WORDS as i32);
                        assert_eq!((0..WORDS).map(|s| reduced[s][s]).sum::<i32>(), WORDS as i32);
                    }
                }
            }
        }
    }
}
