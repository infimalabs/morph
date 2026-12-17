//! Exact finite-alphabet fibers; no floating-point features, lookup prices or training.
use std::collections::HashMap;

#[path = "handoff.rs"]
pub(super) mod handoff;

const WIDTH: usize = 8;
type Word = [i16; WIDTH];

fn digits(mut id: usize) -> Word {
    std::array::from_fn(|_| {
        let d = (id % 3) as i16;
        id /= 3;
        d
    })
}

// Horner, newest digit first, in Z[x]/P and Z[x]/G respectively.
fn residue(word: &Word) -> [i16; 5] {
    word.iter().rev().fold([0; 5], |[a, b, c, u, v], &d| {
        [d + c, a, b - c, d + v, u + v]
    })
}

// Independent schoolbook division. `lower` omits the monic leading coefficient.
fn divide<const N: usize>(mut poly: Word, lower: [i16; N]) -> [i16; N] {
    for k in (N..WIDTH).rev() {
        let q = poly[k];
        for (j, a) in lower.iter().enumerate() {
            poly[k - N + j] -= q * a;
        }
    }
    std::array::from_fn(|j| poly[j])
}

#[derive(Default)]
struct Census<const N: usize> {
    // Residue -> (first word, number seen). IDs are base-three words at this width.
    images: HashMap<[i16; N], (usize, usize)>,
    pairs: usize,
    first: Option<(usize, usize)>,
}

impl<const N: usize> Census<N> {
    fn see(&mut self, key: [i16; N], id: usize) {
        let (earliest, count) = self.images.entry(key).or_insert((id, 0));
        self.pairs += *count;
        if *count != 0 && self.first.is_none() {
            self.first = Some((*earliest, id));
        }
        *count += 1;
    }

    // Exact bits for independently offset-packing the N integer coordinates at this width.
    fn bits(&self) -> u32 {
        (0..N)
            .map(|i| {
                let (lo, hi) = self
                    .images
                    .keys()
                    .map(|k| k[i])
                    .fold((0, 0), |(lo, hi), x| (lo.min(x), hi.max(x)));
                u32::from((hi - lo) as u16)
                    .checked_ilog2()
                    .map_or(0, |n| n + 1)
            })
            .sum()
    }
}

fn census(width: usize) -> (Census<3>, Census<2>, Census<5>) {
    let (mut plastic, mut golden, mut joint) =
        (Census::default(), Census::default(), Census::default());
    for id in 0..3usize.pow(width as u32) {
        let word = digits(id);
        let key @ [a, b, c, u, v] = residue(&word);
        assert_eq!(divide(word, [-1, 0, 1]), [a, b, c]);
        assert_eq!(divide(word, [-1, -1]), [u, v]);
        plastic.see([a, b, c], id);
        golden.see([u, v], id);
        joint.see(key, id);
    }
    (plastic, golden, joint)
}

#[cfg(test)]
pub(super) fn plastic_pair() -> [Word; 2] {
    let (a, b) = census(4).0.first.unwrap();
    [digits(a), digits(b)]
}

pub(super) fn run() {
    let mut shortest = [None; 3];
    println!(
        "w | images P G P+G raw | unordered colliding pairs P G P+G raw | offset-packed bits P P+P G G+G P+G raw(base3)"
    );
    for w in 1..=WIDTH {
        let (p, g, j) = census(w);
        let n = 3usize.pow(w as u32);
        let (pb, gb) = (p.bits(), g.bits());
        println!(
            "{w} | {} {} {} {n} | {} {} {} 0 | {pb} {} {gb} {} {} {}",
            p.images.len(),
            g.images.len(),
            j.images.len(),
            p.pairs,
            g.pairs,
            j.pairs,
            2 * pb,
            2 * gb,
            pb + gb,
            (n - 1).ilog2() + 1
        );
        for (i, pair) in [p.first, g.first, j.first].into_iter().enumerate() {
            if shortest[i].is_none()
                && let Some((a, b)) = pair
            {
                let (left, right) = (digits(a), digits(b));
                let (x, y) = (residue(&left), residue(&right));
                let (same_p, same_g) = (x[..3] == y[..3], x[3..] == y[3..]);
                assert_eq!(
                    (same_p, same_g),
                    [(true, false), (false, true), (true, true)][i]
                );
                let name = ["P", "G", "P+G"][i];
                println!(
                    "  shortest {name}: {:?} vs {:?}; [P|G] = {x:?} vs {y:?}",
                    &left[..w],
                    &right[..w]
                );
                shortest[i] = Some(w);
            }
        }
    }
    assert_eq!(shortest, [Some(4), Some(3), Some(6)]);
}
