//! The scorer knows the order. The readers get only local bit outcomes or
//! pair exchange means; neither fits to the spectrum on the alternating names.

// Pack (r,y) as two bit planes, indexed by public name, not position.
fn source(order: &[usize], signed: bool) -> Vec<i32> {
    let w = 1usize << order.len();
    let mut amplitudes = vec![0; w * w];
    for r in (0..w).filter(|x| x.count_ones().is_multiple_of(2)) {
        for y in (0..w).filter(|x| x.count_ones().is_multiple_of(2)) {
            let mut flips = 0;
            if signed {
                for (i, &a) in order.iter().enumerate() {
                    for &b in &order[i + 1..] {
                        flips ^= (r >> a) & (y >> b) & 1;
                    }
                }
            }
            amplitudes[r * w + y] = 1 - 2 * flips as i32;
        }
    }
    amplitudes
}

// Direct Fourier sum, omitting 1/sqrt(w). Verify the common positive
// amplitude before using just the sorted support of (right,left) words.
fn decode(amplitudes: &[i32], w: usize) -> Vec<usize> {
    let mut words = Vec::new();
    for right in 0..w {
        for left in 0..w {
            let start = (right ^ left) * w;
            let mut sum = 0;
            for y in 0..w {
                let sign = 1 - 2 * ((left & y).count_ones() % 2) as i32;
                sum += sign * amplitudes[start + y];
            }
            if sum != 0 {
                assert_eq!(sum, (w / 2) as i32);
                words.push(right * w + left);
            }
        }
    }
    assert_eq!(words.len(), w);
    words
}

fn matches<const N: usize>(words: &[usize]) -> [usize; N] {
    std::array::from_fn(|i| {
        let mut candidates = (1 << N) - 1;
        for &word in words {
            if word & (1 << (N + i)) == 0 {
                candidates &= !word;
            } else {
                candidates &= word;
            }
        }
        candidates
    })
}

// Contract the two-copy exchange directly. For the diagonal rival only
// unchanged word pairs contribute, even if both swapped words are legal.
fn exchange(words: &[usize], mask: usize) -> (usize, usize) {
    let mut coherent = 0;
    let mut diagonal = 0;
    for &a in words {
        for &b in words {
            let delta = (a ^ b) & mask;
            diagonal += usize::from(delta == 0);
            coherent += usize::from(
                words.binary_search(&(a ^ delta)).is_ok()
                    && words.binary_search(&(b ^ delta)).is_ok(),
            );
        }
    }
    let unit = words.len().pow(2) / 16;
    assert_eq!((coherent % unit, diagonal % unit), (0, 0));
    (coherent / unit, diagonal / unit)
}

// Means in sixteenths. At four sites each row lacks one off-diagonal
// entry: neither the withheld pair nor its complement may be queried.
fn neighbors<const N: usize>(means: [[Option<usize>; N]; N]) -> [usize; N] {
    std::array::from_fn(|i| {
        let mut edges = 0usize;
        let mut missing = 0;
        for (j, entry) in means[i].into_iter().enumerate() {
            if i == j {
                continue;
            }
            match entry {
                Some(4) => edges |= 1 << j,
                Some(1) => (),
                None => missing |= 1 << j,
                _ => panic!("outside the coherent cycle model"),
            }
        }
        if edges.count_ones() < 2 {
            edges |= missing;
        }
        assert_eq!(edges.count_ones(), 2);
        edges
    })
}

// Regroup the original amplitudes by even vs odd *names*. Check the
// entire nonzero spectrum via G² = weight G and tr G = squared norm.
fn score_cut(amplitudes: &[i32], w: usize, bits: u32) {
    let mut rows = vec![vec![0; w]; w];
    for (word, &value) in amplitudes.iter().enumerate() {
        let mut indices = [0; 2];
        for bit in 0..amplitudes.len().ilog2() as usize {
            indices[bit % 2] |= ((word >> bit) & 1) << (bit / 2);
        }
        rows[indices[0]][indices[1]] = value;
    }
    let dot = |a: &[i32], b: &[i32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<i32>();
    let gram: Vec<Vec<_>> = rows
        .iter()
        .map(|a| rows.iter().map(|b| dot(a, b)).collect())
        .collect();
    let norm = (w / 2).pow(2) as i32;
    assert_eq!(
        gram.iter().enumerate().map(|(i, a)| a[i]).sum::<i32>(),
        norm
    );
    for a in &gram {
        for (j, b) in gram.iter().enumerate() {
            assert_eq!(dot(a, b) << bits, norm * a[j]);
        }
    }
}

fn check<const N: usize>(order: [usize; N], expected_bits: u32) {
    let w = 1 << N;
    let cut = (w - 1) / 3; // 0101 or 010101
    let signed = source(&order, true);
    let unsigned = source(&order, false);
    let words = decode(&signed, w);
    let plain = decode(&unsigned, w);
    assert!(plain.iter().all(|&x| x % w == 0 || x % w == w - 1));
    assert_eq!(matches::<N>(&plain), [0; N]);

    let arrows = matches::<N>(&words);
    let means = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let sites = (1 << i) | (1 << j);
            if i == j || sites == cut || sites == w - 1 - cut {
                return None;
            }
            let mask = sites * (w + 1);
            assert_eq!(exchange(&plain, mask).0, 4);
            let (pure, dephased) = exchange(&words, mask);
            assert!(matches!((pure, dephased), (4, 2) | (1, 1)));
            Some(pure)
        })
    });
    let links = neighbors::<N>(means);
    let bits = links
        .iter()
        .step_by(2)
        .map(|row| (row & !cut).count_ones())
        .sum();
    assert_eq!(bits, expected_bits);
    score_cut(&signed, w, bits);
    score_cut(&unsigned, w, 2);

    // Reveal the hidden names. Independently distribute one fair bit per
    // edge with no coherence: the entire calibrated read still ties.
    let mut rival: Vec<_> = (0..w).collect();
    for (i, &site) in order.iter().enumerate() {
        let next = order[(i + 1) % N];
        let prev = order[(i + N - 1) % N];
        assert_eq!(arrows[site], 1 << next);
        assert_eq!(links[site], (1 << next) | (1 << prev));
        for (left, word) in rival.iter_mut().enumerate() {
            *word |= ((left >> next) & 1) << (N + site);
        }
    }
    rival.sort_unstable();
    assert_eq!(words, rival);
    let mut other = order;
    other.rotate_left(1);
    assert_eq!(source(&other, true), signed);
    other.reverse();
    for (x, reversed) in source(&other, true).into_iter().enumerate() {
        let flips = ((x / w) & (x % w)).count_ones();
        let sign = if flips.is_multiple_of(2) { 1 } else { -1 };
        assert_eq!(reversed, sign * signed[x]);
    }
}

#[test]
fn hidden_order_predicts_a_cut_from_local_reads() {
    check([2, 1, 0, 3], 4);
    check([3, 2, 0, 1], 2);
    check([2, 3, 0, 5, 4, 1], 6);
    check([3, 1, 5, 2, 0, 4], 2);
}
