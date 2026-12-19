//! Literal traces of zero-sum states. All amplitudes are unnormalized.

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

// At four the source, tag Hadamards and quarter turns need only Gaussian
// integers. The squared scale is 4³ input words times 2⁴ from the Hadamards.
const SCALE: i32 = 4_i32.pow(SITES as u32 - 1) * WORDS as i32;
const QUARTERS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
type Amplitudes = [[[i32; 2]; WORDS]; WORDS];

// Site a is the low bit. Apply the source sign and chosen phase on r_a y_a,
// then expand the actual four local gates, without grouping words by carry.
fn calibrated_tags(
    words: impl Iterator<Item = [usize; SITES]>,
    marked: bool,
    pre_turns: u32,
    residue_turns: u32,
) -> Amplitudes {
    let mut tags = [[[0; 2]; WORDS]; WORDS];
    for word in words {
        let (r, y) = split(word, 2, [IDENTITY; SITES]);
        let mut phase = residue_turns * (r & 1) as u32;
        if r & y & 1 != 0 {
            phase += 2 * u32::from(marked) + pre_turns;
        }
        for (t, [re, im]) in tags[r].iter_mut().enumerate() {
            let turns = phase + 2 * (y & t).count_ones() + (r & t).count_ones();
            let [a, b] = QUARTERS[turns as usize % QUARTERS.len()];
            *re += a;
            *im += b;
        }
    }
    tags
}

fn complex_trace(tags: &Amplitudes) -> [Density; 2] {
    let mut re = [[0; WORDS]; WORDS];
    let mut im = re;
    for (r, left) in tags.iter().enumerate() {
        for (s, right) in tags.iter().enumerate() {
            for (&[a, b], &[c, d]) in left.iter().zip(right) {
                re[r][s] += a * c + b * d;
                im[r][s] += b * c - a * d;
            }
        }
    }
    [re, im]
}

// Apply (1 - sign*i)/√2 on the retained |1⟩ at a. Keep rational and
// 1/√2 coefficients separate all the way through the X measurement.
fn assert_late_correction([re, im]: &[Density; 2], sign: i32) {
    let mut fixed = [[0; WORDS]; WORDS];
    let mut rotated = fixed;
    for r in 0..WORDS {
        for s in 0..WORDS {
            let direction = sign * ((r & 1) as i32 - (s & 1) as i32);
            if direction == 0 {
                fixed[r][s] = re[r][s];
                assert_eq!(im[r][s], 0);
            } else {
                rotated[r][s] = re[r][s] + direction * im[r][s];
                assert_eq!(im[r][s] - direction * re[r][s], 0);
            }
        }
    }
    assert_z(&fixed, SCALE);
    assert_x(fixed, SCALE, 1, 2);
    assert_x(rotated, SCALE, 1, 2);
}

#[test]
fn calibration_after_discard_breaks_the_immediate_tie() {
    let ideal = complex_trace(&calibrated_tags(legal_words(4), false, 0, 0));
    assert_z(&ideal[0], SCALE);
    assert_x(ideal[0], SCALE, 1, 1);
    let mut dephased = ideal;
    for (r, row) in dephased[0].iter_mut().enumerate() {
        for (s, entry) in row.iter_mut().enumerate() {
            if (r ^ s) & 1 != 0 {
                *entry = 0;
            }
        }
    }
    let imaginary = complex_trace(&calibrated_tags(legal_words(4), false, 0, 1));
    assert_eq!(imaginary[0], dephased[0]);
    assert_ne!(imaginary[1], dephased[1]);
    assert_x(dephased[0], SCALE, 1, 2);

    for marked in [false, true] {
        let prepare = |turns| complex_trace(&calibrated_tags(legal_words(4), marked, turns, 0));
        let guesses = [prepare(0), prepare(2)];
        assert_eq!(guesses[usize::from(marked)], ideal);
        assert_eq!(guesses[usize::from(!marked)], dephased);
        let balanced = prepare(1);
        let sign = if marked { -1 } else { 1 };
        for r in 0..WORDS {
            for s in 0..WORDS {
                // Every real-basis probability ties after averaging over the coin.
                let sum = guesses[0][0][r][s] + guesses[1][0][r][s];
                assert_eq!(2 * balanced[0][r][s], sum);
                assert_eq!(guesses[0][1][r][s], 0);
                assert_eq!(guesses[1][1][r][s], 0);
                assert_eq!(2 * balanced[1][r][s], sign * imaginary[1][r][s]);
            }
        }
        assert_z(&balanced[0], SCALE);
        assert_x(balanced[0], SCALE, 3, 4);
        assert_late_correction(&balanced, sign);
    }
}

