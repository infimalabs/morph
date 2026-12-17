//! Fixed marked measurements, propagated without reranking a coarse block.
#[path = "block_modes/identity.rs"]
pub(super) mod identity;

#[cfg(test)]
const SIZE: usize = 108;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Packet {
    sum: i128,
    contrast: [i128; 3],
}

fn six(x: &[i128]) -> Packet {
    let [a, b, c, d, e, f] = *x else {
        unreachable!("six-word block")
    };
    // Three successive pair sums feed the ordinary second-stage sum.
    Packet {
        sum: (a + b) + (c + d) + (e + f),
        contrast: [a - d, b - e, c - f],
    }
}

fn merge(packets: &[Packet]) -> Packet {
    let mut out = Packet::default();
    for p in packets {
        out.sum += p.sum;
        for (x, y) in out.contrast.iter_mut().zip(p.contrast) {
            *x += y;
        }
    }
    out
}

#[cfg(test)]
fn golden(mut seed: [i128; 2]) -> [i128; SIZE] {
    std::array::from_fn(|_| {
        let [a, b] = seed;
        seed = [b, a + b];
        a
    })
}

fn phase(a: i128, mut u: i128, mut v: i128) -> [i128; 6] {
    std::array::from_fn(|j| {
        let term = u + if j % 2 == 0 { a } else { -a };
        (u, v) = (v, v - u);
        term
    })
}

#[cfg(test)]
fn divisible(n: i128, d: i128) -> Option<i128> {
    (n % d == 0).then(|| n / d)
}

// Read exactly three aligned block totals. Their first differences remove
// the constant mode; both coefficients of the Fibonacci seed survive.
#[cfg(test)]
fn growing_seeds(totals: [i128; 3]) -> Option<[i128; 2]> {
    let [x, y, z] = totals;
    let [d, e] = [y - x, z - y];
    Some([
        divisible(3728 * d - 208 * e, -2048)?,
        divisible(128 * e - 2304 * d, -2048)?,
    ])
}

#[cfg(test)]
fn recover(
    Packet { sum, .. }: Packet,
    phase_tags: Option<[i128; 3]>,
    golden: Packet,
    blocks: i128,
) -> Option<[i128; 4]> {
    let c = divisible(sum - golden.sum, 6 * blocks)?;
    let [x, y, z] = phase_tags?;
    let [gx, gy, gz] = golden.contrast;
    let x = divisible(x - gx, 2 * blocks)?;
    let y = divisible(y - gy, 2 * blocks)?;
    let z = divisible(z - gz, 2 * blocks)?;
    let a = divisible(x + z - y, 3)?;
    Some([c, a, x - a, y + a])
}

#[test]
fn block_modes_exact_alias_and_two_contrast_refusal() {
    let flat = [1; 6];
    let alternating = [1, -1, 1, -1, 1, -1];
    let sixth = phase(0, 1, 0);
    let pairs = |x: [i128; 6]| [x[0] + x[1], x[2] + x[3], x[4] + x[5]];
    assert_eq!((flat[0], alternating[0], sixth[0]), (1, 1, 1));
    assert_eq!(pairs(alternating), [0; 3]);
    assert_eq!(pairs(sixth), [1, -2, 1]);
    assert_eq!(
        (six(&flat).sum, six(&alternating).sum, six(&sixth).sum),
        (6, 0, 0)
    );

    let erased = phase(1, -1, 1);
    let dark = six(&[0; 6]);
    let other = six(&erased);
    assert_ne!(erased, [0; 6]);
    assert_eq!(
        (dark.sum, &dark.contrast[..2]),
        (other.sum, &other.contrast[..2])
    );
    assert_ne!(dark.contrast[2], other.contrast[2]);
    assert_eq!(recover(other, None, dark, 1), None);
    assert_eq!(
        recover(other, Some(other.contrast), dark, 1),
        Some([0, 1, -1, 1])
    );
}

#[test]
fn block_modes_fixed_tags_recover_on_held_out_levels() {
    let seed = [3, -1];
    let periodic = [7, 2, -3, 4];
    let [c, a, u, v] = periodic;
    let g = golden(seed);
    let p = phase(a, u, v);
    let tape: [i128; SIZE] = std::array::from_fn(|j| g[j] + c + p[j % 6]);
    let packets: Vec<_> = tape.chunks_exact(6).map(six).collect();
    let fitted = growing_seeds(std::array::from_fn(|j| packets[j].sum)).unwrap();
    assert_eq!(fitted, seed);
    let clean: Vec<_> = golden(fitted).chunks_exact(6).map(six).collect();
    let check = |i: usize, blocks: usize, measured: Packet, prediction: Packet| {
        assert_eq!(recover(measured, None, prediction, blocks as i128), None);
        assert_eq!(
            recover(
                measured,
                Some(measured.contrast),
                prediction,
                blocks as i128
            ),
            Some(periodic),
            "fine block {i}, grouped {blocks}",
        );
    };
    for i in 3..packets.len() {
        check(i, 1, packets[i], clean[i]);
    }
    // Sizes 12 then 36, using only merged packets after size six.
    let pairs: Vec<_> = packets.chunks_exact(2).map(merge).collect();
    let predicted_pairs: Vec<_> = clean.chunks_exact(2).map(merge).collect();
    for i in 2..pairs.len() {
        check(2 * i, 2, pairs[i], predicted_pairs[i]);
    }
    for i in [1, 2] {
        let start = 3 * i;
        check(
            6 * i,
            6,
            merge(&pairs[start..start + 3]),
            merge(&predicted_pairs[start..start + 3]),
        );
    }
    assert!(clean.windows(2).all(|w| w[1].sum > w[0].sum));
}
