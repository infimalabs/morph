//! The command is computed from the entire surviving support, not a hidden opening.
fn squared_error<const D: usize>(command: [i64; D], den: i64, center: [i64; D]) -> i64 {
    command
        .into_iter()
        .zip(center)
        .map(|(x, c)| (x - den * c).pow(2))
        .sum()
}

fn barycenter<const D: usize, const N: usize>(
    centers: [[i64; D]; N],
    weights: [i64; N],
) -> ([i64; D], i64) {
    (
        std::array::from_fn(|j| centers.iter().zip(weights).map(|(c, w)| c[j] * w).sum()),
        weights.into_iter().sum(),
    )
}

#[test]
fn clock_correction_disk_pairs_pass_below_the_exact_common_radius() {
    const CENTERS: [[i64; 2]; 3] = [[0, 0], [8, 0], [4, 7]];
    const RADIUS_NUM: i64 = 9; // / 2
    for (i, &a) in CENTERS.iter().enumerate() {
        for &b in &CENTERS[..i] {
            let (mid, den) = barycenter([a, b], [1, 1]);
            for center in [a, b] {
                assert!(squared_error(mid, den, center) < RADIUS_NUM.pow(2));
            }
        }
    }

    // Independent weighted certificate: equal center distances at a
    // positive barycenter imply no other point lowers their maximum.
    let (mean, den) = barycenter(CENTERS, [65, 65, 66]);
    let command = [56, 33];
    assert_eq!(mean.map(|x| x * 14), command.map(|x| x * den));
    for c in CENTERS {
        let d2 = squared_error(command, 14, c);
        assert_eq!(d2, 65_i64.pow(2));
        assert!(4 * d2 > 14_i64.pow(2) * RADIUS_NUM.pow(2));
    }
}

#[test]
fn clock_correction_coupling_loses_on_identical_openings_that_separate_tolerances_route() {
    const CENTERS: [[i64; 3]; 4] = [[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]];
    const RADIUS_SQ_NUM: i64 = 25; // / 9
    for omit in 0..CENTERS.len() {
        let mut triple = CENTERS;
        triple.swap(omit, CENTERS.len() - 1);
        let triple = triple.first_chunk::<3>().copied().unwrap();
        let (command, den) = barycenter(triple, [1; 3]);
        for c in triple {
            let d2 = squared_error(command, den, c);
            assert_eq!(d2, 24); // 8/3 in unit coordinates.
            assert!(d2 < RADIUS_SQ_NUM);
            assert!(4 * d2 > 9 * den.pow(2)); // At radius 3/2 the triple fails.
        }
        // The three center distances even form an equilateral table,
        // which does not make their surrounding Euclidean space ultrametric.
        for (i, &a) in triple.iter().enumerate() {
            for &b in &triple[..i] {
                assert_eq!(squared_error(a, 1, b), 8); // Yet the pair fits at 3/2.
            }
        }
    }
    let (command, den) = barycenter(CENTERS, [1; 4]);
    assert_eq!(command, [0; 3]);
    for [x, y, z] in CENTERS {
        // The positive barycenter lower bound exceeds the coupled radius;
        // each factor alone passes using the same full-support command.
        let [real, plane] = [squared_error([0], 1, [x]), squared_error([0; 2], 1, [y, z])];
        assert!(9 * real < RADIUS_SQ_NUM && 9 * plane < RADIUS_SQ_NUM);
        assert!(9 * squared_error(command, den, [x, y, z]) > den.pow(2) * RADIUS_SQ_NUM);
    }
}

fn prefix_command(constraints: &[&[u8]]) -> Option<[u8; 2]> {
    let longest = constraints.iter().copied().max_by_key(|p| p.len())?;
    constraints.iter().all(|p| longest.starts_with(p)).then(|| {
        let mut word = [b'0'; 2];
        word[..longest.len()].copy_from_slice(longest);
        word
    })
}

#[test]
fn clock_correction_prefix_constraints_match_literal_transcripts() {
    const PREFIXES: [&[u8]; 7] = [b"", b"0", b"1", b"00", b"01", b"10", b"11"];
    let words = [b"00", b"01", b"10", b"11"];
    for bits in 1..1 << PREFIXES.len() {
        let support: Vec<_> = PREFIXES
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, p)| (bits & (1 << i) != 0).then_some(p))
            .collect();
        let fits = |word: &[u8], p: &[u8]| p.iter().enumerate().all(|(i, b)| word[i] == *b);
        let literal = words
            .iter()
            .any(|word| support.iter().all(|p| fits(word.as_slice(), p)));
        let pairwise = support.iter().enumerate().all(|(i, a)| {
            support[..i].iter().all(|b| {
                words
                    .iter()
                    .any(|w| fits(w.as_slice(), a) && fits(w.as_slice(), b))
            })
        });
        assert_eq!(pairwise, literal);
        let command = prefix_command(&support);
        assert_eq!(command.is_some(), literal);
        if let Some(word) = command {
            assert!(support.iter().all(|p| fits(&word, p)));
        }
    }
}

#[test]
fn clock_correction_interval_contact_is_legal_but_a_gap_is_not() {
    let left = 0..=1;
    let right = 1..=2;
    let too_far = 2..=3;
    let common = |a: &std::ops::RangeInclusive<i32>, b: &std::ops::RangeInclusive<i32>| {
        a.clone().find(|x| b.contains(x))
    };
    assert_eq!(common(&left, &right), Some(1));
    assert_eq!(common(&left, &too_far), None);
}