#[test]
fn emission_order_sign_survives_digit_discard() {
    fn negative(word: [usize; SITES]) -> bool {
        word[1] & word[2] & 1 != 0
    }
    let prepare =
        |sign| calibrated_tags(legal_words(4).filter(|&w| negative(w) == sign), false, 0, 0);
    let mut signed = prepare(false);
    for (row, minus) in signed.iter_mut().zip(prepare(true)) {
        for ([re, im], [x, y]) in row.iter_mut().zip(minus) {
            *re -= x;
            *im -= y;
        }
    }
    let [re, im] = complex_trace(&signed);
    let [ideal, _] = complex_trace(&calibrated_tags(legal_words(4), false, 0, 0));
    let signed_bit = |r: usize| (r >> 1) & (r >> 2) & 1;
    let mut dephased = [[0; WORDS]; WORDS];
    for r in 0..WORDS {
        dephased[r][r] = re[r][r];
        for s in 0..WORDS {
            let sign = if signed_bit(r) == signed_bit(s) {
                1
            } else {
                -1
            };
            assert_eq!(re[r][s], sign * ideal[r][s]);
            assert_eq!(im[r][s], 0);
        }
    }
    assert_z(&re, SCALE);
    assert_z(&dephased, SCALE);
    assert_x(re, SCALE, 1, 4);
    assert_x(ideal, SCALE, 1, 1);
    assert_x(dephased, SCALE, 1, 8);
}

#[test]
fn a_tag_outcome_is_not_a_private_coin() {
    let ideal = complex_trace(&calibrated_tags(legal_words(4), false, 0, 0));
    for marked in [false, true] {
        let tags = calibrated_tags(legal_words(4), marked, 0, 0);
        for eigenvalue in [-1, 1] {
            let mut branch = tags;
            for (r, row) in branch.iter_mut().enumerate() {
                let phase = if marked && r & 1 != 0 { eigenvalue } else { 1 };
                for pair in row.chunks_exact_mut(2) {
                    // Contract with ⟨0| - i·eigenvalue·⟨1|, then correct r_a.
                    let [a, b] = pair[0];
                    let [c, d] = pair[1];
                    pair[0] = [phase * (a + eigenvalue * d), phase * (b - eigenvalue * c)];
                    pair[1] = [0; 2];
                }
            }
            // Omitted 1/√2 on the bra: equality gives probability 1/2 per branch.
            assert_eq!(complex_trace(&branch), ideal);
        }
    }
}

#[test]
fn calibration_never_changes_a_basis_residue() {
    for x in 0..4 {
        let word = [x, 0, 0, 0];
        for marked in [false, true] {
            for (pre, retained) in [(0, 0), (1, 0), (2, 0), (0, 1)] {
                let tags = calibrated_tags(std::iter::once(word), marked, pre, retained);
                let [re, im] = complex_trace(&tags);
                let mut expected = [[0; WORDS]; WORDS];
                expected[x % 2][x % 2] = WORDS as i32;
                assert_eq!(re, expected);
                assert_eq!(im, [[0; WORDS]; WORDS]);
            }
        }
    }
}

// Two binary labels per site, not one cyclic digit. Site 1 is the low bit.
// For each fixed tag word y, read a whole vector of residue amplitudes.
// Adding probabilities (not amplitudes) across y traces out the tags.
fn chain_tables<const W: usize>(
    signed: bool,
    flip_sites: usize,
    correction: impl Fn(usize) -> usize,
) -> ([i32; W], [i32; W]) {
    let mut z = [0; W];
    let mut x = [0; W];
    let sites = W.ilog2() as usize;
    for y in (0..W).filter(|y| y.count_ones().is_multiple_of(2)) {
        let correction_sites = correction(y);
        let mut row = [0; W];
        for r in (0..W).filter(|r| r.count_ones().is_multiple_of(2)) {
            let mut flips = (r & y & flip_sites).count_ones() + (r & correction_sites).count_ones();
            if signed {
                for i in 0..sites {
                    if r & (1 << i) != 0 {
                        flips += (y >> (i + 1)).count_ones();
                    }
                }
            }
            row[r] = if flips.is_multiple_of(2) { 1 } else { -1 };
            z[r] += row[r] * row[r];
        }
        for site in 0..sites {
            hadamard(&mut row, site);
        }
        for (probability, amplitude) in x.iter_mut().zip(row) {
            *probability += amplitude * amplitude;
        }
    }
    (z, x)
}

