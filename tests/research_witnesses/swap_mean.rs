//! Exact four-site examples: amplitudes in sixth roots of unity, not fitted densities.

// Each entry is twice (real part, imaginary part / sqrt(3)).
const ROOT: [(i32, i32); 6] = [(2, 0), (1, 1), (-1, 1), (-2, 0), (-1, -1), (1, -1)];
type Source = [[usize; 2]; 2];

// Word abcd. On legal words with a=1, choose the exponent by (ab parity, c).
fn phase(source: Source, word: usize) -> usize {
    if word & 8 == 0 {
        0
    } else {
        source[1 ^ ((word >> 2) & 1)][(word >> 1) & 1]
    }
}

// Sum the two row products per block, in units giving 4z. Flipping ab
// preserves legality and pairs each a=1 word with its a=0 partner.
fn coherences(source: Source) -> [(i32, i32); 2] {
    let mut blocks = [(0, 0); 2];
    for x in [9, 10, 12, 15] {
        let (re, im) = ROOT[(phase(source, x) + 6 - phase(source, x ^ 12)) % 6];
        let block = &mut blocks[1 ^ ((x >> 2) & 1)];
        block.0 += re;
        block.1 += im;
    }
    blocks
}

// Joint Born weights in order ++,+-,-+,--. Apply both projectors to the
// two-copy vector; even initially empty rows can receive swapped amplitudes.
fn signs(left: Source, right: Source) -> [i32; 4] {
    let mut weights = [0; 4];
    for x in 0usize..16 {
        for y in 0usize..16 {
            let amplitude = |mask: usize| {
                let flip = (x ^ y) & mask;
                let (u, v) = (x ^ flip, y ^ flip);
                if (u.count_ones() | v.count_ones()) & 1 != 0 {
                    (0, 0)
                } else {
                    ROOT[(phase(left, u) + phase(right, v)) % 6]
                }
            };
            let [id, a, b, ab] = [0, 8, 4, 12].map(amplitude);
            for (i, weight) in weights.iter_mut().enumerate() {
                let s = if i & 2 == 0 { 1 } else { -1 };
                let t = if i & 1 == 0 { 1 } else { -1 };
                let re = id.0 + s * a.0 + t * b.0 + s * t * ab.0;
                let im = id.1 + s * a.1 + t * b.1 + s * t * ab.1;
                *weight += re * re + 3 * im * im;
            }
        }
    }
    // 2 for ROOT, 8 for two copies, 4 for the projectors. Report in 128ths.
    assert_eq!(weights.iter().sum::<i32>(), 64 * 64);
    weights.map(|w| {
        assert_eq!(w % 32, 0);
        w / 32
    })
}

#[test]
fn swap_mean_separates_fixed_sources_but_not_an_independent_phase_lottery() {
    let plus = [[1, 1]; 2];
    let minus = [[5, 5]; 2];
    let entropy = [[1, 5]; 2];
    for (source, blocks, mean_16) in [
        (plus, [(2, 2); 2], 8),
        (minus, [(2, -2); 2], 8),
        (entropy, [(2, 0); 2], 5),
        ([[0, 0], [0, 3]], [(4, 0), (0, 0)], 6),
        ([[0, 3]; 2], [(0, 0); 2], 4),
        ([[0, 0]; 2], [(4, 0); 2], 8),
        ([[3, 3]; 2], [(-4, 0); 2], 8),
    ] {
        assert_eq!(coherences(source), blocks);
        let p = 2 * mean_16;
        assert_eq!(signs(source, source), [64 + p, 32 - p, 32 - p, p]);
    }

    // Redraw independently vs share one sign: identical one-copy averages.
    for ((p, m), e) in coherences(plus)
        .into_iter()
        .zip(coherences(minus))
        .zip(coherences(entropy))
    {
        assert_eq!((p.0 + m.0, p.1 + m.1), (2 * e.0, 2 * e.1));
    }
    let pp = signs(plus, plus);
    let mm = signs(minus, minus);
    let pm = signs(plus, minus);
    let mp = signs(minus, plus);
    for (i, expected) in signs(entropy, entropy).into_iter().enumerate() {
        assert_eq!(pp[i] + mm[i] + pm[i] + mp[i], 4 * expected);
        assert_eq!(pp[i] + mm[i], 2 * pp[i]);
    }
}