fn even_site_mask(sites: u32) -> usize {
    (1..sites).step_by(2).map(|i| 1usize << i).sum()
}

fn check_chain<const W: usize>() {
    let pairs = W.ilog2() / 2;
    let even_sites = even_site_mask(W.ilog2());
    let (z, unsigned) = chain_tables::<W>(false, 0, |_| 0);
    let (bare_z, bare) = chain_tables::<W>(true, 0, |_| 0);
    let (fixed_z, fixed) = chain_tables::<W>(true, even_sites, |_| 0);
    assert_eq!(bare_z, z);
    assert_eq!(fixed_z, z);
    let norm = (W / 2).pow(2) as i32;
    let x_scale = norm * W as i32; // One omitted factor of 1/2 per Hadamard.
    for word in 0..W {
        let even = word.count_ones().is_multiple_of(2);
        let unanimous = word == 0 || word == W - 1;
        let paired = (0..pairs).all(|j| matches!((word >> (2 * j)) & 3, 0 | 3));
        assert_eq!(z[word], if even { (W / 2) as i32 } else { 0 });
        assert_eq!(unsigned[word], if unanimous { x_scale / 2 } else { 0 });
        assert_eq!(bare[word], norm);
        assert_eq!(fixed[word], if paired { x_scale >> pairs } else { 0 });
    }
    assert_eq!((fixed[0] + fixed[W - 1]) << (pairs - 1), x_scale);
}

#[test]
fn ordered_binary_tags_leave_agreement_within_pairs() {
    check_chain::<{ 1 << 2 }>();
    check_chain::<{ 1 << 4 }>();
    check_chain::<{ 1 << 6 }>();
}

fn interior_tag_parities(tags: usize, pairs: u32) -> usize {
    (0..pairs).fold(0, |record, j| {
        let two_tags = (tags >> (2 * j)) & 3;
        record | ((two_tags.count_ones() as usize & 1) << j)
    })
}

fn prefix_corrections(mut record: usize) -> usize {
    let mut sites = 0;
    while record != 0 {
        let j = record.trailing_zeros();
        sites ^= (1 << (2 * j + 2)) - 1;
        record &= record - 1;
    }
    sites
}

fn check_saved_records<const W: usize>() {
    let sites = W.ilog2();
    let missing = sites / 2 - 1;
    let alternate = even_site_mask(sites);
    let (reference_z, _) = chain_tables::<W>(false, 0, |_| 0);
    let scale = (W / 2).pow(2) as i32 * W as i32;
    let unanimous = |x: [i32; W]| x[0] + x[W - 1];
    for budget in 0..=sites {
        let pooled = budget.min(missing);
        let raw = (budget / 2).min(missing);
        let (pooled_z, pooled_x) = chain_tables::<W>(true, alternate, |y| {
            let record = interior_tag_parities(y >> 1, pooled);
            prefix_corrections(record)
        });
        let (raw_z, raw_x) = chain_tables::<W>(true, alternate, |y| {
            let record = (y >> 1) & ((1 << (2 * raw)) - 1);
            // Decode only the two bits sent by each selected pair.
            prefix_corrections(interior_tag_parities(record, raw))
        });
        assert_eq!(pooled_z, reference_z);
        assert_eq!(raw_z, reference_z);
        assert_eq!(unanimous(pooled_x), scale >> (missing - pooled));
        assert_eq!(unanimous(raw_x), scale >> (missing - raw));
    }

    let coin_sum = (0..=1)
        .map(|coin| {
            let guessed_first = if missing == 0 { 0 } else { coin };
            let (z, x) = chain_tables::<W>(true, alternate, |_| prefix_corrections(guessed_first));
            assert_eq!(z, reference_z);
            unanimous(x)
        })
        .sum::<i32>();
    assert_eq!(coin_sum, 2 * (scale >> missing));
}

#[test]
fn saved_tag_bits_price_pooled_collection_separately_from_raw_reporting() {
    check_saved_records::<{ 1 << 2 }>();
    check_saved_records::<{ 1 << 4 }>();
    check_saved_records::<{ 1 << 6 }>();
}
